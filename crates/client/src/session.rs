//! Liga provider, máquina de estados e banco. É a única porta de entrada da interface.
use serde::Deserialize;
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::{mpsc, watch};

use crate::{
    collection::catalog,
    core::{AppError, Connection, Phase, Result, Signal},
    gameflow::{Machine, Outcome, View},
    integration::{ClientProvider, Command, Fault},
    storage::{Settings, Storage},
};

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Request {
    View,
    Catalog,
    Profile,
    Collection,
    Clash,
    News,
    Store,
    Capabilities,
    History,
    Settings,
    SaveSettings { settings: Settings },
    Command { command: Command },
    Simulate { fault: Fault },
}

pub struct Session {
    provider: Arc<dyn ClientProvider>,
    storage: Arc<Storage>,
    view: watch::Receiver<View>,
}

impl Session {
    /// Precisa rodar dentro de um runtime Tokio.
    pub fn start(provider: Arc<dyn ClientProvider>, storage: Storage) -> Self {
        let storage = Arc::new(storage);
        let (tx, view) = watch::channel(Machine::default().view().clone());
        tokio::spawn(run(provider.connect(), provider.clone(), storage.clone(), tx));
        Self { provider, storage, view }
    }

    /// Recebe sempre o estado mais recente; quem estiver lento pula os intermediários.
    pub fn subscribe(&self) -> watch::Receiver<View> {
        self.view.clone()
    }

    pub fn settings(&self) -> Result<Settings> {
        self.storage.settings()
    }

    pub async fn handle(&self, request: Request) -> Result<Value> {
        match request {
            Request::View => json(&*self.view.borrow()),
            Request::Catalog => json(catalog()),
            Request::Profile => json(self.provider.profile().await?),
            Request::Collection => json(self.provider.collection().await?),
            Request::Clash => json(self.provider.clash().await?),
            Request::News => json(self.provider.news().await?),
            Request::Store => json(self.provider.store().await?),
            Request::Capabilities => json(self.provider.capabilities()),
            Request::History => json(self.storage.history()?),
            Request::Settings => json(self.storage.settings()?),
            Request::SaveSettings { settings } => json(self.storage.save_settings(&settings)?),
            Request::Command { command } => {
                let connection = self.view.borrow().connection;
                match connection {
                    Connection::Connected => json(self.provider.execute(command).await?),
                    Connection::Incompatible => Err(AppError::unavailable(
                        "Versão do cliente não suportada. As ações estão bloqueadas.",
                    )),
                    _ => Err(AppError::unavailable("Sem conexão. Tente de novo após reconectar.")),
                }
            }
            Request::Simulate { fault } => json(self.provider.simulate(fault)?),
        }
    }
}

fn json(value: impl serde::Serialize) -> Result<Value> {
    serde_json::to_value(value)
        .map_err(|e| AppError { code: "internal", message: format!("Falha ao serializar: {e}") })
}

async fn run(
    mut signals: mpsc::Receiver<Signal>,
    provider: Arc<dyn ClientProvider>,
    storage: Arc<Storage>,
    view: watch::Sender<View>,
) {
    let mut machine = Machine::default();
    let mut saved = None;
    while let Some(signal) = signals.recv().await {
        let resync = match signal {
            Signal::Connected => true,
            Signal::Disconnected => {
                machine.disconnected();
                false
            }
            Signal::Event(envelope) => machine.apply(envelope) == Outcome::NeedsSnapshot,
        };
        // Se o snapshot falhar, a conexão caiu: o próximo `Connected` tenta de novo.
        if resync {
            match provider.snapshot().await {
                Ok(snapshot) => machine.restore(snapshot),
                Err(_) => machine.disconnected(),
            }
        }
        if let Phase::PostGame(result) = &machine.view().phase
            && saved.as_ref() != Some(&result.id)
        {
            match storage.save_match(result) {
                Ok(()) => saved = Some(result.id.clone()),
                Err(e) => eprintln!("histórico não gravado: {e}"),
            }
        }
        view.send_if_modified(|current| {
            let changed = current != machine.view();
            if changed {
                current.clone_from(machine.view());
            }
            changed
        });
    }
    machine.disconnected();
    view.send_replace(machine.view().clone());
}

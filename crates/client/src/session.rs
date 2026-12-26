//! Uma janela: liga a conta aberta nela ao `World` e à máquina de estados. É a única porta de entrada da interface.
use serde::Deserialize;
use serde_json::Value;
use std::sync::{Arc, Mutex, MutexGuard};
use tokio::{
    sync::{Mutex as AsyncMutex, mpsc, watch},
    task::JoinHandle,
};

use crate::{
    account::{Account, AccountId, Password},
    collection::{catalog, clash, news, profile},
    core::{AppError, Command, Connection, Fault, Result, Signal},
    gameflow::{Machine, Outcome, View},
    storage::Settings,
    world::World,
};

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Request {
    View,
    Catalog,
    Settings,
    SaveSettings { settings: Settings },
    SignUp { name: String, password: Password },
    SignIn { name: String, password: Password },
    // Daqui para baixo, só com conta aberta.
    SignOut,
    DeleteAccount { password: Password },
    Profile,
    Collection,
    Clash,
    News,
    Store,
    Wallet,
    History,
    Command { command: Command },
    Simulate { fault: Fault },
}

pub struct Session {
    world: Arc<World>,
    account: Mutex<Option<Account>>,
    /// Uma entrada ou saída por vez; guarda a tarefa que acompanha a conta aberta.
    door: AsyncMutex<Option<JoinHandle<()>>>,
    view: Arc<watch::Sender<View>>,
}

impl Session {
    pub fn new(world: Arc<World>) -> Self {
        let view = Arc::new(watch::Sender::new(Machine::new(None, world.unsaved()).view().clone()));
        Self { world, account: Mutex::default(), door: AsyncMutex::default(), view }
    }

    /// Recebe sempre o estado mais recente; quem estiver lento pula os intermediários.
    pub fn subscribe(&self) -> watch::Receiver<View> {
        self.view.subscribe()
    }

    /// Ajustes da conta aberta ou, sem ela, os do computador.
    pub fn settings(&self) -> Result<Settings> {
        self.world.settings(self.account().as_ref().map(|a| a.id))
    }

    fn account(&self) -> MutexGuard<'_, Option<Account>> {
        self.account.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn signed_in(&self) -> Result<Account> {
        self.account().clone().ok_or_else(AppError::unauthenticated)
    }

    pub async fn handle(&self, request: Request) -> Result<Value> {
        let id = || self.signed_in().map(|a| a.id);
        match request {
            Request::View => json(&*self.view.borrow()),
            Request::Catalog => json(catalog()),
            Request::Settings => json(self.settings()?),
            Request::SaveSettings { settings } => json(self.world.save_settings(id().ok(), &settings)?),
            Request::SignUp { name, password } => json(self.enter(&name, password, true).await?),
            Request::SignIn { name, password } => json(self.enter(&name, password, false).await?),
            Request::SignOut => json(self.leave(None).await?),
            Request::DeleteAccount { password } => json(self.leave(Some(password)).await?),
            Request::Profile => {
                let account = self.signed_in()?;
                let (progress, queues) = (self.world.progress(account.id)?, self.world.rankings(account.id)?);
                json(profile(account.name, progress, queues, self.world.honors(account.id)?))
            }
            Request::Collection => json(self.world.collection(id()?)?),
            Request::Clash => json(id().map(|_| clash())?),
            Request::News => json(id().map(|_| news())?),
            Request::Store => json(self.world.offers(id()?)?),
            Request::Wallet => json(self.world.wallet(id()?)?),
            Request::History => json(self.world.history(id()?)?),
            Request::Command { command } => {
                let id = id()?;
                let connection = self.view.borrow().connection;
                match connection {
                    Connection::Connected => json(self.world.execute(id, command)?),
                    Connection::Incompatible => Err(AppError::unavailable(
                        "Versão do cliente não suportada. As ações estão bloqueadas.",
                    )),
                    _ => Err(AppError::unavailable("Sem conexão. Tente de novo após reconectar.")),
                }
            }
            Request::Simulate { fault } => json(self.world.simulate(id()?, fault)?),
        }
    }

    async fn enter(&self, name: &str, password: Password, create: bool) -> Result<()> {
        let mut door = self.door.lock().await;
        if self.account().is_some() {
            return Err(AppError::invalid("Esta janela já tem uma conta aberta. Saia dela primeiro."));
        }
        let account = if create {
            self.world.sign_up(name, password).await?
        } else {
            self.world.sign_in(name, password).await?
        };
        let signals = self.world.open(account.clone())?;
        *self.account() = Some(account.clone());
        let machine = Machine::new(Some(account.clone()), self.world.unsaved());
        self.view.send_replace(machine.view().clone());
        *door =
            Some(tokio::spawn(follow(signals, self.world.clone(), account.id, machine, self.view.clone())));
        Ok(())
    }

    /// Fecha a conta desta janela. Com a senha, também a apaga.
    async fn leave(&self, delete: Option<Password>) -> Result<()> {
        let mut door = self.door.lock().await;
        let account = self.signed_in()?;
        match delete {
            Some(password) => self.world.delete(&account, password).await?,
            None => self.world.close(account.id),
        }
        *self.account() = None;
        // O canal fechou junto: a tarefa termina antes de a tela voltar à entrada.
        if let Some(task) = door.take() {
            let _ = task.await;
        }
        self.view.send_replace(Machine::new(None, self.world.unsaved()).view().clone());
        Ok(())
    }
}

/// Fechar a janela equivale a sair da conta.
impl Drop for Session {
    fn drop(&mut self) {
        if let Some(account) = self.account().take() {
            self.world.close(account.id);
        }
    }
}

fn json(value: impl serde::Serialize) -> Result<Value> {
    serde_json::to_value(value).map_err(|e| AppError::internal(format!("Falha ao serializar: {e}")))
}

/// Leva os sinais da conta à máquina de estados e publica o resultado, até a conta ser fechada.
async fn follow(
    mut signals: mpsc::Receiver<Signal>,
    world: Arc<World>,
    id: AccountId,
    mut machine: Machine,
    view: Arc<watch::Sender<View>>,
) {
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
            match world.snapshot(id) {
                Ok(snapshot) => machine.restore(snapshot),
                Err(_) => machine.disconnected(),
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
}

//! O mundo do processo: contas abertas, regras e banco. Cada comando passa por aqui, um de cada vez.
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard, Weak},
};
use tokio::{
    sync::{Notify, mpsc},
    time::{Instant, sleep_until},
};

use crate::{
    account::{Account, AccountId, Attempts, Password, display_name, name_key},
    collection::Collection,
    core::{AppError, Command, Fault, MatchResult, Result, Signal, Snapshot},
    progress::Progress,
    seat::Seat,
    storage::{Settings, Storage, Wallet},
    store::{Offer, offers, price},
};

pub struct World {
    storage: Storage,
    state: Mutex<State>,
    changed: Arc<Notify>,
    seed: u64,
    speed: u32,
}

#[derive(Default)]
struct State {
    /// Contas abertas; cada uma em uma janela.
    seats: HashMap<AccountId, Seat>,
    attempts: Attempts,
}

impl World {
    /// Precisa rodar dentro de um runtime Tokio. `speed` acelera só as esperas que não dependem do jogador.
    pub fn start(storage: Storage, seed: u64, speed: u32) -> Arc<Self> {
        let changed = Arc::new(Notify::new());
        let world =
            Arc::new(Self { storage, state: Mutex::default(), changed: changed.clone(), seed, speed });
        tokio::spawn(keep_time(Arc::downgrade(&world), changed));
        world
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub async fn sign_up(&self, name: &str, password: Password) -> Result<Account> {
        let name = display_name(name)?;
        password.validate()?;
        let hash = blocking(move || password.hash()).await??;
        self.storage.create_account(&name, &name_key(&name), &hash)
    }

    /// Nome inexistente e senha errada têm a mesma resposta.
    pub async fn sign_in(&self, name: &str, password: Password) -> Result<Account> {
        let wrong = || AppError::invalid("Nome ou senha incorretos.");
        let key = name_key(&display_name(name).map_err(|_| wrong())?);
        self.authenticate(&key, password).await?.ok_or_else(wrong)
    }

    async fn authenticate(&self, key: &str, password: Password) -> Result<Option<Account>> {
        self.state().attempts.begin(key)?;
        let (account, hash) = self.storage.account(key)?.unzip();
        let right = blocking(move || password.matches(hash.as_deref())).await?;
        if right {
            self.state().attempts.succeed(key);
        }
        Ok(account.filter(|_| right))
    }

    /// Exige a senha de novo. Se o banco falhar, a conta continua aberta.
    pub async fn delete(&self, account: &Account, password: Password) -> Result<()> {
        if self.authenticate(&name_key(&account.name), password).await?.is_none() {
            return Err(AppError::invalid("Senha incorreta."));
        }
        let mut state = self.state();
        self.storage.delete_account(account.id)?;
        state.seats.remove(&account.id);
        Ok(())
    }

    /// Liga a conta a uma janela.
    pub fn open(&self, account: Account) -> Result<mpsc::Receiver<Signal>> {
        let mut state = self.state();
        if state.seats.contains_key(&account.id) {
            return Err(AppError::invalid("Esta conta já está aberta em outra janela."));
        }
        // Pode ter sido excluída por outra janela enquanto a senha era conferida.
        if !self.storage.account(&name_key(&account.name))?.is_some_and(|(a, _)| a.id == account.id) {
            return Err(AppError::invalid("Esta conta não existe mais."));
        }
        let id = account.id;
        let (seat, signals) = Seat::open(account, self.seed.wrapping_add((id as u64) << 32), self.speed);
        state.seats.insert(id, seat);
        Ok(signals)
    }

    /// Desliga a conta da janela: grupo, fila e seleção dela terminam aqui.
    pub fn close(&self, id: AccountId) {
        self.state().seats.remove(&id);
        self.changed.notify_one();
    }

    fn seat<T>(&self, id: AccountId, act: impl FnOnce(&mut Seat) -> Result<T>) -> Result<T> {
        act(self.state().seats.get_mut(&id).ok_or_else(AppError::unauthenticated)?)
    }

    pub fn snapshot(&self, id: AccountId) -> Result<Snapshot> {
        self.seat(id, |s| s.snapshot())
    }

    pub fn execute(&self, id: AccountId, command: Command) -> Result<()> {
        if let Command::Buy { champion, skin, currency } = command {
            let price = price(&champion, skin, currency)?;
            // Sob a trava: duas compras da mesma conta nunca conferem o saldo ao mesmo tempo.
            return self.seat(id, |s| {
                s.online()?;
                self.storage.buy(id, &champion, skin, currency, price)
            });
        }
        let result = self.seat(id, |s| s.execute(command));
        self.changed.notify_one();
        result
    }

    pub fn simulate(&self, id: AccountId, fault: Fault) -> Result<()> {
        self.seat(id, |s| {
            s.simulate(fault);
            Ok(())
        })?;
        self.changed.notify_one();
        Ok(())
    }

    pub fn unsaved(&self) -> bool {
        self.storage.unsaved()
    }

    pub fn offers(&self, id: AccountId) -> Result<Vec<Offer>> {
        Ok(offers(&self.storage.owned(id)?))
    }

    pub fn collection(&self, id: AccountId) -> Result<Collection> {
        let (champions, skins): (Vec<_>, Vec<_>) =
            self.storage.owned(id)?.into_iter().partition(|(_, skin)| *skin == 0);
        Ok(Collection {
            champions: champions.into_iter().map(|(id, _)| id).collect(),
            skins: skins.into_iter().map(|(id, skin)| format!("{id}:{skin}")).collect(),
        })
    }

    pub fn wallet(&self, id: AccountId) -> Result<Wallet> {
        self.storage.wallet(id)
    }

    pub fn progress(&self, id: AccountId) -> Result<Progress> {
        self.storage.progress(id)
    }

    pub fn history(&self, id: AccountId) -> Result<Vec<MatchResult>> {
        // Sob a trava: quem já viu o resultado o encontra gravado.
        let _state = self.state();
        self.storage.history(id)
    }

    pub fn settings(&self, account: Option<AccountId>) -> Result<Settings> {
        self.storage.settings(account)
    }

    pub fn save_settings(&self, account: Option<AccountId>, settings: &Settings) -> Result<()> {
        self.storage.save_settings(account, settings)
    }

    fn due(&self) -> Option<Instant> {
        self.state().seats.values().filter_map(Seat::due).min()
    }

    fn wake(&self) {
        let now = Instant::now();
        for (&id, seat) in &mut self.state().seats {
            if let Some(result) = seat.wake(now) {
                // Só aparece depois de gravado. Sem recompensa, a tela avisa que a partida não foi registrada.
                let saved = self.storage.finish_match(id, result.clone()).unwrap_or_else(|e| {
                    eprintln!("partida não gravada: {e}");
                    result
                });
                seat.show(saved);
            }
        }
    }
}

impl Drop for World {
    fn drop(&mut self) {
        self.changed.notify_one();
    }
}

/// Dorme até o próximo prazo ou até um comando: não há polling. Termina junto com o mundo.
async fn keep_time(world: Weak<World>, changed: Arc<Notify>) {
    loop {
        let Some(next) = world.upgrade().map(|w| w.due()) else { return };
        tokio::select! {
            () = sleep_until(next.unwrap_or_else(Instant::now)), if next.is_some() => {
                if let Some(world) = world.upgrade() {
                    world.wake();
                }
            }
            () = changed.notified() => {}
        }
    }
}

/// O Argon2 ocupa a CPU por dezenas de milissegundos: fora das threads do runtime.
async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Result<T> {
    tokio::task::spawn_blocking(work).await.map_err(|_| AppError::internal("A operação foi interrompida."))
}

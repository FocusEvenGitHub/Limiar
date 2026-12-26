//! Fronteira entre o app e qualquer origem de dados.
use serde::Deserialize;
use tokio::sync::mpsc;

pub mod mock;

use crate::{
    collection::{Collection, News, Profile, Tournament},
    core::{BoxFuture, Result, Signal, Snapshot},
    matchmaking::{Mode, Role},
    store::{Currency, Store},
};

pub trait ClientProvider: Send + Sync {
    /// Inicia a conexão. Chamado uma única vez.
    fn connect(&self) -> mpsc::Receiver<Signal>;
    fn snapshot(&self) -> BoxFuture<'_, Result<Snapshot>>;
    fn execute(&self, command: Command) -> BoxFuture<'_, Result<()>>;
    fn profile(&self) -> BoxFuture<'_, Result<Profile>>;
    fn collection(&self) -> BoxFuture<'_, Result<Collection>>;
    fn clash(&self) -> BoxFuture<'_, Result<Vec<Tournament>>>;
    fn news(&self) -> BoxFuture<'_, Result<Vec<News>>>;
    fn store(&self) -> BoxFuture<'_, Result<Store>>;
    /// Só o provider simulado provoca falhas.
    fn simulate(&self, _fault: Fault) -> Result<()> {
        Err(crate::core::AppError::unavailable("Disponível apenas na demonstração."))
    }
}

/// Toda variante corresponde a um clique do jogador.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Command {
    CreateLobby {
        mode: Mode,
    },
    LeaveLobby,
    Invite {
        friend: String,
    },
    Kick {
        member: String,
    },
    SetRoles {
        roles: [Role; 2],
    },
    StartQueue,
    CancelQueue,
    AcceptMatch,
    DeclineMatch,
    Hover {
        champion: String,
    },
    Ban {
        champion: String,
    },
    Pick {
        champion: String,
    },
    SetSpells {
        spells: [String; 2],
    },
    SetRunes {
        page: String,
    },
    SetSkin {
        skin: u32,
    },
    ReturnHome,
    PlayAgain,
    /// Compra fictícia, sem dinheiro real.
    BuyDemo {
        champion: String,
        skin: u32,
        currency: Currency,
    },
    SendMessage {
        friend: String,
        text: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Fault {
    Disconnect,
    OutOfOrder,
    Duplicate,
    UnknownEvent,
    ToggleVersion,
}

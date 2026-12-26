//! Tipos compartilhados por todos os módulos.
use serde::{Deserialize, Serialize};
use std::{future::Future, pin::Pin, time::SystemTime};

use crate::{
    champion_select::ChampionSelect,
    matchmaking::{Lobby, Queue, ReadyCheck},
    social::{Friend, Message},
};

/// Versão do contrato entre provider e núcleo. Um snapshot com outra versão bloqueia as ações.
pub const PROTOCOL: u32 = 1;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
pub type Result<T> = std::result::Result<T, AppError>;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AppError {
    pub code: &'static str,
    pub message: String,
}

impl AppError {
    pub fn invalid(message: impl Into<String>) -> Self {
        Self { code: "invalid", message: message.into() }
    }
    pub fn unavailable(message: impl Into<String>) -> Self {
        Self { code: "unavailable", message: message.into() }
    }
    pub fn storage(error: impl std::fmt::Display) -> Self {
        Self { code: "storage", message: format!("Falha no banco local: {error}") }
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for AppError {}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "name", rename_all = "camelCase")]
pub enum Phase {
    Home,
    Lobby(Lobby),
    Matchmaking(Queue),
    ReadyCheck(ReadyCheck),
    ChampionSelect(ChampionSelect),
    Loading(Match),
    InGame(Match),
    PostGame(MatchResult),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Match {
    pub started_at: u64,
    /// `None` quando a duração não é conhecida.
    pub ends_at: Option<u64>,
    pub mode: String,
    /// Conversa da equipe, a mesma da seleção.
    pub chat: String,
    pub players: Vec<Player>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Player {
    pub name: String,
    pub champion: String,
    pub skin: u32,
    pub ally: bool,
    pub me: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchResult {
    pub id: String,
    pub played_at: u64,
    pub duration_secs: u32,
    pub mode: String,
    pub win: bool,
    pub players: Vec<PlayerResult>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerResult {
    #[serde(flatten)]
    pub player: Player,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub damage: u32,
    pub gold: u32,
    pub cs: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Connection {
    Connecting,
    Connected,
    Reconnecting,
    Incompatible,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Event {
    Phase {
        phase: Phase,
    },
    Friends {
        friends: Vec<Friend>,
    },
    Message {
        message: Message,
    },
    /// Evento de uma versão mais nova: ignorado, nunca fatal.
    #[serde(other)]
    Unknown,
}

/// `epoch` muda a cada conexão; `seq` cresce de um em um dentro dela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Envelope {
    pub epoch: u64,
    pub seq: u64,
    pub event: Event,
}

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::large_enum_variant)] // quase todo sinal é um evento; encaixotar só somaria alocações
pub enum Signal {
    Connected,
    Disconnected,
    Event(Envelope),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub protocol: u32,
    pub epoch: u64,
    pub seq: u64,
    pub phase: Phase,
    pub friends: Vec<Friend>,
    pub messages: Vec<Message>,
}

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

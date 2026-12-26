//! Tipos compartilhados por todos os módulos.
use serde::{Deserialize, Serialize};
use std::time::SystemTime;

use crate::{
    champion_select::ChampionSelect,
    matchmaking::{Invite, Level, Lobby, Mode, Queue, ReadyCheck, Role},
    progress::{RankChange, Reward},
    social::{Friend, Message},
    store::Currency,
};

/// Versão do contrato entre `World` e `Session`. Um snapshot com outra versão bloqueia as ações.
pub const PROTOCOL: u32 = 2;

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
    /// A interface volta à tela de entrada.
    pub fn unauthenticated() -> Self {
        Self { code: "unauthenticated", message: "Entre em uma conta para continuar.".into() }
    }
    pub fn internal(message: impl Into<String>) -> Self {
        Self { code: "internal", message: message.into() }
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
    PostGame(MatchResult),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Match {
    pub started_at: u64,
    pub ends_at: u64,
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
    /// Vazios em partidas antigas.
    #[serde(default)]
    pub spells: Vec<String>,
    #[serde(default)]
    pub rune_page: String,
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
    /// Vazio em partidas anteriores às recompensas ou quando a gravação falhou.
    #[serde(default)]
    pub reward: Option<Reward>,
    /// Só em partidas ranqueadas.
    #[serde(default)]
    pub ranking: Option<RankChange>,
    /// Origem de todos os números. Vazia em partidas antigas.
    #[serde(default)]
    pub seed: Option<u32>,
    /// Colega que esta conta reconheceu.
    #[serde(default)]
    pub honor: Option<Honor>,
}

/// `player` é a posição em `MatchResult::players`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Honor {
    pub player: usize,
    pub kind: HonorKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HonorKind {
    Calm,
    Teamwork,
    Leadership,
}

impl HonorKind {
    pub fn key(self) -> &'static str {
        match self {
            Self::Calm => "calm",
            Self::Teamwork => "teamwork",
            Self::Leadership => "leadership",
        }
    }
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
    Invites {
        invites: Vec<Invite>,
    },
    Message {
        message: Message,
    },
    /// Abriu, trocou ou fechou a conversa com um amigo.
    Chat {
        chat: Option<String>,
        messages: Vec<Message>,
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
    pub invites: Vec<Invite>,
    pub chat: Option<String>,
    pub messages: Vec<Message>,
}

/// Toda variante corresponde a um clique do jogador.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Command {
    CreateLobby {
        mode: Mode,
    },
    LeaveLobby,
    /// Só amigos online.
    Invite {
        friend: String,
    },
    AnswerInvite {
        party: String,
        accept: bool,
    },
    Kick {
        member: String,
    },
    SetRoles {
        roles: [Role; 2],
    },
    /// Personalizada: muda de lugar.
    TakeSeat {
        seat: usize,
    },
    /// Personalizada: põe, troca ou tira (`None`) um simulado.
    SetBot {
        seat: usize,
        level: Option<Level>,
    },
    /// Nível dos adversários, no treino e contra simulados.
    SetLevel {
        level: Level,
    },
    SetBans {
        on: bool,
    },
    /// No resultado: reconhece um colega do próprio time.
    Honor {
        honor: Honor,
    },
    /// Procura partida ou, nos modos sem fila, começa.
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
    /// Compra com moeda fictícia, sem dinheiro real.
    Buy {
        champion: String,
        skin: u32,
        currency: Currency,
    },
    SendMessage {
        friend: String,
        text: String,
    },
    /// Pelo nome da conta.
    RequestFriend {
        name: String,
    },
    AnswerFriend {
        friend: String,
        accept: bool,
    },
    /// Desfaz a amizade ou cancela o pedido enviado.
    RemoveFriend {
        friend: String,
    },
    /// Conversa à vista; `None` quando nenhuma está.
    OpenChat {
        friend: Option<String>,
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

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

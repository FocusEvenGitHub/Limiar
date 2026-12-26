//! Lobby, fila e confirmação de partida.
use serde::{Deserialize, Serialize};

pub const PARTY_LIMIT: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    Draft,
    RankedSolo,
    RankedFlex,
    Aram,
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Draft => "Escolha alternada",
            Self::RankedSolo => "Ranqueada solo/duo",
            Self::RankedFlex => "Ranqueada flexível",
            Self::Aram => "ARAM",
        }
    }
    pub fn party_limit(self) -> usize {
        if self == Self::RankedSolo { 2 } else { PARTY_LIMIT }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Role {
    Top,
    Jungle,
    Mid,
    Bottom,
    Support,
    Fill,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Member {
    pub id: String,
    pub name: String,
    pub me: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Lobby {
    pub mode: Mode,
    pub mode_label: String,
    pub limit: usize,
    pub members: Vec<Member>,
    pub roles: [Role; 2],
    /// Por que o jogador voltou ao lobby, quando não foi ele que pediu.
    pub notice: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Queue {
    pub mode_label: String,
    pub started_at: u64,
    pub estimate_secs: u32,
    pub members: Vec<Member>,
    pub limit: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadyCheck {
    pub mode_label: String,
    pub started_at: u64,
    pub ends_at: u64,
    pub accepted: bool,
}

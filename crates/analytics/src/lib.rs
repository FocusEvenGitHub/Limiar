//! Limiar Analytics: consulta de perfis reais de League of Legends.
//! Isolado da simulação por decisão (ADR 0011): este crate e `limiar-client` não dependem um do outro.
pub mod cache;
pub mod demo;
pub mod game;
pub mod limit;
pub mod names;
pub mod riot;
pub mod server;
pub mod service;
pub mod stats;

use serde_json::{Value, json};
use std::time::SystemTime;

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

pub type Result<T> = std::result::Result<T, Fault>;

/// Nenhuma variante guarda o erro original da rede: ele poderia levar detalhes do pedido para a tela.
#[derive(Debug, Clone, PartialEq)]
pub enum Fault {
    Invalid(String),
    NotFound(&'static str),
    /// Segundos até poder tentar de novo.
    Limited(u64),
    /// Chave recusada ou vencida.
    Key,
    /// Rede ou serviço da Riot fora do ar.
    Down,
    /// O identificador guardado não vale mais. Acontece ao trocar de chave.
    Stale,
    Internal(String),
}

impl Fault {
    /// Com cache antigo, estes erros não impedem de mostrar o que já se sabe.
    pub fn transient(&self) -> bool {
        matches!(self, Self::Limited(_) | Self::Key | Self::Down)
    }

    pub fn status(&self) -> u16 {
        match self {
            Self::Invalid(_) => 400,
            Self::NotFound(_) => 404,
            Self::Limited(_) => 429,
            Self::Key | Self::Down | Self::Stale => 502,
            Self::Internal(_) => 500,
        }
    }

    pub fn json(&self) -> Value {
        let (code, message) = match self {
            Self::Invalid(text) => ("invalid", text.clone()),
            Self::NotFound(text) => ("notFound", (*text).into()),
            Self::Limited(s) => ("limited", format!("Limite de consultas atingido. Tente de novo em {s} s.")),
            Self::Key => ("key", "A Riot recusou a chave do gateway. Ela pode ter vencido.".into()),
            Self::Down => ("down", "A Riot não respondeu. Tente de novo em instantes.".into()),
            Self::Stale => ("stale", "O perfil guardado não vale mais. Consulte de novo.".into()),
            Self::Internal(text) => ("internal", text.clone()),
        };
        let retry = if let Self::Limited(s) = self { Some(s) } else { None };
        json!({ "code": code, "message": message, "retryAfter": retry })
    }
}

impl From<rusqlite::Error> for Fault {
    fn from(error: rusqlite::Error) -> Self {
        Self::Internal(format!("Falha no cache da Análise: {error}"))
    }
}
impl From<serde_json::Error> for Fault {
    fn from(_: serde_json::Error) -> Self {
        Self::Internal("Registro ilegível no cache da Análise.".into())
    }
}

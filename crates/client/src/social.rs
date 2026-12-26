//! Amigos, presença e chat.
use serde::{Deserialize, Serialize};

use crate::core::{AppError, Result};

pub const MESSAGE_LIMIT: usize = 500;
/// Mensagens guardadas por conversa. A da equipe vive só em memória; a de amigos, no banco.
pub const CHAT_CAPACITY: usize = 200;
pub const FRIEND_LIMIT: u32 = 100;
pub const REQUEST_LIMIT: u32 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Presence {
    Online,
    InParty,
    InGame,
    Offline,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Relation {
    Friend,
    /// Pedido recebido, à espera de resposta.
    Incoming,
    /// Pedido enviado.
    Outgoing,
}

/// Amizade ou pedido. Em pedidos a presença é sempre `Offline`: só amigos a conhecem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Friend {
    pub id: String,
    pub name: String,
    pub relation: Relation,
    pub presence: Presence,
    pub unread: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    pub id: u64,
    pub friend_id: String,
    pub mine: bool,
    /// Quem escreveu, na conversa da equipe.
    pub sender: Option<String>,
    pub text: String,
    pub sent_at: u64,
}

pub fn validate_message(text: &str) -> Result<&str> {
    let text = text.trim();
    if text.is_empty() {
        return Err(AppError::invalid("Escreva uma mensagem."));
    }
    if text.chars().count() > MESSAGE_LIMIT {
        return Err(AppError::invalid(format!("A mensagem passa de {MESSAGE_LIMIT} caracteres.")));
    }
    Ok(text)
}

pub fn push_message(messages: &mut Vec<Message>, message: Message) {
    let same = |m: &Message| m.friend_id == message.friend_id;
    if messages.iter().filter(|m| same(m)).count() >= CHAT_CAPACITY
        && let Some(oldest) = messages.iter().position(same)
    {
        messages.remove(oldest);
    }
    messages.push(message);
}

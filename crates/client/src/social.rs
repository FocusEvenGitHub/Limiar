//! Amigos, presença e chat.
use serde::{Deserialize, Serialize};

use crate::core::{AppError, Result};

pub const MESSAGE_LIMIT: usize = 500;
/// Mensagens mantidas em memória. O chat nunca é gravado em disco.
pub const CHAT_CAPACITY: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Presence {
    Online,
    Away,
    InGame,
    Offline,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Friend {
    pub id: String,
    pub name: String,
    pub presence: Presence,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    pub id: u64,
    pub friend_id: String,
    pub mine: bool,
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
    messages.push(message);
    if messages.len() > CHAT_CAPACITY {
        messages.remove(0);
    }
}

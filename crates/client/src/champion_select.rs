//! Regras da seleção de campeões. Nenhuma função daqui escolhe pelo jogador.
use serde::{Deserialize, Serialize};

use crate::{
    collection::catalog,
    core::{AppError, Result},
    matchmaking::Role,
};

/// Ordem de escolha. Células 0 a 4 são aliadas; 5 a 9, adversárias.
pub const PICK_ORDER: [usize; 10] = [0, 5, 6, 1, 2, 7, 8, 3, 4, 9];
pub const RUNE_PAGES: [&str; 4] = ["Conquistador", "Eletrocutar", "Invocar Aery", "Guardião"];

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Step {
    Ban,
    Pick,
    Final,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Slot {
    pub name: String,
    pub role: Role,
    pub champion: Option<String>,
    pub skin: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChampionSelect {
    pub step: Step,
    pub started_at: u64,
    pub ends_at: u64,
    pub slots: Vec<Slot>,
    pub me: usize,
    /// Posição em `PICK_ORDER` durante as escolhas.
    pub turn: usize,
    pub active: Option<usize>,
    /// Um por célula, revelados juntos ao fim da fase de bans. `None`: não baniu.
    pub bans: Vec<Option<String>>,
    pub my_ban: Option<String>,
    pub hover: Option<String>,
    pub spells: [String; 2],
    pub rune_page: String,
    pub rune_pages: Vec<String>,
    /// Conversa da equipe nesta partida.
    pub chat: String,
}

impl ChampionSelect {
    pub fn my_turn(&self) -> bool {
        match self.step {
            Step::Ban => self.my_ban.is_none(),
            Step::Pick => self.active == Some(self.me),
            Step::Final => false,
        }
    }

    pub fn is_taken(&self, id: &str) -> bool {
        self.bans.iter().flatten().chain(&self.my_ban).any(|b| b == id)
            || self.slots.iter().any(|s| s.champion.as_deref() == Some(id))
    }

    fn check_free(&self, id: &str) -> Result<()> {
        if catalog().champion(id).is_none() {
            return Err(AppError::invalid("Campeão desconhecido."));
        }
        if self.is_taken(id) {
            return Err(AppError::invalid("Este campeão já foi banido ou escolhido."));
        }
        Ok(())
    }

    pub fn hover(&mut self, id: String) -> Result<()> {
        self.check_free(&id)?;
        if self.step == Step::Final || self.slots[self.me].champion.is_some() {
            return Err(AppError::invalid("Sua escolha já foi confirmada."));
        }
        self.hover = Some(id);
        Ok(())
    }

    pub fn ban(&mut self, id: String) -> Result<()> {
        if self.step != Step::Ban || !self.my_turn() {
            return Err(AppError::invalid("Não é a sua vez de banir."));
        }
        self.check_free(&id)?;
        self.my_ban = Some(id);
        self.hover = None;
        Ok(())
    }

    pub fn pick(&mut self, id: String) -> Result<()> {
        if self.step != Step::Pick || !self.my_turn() {
            return Err(AppError::invalid("Não é a sua vez de escolher."));
        }
        self.check_free(&id)?;
        self.slots[self.me].champion = Some(id);
        self.hover = None;
        Ok(())
    }

    pub fn set_spells(&mut self, spells: [String; 2]) -> Result<()> {
        if spells[0] == spells[1] || spells.iter().any(|s| !catalog().has_spell(s)) {
            return Err(AppError::invalid("Escolha dois feitiços diferentes."));
        }
        self.spells = spells;
        Ok(())
    }

    pub fn set_runes(&mut self, page: String) -> Result<()> {
        if !self.rune_pages.contains(&page) {
            return Err(AppError::invalid("Página de runas desconhecida."));
        }
        self.rune_page = page;
        Ok(())
    }

    pub fn set_skin(&mut self, skin: u32) -> Result<()> {
        let slot = &mut self.slots[self.me];
        let valid = slot
            .champion
            .as_deref()
            .and_then(|id| catalog().champion(id))
            .is_some_and(|c| c.skins.iter().any(|s| s.num == skin));
        if !valid {
            return Err(AppError::invalid("Visual indisponível para este campeão."));
        }
        slot.skin = skin;
        Ok(())
    }
}

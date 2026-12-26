//! Regras da seleção de campeões. Há uma por partida; cada conta recebe só o que pode ver.
//! Nenhuma função daqui escolhe pelo jogador.
use serde::{Deserialize, Serialize};

use crate::{
    account::AccountId,
    collection::catalog,
    core::{AppError, Player, Result},
    matchmaking::Role,
};

/// Ordem de escolha. Os lugares 0 a 4 são de um time; 5 a 9, do outro.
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
    /// Intenção de escolha. Nunca vem preenchida nos adversários.
    pub hover: Option<String>,
    pub skin: u32,
    /// Ninguém joga neste lugar.
    pub empty: bool,
}

/// A seleção como uma conta a vê: 0 a 4 são sempre aliados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChampionSelect {
    pub step: Step,
    pub started_at: u64,
    pub ends_at: u64,
    pub slots: Vec<Slot>,
    pub me: usize,
    pub active: Option<usize>,
    /// Um por lugar, revelados juntos ao fim da fase de bans. `None`: não baniu.
    pub bans: Vec<Option<String>>,
    pub my_ban: Option<String>,
    /// Falso quando a partida não tem banimentos.
    pub banning: bool,
    /// Todos os campeões liberados, como no treino.
    pub free: bool,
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
}

/// Um lugar na partida.
#[derive(Debug, Clone)]
pub(crate) struct Cell {
    /// `None`: participante simulado.
    pub account: Option<AccountId>,
    pub name: String,
    pub role: Role,
    pub accepted: bool,
    /// Ninguém joga neste lugar.
    pub empty: bool,
    /// Peso na chance de vitória.
    pub power: u32,
    pub champion: Option<String>,
    pub skin: u32,
    pub ban: Option<String>,
    pub hover: Option<String>,
    pub spells: [String; 2],
    pub rune_page: String,
}

/// O estado único da partida.
#[derive(Debug)]
pub(crate) struct Draft {
    pub cells: Vec<Cell>,
    pub step: Step,
    /// Posição em `PICK_ORDER` durante as escolhas.
    pub turn: usize,
    pub banning: bool,
    pub free: bool,
    pub started_at: u64,
    pub ends_at: u64,
}

/// Troca os times de lugar para quem está no segundo. Vale nos dois sentidos.
pub(crate) fn seen_from(cell: usize, index: usize) -> usize {
    (index + cell / 5 * 5) % 10
}

impl Draft {
    pub fn active(&self) -> Option<usize> {
        PICK_ORDER.get(self.turn).copied().filter(|_| self.step == Step::Pick)
    }

    /// Banimentos só contam depois de revelados.
    pub fn is_taken(&self, id: &str) -> bool {
        self.cells.iter().any(|c| {
            c.champion.as_deref() == Some(id) || (self.step != Step::Ban && c.ban.as_deref() == Some(id))
        })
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

    pub fn hover(&mut self, cell: usize, id: String) -> Result<()> {
        self.check_free(&id)?;
        if self.step == Step::Final || self.cells[cell].champion.is_some() {
            return Err(AppError::invalid("Sua escolha já foi confirmada."));
        }
        self.cells[cell].hover = Some(id);
        Ok(())
    }

    pub fn ban(&mut self, cell: usize, id: String) -> Result<()> {
        if self.step != Step::Ban || self.cells[cell].ban.is_some() {
            return Err(AppError::invalid("Não é a sua vez de banir."));
        }
        self.check_free(&id)?;
        self.cells[cell].ban = Some(id);
        self.cells[cell].hover = None;
        Ok(())
    }

    pub fn pick(&mut self, cell: usize, id: String) -> Result<()> {
        if self.active() != Some(cell) || self.cells[cell].champion.is_some() {
            return Err(AppError::invalid("Não é a sua vez de escolher."));
        }
        self.check_free(&id)?;
        self.cells[cell].champion = Some(id);
        self.cells[cell].hover = None;
        Ok(())
    }

    pub fn set_spells(&mut self, cell: usize, spells: [String; 2]) -> Result<()> {
        if spells[0] == spells[1] || spells.iter().any(|s| !catalog().has_spell(s)) {
            return Err(AppError::invalid("Escolha dois feitiços diferentes."));
        }
        self.cells[cell].spells = spells;
        Ok(())
    }

    pub fn set_runes(&mut self, cell: usize, page: String) -> Result<()> {
        if !RUNE_PAGES.contains(&page.as_str()) {
            return Err(AppError::invalid("Página de runas desconhecida."));
        }
        self.cells[cell].rune_page = page;
        Ok(())
    }

    pub fn set_skin(&mut self, cell: usize, skin: u32) -> Result<()> {
        let slot = &mut self.cells[cell];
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

    pub fn view(&self, cell: usize, chat: String) -> ChampionSelect {
        let mine = &self.cells[cell];
        let seen = || (0..10).map(|i| (i < 5, &self.cells[seen_from(cell, i)]));
        ChampionSelect {
            step: self.step,
            started_at: self.started_at,
            ends_at: self.ends_at,
            slots: seen()
                .map(|(ally, c)| Slot {
                    name: c.name.clone(),
                    role: c.role,
                    champion: c.champion.clone(),
                    hover: c.hover.clone().filter(|_| ally),
                    skin: if ally { c.skin } else { 0 },
                    empty: c.empty,
                })
                .collect(),
            me: seen_from(cell, cell),
            active: self.active().map(|c| seen_from(cell, c)),
            bans: if self.step == Step::Ban { vec![] } else { seen().map(|(_, c)| c.ban.clone()).collect() },
            my_ban: mine.ban.clone(),
            banning: self.banning,
            free: self.free,
            spells: mine.spells.clone(),
            rune_page: mine.rune_page.clone(),
            rune_pages: RUNE_PAGES.map(Into::into).to_vec(),
            chat,
        }
    }

    /// Todos os jogadores e os lugares deles, com o time de `cell` primeiro.
    pub fn players(&self, cell: usize) -> Vec<(usize, Player)> {
        (0..10)
            .map(|i| (i, seen_from(cell, i)))
            .filter(|(_, at)| !self.cells[*at].empty)
            .map(|(i, at)| {
                let c = &self.cells[at];
                let player = Player {
                    name: c.name.clone(),
                    champion: c.champion.clone().unwrap_or_default(),
                    skin: c.skin,
                    ally: i < 5,
                    me: at == cell,
                    spells: c.spells.to_vec(),
                    rune_page: c.rune_page.clone(),
                };
                (at, player)
            })
            .collect()
    }
}

//! Nível, experiência e recompensas. Só contas, sem estado: quem grava é o extrato.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub level: u32,
    pub xp_in_level: u64,
    pub xp_to_next: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reward {
    pub ip: u64,
    pub rp: u64,
    pub xp: u64,
    /// Nível alcançado, quando a partida fez a conta subir.
    pub level_up: Option<u32>,
}

/// Saldos de uma conta nova.
pub const START_IP: u64 = 1500;
pub const START_RP: u64 = 1000;
pub const RP_PER_LEVEL: u64 = 100;

/// Experiência para sair do nível `level`.
fn cost(level: u32) -> u64 {
    (200 + 50 * (u64::from(level) - 1)).min(1000)
}

impl Progress {
    pub fn from_xp(xp: u64) -> Self {
        let (mut level, mut left) = (1, xp);
        while left >= cost(level) {
            left -= cost(level);
            level += 1;
        }
        Self { level, xp_in_level: left, xp_to_next: cost(level) - left }
    }
}

/// O que uma partida rende a quem tinha `xp` antes dela.
pub fn reward(xp: u64, win: bool) -> Reward {
    let (ip, gained) = if win { (250, 200) } else { (150, 120) };
    let (before, after) = (Progress::from_xp(xp).level, Progress::from_xp(xp + gained).level);
    Reward {
        ip,
        rp: u64::from(after - before) * RP_PER_LEVEL,
        xp: gained,
        level_up: (after > before).then_some(after),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nivel_segue_a_tabela() {
        let level = |xp| Progress::from_xp(xp).level;
        assert_eq!([level(0), level(199), level(200), level(449), level(450)], [1, 1, 2, 2, 3]);
        assert_eq!(Progress::from_xp(449), Progress { level: 2, xp_in_level: 249, xp_to_next: 1 });
        // A partir do nível 17 o custo para de crescer.
        assert_eq!([cost(16), cost(17), cost(18), cost(500)], [950, 1000, 1000, 1000]);
    }

    #[test]
    fn partida_rende_e_paga_o_nivel() {
        assert_eq!(reward(0, true), Reward { ip: 250, rp: 100, xp: 200, level_up: Some(2) });
        assert_eq!(reward(0, false), Reward { ip: 150, rp: 0, xp: 120, level_up: None });
        assert_eq!(reward(449, false).level_up, Some(3));
    }
}

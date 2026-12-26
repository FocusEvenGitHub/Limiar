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

/// O que uma partida rende a quem tinha `xp` antes dela. `share` é a porcentagem que o modo paga.
pub fn reward(xp: u64, win: bool, share: u64) -> Reward {
    let (ip, gained) = if win { (250, 200) } else { (150, 120) };
    let (ip, gained) = (ip * share / 100, gained * share / 100);
    let (before, after) = (Progress::from_xp(xp).level, Progress::from_xp(xp + gained).level);
    Reward {
        ip,
        rp: u64::from(after - before) * RP_PER_LEVEL,
        xp: gained,
        level_up: (after > before).then_some(after),
    }
}

/// Placar das filas ranqueadas. Mede só partidas simuladas, nunca habilidade.
pub const WIN_POINTS: i64 = 20;
pub const LOSS_POINTS: i64 = 15;

/// Efeito de uma partida ranqueada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RankChange {
    /// O que somou ou perdeu de fato.
    pub change: i64,
    pub tier: String,
    pub points: u32,
}

/// Divisão e pontos dentro dela. A última divisão não tem teto.
pub fn tier(total: u32) -> (String, u32) {
    let division = (total / 100).min(19);
    let name = ["Bronze", "Prata", "Ouro", "Platina", "Diamante"][division as usize / 4];
    let step = ["IV", "III", "II", "I"][division as usize % 4];
    (format!("{name} {step}"), total - division * 100)
}

pub fn rank(total: u32, win: bool) -> u32 {
    let change = if win { WIN_POINTS } else { -LOSS_POINTS };
    (i64::from(total) + change).max(0) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranked_points_climb_divisions_and_stop_at_zero() {
        assert_eq!(rank(10, false), 0);
        assert_eq!(tier(0), ("Bronze IV".into(), 0));
        assert_eq!(tier(rank(90, true)), ("Bronze III".into(), 10));
        assert_eq!(tier(400), ("Prata IV".into(), 0));
        assert_eq!(tier(1_999), ("Diamante I".into(), 99));
        assert_eq!(tier(2_350), ("Diamante I".into(), 450));
    }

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
        assert_eq!(reward(0, true, 100), Reward { ip: 250, rp: 100, xp: 200, level_up: Some(2) });
        assert_eq!(reward(0, false, 100), Reward { ip: 150, rp: 0, xp: 120, level_up: None });
        assert_eq!(reward(449, false, 100).level_up, Some(3));
        // Mais do que uma partida paga hoje: cada nível alcançado conta.
        assert_eq!(reward(0, true, 500), Reward { ip: 1250, rp: 300, xp: 1000, level_up: Some(4) });
        assert_eq!(reward(0, true, 50), Reward { ip: 125, rp: 0, xp: 100, level_up: None });
        assert_eq!(reward(199, true, 0), Reward { ip: 0, rp: 0, xp: 0, level_up: None });
    }
}

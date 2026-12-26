//! Números de uma partida simulada. A mesma semente dá sempre o mesmo resultado, e nada da conta influencia.

/// Um jogador no placar, na ordem dos lugares da partida.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Line {
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub damage: u32,
    pub gold: u32,
    pub cs: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Score {
    /// Time vencedor: 0 ou 1.
    pub winner: usize,
    pub duration_secs: u32,
    pub lines: [Line; 10],
}

pub fn simulate(seed: u32) -> Score {
    // Espalha sementes vizinhas; o xorshift não aceita zero.
    let mut state = (u64::from(seed) + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mut random = |below: u32| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        ((state >> 32) % u64::from(below)) as u32
    };
    let winner = random(2) as usize;
    let duration_secs = 1_200 + random(1_201);
    let mut lines = [Line::default(); 10];
    let most = 20 + random(21);
    let least = 6 + random(most - 6);
    // Cada abate tem um autor, uma vítima e, às vezes, ajudantes: por isso os times sempre batem.
    for (team, total) in [(winner, most), (1 - winner, least)] {
        for _ in 0..total {
            let killer = random(5) as usize;
            lines[team * 5 + killer].kills += 1;
            lines[(1 - team) * 5 + random(5) as usize].deaths += 1;
            for helper in (0..5).filter(|h| *h != killer) {
                lines[team * 5 + helper].assists += u32::from(random(5) < 2);
            }
        }
    }
    let minutes = duration_secs / 60;
    for (cell, line) in lines.iter_mut().enumerate() {
        // Tropas por minuto, em décimos, por função.
        line.cs = minutes * ([62, 50, 68, 72, 12][cell % 5] + random(20)) / 10;
        line.damage = 4_000 + minutes * 250 + line.kills * 1_100 + line.assists * 350 + random(5_000);
        line.gold = 500 + minutes * 130 + line.cs * 20 + line.kills * 300 + line.assists * 120;
    }
    Score { winner, duration_secs, lines }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn teams_always_add_up() {
        let mut wins = 0;
        for seed in 0..1000 {
            let score = simulate(seed);
            assert_eq!(score, simulate(seed));
            wins += score.winner;
            assert!((1_200..=2_400).contains(&score.duration_secs));
            let (a, b) = score.lines.split_at(5);
            for (team, foes) in [(a, b), (b, a)] {
                let kills: u32 = team.iter().map(|l| l.kills).sum();
                assert_eq!(kills, foes.iter().map(|l| l.deaths).sum::<u32>(), "semente {seed}");
                assert!(team.iter().all(|l| l.assists <= kills - l.kills), "semente {seed}");
            }
        }
        assert!((400..600).contains(&wins), "{wins} vitórias de um dos times em mil");
    }
}

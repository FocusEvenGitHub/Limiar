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

/// Chance, em porcentagem, de o primeiro time vencer. Forças iguais dão 50.
fn odds(power: &[u32; 10]) -> u32 {
    let [a, b] = [0, 5].map(|team| power[team..team + 5].iter().sum::<u32>() as i32);
    (50 + 100 * (a - b) / (a + b).max(1)).clamp(10, 90) as u32
}

/// `power` é o peso de cada lugar na chance de vitória; zero é um lugar vazio. Os dois times precisam de alguém.
pub fn simulate(seed: u32, power: [u32; 10]) -> Score {
    // Espalha sementes vizinhas; o xorshift não aceita zero.
    let mut state = (u64::from(seed) + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mut random = |below: u32| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        ((state >> 32) % u64::from(below)) as u32
    };
    let present = [0, 5].map(|team| (team..team + 5).filter(|&c| power[c] > 0).collect::<Vec<_>>());
    let winner = usize::from(random(100) >= odds(&power));
    let duration_secs = 1_200 + random(1_201);
    let mut lines = [Line::default(); 10];
    let most = 20 + random(21);
    let least = 6 + random(most - 6);
    // Cada abate tem um autor, uma vítima e, às vezes, ajudantes: por isso os times sempre batem.
    let people = present.iter().map(Vec::len).sum::<usize>() as u32;
    for (team, total) in [(winner, most), (1 - winner, least)] {
        let (own, foes) = (&present[team], &present[1 - team]);
        // Com menos gente, menos abates.
        for _ in 0..(total * people / 10).max(1) {
            let killer = own[random(own.len() as u32) as usize];
            lines[killer].kills += 1;
            lines[foes[random(foes.len() as u32) as usize]].deaths += 1;
            for &helper in own.iter().filter(|h| **h != killer) {
                lines[helper].assists += u32::from(random(5) < 2);
            }
        }
    }
    let minutes = duration_secs / 60;
    for (cell, line) in lines.iter_mut().enumerate().filter(|(cell, _)| power[*cell] > 0) {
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
            let score = simulate(seed, [3; 10]);
            assert_eq!(score, simulate(seed, [3; 10]));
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

    #[test]
    fn level_changes_only_the_odds() {
        let against = |level: u32| {
            let power = std::array::from_fn(|c| if c < 5 { 3 } else { level });
            (0..1000).filter(|seed| simulate(*seed, power).winner == 0).count()
        };
        let [easy, medium, hard] = [2, 3, 4].map(against);
        assert!(easy > medium + 100 && medium > hard + 50, "{easy}, {medium}, {hard}");
        assert_eq!(odds(&[3; 10]), 50);
        // Um contra cinco continua possível.
        assert_eq!(odds(&[3, 0, 0, 0, 0, 4, 4, 4, 4, 4]), 10);
    }

    #[test]
    fn empty_places_never_score() {
        for seed in 0..200 {
            let score = simulate(seed, [0, 0, 3, 0, 0, 0, 0, 2, 0, 0]);
            for (cell, line) in score.lines.iter().enumerate() {
                assert_eq!(*line == Line::default(), ![2, 7].contains(&cell), "semente {seed}, lugar {cell}");
            }
            assert_eq!(score.lines[2].kills, score.lines[7].deaths);
        }
    }
}

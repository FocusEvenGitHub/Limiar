//! Contas sobre as partidas já reduzidas. Funções puras; as definições estão na spec 015.
use serde::Serialize;

use crate::{
    game::{Game, Queue},
    names::Named,
};

/// Partidas em cada ponto da média móvel.
const WINDOW: usize = 5;
/// Abaixo disto, a porcentagem vem com aviso.
const SMALL: usize = 5;
const TOP: usize = 8;

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub summary: Summary,
    /// Da mais antiga à mais nova.
    pub evolution: Vec<Point>,
    pub champions: Vec<Usage>,
    pub items: Vec<Usage>,
    pub runes: Vec<Usage>,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub games: usize,
    pub wins: usize,
    pub remakes: usize,
    pub small: bool,
    pub win_rate: Option<f64>,
    /// `None` sem mortes: a tela mostra "Perfeito", ou nada quando não há partidas.
    pub kda: Option<f64>,
    pub kills: u64,
    pub deaths: u64,
    pub assists: u64,
    /// Não se aplica ao ARAM.
    pub cs_per_minute: Option<f64>,
    pub participation: Option<f64>,
    pub damage_per_minute: Option<f64>,
    pub vision_per_minute: Option<f64>,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Point {
    pub id: String,
    pub played_at: u64,
    pub champion: String,
    pub win: bool,
    pub kda: Measure,
    pub cs: Option<Measure>,
    pub damage: Measure,
}
/// O valor da partida e a média móvel até ela.
#[derive(Debug, PartialEq, Serialize)]
pub struct Measure {
    pub value: f64,
    pub average: f64,
}

/// Quantas vezes algo foi usado. É um registro do que o jogador fez, não uma recomendação.
#[derive(Debug, PartialEq, Serialize)]
pub struct Usage {
    #[serde(flatten)]
    pub what: Named,
    pub games: usize,
    pub wins: usize,
    pub kda: Option<f64>,
}

fn sum(games: &[&Game], field: impl Fn(&Game) -> u64) -> u64 {
    games.iter().map(|g| field(g)).sum()
}
fn round(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}
fn ratio(part: u64, whole: u64) -> Option<f64> {
    (whole > 0).then(|| round(part as f64 / whole as f64))
}
fn per_minute(games: &[&Game], field: impl Fn(&Game) -> u64) -> Option<f64> {
    let seconds = sum(games, |g| g.seconds);
    (seconds > 0).then(|| round(sum(games, field) as f64 * 60.0 / seconds as f64))
}
fn kda(games: &[&Game]) -> Option<f64> {
    ratio(sum(games, |g| g.kills + g.assists), sum(games, |g| g.deaths))
}
/// No gráfico, zero mortes conta como uma: "Perfeito" não tem altura.
fn kda_height(games: &[&Game]) -> f64 {
    ratio(sum(games, |g| g.kills + g.assists), sum(games, |g| g.deaths).max(1)).unwrap_or(0.0)
}
fn wins(games: &[&Game]) -> usize {
    games.iter().filter(|g| g.win).count()
}

fn usage(games: &[&Game], of: impl Fn(&Game) -> Vec<Named>) -> Vec<Usage> {
    let mut groups: Vec<(Named, Vec<&Game>)> = Vec::new();
    for game in games {
        let mut seen = Vec::new();
        for what in of(game) {
            // Dois itens iguais na mesma partida contam uma vez.
            if seen.contains(&what.id) {
                continue;
            }
            seen.push(what.id);
            match groups.iter_mut().find(|g| g.0.id == what.id) {
                Some(group) => group.1.push(game),
                None => groups.push((what, vec![game])),
            }
        }
    }
    groups.sort_by_key(|(what, games)| (std::cmp::Reverse(games.len()), what.id));
    groups.truncate(TOP);
    let one = |(what, games): (Named, Vec<&Game>)| Usage {
        what,
        games: games.len(),
        wins: wins(&games),
        kda: kda(&games),
    };
    groups.into_iter().map(one).collect()
}

/// `games` vem da mais nova à mais antiga, como na Riot.
pub fn report(games: &[Game]) -> Report {
    let counted: Vec<&Game> = games.iter().filter(|g| !g.remake).collect();
    let farmed: Vec<&Game> = counted.iter().copied().filter(|g| g.queue != Queue::Aram).collect();
    let won = wins(&counted);
    let summary = Summary {
        games: counted.len(),
        wins: won,
        remakes: games.len() - counted.len(),
        small: counted.len() < SMALL,
        win_rate: ratio(won as u64 * 100, counted.len() as u64),
        kda: kda(&counted),
        kills: sum(&counted, |g| g.kills),
        deaths: sum(&counted, |g| g.deaths),
        assists: sum(&counted, |g| g.assists),
        cs_per_minute: per_minute(&farmed, |g| g.cs),
        participation: ratio(sum(&counted, |g| (g.kills + g.assists) * 100), sum(&counted, |g| g.team_kills)),
        damage_per_minute: per_minute(&counted, |g| g.damage),
        vision_per_minute: per_minute(&counted, |g| g.vision),
    };
    let oldest: Vec<&Game> = counted.iter().rev().copied().collect();
    let evolution = oldest.iter().enumerate().map(|(i, game)| {
        let window = &oldest[(i + 1).saturating_sub(WINDOW)..=i];
        let farmed: Vec<&Game> = window.iter().copied().filter(|g| g.queue != Queue::Aram).collect();
        Point {
            id: game.id.clone(),
            played_at: game.played_at,
            champion: game.champion.name.clone(),
            win: game.win,
            kda: Measure { value: kda_height(&[*game]), average: kda_height(window) },
            cs: (game.queue != Queue::Aram).then(|| Measure {
                value: per_minute(&[*game], |g| g.cs).unwrap_or(0.0),
                average: per_minute(&farmed, |g| g.cs).unwrap_or(0.0),
            }),
            damage: Measure {
                value: per_minute(&[*game], |g| g.damage).unwrap_or(0.0),
                average: per_minute(window, |g| g.damage).unwrap_or(0.0),
            },
        }
    });
    Report {
        summary,
        evolution: evolution.collect(),
        champions: usage(&counted, |g| vec![g.champion.clone()]),
        items: usage(&counted, |g| g.items.clone()),
        runes: usage(&counted, |g| g.runes.first().cloned().into_iter().collect()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::names;

    fn game(id: u32, win: bool, (kills, deaths, assists): (u64, u64, u64)) -> Game {
        Game {
            id: id.to_string(),
            queue: Queue::Solo,
            played_at: 1000 - u64::from(id),
            seconds: 1800,
            win,
            remake: false,
            champion: names::champion(103),
            role: "MIDDLE".into(),
            kills,
            deaths,
            assists,
            team_kills: 20,
            cs: 210,
            gold: 12_000,
            damage: 18_000,
            vision: 30,
            items: vec![names::item(3089), names::item(3089)],
            runes: vec![names::rune(8112), names::rune(8000)],
            secondary: None,
            others: vec![],
        }
    }

    #[test]
    fn matches_the_numbers_done_by_hand() {
        let mut aram = game(3, false, (3, 5, 7));
        (aram.queue, aram.cs) = (Queue::Aram, 40);
        let mut remake = game(4, false, (0, 9, 0));
        remake.remake = true;
        let report = report(&[game(1, true, (10, 2, 5)), game(2, true, (4, 3, 6)), aram, remake]);
        let s = &report.summary;
        assert_eq!((s.games, s.wins, s.remakes, s.small), (3, 2, 1, true));
        assert_eq!(s.win_rate, Some(66.67));
        assert_eq!(s.kda, Some(3.5)); // (17 + 18) / 10
        assert_eq!(s.cs_per_minute, Some(7.0)); // 420 em 60 min; o ARAM não entra
        assert_eq!(s.participation, Some(58.33)); // 35 de 60
        assert_eq!(s.damage_per_minute, Some(600.0));
        assert_eq!(s.vision_per_minute, Some(1.0));
        assert_eq!((report.items[0].games, report.runes.len()), (3, 1));
        let ids: Vec<_> = report.evolution.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["3", "2", "1"], "da mais antiga à mais nova, sem o remake");
        assert!(report.evolution[0].cs.is_none());
        assert_eq!(report.evolution[2].kda, Measure { value: 7.5, average: 3.5 });
    }

    #[test]
    fn no_deaths_and_no_games_have_no_ratio() {
        assert_eq!(report(&[game(1, true, (5, 0, 5))]).summary.kda, None);
        assert_eq!(report(&[game(1, true, (5, 0, 5))]).evolution[0].kda.value, 10.0);
        let empty = report(&[]).summary;
        assert_eq!((empty.games, empty.win_rate, empty.kda, empty.cs_per_minute), (0, None, None, None));
    }

    #[test]
    fn the_average_forgets_games_older_than_the_window() {
        let games: Vec<_> = (0..7).map(|i| game(i, true, (if i == 6 { 100 } else { 2 }, 1, 0))).collect();
        let averages: Vec<_> = report(&games).evolution.iter().map(|p| p.kda.average).collect();
        assert_eq!(averages[0], 100.0);
        assert_eq!(averages[4], 21.6);
        assert_eq!(averages[5..], [2.0, 2.0]);
        assert!(!report(&games).summary.small);
    }
}

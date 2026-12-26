//! Fonte padrão: perfis inventados, no formato da Riot. Só existem os da lista, para nunca mostrar números falsos sob o
//! nome de alguém real.
use serde_json::{Value, json};

use crate::{Fault, Result, names, now_ms, riot::Ask, riot::MATCHES};

const HOUR: u64 = 3_600_000;
const BUILD: &[u32] = &[3078, 6653, 3157, 3089, 3031, 3006, 3020, 3047, 3071, 3053, 3742, 3026, 3111];
const KEYSTONES: &[(u32, u32)] = &[(8112, 8100), (8010, 8000), (8229, 8200), (8437, 8400), (8005, 8000)];

/// Nome, tag e quantas partidas tem. O último sempre responde "limite atingido".
const PROFILES: &[(&str, &str, u64)] =
    &[("Aurora de Teste", "DEMO", 24), ("Novato de Teste", "DEMO", 3), ("Limite de Teste", "DEMO", 0)];

pub struct Demo {
    /// As partidas são contadas para trás a partir daqui.
    today: u64,
}

impl Default for Demo {
    fn default() -> Self {
        Self { today: now_ms() / HOUR * HOUR }
    }
}

/// Sorteio repetível: a mesma semente dá sempre os mesmos números.
struct Dice(u64);
impl Dice {
    fn roll(&mut self, from: u64, to: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        from + (z ^ (z >> 31)) % (to - from + 1)
    }
}

impl Demo {
    pub fn examples() -> Vec<String> {
        PROFILES.iter().map(|(name, tag, _)| format!("{name}#{tag}")).collect()
    }

    pub fn ask(&self, ask: Ask) -> Result<Value> {
        let unknown = Fault::NotFound("Na demonstração só existem os perfis de exemplo.");
        match ask {
            Ask::Account { name, tag } => {
                let same = |p: &(&str, &str, u64)| {
                    p.0.to_lowercase() == name.to_lowercase() && p.1.eq_ignore_ascii_case(tag)
                };
                let index = PROFILES.iter().position(same).ok_or(unknown)?;
                if index == 2 {
                    return Err(Fault::Limited(20));
                }
                let (name, tag, _) = PROFILES[index];
                Ok(json!({ "puuid": format!("demo-{index}"), "gameName": name, "tagLine": tag }))
            }
            Ask::Summoner(puuid) => {
                Ok(json!({ "puuid": puuid, "summonerLevel": if puuid == "demo-0" { 214 } else { 31 } }))
            }
            Ask::Ranks("demo-0") => Ok(json!([
                { "queueType": "RANKED_SOLO_5x5", "tier": "GOLD", "rank": "II", "leaguePoints": 45, "wins": 52, "losses": 48 },
                { "queueType": "RANKED_FLEX_SR", "tier": "SILVER", "rank": "I", "leaguePoints": 72, "wins": 11, "losses": 9 },
            ])),
            Ask::Ranks(_) => Ok(json!([])),
            Ask::Mastery(puuid) => {
                let mut dice = Dice(puuid.len() as u64 + 7);
                let top = pool(puuid).into_iter().zip(0u64..).map(|(champion, i)| {
                    json!({ "championId": champion, "championLevel": 24 - i * 4, "championPoints": 260_000 / (i + 1) + dice.roll(0, 9000) })
                });
                Ok(top.collect())
            }
            Ask::MatchIds(puuid) => {
                let index: usize = puuid.trim_start_matches("demo-").parse().map_err(|_| unknown.clone())?;
                let total = PROFILES.get(index).ok_or(unknown)?.2;
                Ok((0..total).take(MATCHES).map(|n| format!("DEMO_{index}_{n}")).collect())
            }
            Ask::Match(id) => self.game(id).ok_or(unknown),
            Ask::Timeline(id) => timeline(id).ok_or(unknown),
        }
    }

    /// Só para o cache da demonstração: a Riot não fornece o passado do ranking.
    pub fn past_ranks(&self) -> impl Iterator<Item = (u64, Value)> {
        let steps = [
            ("III", 12),
            ("III", 38),
            ("III", 21),
            ("III", 64),
            ("III", 88),
            ("II", 9),
            ("II", 31),
            ("II", 18),
        ];
        let start = self.today - steps.len() as u64 * 48 * HOUR;
        steps.into_iter().enumerate().map(move |(i, (rank, points))| {
            let entry = json!([{ "queue": "solo", "tier": "GOLD", "division": rank, "points": points, "wins": 40 + i, "losses": 41 + i / 2 }]);
            (start + i as u64 * 48 * HOUR, entry)
        })
    }

    fn game(&self, id: &str) -> Option<Value> {
        let (index, n) = parse(id)?;
        let mut dice = Dice(index * 1000 + n);
        // Uma personalizada e uma de Arena provam que elas não aparecem; uma é encerrada no começo.
        let queue = match n {
            4 => 0,
            9 => 1700,
            _ => [420, 420, 420, 440, 450, 400][dice.roll(0, 5) as usize],
        };
        let remake = n == 13;
        let minutes = if remake { 3 } else { duration(id)? };
        let all = names::champion_ids();
        let seat = dice.roll(0, 9);
        let favorites = pool(&format!("demo-{index}"));
        let win = dice.roll(0, 99) < 54;
        let players = (0..10u64).map(|i| {
            let me = i == seat;
            let ally = (i < 5) == (seat < 5);
            let champion = if me { favorites[dice.roll(0, 9) as usize % 7 % favorites.len()] } else { all[dice.roll(0, all.len() as u64 - 1) as usize] };
            let good = u64::from(ally == win);
            let (keystone, style) = KEYSTONES[champion as usize % KEYSTONES.len()];
            let mut player = json!({
                "puuid": if me { format!("demo-{index}") } else { format!("outro-{i}") },
                "riotIdGameName": format!("Outro Jogador {i}"),
                "participantId": i + 1, "teamId": if i < 5 { 100 } else { 200 }, "championId": champion,
                "win": ally == win, "gameEndedInEarlySurrender": remake,
                "teamPosition": if queue == 450 { "" } else { ["TOP", "JUNGLE", "MIDDLE", "BOTTOM", "UTILITY"][i as usize % 5] },
                "kills": dice.roll(1, 5) + good * dice.roll(0, 7), "deaths": if me && n == 2 { 0 } else { dice.roll(2, 8) - good },
                "assists": dice.roll(2, 9) + good * 3,
                "totalMinionsKilled": minutes * dice.roll(48, 82) / 10, "neutralMinionsKilled": dice.roll(0, 16),
                "goldEarned": minutes * dice.roll(340, 460), "totalDamageDealtToChampions": minutes * dice.roll(420, 980),
                "visionScore": minutes * dice.roll(5, 13) / 10, "item6": 3340,
                "perks": { "styles": [
                    { "style": style, "selections": [{ "perk": keystone }] },
                    { "style": if style == 8300 { 8000 } else { 8300 }, "selections": [] },
                ] },
            });
            for slot in 0..(minutes / 6).min(6) {
                player[format!("item{slot}")] = json!(BUILD[(champion as u64 + slot * 2 + dice.roll(0, 1)) as usize % BUILD.len()]);
            }
            player
        });
        let players: Vec<Value> = players.collect();
        let start = self.today - (n + 1) * 9 * HOUR;
        Some(json!({
            "metadata": { "matchId": id },
            "info": { "queueId": queue, "gameStartTimestamp": start, "gameEndTimestamp": start + minutes * 60_000,
                "gameDuration": minutes * 60 + dice.roll(0, 59), "participants": players },
        }))
    }
}

fn parse(id: &str) -> Option<(u64, u64)> {
    let (index, n) = id.strip_prefix("DEMO_")?.split_once('_')?;
    Some((index.parse().ok()?, n.parse().ok()?))
}

fn duration(id: &str) -> Option<u64> {
    let (index, n) = parse(id)?;
    Some(Dice(index * 77 + n).roll(19, 38))
}

fn pool(puuid: &str) -> Vec<u32> {
    if puuid == "demo-0" { vec![103, 64, 222, 412, 86] } else { vec![22, 99, 32] }
}

fn timeline(id: &str) -> Option<Value> {
    let (index, n) = parse(id)?;
    let mut dice = Dice(index * 31 + n);
    let (mut gold, mut cs) = (500, 0);
    let frames = (0..=duration(id)?).map(|minute| {
        if minute > 0 {
            gold += dice.roll(180, 620);
            cs += if minute > 1 { dice.roll(3, 10) } else { 0 };
        }
        let at = minute * 60_000;
        let mut events = vec![];
        if minute % 6 == 1 {
            let item = BUILD[(n + minute) as usize % BUILD.len()];
            events.push(json!({ "type": "ITEM_PURCHASED", "participantId": 1, "timestamp": at, "itemId": item }));
        }
        json!({ "timestamp": at, "events": events, "participantFrames": { "1": { "totalGold": gold, "minionsKilled": cs, "jungleMinionsKilled": 0 } } })
    });
    let frames: Vec<Value> = frames.collect();
    let me = json!({ "participantId": 1, "puuid": format!("demo-{index}") });
    Some(json!({ "info": { "participants": [me], "frames": frames } }))
}

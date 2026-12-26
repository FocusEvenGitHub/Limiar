//! Reduz uma partida da Riot ao que a Análise mostra. Nada além disto é guardado.
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::names::{Named, champion, item, rune};

/// Só estas filas aparecem. Personalizadas exigem consentimento do jogador; Arena e modos com aprimoramentos têm regra
/// própria. Fila nova só entra por decisão: ver docs/RIOT_API.md.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Queue {
    Solo,
    Flex,
    Normal,
    Aram,
}

impl Queue {
    pub fn from_riot(id: u64) -> Option<Self> {
        match id {
            420 => Some(Self::Solo),
            440 => Some(Self::Flex),
            400 | 430 | 480 | 490 => Some(Self::Normal),
            450 => Some(Self::Aram),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: String,
    pub queue: Queue,
    pub played_at: u64,
    pub seconds: u64,
    pub win: bool,
    /// Encerrada por rendição antecipada: aparece na lista e fica fora das contas.
    pub remake: bool,
    pub champion: Named,
    pub role: String,
    pub kills: u64,
    pub deaths: u64,
    pub assists: u64,
    pub team_kills: u64,
    pub cs: u64,
    pub gold: u64,
    pub damage: u64,
    pub vision: u64,
    pub items: Vec<Named>,
    /// A primeira é a essencial.
    pub runes: Vec<Named>,
    pub secondary: Option<Named>,
    pub others: Vec<Other>,
}

/// Outro participante: campeão, time e placar. Nunca nome nem identificador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Other {
    pub champion: Named,
    pub ally: bool,
    pub kills: u64,
    pub deaths: u64,
    pub assists: u64,
}

/// A Riot omite campos vazios: ausente vale zero.
fn number(value: &Value, key: &str) -> u64 {
    value[key].as_u64().unwrap_or(0)
}
fn id(value: &Value) -> Option<u32> {
    value.as_u64().and_then(|n| u32::try_from(n).ok()).filter(|n| *n > 0)
}
fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

/// `None` quando a partida não pode aparecer ou não é do jogador.
pub fn reduce(raw: &Value, puuid: &str) -> Option<Game> {
    let info = &raw["info"];
    let queue = Queue::from_riot(info["queueId"].as_u64()?)?;
    let players = list(&info["participants"]);
    let me = players.iter().find(|p| p["puuid"] == puuid)?;
    let ally = |p: &Value| p["teamId"] == me["teamId"];
    let duration = number(info, "gameDuration");
    let styles = list(&me["perks"]["styles"]);
    let selections = |i: usize| list(styles.get(i).map_or(&Value::Null, |s| &s["selections"]));
    let others = players.iter().filter(|p| p["puuid"] != puuid).map(|p| Other {
        champion: champion(id(&p["championId"]).unwrap_or(0)),
        ally: ally(p),
        kills: number(p, "kills"),
        deaths: number(p, "deaths"),
        assists: number(p, "assists"),
    });
    Some(Game {
        id: raw["metadata"]["matchId"].as_str()?.into(),
        queue,
        played_at: number(info, "gameStartTimestamp"),
        // Antes do 11.20 não havia `gameEndTimestamp`, e a duração vinha em milissegundos.
        seconds: if info["gameEndTimestamp"].is_u64() { duration } else { duration / 1000 },
        win: me["win"] == true,
        remake: me["gameEndedInEarlySurrender"] == true,
        champion: champion(id(&me["championId"]).unwrap_or(0)),
        role: me["teamPosition"].as_str().unwrap_or("").into(),
        kills: number(me, "kills"),
        deaths: number(me, "deaths"),
        assists: number(me, "assists"),
        team_kills: players.iter().filter(|p| ally(p)).map(|p| number(p, "kills")).sum(),
        cs: number(me, "totalMinionsKilled") + number(me, "neutralMinionsKilled"),
        gold: number(me, "goldEarned"),
        damage: number(me, "totalDamageDealtToChampions"),
        vision: number(me, "visionScore"),
        // O sétimo espaço é o amuleto, que não faz parte da build.
        items: (0..6).filter_map(|i| id(&me[format!("item{i}")])).map(item).collect(),
        runes: selections(0).iter().chain(selections(1)).filter_map(|s| id(&s["perk"])).map(rune).collect(),
        secondary: styles.get(1).and_then(|s| id(&s["style"])).map(rune),
        others: others.collect(),
    })
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Timeline {
    pub minutes: Vec<Minute>,
    pub purchases: Vec<Purchase>,
}
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Minute {
    pub minute: u64,
    pub gold: u64,
    pub cs: u64,
}
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Purchase {
    pub minute: u64,
    pub items: Vec<Named>,
}

/// Ouro e farm por minuto e a ordem de compra, só do jogador consultado.
pub fn timeline(raw: &Value, puuid: &str) -> Option<Timeline> {
    let info = &raw["info"];
    let me = list(&info["participants"]).iter().find(|p| p["puuid"] == puuid)?["participantId"].as_u64()?;
    let mut minutes = Vec::new();
    let mut bought: Vec<(u64, u32)> = Vec::new();
    for frame in list(&info["frames"]) {
        let state = &frame["participantFrames"][me.to_string()];
        if state.is_object() {
            minutes.push(Minute {
                minute: (number(frame, "timestamp") + 30_000) / 60_000,
                gold: number(state, "totalGold"),
                cs: number(state, "minionsKilled") + number(state, "jungleMinionsKilled"),
            });
        }
        for event in list(&frame["events"]).iter().filter(|e| e["participantId"] == me) {
            match event["type"].as_str() {
                Some("ITEM_PURCHASED") => {
                    bought.extend(id(&event["itemId"]).map(|i| (number(event, "timestamp") / 60_000, i)));
                }
                // `beforeId` só vem preenchido quando o desfeito foi uma compra.
                Some("ITEM_UNDO") => {
                    let undone = id(&event["beforeId"]);
                    if let Some(at) = bought.iter().rposition(|b| Some(b.1) == undone) {
                        bought.remove(at);
                    }
                }
                _ => {}
            }
        }
    }
    let mut purchases: Vec<Purchase> = Vec::new();
    for (minute, bought) in bought {
        match purchases.last_mut().filter(|p| p.minute == minute) {
            Some(last) => last.items.push(item(bought)),
            None => purchases.push(Purchase { minute, items: vec![item(bought)] }),
        }
    }
    Some(Timeline { minutes, purchases })
}

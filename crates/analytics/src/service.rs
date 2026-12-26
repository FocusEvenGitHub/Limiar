//! Junta fonte, cache e contas. Uma consulta por perfil de cada vez: pedidos iguais simultâneos usam o cache do primeiro.
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use tokio::sync::Mutex as AsyncMutex;

use crate::{
    Fault, Result,
    cache::{Cache, DAY, Profile},
    demo::Demo,
    game::{self, Game, Queue, Timeline},
    names::champion,
    now_ms,
    riot::{Ask, MATCHES, SERVERS, Server, Source},
    stats,
};

const MINUTE: u64 = 60_000;

/// Quem se quer consultar. Não prova que a pessoa seja dona do perfil.
#[derive(Debug, Clone)]
pub struct Who {
    name: String,
    tag: String,
    server: &'static Server,
    key: String,
}

impl Who {
    pub fn new(riot_id: &str, server: &str) -> Result<Self> {
        let wrong = || Fault::Invalid("Escreva o Riot ID completo, como Nome#TAG.".into());
        let (name, tag) = riot_id.split_once('#').ok_or_else(wrong)?;
        let (name, tag) = (name.trim(), tag.trim());
        let fits = |text: &str, min, max| {
            (min..=max).contains(&text.chars().count()) && !text.chars().any(|c| c.is_control() || c == '#')
        };
        if !fits(name, 3, 16) || !fits(tag, 2, 5) {
            return Err(wrong());
        }
        let server = SERVERS
            .iter()
            .find(|s| s.id == server)
            .ok_or_else(|| Fault::Invalid("Escolha um servidor da lista.".into()))?;
        let key = format!("{name}#{tag}").to_lowercase();
        Ok(Self { name: name.into(), tag: tag.into(), server, key })
    }
}

/// Um trecho do perfil com a hora em que foi buscado.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Part {
    fetched_at: u64,
    /// A busca nova falhou e este é o valor antigo.
    stale: bool,
    value: Value,
}

pub struct Service {
    source: Source,
    cache: Cache,
    busy: Mutex<HashMap<String, Arc<AsyncMutex<()>>>>,
}

impl Service {
    pub fn new(source: Source, cache: Cache) -> Result<Self> {
        cache.purge(now_ms())?;
        Ok(Self { source, cache, busy: Mutex::default() })
    }

    pub fn cache(&self) -> &Cache {
        &self.cache
    }

    pub fn status(&self) -> Value {
        let servers: Vec<_> = SERVERS.iter().map(|s| json!({ "id": s.id, "name": s.name })).collect();
        let examples = if let Source::Demo(_) = self.source { Demo::examples() } else { vec![] };
        json!({ "source": self.source.name(), "servers": servers, "examples": examples })
    }

    fn turn(&self, who: &Who) -> Arc<AsyncMutex<()>> {
        let mut busy = self.busy.lock().unwrap_or_else(|e| e.into_inner());
        busy.retain(|_, lock| Arc::strong_count(lock) > 1);
        busy.entry(format!("{}/{}", who.server.id, who.key)).or_default().clone()
    }

    async fn resolve(&self, who: &Who) -> Result<Profile> {
        let now = now_ms();
        self.cache.purge(now)?;
        let known = self.cache.find(who.server.id, &who.key)?;
        if let Some(profile) = &known {
            self.cache.seen(profile.id, now)?;
            if now < profile.resolved_at + DAY {
                return Ok(profile.clone());
            }
        }
        let account = match self.source.ask(who.server, Ask::Account { name: &who.name, tag: &who.tag }).await
        {
            Ok(account) => account,
            Err(e) if e.transient() => return known.ok_or(e),
            Err(e) => return Err(e),
        };
        let puuid = account["puuid"].as_str().ok_or(Fault::Down)?;
        let name = account["gameName"].as_str().unwrap_or(&who.name);
        let tag = account["tagLine"].as_str().unwrap_or(&who.tag);
        self.cache.resolve(who.server.id, &who.key, (puuid, name, tag), now)?;
        let profile = self
            .cache
            .find(who.server.id, &who.key)?
            .ok_or_else(|| Fault::Internal("O cache da Análise não guardou o perfil.".into()))?;
        if let (Source::Demo(demo), "demo-0", true) = (&self.source, puuid, known.is_none()) {
            for (day, ranks) in demo.past_ranks() {
                self.cache.save_ranks(profile.id, day, &ranks)?;
            }
        }
        Ok(profile)
    }

    /// Do cache, se ainda vale; senão, da fonte. Se ela falhar por um motivo passageiro, volta o valor antigo.
    async fn part(
        &self,
        who: &Who,
        profile: &Profile,
        (kind, ttl): (&str, u64),
        ask: Ask<'_>,
        shape: fn(&Value) -> Value,
    ) -> Result<Part> {
        let now = now_ms();
        let known = self.cache.document(profile.id, kind)?;
        if let Some((at, value)) = &known
            && now < at + ttl
        {
            return Ok(Part { fetched_at: *at, stale: false, value: value.clone() });
        }
        match self.source.ask(who.server, ask).await {
            Ok(raw) => {
                let value = shape(&raw);
                self.cache.save_document(profile.id, kind, now, &value)?;
                if kind == "ranks" {
                    self.cache.save_ranks(profile.id, now, &value)?;
                }
                Ok(Part { fetched_at: now, stale: false, value })
            }
            Err(e) if e.transient() => match known {
                Some((fetched_at, value)) => Ok(Part { fetched_at, stale: true, value }),
                None => Err(e),
            },
            Err(e) => Err(e),
        }
    }

    pub async fn profile(&self, who: &Who) -> Result<Value> {
        let turn = self.turn(who);
        let _turn = turn.lock().await;
        match self.read_profile(who).await {
            Err(Fault::Stale) => {
                self.cache.forget(who.server.id, &who.key)?;
                self.read_profile(who).await
            }
            other => other,
        }
    }

    async fn read_profile(&self, who: &Who) -> Result<Value> {
        let profile = self.resolve(who).await?;
        let puuid = profile.puuid.as_str();
        let summoner =
            self.part(who, &profile, ("summoner", 10 * MINUTE), Ask::Summoner(puuid), level).await?;
        // O perfil aparece mesmo sem uma destas partes; a tela diz qual faltou.
        let optional = |part: Result<Part>| match part {
            Ok(part) => Ok(Some(part)),
            Err(e) if e.transient() => Ok(None),
            Err(e) => Err(e),
        };
        let ranks = self.part(who, &profile, ("ranks", 10 * MINUTE), Ask::Ranks(puuid), ranks).await;
        let mastery = self.part(who, &profile, ("mastery", 60 * MINUTE), Ask::Mastery(puuid), mastery).await;
        let (ranks, mastery) = (optional(ranks)?, optional(mastery)?);
        let days = self.cache.ranks(profile.id)?;
        let history: Vec<_> = days.iter().map(|(day, ranks)| json!({ "day": day, "ranks": ranks })).collect();
        Ok(json!({
            "source": self.source.name(),
            "name": profile.name, "tag": profile.tag, "server": who.server.name,
            "summoner": summoner, "ranks": ranks, "mastery": mastery, "rankHistory": history,
        }))
    }

    /// As `count` partidas mais recentes. A tela pede de cinco em cinco; as já vistas vêm do cache.
    pub async fn matches(&self, who: &Who, queue: Option<Queue>, count: usize) -> Result<Value> {
        let turn = self.turn(who);
        let _turn = turn.lock().await;
        let profile = self.resolve(who).await?;
        let keep = |raw: &Value| raw.clone();
        let list = self.part(who, &profile, ("ids", 2 * MINUTE), Ask::MatchIds(&profile.puuid), keep).await?;
        let ids: Vec<&str> = list.value.as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        let wanted = &ids[..count.min(MATCHES).min(ids.len())];
        let (mut games, mut trouble) = (Vec::new(), None);
        for (done, id) in wanted.iter().enumerate() {
            match self.game(who, &profile, id).await {
                Ok(game) => games.extend(game),
                // O que já veio aparece; o resto fica para a próxima tentativa.
                Err(e) if e.transient() && done > 0 => {
                    trouble = Some((done, e));
                    break;
                }
                Err(e) => return Err(e),
            }
        }
        let (checked, fault) = trouble.map_or((wanted.len(), None), |(done, e)| (done, Some(e.json())));
        games.retain(|g| queue.is_none_or(|q| q == g.queue));
        Ok(json!({
            "total": ids.len(), "checked": checked, "fault": fault,
            "fetchedAt": list.fetched_at, "stale": list.stale,
            "report": stats::report(&games), "games": games,
        }))
    }

    async fn game(&self, who: &Who, profile: &Profile, id: &str) -> Result<Option<Game>> {
        if let Some(known) = self.cache.game(profile.id, id)? {
            return Ok(known);
        }
        let game = match self.source.ask(who.server, Ask::Match(id)).await {
            Ok(raw) => game::reduce(&raw, &profile.puuid),
            // Partida que a Riot não tem mais: não aparece, e não vale perguntar de novo.
            Err(Fault::NotFound(_)) => None,
            Err(e) => return Err(e),
        };
        self.cache.save_game(profile.id, id, game.as_ref())?;
        Ok(game)
    }

    /// Só abre partidas que já apareceram na lista deste perfil.
    pub async fn timeline(&self, who: &Who, id: &str) -> Result<Timeline> {
        let turn = self.turn(who);
        let _turn = turn.lock().await;
        let missing = Fault::NotFound("Consulte o perfil antes de abrir esta partida.");
        let profile = self.cache.find(who.server.id, &who.key)?.ok_or(missing.clone())?;
        self.cache.game(profile.id, id)?.flatten().ok_or(missing)?;
        if let Some(known) = self.cache.timeline(profile.id, id)? {
            return Ok(known);
        }
        let raw = self.source.ask(who.server, Ask::Timeline(id)).await?;
        let timeline = game::timeline(&raw, &profile.puuid).ok_or(Fault::Down)?;
        self.cache.save_timeline(profile.id, id, &timeline)?;
        Ok(timeline)
    }

    pub async fn forget(&self, who: &Who) -> Result<Value> {
        let turn = self.turn(who);
        let _turn = turn.lock().await;
        Ok(json!({ "forgotten": self.cache.forget(who.server.id, &who.key)? }))
    }
}

fn level(raw: &Value) -> Value {
    json!({ "level": raw["summonerLevel"].as_u64().unwrap_or(0) })
}

/// Só o ranking oficial, como a Riot o informa.
fn ranks(raw: &Value) -> Value {
    let entry = |r: &Value| {
        let queue = match r["queueType"].as_str()? {
            "RANKED_SOLO_5x5" => "solo",
            "RANKED_FLEX_SR" => "flex",
            _ => return None,
        };
        let number = |key: &str| r[key].as_u64().unwrap_or(0);
        Some(json!({
            "queue": queue, "tier": r["tier"], "division": r["rank"],
            "points": number("leaguePoints"), "wins": number("wins"), "losses": number("losses"),
        }))
    };
    raw.as_array().into_iter().flatten().filter_map(entry).collect()
}

fn mastery(raw: &Value) -> Value {
    let entry = |m: &Value| {
        let id = m["championId"].as_u64().and_then(|id| u32::try_from(id).ok())?;
        Some(json!({ "champion": champion(id), "level": m["championLevel"], "points": m["championPoints"] }))
    };
    raw.as_array().into_iter().flatten().filter_map(entry).collect()
}

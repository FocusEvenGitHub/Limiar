//! O módulo inteiro contra uma Riot falsa neste computador. Nenhum teste chama a Riot de verdade.
use limiar_analytics::{
    Fault,
    cache::{Cache, DAY},
    demo::Demo,
    game::Queue,
    now_ms,
    riot::{Riot, Source},
    server::serve,
    service::{Service, Who},
};
use serde_json::{Value, json};
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

const KEY: &str = "RGAPI-chave-falsa-de-teste";

#[derive(Default)]
struct Fake {
    /// Host regional e caminho de cada pedido, com a hora de chegada.
    seen: Mutex<Vec<(String, Instant)>>,
    /// Quando presente, toda resposta é esta.
    broken: Mutex<Option<(u16, &'static str)>>,
    /// Limite de aplicação por segundo, aplicado de verdade.
    per_second: Option<usize>,
    exceeded: Mutex<usize>,
}

impl Fake {
    fn count(&self, part: &str) -> usize {
        self.seen.lock().unwrap().iter().filter(|s| s.0.contains(part)).count()
    }
    fn answer(&self, request: &str) -> (u16, String, Value) {
        let path = request.split(' ').nth(1).unwrap().to_owned();
        let now = Instant::now();
        let mut seen = self.seen.lock().unwrap();
        let host = path.split('/').nth(1).unwrap().to_owned();
        let same = |s: &&(String, Instant)| s.0.starts_with(&format!("/{host}/"));
        let recent = seen.iter().filter(same).filter(|s| now - s.1 < Duration::from_secs(1)).count();
        seen.push((path.clone(), now));
        let mut headers = String::new();
        if let Some(max) = self.per_second {
            headers = format!("X-App-Rate-Limit: {max}:1\r\nX-App-Rate-Limit-Count: {}:1\r\n", recent + 1);
            if recent >= max {
                *self.exceeded.lock().unwrap() += 1;
                return (429, headers + "Retry-After: 1\r\n", json!({}));
            }
        }
        if !request.to_lowercase().contains(&format!("x-riot-token: {}", KEY.to_lowercase())) {
            return (401, headers, json!({}));
        }
        if let Some((status, extra)) = *self.broken.lock().unwrap() {
            // O corpo repete a chave para provar que nada da resposta de erro vaza.
            return (status, format!("{headers}{extra}"), json!({ "status": { "message": KEY } }));
        }
        let body = match path.split('?').next().unwrap() {
            p if p.contains("/by-riot-id/Ana%20L%C3%BAcia/BR1") => {
                json!({ "puuid": "p1", "gameName": "Ana Lúcia", "tagLine": "BR1" })
            }
            p if p.contains("/summoners/by-puuid/p1") => json!({ "summonerLevel": 88 }),
            p if p.contains("/entries/by-puuid/p1") => json!([
                { "queueType": "RANKED_SOLO_5x5", "tier": "GOLD", "rank": "IV", "leaguePoints": 5, "wins": 3, "losses": 2 },
                { "queueType": "CHERRY", "leaguePoints": 900 },
            ]),
            p if p.contains("/champion-masteries/") => {
                json!([{ "championId": 103, "championLevel": 7, "championPoints": 1000 }])
            }
            p if p.ends_with("/by-puuid/p1/ids") => (0..20).map(|n| format!("BR1_{n}")).collect(),
            p if p.ends_with("/timeline") => timeline(),
            p if p.contains("/matches/BR1_") => game(p.rsplit('_').next().unwrap().parse().unwrap()),
            _ => return (404, headers, json!({})),
        };
        (200, headers, body)
    }
}

fn game(n: u64) -> Value {
    // 1: personalizada; 2: Arena; 3: fila que ainda não existe.
    let queue = match n {
        1 => 0,
        2 => 1700,
        3 => 9999,
        _ => 420,
    };
    let player = |puuid: &str, team, champion| {
        json!({ "puuid": puuid, "riotIdGameName": "Nome Alheio", "riotIdTagline": "XYZ", "summonerName": "Nome Alheio",
            "teamId": team, "championId": champion, "win": team == 100, "kills": 4, "deaths": 2, "assists": 6,
            "totalMinionsKilled": 150, "neutralMinionsKilled": 10, "item0": 3089, "item6": 3340,
            "perks": { "styles": [{ "style": 8100, "selections": [{ "perk": 8112 }] }, { "style": 8000, "selections": [] }] } })
    };
    json!({ "metadata": { "matchId": format!("BR1_{n}"), "participants": ["p1", "alheio"] },
        "info": { "queueId": queue, "gameDuration": 1200, "gameStartTimestamp": 1, "gameEndTimestamp": 2,
            "participants": [player("p1", 100, 103), player("alheio", 200, 64)] } })
}

fn timeline() -> Value {
    let event = |kind: &str, player, item, at| json!({ "type": kind, "participantId": player, "itemId": item, "beforeId": item, "timestamp": at });
    json!({ "info": { "participants": [{ "participantId": 2, "puuid": "p1" }, { "participantId": 1, "puuid": "alheio" }],
        "frames": [
            { "timestamp": 0, "participantFrames": { "2": { "totalGold": 500 }, "1": { "totalGold": 9 } }, "events": [] },
            { "timestamp": 60_012, "participantFrames": { "2": { "totalGold": 700, "minionsKilled": 4, "jungleMinionsKilled": 1 } }, "events": [
                event("ITEM_PURCHASED", 2, 3089, 61_000), event("ITEM_PURCHASED", 1, 3031, 61_000),
                event("ITEM_PURCHASED", 2, 3020, 62_000), event("ITEM_UNDO", 2, 3020, 63_000)] },
        ] } })
}

async fn start(fake: Fake) -> (Arc<Fake>, Service) {
    let fake = Arc::new(fake);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let shared = fake.clone();
    tokio::spawn(async move {
        loop {
            let (mut stream, _) = listener.accept().await.unwrap();
            let fake = shared.clone();
            tokio::spawn(async move {
                let mut text = Vec::new();
                while !text.ends_with(b"\r\n\r\n") {
                    text.push(stream.read_u8().await.unwrap());
                }
                let (status, headers, body) = fake.answer(&String::from_utf8(text).unwrap());
                let body = body.to_string();
                let reply = format!(
                    "HTTP/1.1 {status} X\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                stream.write_all(reply.as_bytes()).await.unwrap();
            });
        }
    });
    let riot = Riot::with_base(KEY, move |host| format!("http://127.0.0.1:{port}/{host}")).unwrap();
    (fake, Service::new(Source::Riot(riot), Cache::in_memory().unwrap()).unwrap())
}

fn ana() -> Who {
    Who::new(" Ana Lúcia # BR1", "br1").unwrap()
}
fn relaxed() -> Fake {
    Fake { per_second: Some(500), ..Fake::default() }
}

#[tokio::test]
async fn a_profile_brings_only_official_data_and_uses_the_right_hosts() {
    let (fake, service) = start(relaxed()).await;
    let profile = service.profile(&ana()).await.unwrap();
    assert_eq!((&profile["source"], &profile["name"]), (&json!("riot"), &json!("Ana Lúcia")));
    assert_eq!(profile["summoner"]["value"]["level"], 88);
    assert_eq!(profile["ranks"]["value"].as_array().unwrap().len(), 1, "a Arena não entra no ranking");
    assert_eq!(profile["mastery"]["value"][0]["champion"]["name"], "Ahri");
    assert_eq!(profile["rankHistory"].as_array().unwrap().len(), 1);
    assert_eq!((fake.count("/americas/riot/"), fake.count("/br1/lol/")), (1, 3));
    service.profile(&ana()).await.unwrap();
    assert_eq!(fake.count("/"), 4, "a segunda consulta vem do cache");
}

#[tokio::test]
async fn hidden_queues_and_other_names_never_leave_the_gateway() {
    let (fake, service) = start(relaxed()).await;
    let all = service.matches(&ana(), None, 20).await.unwrap();
    assert_eq!((&all["total"], &all["checked"]), (&json!(20), &json!(20)));
    let ids: Vec<_> = all["games"].as_array().unwrap().iter().map(|g| g["id"].as_str().unwrap()).collect();
    assert_eq!(ids.len(), 17);
    assert!(!ids.iter().any(|id| ["BR1_1", "BR1_2", "BR1_3"].contains(id)));
    assert_eq!(all["report"]["summary"]["csPerMinute"], 8.0);
    assert_eq!(all["games"][0]["items"].as_array().unwrap().len(), 1, "o amuleto fica fora");
    let text = all.to_string();
    assert!(!text.contains("Nome Alheio") && !text.contains("alheio") && !text.contains("XYZ"));
    assert_eq!(service.matches(&ana(), Some(Queue::Aram), 20).await.unwrap()["games"], json!([]));
    assert_eq!(fake.count("/matches/BR1_"), 20, "nem as escondidas são buscadas de novo");
    for hidden in ["BR1_1", "BR1_99", "../x"] {
        assert!(matches!(service.timeline(&ana(), hidden).await, Err(Fault::NotFound(_))));
    }
}

#[tokio::test]
async fn a_timeline_follows_only_the_player_and_drops_undone_purchases() {
    let (fake, service) = start(relaxed()).await;
    service.matches(&ana(), None, 5).await.unwrap();
    for _ in 0..2 {
        let timeline = json!(service.timeline(&ana(), "BR1_0").await.unwrap());
        assert_eq!(timeline["minutes"][1], json!({ "minute": 1, "gold": 700, "cs": 5 }));
        assert_eq!(timeline["purchases"].as_array().unwrap().len(), 1);
        assert_eq!(timeline["purchases"][0]["items"].as_array().unwrap().len(), 1);
    }
    assert_eq!(fake.count("/timeline"), 1);
}

#[tokio::test]
async fn equal_requests_at_once_become_one() {
    let (fake, service) = start(relaxed()).await;
    let who = ana();
    let (a, b, c) = tokio::join!(service.profile(&who), service.profile(&who), service.profile(&who));
    assert!(a.is_ok() && b.is_ok() && c.is_ok());
    assert_eq!(fake.count("/"), 4);
}

#[tokio::test]
async fn the_server_limit_is_never_exceeded() {
    let (fake, service) = start(Fake { per_second: Some(8), ..Fake::default() }).await;
    let page = service.matches(&ana(), None, 20).await.unwrap();
    assert_eq!((&page["checked"], &page["fault"]), (&json!(20), &json!(null)));
    assert_eq!(*fake.exceeded.lock().unwrap(), 0);
}

#[tokio::test]
async fn a_429_stops_everything_until_the_time_given() {
    let (fake, service) = start(relaxed()).await;
    *fake.broken.lock().unwrap() = Some((429, "Retry-After: 7\r\nX-Rate-Limit-Type: application\r\n"));
    assert_eq!(service.profile(&ana()).await, Err(Fault::Limited(7)));
    *fake.broken.lock().unwrap() = None;
    assert!(matches!(service.profile(&ana()).await, Err(Fault::Limited(_))));
    assert_eq!(fake.count("/"), 1, "o segundo pedido nem saiu");
}

#[tokio::test]
async fn failures_have_their_own_text_and_never_the_key() {
    for (status, code) in
        [(401, "key"), (403, "key"), (404, "notFound"), (400, "invalid"), (500, "down"), (302, "down")]
    {
        let (fake, service) = start(relaxed()).await;
        *fake.broken.lock().unwrap() = Some((status, "Location: http://127.0.0.1:1/\r\n"));
        let fault = service.profile(&ana()).await.unwrap_err();
        assert_eq!(fault.json()["code"], code, "{status}");
        assert!(!format!("{fault:?}{}", fault.json()).contains(KEY));
    }
}

#[tokio::test]
async fn a_known_profile_survives_an_outage_with_its_age() {
    let (fake, service) = start(relaxed()).await;
    service.profile(&ana()).await.unwrap();
    service.matches(&ana(), None, 5).await.unwrap();
    let cache = service.cache();
    let id = cache.find("br1", "ana lúcia#br1").unwrap().unwrap().id;
    let old = now_ms() - DAY / 2;
    for kind in ["ranks", "ids"] {
        let (_, value) = cache.document(id, kind).unwrap().unwrap();
        cache.save_document(id, kind, old, &value).unwrap();
    }
    *fake.broken.lock().unwrap() = Some((503, ""));
    let profile = service.profile(&ana()).await.unwrap();
    assert_eq!((&profile["ranks"]["stale"], &profile["ranks"]["fetchedAt"]), (&json!(true), &json!(old)));
    let page = service.matches(&ana(), None, 10).await.unwrap();
    assert_eq!((&page["stale"], &page["checked"]), (&json!(true), &json!(5)), "mostra o que já tinha");
    assert_eq!(page["fault"]["code"], "down");
}

#[tokio::test]
async fn forgetting_and_time_erase_everything_of_the_profile() {
    let (_, service) = start(relaxed()).await;
    service.profile(&ana()).await.unwrap();
    service.matches(&ana(), None, 5).await.unwrap();
    assert!(service.cache().rows().unwrap() > 9);
    service.forget(&ana()).await.unwrap();
    assert_eq!(service.cache().rows().unwrap(), 0);
    service.profile(&ana()).await.unwrap();
    service.cache().purge(now_ms() + 31 * DAY).unwrap();
    assert_eq!(service.cache().rows().unwrap(), 0);
}

#[tokio::test]
async fn riot_ids_are_checked_before_any_request() {
    for (id, server) in [
        ("Ana", "br1"),
        ("An#BR1", "br1"),
        ("Ana#B", "br1"),
        ("Ana#BR1#X", "br1"),
        ("Ana#BR1", "xx"),
        ("", ""),
    ] {
        assert!(matches!(Who::new(id, server), Err(Fault::Invalid(_))), "{id}");
    }
}

#[tokio::test]
async fn the_demo_only_knows_its_own_people_and_covers_the_whole_screen() {
    let service = Service::new(Source::Demo(Demo::default()), Cache::in_memory().unwrap()).unwrap();
    let who = Who::new("aurora de teste#demo", "br1").unwrap();
    let profile = service.profile(&who).await.unwrap();
    assert_eq!(profile["source"], "demo");
    assert!(profile["rankHistory"].as_array().unwrap().len() > 5);
    let page = service.matches(&who, None, 20).await.unwrap();
    assert_eq!(page["games"].as_array().unwrap().len(), 18, "sem a personalizada e a de Arena");
    assert_eq!(page["report"]["summary"]["remakes"], 1);
    assert!(!page.to_string().contains("Outro Jogador"));
    let id = page["games"][0]["id"].as_str().unwrap();
    assert!(service.timeline(&who, id).await.unwrap().minutes.len() > 15);
    let real = Who::new("Alguém Real#BR1", "br1").unwrap();
    assert!(matches!(service.profile(&real).await, Err(Fault::NotFound(_))));
}

#[tokio::test]
async fn only_local_requests_from_the_app_are_answered() {
    let service = Service::new(Source::Demo(Demo::default()), Cache::in_memory().unwrap()).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(serve(listener, Arc::new(service)));
    let ask = async |line: &str, headers: &str| {
        let mut stream = TcpStream::connect(addr).await.unwrap();
        let text = format!("{line} HTTP/1.1\r\nConnection: close\r\n{headers}\r\n");
        stream.write_all(text.as_bytes()).await.unwrap();
        let mut reply = String::new();
        stream.read_to_string(&mut reply).await.unwrap();
        reply
    };
    let good = "Host: 127.0.0.1:1422\r\nX-Limiar: 1\r\n";
    assert!(ask("GET /v1/status", good).await.contains("Brasil"));
    let person = "riotId=Aurora+de+Teste%23DEMO&server=br1";
    assert!(ask(&format!("GET /v1/profile?{person}"), good).await.starts_with("HTTP/1.1 200"));
    assert!(ask(&format!("DELETE /v1/profile?{person}"), good).await.contains("\"forgotten\":true"));
    for bad in [
        "Host: 127.0.0.1\r\n",
        "Host: site.example\r\nX-Limiar: 1\r\n",
        &format!("{good}Origin: https://site.example\r\n"),
    ] {
        assert!(ask("GET /v1/status", bad).await.starts_with("HTTP/1.1 400"), "{bad}");
    }
    assert!(
        ask("GET /v1/matches?queue=arena&riotId=Ana%23BR1&server=br1", good)
            .await
            .contains("Fila desconhecida")
    );
}

/// ADR 0011: a simulação e a Análise não se enxergam, e o aplicativo não leva o que fala com a Riot.
#[test]
fn the_simulation_and_the_analytics_do_not_depend_on_each_other() {
    let own = include_str!("../Cargo.toml");
    let (client, app) =
        (include_str!("../../client/Cargo.toml"), include_str!("../../../src-tauri/Cargo.toml"));
    assert!(!own.contains("limiar-client"));
    assert!(!client.contains("limiar-analytics") && !app.contains("limiar-analytics"));
}

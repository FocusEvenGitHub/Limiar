//! Adaptador da Riot API. Fica desligado até a lista "Antes de ligar" de docs/RIOT_API.md ser cumprida.
use reqwest::{Client, Url, header::HeaderValue, redirect::Policy};
use serde_json::Value;
use std::time::Duration;

use crate::{
    Fault, Result,
    demo::Demo,
    limit::{Headers, Limiter},
};

const BODY_LIMIT: usize = 16 * 1024 * 1024;
/// Quando o 429 não diz quanto esperar.
const RETRY: u64 = 10;

/// Servidor do jogador e os hosts regionais que o atendem.
#[derive(Debug, PartialEq)]
pub struct Server {
    pub id: &'static str,
    pub name: &'static str,
    accounts: &'static str,
    matches: &'static str,
}

const fn server(
    id: &'static str,
    name: &'static str,
    accounts: &'static str,
    matches: &'static str,
) -> Server {
    Server { id, name, accounts, matches }
}

/// `account-v1` não existe em `sea`; qualquer região dela conhece todas as contas.
pub static SERVERS: &[Server] = &[
    server("br1", "Brasil", "americas", "americas"),
    server("la1", "América Latina Norte", "americas", "americas"),
    server("la2", "América Latina Sul", "americas", "americas"),
    server("na1", "América do Norte", "americas", "americas"),
    server("euw1", "Europa Ocidental", "europe", "europe"),
    server("eun1", "Europa Nórdica e Oriental", "europe", "europe"),
    server("tr1", "Turquia", "europe", "europe"),
    server("ru", "Rússia", "europe", "europe"),
    server("kr", "Coreia", "asia", "asia"),
    server("jp1", "Japão", "asia", "asia"),
    server("oc1", "Oceania", "asia", "sea"),
    server("ph2", "Filipinas", "asia", "sea"),
    server("sg2", "Singapura", "asia", "sea"),
    server("th2", "Tailândia", "asia", "sea"),
    server("tw2", "Taiwan", "asia", "sea"),
    server("vn2", "Vietnã", "asia", "sea"),
];

/// As únicas perguntas que o módulo faz.
#[derive(Debug, Clone, Copy)]
pub enum Ask<'a> {
    Account { name: &'a str, tag: &'a str },
    Summoner(&'a str),
    Ranks(&'a str),
    Mastery(&'a str),
    MatchIds(&'a str),
    Match(&'a str),
    Timeline(&'a str),
}

pub const MATCHES: usize = 20;

impl Ask<'_> {
    /// Host, nome do método para o limite, e caminho.
    fn route(&self, server: &'static Server) -> (&'static str, &'static str, Vec<&str>) {
        match self {
            Self::Account { name, tag } => (
                server.accounts,
                "account",
                vec!["riot", "account", "v1", "accounts", "by-riot-id", name, tag],
            ),
            Self::Summoner(puuid) => {
                (server.id, "summoner", vec!["lol", "summoner", "v4", "summoners", "by-puuid", puuid])
            }
            Self::Ranks(puuid) => {
                (server.id, "ranks", vec!["lol", "league", "v4", "entries", "by-puuid", puuid])
            }
            Self::Mastery(puuid) => {
                let path =
                    vec!["lol", "champion-mastery", "v4", "champion-masteries", "by-puuid", puuid, "top"];
                (server.id, "mastery", path)
            }
            Self::MatchIds(puuid) => {
                (server.matches, "ids", vec!["lol", "match", "v5", "matches", "by-puuid", puuid, "ids"])
            }
            Self::Match(id) => (server.matches, "match", vec!["lol", "match", "v5", "matches", id]),
            Self::Timeline(id) => {
                (server.matches, "timeline", vec!["lol", "match", "v5", "matches", id, "timeline"])
            }
        }
    }

    fn missing(&self) -> &'static str {
        match self {
            Self::Account { .. } => "Nenhuma conta tem este Riot ID. Confira o nome e a tag.",
            Self::Match(_) | Self::Timeline(_) => "A Riot não tem mais esta partida.",
            _ => "Esta conta não tem perfil de League of Legends neste servidor.",
        }
    }
}

pub enum Source {
    Demo(Demo),
    Riot(Riot),
}

impl Source {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Demo(_) => "demo",
            Self::Riot(_) => "riot",
        }
    }

    /// As duas fontes respondem no formato da Riot.
    pub async fn ask(&self, server: &'static Server, ask: Ask<'_>) -> Result<Value> {
        match self {
            Self::Demo(demo) => demo.ask(ask),
            Self::Riot(riot) => riot.ask(server, ask).await,
        }
    }
}

/// Não implementa `Debug`: a chave não tem como ir parar em um log por engano.
pub struct Riot {
    http: Client,
    key: HeaderValue,
    base: Box<dyn Fn(&str) -> String + Send + Sync>,
    limiter: Limiter,
}

impl Riot {
    pub fn new(key: &str) -> Result<Self> {
        Self::with_base(key, |host| format!("https://{host}.api.riotgames.com"))
    }

    /// `base` só muda nos testes, para apontar a um servidor falso.
    pub fn with_base(key: &str, base: impl Fn(&str) -> String + Send + Sync + 'static) -> Result<Self> {
        let mut key = HeaderValue::from_str(key.trim()).ok().filter(|k| !k.is_empty()).ok_or_else(|| {
            Fault::Invalid("A chave da Riot está vazia ou tem caracteres inválidos.".into())
        })?;
        key.set_sensitive(true);
        let http = Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(15))
            // Um redirecionamento levaria a chave a outro endereço.
            .redirect(Policy::none())
            .build()
            .map_err(|_| Fault::Internal("Não foi possível preparar a conexão com a Riot.".into()))?;
        Ok(Self { http, key, base: Box::new(base), limiter: Limiter::default() })
    }

    async fn ask(&self, server: &'static Server, ask: Ask<'_>) -> Result<Value> {
        let (host, method, path) = ask.route(server);
        let mut url =
            Url::parse(&(self.base)(host)).map_err(|_| Fault::Internal("Endereço inválido.".into()))?;
        // `extend` escapa cada parte: um nome com "/" ou "?" não muda o caminho.
        url.path_segments_mut().map_err(|()| Fault::Internal("Endereço inválido.".into()))?.extend(path);
        match ask {
            Ask::Mastery(_) => url.set_query(Some("count=10")),
            Ask::MatchIds(_) => url.set_query(Some(&format!("start=0&count={MATCHES}"))),
            _ => {}
        }
        self.limiter.acquire(host, method).await?;
        let request = self.http.get(url).header("X-Riot-Token", self.key.clone());
        let mut response = request.send().await.map_err(|_| Fault::Down)?;
        let header = |name: &str| response.headers().get(name).and_then(|v| v.to_str().ok());
        let limits = Headers {
            app: header("x-app-rate-limit"),
            app_count: header("x-app-rate-limit-count"),
            method: header("x-method-rate-limit"),
            method_count: header("x-method-rate-limit-count"),
        };
        self.limiter.learn(host, method, &limits);
        match response.status().as_u16() {
            200 => {}
            400 if matches!(ask, Ask::Account { .. }) => {
                return Err(Fault::Invalid("A Riot não aceitou este Riot ID.".into()));
            }
            400 => return Err(Fault::Stale),
            401 | 403 => return Err(Fault::Key),
            404 => return Err(Fault::NotFound(ask.missing())),
            429 => {
                let seconds = header("retry-after").and_then(|s| s.parse().ok()).unwrap_or(RETRY);
                let whole = header("x-rate-limit-type") == Some("application");
                self.limiter.block(host, method, whole, seconds);
                return Err(Fault::Limited(seconds));
            }
            _ => return Err(Fault::Down),
        }
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|_| Fault::Down)? {
            body.extend_from_slice(&chunk);
            if body.len() > BODY_LIMIT {
                return Err(Fault::Down);
            }
        }
        serde_json::from_slice(&body).map_err(|_| Fault::Down)
    }
}

//! Catálogo estático (Data Dragon) e dados de perfil, coleção e Clash.
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

use crate::{core::now_ms, matchmaking::Mode, progress::Progress};

#[derive(Debug, Serialize, Deserialize)]
pub struct Catalog {
    pub version: String,
    pub champions: Vec<Champion>,
    pub spells: Vec<Spell>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Champion {
    pub id: String,
    pub name: String,
    pub title: String,
    pub tags: Vec<String>,
    pub skins: Vec<Skin>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Skin {
    pub num: u32,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Spell {
    pub id: String,
    pub name: String,
}

impl Catalog {
    pub fn champion(&self, id: &str) -> Option<&Champion> {
        self.champions.iter().find(|c| c.id == id)
    }
    pub fn has_spell(&self, id: &str) -> bool {
        self.spells.iter().any(|s| s.id == id)
    }
}

pub fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG
        .get_or_init(|| serde_json::from_str(include_str!("catalog.json")).expect("catálogo embutido válido"))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub name: String,
    pub tag: String,
    pub level: u32,
    pub xp_in_level: u64,
    pub xp_to_next: u64,
    pub queues: Vec<Ranking>,
}

#[derive(Debug, Serialize)]
pub struct Ranking {
    pub queue: String,
    pub tier: String,
    pub points: u32,
    pub wins: u32,
    pub losses: u32,
}

#[derive(Debug, Serialize)]
pub struct Collection {
    pub champions: Vec<String>,
    /// Visuais comprados, como "campeão:visual".
    pub skins: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tournament {
    pub name: String,
    pub day: String,
    pub starts_at: u64,
}

/// Destaque da Home. `page` leva a uma tela do app; nunca a uma compra.
#[derive(Debug, Serialize)]
pub struct News {
    pub kind: String,
    pub title: String,
    pub text: String,
    pub page: Option<String>,
}

/// Perfil simulado: só o nome vem da conta. Nível e ranking reais chegam nas specs 007 e 012.
pub fn profile(name: String, progress: Progress) -> Profile {
    let rank = |queue: &str, tier: &str, points, wins, losses| Ranking {
        queue: queue.into(),
        tier: tier.into(),
        points,
        wins,
        losses,
    };
    Profile {
        name,
        tag: "DEMO".into(),
        level: progress.level,
        xp_in_level: progress.xp_in_level,
        xp_to_next: progress.xp_to_next,
        queues: vec![
            rank(Mode::RankedSolo.label(), "Ouro II", 64, 71, 63),
            rank(Mode::RankedFlex.label(), "Platina IV", 12, 28, 21),
        ],
    }
}

pub fn clash() -> Vec<Tournament> {
    const DAY: u64 = 86_400_000;
    let cup = |day: &str, days| Tournament {
        name: "Copa de demonstração".into(),
        day: day.into(),
        starts_at: now_ms() + days * DAY,
    };
    vec![cup("Dia 1", 9), cup("Dia 2", 10)]
}

pub fn news() -> Vec<News> {
    let item = |kind: &str, title: &str, text: &str, page: Option<&str>| News {
        kind: kind.into(),
        title: title.into(),
        text: text.into(),
        page: page.map(Into::into),
    };
    vec![
        item(
            "Temporada",
            "A temporada de demonstração começou",
            "Jogue uma partida simulada do lobby ao resultado. Cada partida rende IP e experiência fictícios à sua conta do Limiar.",
            None,
        ),
        item(
            "Clash",
            "Copa de demonstração em dois dias de disputa",
            "Veja as datas fictícias e o que o Limiar pode, ou não, fazer no Clash.",
            Some("clash"),
        ),
        item(
            "Coleção",
            "Escolha a arte de fundo da sua Home",
            "Abra um campeão na mochila e clique em qualquer visual para usá-lo aqui.",
            Some("collection"),
        ),
    ]
}

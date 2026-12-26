//! Catálogo estático (Data Dragon) e dados de perfil, coleção e Clash.
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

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
pub struct Profile {
    pub name: String,
    pub tag: String,
    pub level: u32,
    /// Avanço até o próximo nível, de 0 a 100.
    pub progress: u32,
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
    /// Visuais obtidos na loja simulada, como "campeão:visual".
    pub skins: Vec<String>,
    pub loot: Vec<Loot>,
}

#[derive(Debug, Serialize)]
pub struct Loot {
    pub name: String,
    pub kind: String,
    pub count: u32,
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

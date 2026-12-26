//! Nomes em português de campeões, itens e runas (Data Dragon 16.24.1). O que for mais novo aparece pelo número.
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::OnceLock};

#[derive(Deserialize)]
struct Names {
    champions: HashMap<u32, (String, String)>,
    items: HashMap<u32, String>,
    runes: HashMap<u32, String>,
}

/// Identificador com o nome para mostrar. Em campeões, `key` é o nome do arquivo de imagem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Named {
    pub id: u32,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
}

fn names() -> &'static Names {
    static NAMES: OnceLock<Names> = OnceLock::new();
    NAMES.get_or_init(|| serde_json::from_str(include_str!("names.json")).expect("names.json válido"))
}

pub fn champion(id: u32) -> Named {
    match names().champions.get(&id) {
        Some((key, name)) => Named { id, name: name.clone(), key: Some(key.clone()) },
        None => Named { id, name: format!("Campeão {id}"), key: None },
    }
}
pub fn item(id: u32) -> Named {
    Named { id, name: names().items.get(&id).cloned().unwrap_or(format!("Item {id}")), key: None }
}
pub fn rune(id: u32) -> Named {
    Named { id, name: names().runes.get(&id).cloned().unwrap_or(format!("Runa {id}")), key: None }
}
/// Em ordem, para a demonstração ser sempre a mesma.
pub fn champion_ids() -> Vec<u32> {
    let mut ids: Vec<_> = names().champions.keys().copied().collect();
    ids.sort_unstable();
    ids
}

//! Loja: o que está à venda e por quanto. Moedas fictícias, sem dinheiro real. Quem cobra e entrega é o `storage`.
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::{
    bots::POOL,
    collection::catalog,
    core::{AppError, Result},
};

/// Itens de uma conta, como (campeão, visual). O visual 0 é o próprio campeão.
pub type Owned = HashSet<(String, u32)>;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Currency {
    Ip,
    Rp,
}

impl Currency {
    pub fn key(self) -> &'static str {
        match self {
            Self::Ip => "ip",
            Self::Rp => "rp",
        }
    }
}

/// `skin` 0 é o próprio campeão. Visuais só têm preço em RP.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Offer {
    pub champion: String,
    pub skin: u32,
    pub ip: Option<u32>,
    pub rp: u32,
}

/// Vinte campeões que toda conta tem: 10 banimentos e 9 escolhas tiram no máximo 19 do jogador.
pub fn starters() -> impl Iterator<Item = &'static str> {
    POOL.iter().flat_map(|role| role.iter().take(4).copied())
}

fn offer(index: usize, champion: &str, skin: u32) -> Offer {
    let (ip, rp) = if skin == 0 {
        let tier = 1 + (index / 3 % 3) as u32;
        (Some(tier * 1500), tier * 300)
    } else {
        (None, (1 + skin % 3) * 400)
    };
    Offer { champion: champion.into(), skin, ip, rp }
}

/// Campeões que faltam e visuais dos campeões que a conta já tem.
pub fn offers(owned: &Owned) -> Vec<Offer> {
    let has = |id: &str, skin| owned.contains(&(id.to_owned(), skin));
    let mut offers = vec![];
    for (i, c) in catalog().champions.iter().enumerate() {
        if has(&c.id, 0) {
            let missing = c.skins.iter().filter(|s| s.num != 0 && !has(&c.id, s.num));
            offers.extend(missing.map(|s| offer(i, &c.id, s.num)));
        } else {
            offers.push(offer(i, &c.id, 0));
        }
    }
    offers
}

/// Preço de um item do catálogo. A interface nunca informa preço.
pub fn price(champion: &str, skin: u32, currency: Currency) -> Result<u32> {
    let champions = &catalog().champions;
    let index = champions
        .iter()
        .position(|c| c.id == champion && (skin == 0 || c.skins.iter().any(|s| s.num == skin)))
        .ok_or_else(|| AppError::invalid("Este item não está à venda."))?;
    let offer = offer(index, champion, skin);
    match currency {
        Currency::Ip => offer.ip.ok_or_else(|| AppError::invalid("Visuais só podem ser obtidos com RP.")),
        Currency::Rp => Ok(offer.rp),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_starter_always_survives_the_draft() {
        let unique: HashSet<_> = starters().collect();
        assert!(unique.len() > 10 + 9);
        assert!(unique.iter().all(|id| catalog().champion(id).is_some()));
    }

    #[test]
    fn offers_follow_what_the_account_has() {
        let mut owned: Owned = starters().map(|id| (id.to_owned(), 0)).collect();
        let list = offers(&owned);
        let sells = |list: &[Offer], id: &str, skin| list.iter().any(|o| o.champion == id && o.skin == skin);
        assert!(sells(&list, "Ahri", 1) && !sells(&list, "Ahri", 0));
        assert!(sells(&list, "Teemo", 0) && !sells(&list, "Teemo", 1), "visual exige o campeão");
        owned.extend([("Teemo".into(), 0), ("Ahri".into(), 1)]);
        let list = offers(&owned);
        assert!(sells(&list, "Teemo", 1) && !sells(&list, "Teemo", 0) && !sells(&list, "Ahri", 1));
        // O preço cobrado é o mesmo da vitrine.
        for o in &list {
            assert_eq!(price(&o.champion, o.skin, Currency::Rp).unwrap(), o.rp);
            assert_eq!(price(&o.champion, o.skin, Currency::Ip).ok(), o.ip);
        }
    }

    #[test]
    fn unknown_items_have_no_price() {
        assert!(price("Inexistente", 0, Currency::Rp).is_err());
        assert!(price("Ahri", 9999, Currency::Rp).is_err());
        assert!(price("Ahri", 1, Currency::Ip).is_err(), "visual só com RP");
    }
}

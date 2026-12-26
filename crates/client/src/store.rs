//! Loja de demonstração. Saldos e preços são inventados; nada aqui movimenta dinheiro nem contata a Riot.
use serde::{Deserialize, Serialize};

use crate::{
    collection::catalog,
    core::{AppError, Result},
};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Currency {
    Essence,
    Rp,
}

/// `skin` 0 é o próprio campeão. Visuais só têm preço em RP.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Offer {
    pub champion: String,
    pub skin: u32,
    pub essence: Option<u32>,
    pub rp: u32,
    pub owned: bool,
}

/// Vive só na memória: reabrir o app devolve os saldos e desfaz as compras.
#[derive(Debug, Clone, Serialize)]
pub struct Store {
    pub essence: u32,
    pub rp: u32,
    pub offers: Vec<Offer>,
}

/// Posse inicial simulada: dois de cada três campeões.
fn starts_owned(index: usize) -> bool {
    index % 3 != 2
}

impl Default for Store {
    fn default() -> Self {
        let mut offers = vec![];
        for (i, c) in catalog().champions.iter().enumerate() {
            let tier = 1 + (i / 3 % 3) as u32;
            let offer = |skin, essence, rp| Offer { champion: c.id.clone(), skin, essence, rp, owned: false };
            if !starts_owned(i) {
                offers.push(offer(0, Some(tier * 1500), tier * 300));
            } else if i % 12 == 0
                && let Some(skin) = c.skins.iter().rfind(|s| s.num != 0)
            {
                // Só visuais de campeões que o jogador já tem.
                offers.push(offer(skin.num, None, tier * 400));
            }
        }
        Self { essence: 12_000, rp: 2_500, offers }
    }
}

impl Store {
    /// Repetir uma compra já feita não cobra de novo.
    pub fn buy(&mut self, champion: &str, skin: u32, currency: Currency) -> Result<()> {
        let offer = self
            .offers
            .iter_mut()
            .find(|o| o.champion == champion && o.skin == skin)
            .ok_or_else(|| AppError::invalid("Este item não está à venda."))?;
        if offer.owned {
            return Ok(());
        }
        let (balance, price) = match currency {
            Currency::Essence => (&mut self.essence, offer.essence),
            Currency::Rp => (&mut self.rp, Some(offer.rp)),
        };
        let price = price.ok_or_else(|| AppError::invalid("Visuais só podem ser obtidos com RP."))?;
        *balance = balance
            .checked_sub(price)
            .ok_or_else(|| AppError::invalid("Saldo de demonstração insuficiente."))?;
        offer.owned = true;
        Ok(())
    }

    pub fn champions(&self) -> Vec<String> {
        let bought = |id: &str| self.offers.iter().any(|o| o.owned && o.skin == 0 && o.champion == id);
        catalog()
            .champions
            .iter()
            .enumerate()
            .filter(|(i, c)| starts_owned(*i) || bought(&c.id))
            .map(|(_, c)| c.id.clone())
            .collect()
    }

    /// Visuais comprados, como "campeão:visual".
    pub fn skins(&self) -> Vec<String> {
        self.offers
            .iter()
            .filter(|o| o.owned && o.skin != 0)
            .map(|o| format!("{}:{}", o.champion, o.skin))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buying_charges_once_and_changes_the_collection() {
        let mut store = Store::default();
        let item = store.offers.iter().find(|o| o.skin == 0).unwrap().clone();
        assert!(!store.champions().contains(&item.champion));
        store.buy(&item.champion, 0, Currency::Essence).unwrap();
        store.buy(&item.champion, 0, Currency::Rp).expect("clique duplo é inofensivo");
        assert_eq!((store.essence, store.rp), (12_000 - item.essence.unwrap(), 2_500));
        assert!(store.champions().contains(&item.champion));

        let skin = store.offers.iter().find(|o| o.skin != 0).unwrap().clone();
        assert!(store.champions().contains(&skin.champion));
        assert!(store.buy(&skin.champion, skin.skin, Currency::Essence).is_err(), "visual só com RP");
        store.buy(&skin.champion, skin.skin, Currency::Rp).unwrap();
        assert_eq!(store.skins(), [format!("{}:{}", skin.champion, skin.skin)]);
    }

    #[test]
    fn refused_purchases_change_nothing() {
        let mut store = Store::default();
        assert!(store.buy("Inexistente", 0, Currency::Rp).is_err());
        store.rp = 0;
        let item = store.offers[0].clone();
        assert!(store.buy(&item.champion, item.skin, Currency::Rp).is_err(), "sem saldo");
        assert_eq!((store.rp, &store.offers[0]), (0, &item));
    }
}

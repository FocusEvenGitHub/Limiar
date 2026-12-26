//! Lobby, fila e confirmação de partida.
use serde::{Deserialize, Serialize};

pub const PARTY_LIMIT: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    Draft,
    RankedSolo,
    RankedFlex,
    Aram,
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Draft => "Escolha alternada",
            Self::RankedSolo => "Ranqueada solo/duo",
            Self::RankedFlex => "Ranqueada flexível",
            Self::Aram => "ARAM",
        }
    }
    /// Chave do ranking no banco. `None` nos modos que não valem pontos.
    pub fn ranked(self) -> Option<&'static str> {
        match self {
            Self::RankedSolo => Some("rankedSolo"),
            Self::RankedFlex => Some("rankedFlex"),
            Self::Draft | Self::Aram => None,
        }
    }
    pub fn party_limit(self) -> usize {
        if self == Self::RankedSolo { 2 } else { PARTY_LIMIT }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Role {
    Top,
    Jungle,
    Mid,
    Bottom,
    Support,
    Fill,
}

/// Na ordem dos lugares de cada time.
pub const ROLES: [Role; 5] = [Role::Top, Role::Jungle, Role::Mid, Role::Bottom, Role::Support];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Member {
    pub id: String,
    pub name: String,
    pub me: bool,
    pub leader: bool,
    pub roles: [Role; 2],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Lobby {
    pub mode: Mode,
    pub mode_label: String,
    pub limit: usize,
    pub members: Vec<Member>,
    /// Contas convidadas que ainda não responderam.
    pub invited: Vec<String>,
    /// Por que o jogador voltou ao lobby, quando não foi ele que pediu.
    pub notice: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Queue {
    pub mode_label: String,
    pub started_at: u64,
    pub estimate_secs: u32,
    pub members: Vec<Member>,
    pub limit: usize,
    /// Por que a busca recomeçou, quando uma partida foi cancelada.
    pub notice: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadyCheck {
    pub mode_label: String,
    pub started_at: u64,
    pub ends_at: u64,
    pub accepted: bool,
    /// Quantos dos dez já aceitaram.
    pub ready: usize,
}

/// Convite recebido para um grupo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Invite {
    pub party: String,
    pub from: String,
    pub mode_label: String,
    pub ends_at: u64,
}

/// Distribui grupos, por ordem de chegada, em dois times de cinco, sem separar nenhum. Cada item é o time do grupo
/// de mesma posição; `None` ou ausente continua na fila. Com `fill`, aceita sobrar lugar para simulados.
pub(crate) fn form(sizes: &[usize], fill: bool) -> Option<Vec<Option<usize>>> {
    // shortcut: combina só os 10 grupos mais antigos, suficientes para dez contas sozinhas. Rever com filas grandes.
    let sizes = &sizes[..sizes.len().min(10)];
    let mut teams = vec![];
    if complete(sizes, [5, 5], &mut teams) {
        return Some(teams);
    }
    fill.then(|| {
        let mut room = [5, 5];
        sizes
            .iter()
            .map(|&size| {
                let team = usize::from(room[1] > room[0]);
                (size <= room[team]).then(|| {
                    room[team] -= size;
                    team
                })
            })
            .collect()
    })
}

fn complete(sizes: &[usize], room: [usize; 2], teams: &mut Vec<Option<usize>>) -> bool {
    if room == [0, 0] {
        return true;
    }
    let Some((&size, rest)) = sizes.split_first() else { return false };
    let roomier = usize::from(room[1] > room[0]);
    for team in [Some(roomier), Some(1 - roomier), None] {
        let mut left = room;
        if let Some(team) = team {
            if size > room[team] {
                continue;
            }
            left[team] -= size;
        }
        teams.push(team);
        if complete(rest, left, teams) {
            return true;
        }
        teams.pop();
    }
    false
}

/// Função de cada pessoa do time: por ordem de chegada, a primeira opção livre, depois a segunda, depois a que sobrar.
/// Quem aceita qualquer uma fica por último.
pub(crate) fn assign(wishes: &[[Role; 2]]) -> Vec<usize> {
    let mut free = [true; 5];
    let mut take = |role: usize| std::mem::take(&mut free[role]).then_some(role);
    let wanted =
        |wish: &[Role; 2]| wish.iter().map_while(|w| ROLES.iter().position(|r| r == w)).collect::<Vec<_>>();
    let first: Vec<_> = wishes.iter().map(|w| wanted(w).into_iter().find_map(&mut take)).collect();
    first.into_iter().map(|role| role.or_else(|| (0..5).find_map(&mut take)).unwrap_or_default()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_are_never_split() {
        let full = |sizes: &[usize]| form(sizes, false);
        assert_eq!(full(&[1]), None);
        assert_eq!(full(&[5, 4]), None);
        assert_eq!(full(&[1; 10]).unwrap().iter().filter(|t| **t == Some(0)).count(), 5);
        // O segundo não cabe com os demais e espera; ninguém é separado.
        assert_eq!(full(&[3, 4, 3, 2, 2]), Some(vec![Some(0), None, Some(1), Some(0), Some(1)]));
        assert_eq!(full(&[1, 1, 3, 5]), Some(vec![Some(0), Some(0), Some(0), Some(1)]));
        // Com simulados, os dois primeiros ficam em times opostos.
        assert_eq!(form(&[1, 1], true), Some(vec![Some(0), Some(1)]));
        assert_eq!(form(&[4, 4, 2, 1], true), Some(vec![Some(0), Some(1), None, Some(0)]));
    }

    #[test]
    fn roles_follow_the_order_of_arrival() {
        use Role::*;
        assert_eq!(assign(&[[Mid, Fill]]), [2]);
        assert_eq!(assign(&[[Mid, Top], [Mid, Top], [Mid, Top]]), [2, 0, 1]);
        assert_eq!(assign(&[[Fill, Mid], [Top, Fill]]), [1, 0], "quem aceita qualquer uma fica por último");
    }
}

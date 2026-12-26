//! Participantes simulados: não têm conta, carteira nem histórico. Só eles agem sozinhos; o jogador nunca.
use crate::social::{Friend, Presence};

/// Sugestões usadas pelos participantes simulados, por função.
pub const POOL: [&[&str]; 5] = [
    &["Aatrox", "Camille", "Garen", "Ornn", "Fiora", "Shen"],
    &["LeeSin", "Viego", "Sejuani", "Vi", "Elise", "Lillia"],
    &["Ahri", "Orianna", "Syndra", "Viktor", "Zed", "Vex"],
    &["Jinx", "Kaisa", "Ezreal", "Jhin", "Ashe", "Xayah"],
    &["Thresh", "Nami", "Lulu", "Rakan", "Leona", "Milio"],
];

/// Amigos fictícios de toda conta. Saem na spec 009, quando a amizade for entre contas.
pub fn friends() -> Vec<Friend> {
    let friend = |id: &str, name: &str, presence| Friend { id: id.into(), name: name.into(), presence };
    vec![
        friend("f1", "Marola", Presence::Online),
        friend("f2", "Dona Neblina", Presence::Online),
        friend("f3", "Quartzo", Presence::InGame),
        friend("f4", "Pé de Vento", Presence::Away),
        friend("f5", "Tamborim", Presence::Online),
        friend("f6", "Farol Velho", Presence::Offline),
    ]
}

/// Desconhecidos permanecem anônimos, como na seleção ranqueada oficial.
pub fn stranger(cell: usize) -> String {
    if cell < 5 { format!("Aliado {}", cell + 1) } else { format!("Oponente {}", cell - 4) }
}

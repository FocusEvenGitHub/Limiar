//! Participantes simulados: não têm conta, carteira nem histórico. Só eles agem sozinhos; o jogador nunca.

/// Sugestões usadas pelos participantes simulados, por função.
pub const POOL: [&[&str]; 5] = [
    &["Aatrox", "Camille", "Garen", "Ornn", "Fiora", "Shen"],
    &["LeeSin", "Viego", "Sejuani", "Vi", "Elise", "Lillia"],
    &["Ahri", "Orianna", "Syndra", "Viktor", "Zed", "Vex"],
    &["Jinx", "Kaisa", "Ezreal", "Jhin", "Ashe", "Xayah"],
    &["Thresh", "Nami", "Lulu", "Rakan", "Leona", "Milio"],
];

/// Nenhuma conta pode ter um nome que comece assim.
pub const PREFIX: &str = "Simulado";

/// O mesmo para todos na partida: quem é simulado aparece identificado.
pub fn name(cell: usize) -> String {
    format!("{PREFIX} {}", cell + 1)
}

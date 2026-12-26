//! Participantes simulados: não têm conta, carteira nem histórico. Só eles agem sozinhos; o jogador nunca.

/// Sugestões usadas pelos participantes simulados, por função.
pub const POOL: [&[&str]; 5] = [
    &["Aatrox", "Camille", "Garen", "Ornn", "Fiora", "Shen"],
    &["LeeSin", "Viego", "Sejuani", "Vi", "Elise", "Lillia"],
    &["Ahri", "Orianna", "Syndra", "Viktor", "Zed", "Vex"],
    &["Jinx", "Kaisa", "Ezreal", "Jhin", "Ashe", "Xayah"],
    &["Thresh", "Nami", "Lulu", "Rakan", "Leona", "Milio"],
];

/// Desconhecidos permanecem anônimos, como na seleção ranqueada oficial.
pub fn stranger(cell: usize) -> String {
    if cell < 5 { format!("Aliado {}", cell + 1) } else { format!("Oponente {}", cell - 4) }
}

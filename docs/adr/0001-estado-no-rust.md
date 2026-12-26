# 0001 — O estado da partida fica no Rust

**Decisão.** Provider, máquina de estados e regras ficam em um crate sem janela. O React recebe um `View` completo.

**Motivo.** Quedas e eventos fora de ordem são tratados em um lugar só e testados sem abrir o app.

**Consequência.** O `View` inteiro é serializado a cada mudança. É pequeno, e as mudanças são raras (poucas por segundo).
Se o chat crescer, separar mensagens do `View`.

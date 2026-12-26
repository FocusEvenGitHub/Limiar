# 0002 — Um crate com módulos, não dez pacotes

**Decisão.** Os módulos pedidos são módulos Rust em `limiar-client`; `desktop` e `ui` ficam separados.

**Motivo.** Há um único consumidor e um único ciclo de versão. Dez crates somariam configuração sem isolar nada a mais.

**Rever quando** um módulo precisar de outro ciclo de versão ou o tempo de compilação incomodar.

# Roadmap

Cada versão só começa depois da aprovação da anterior.

## v0.1 — Fluxo simulado (atual)

Aplicativo desktop com o ciclo completo simulado, identidade visual e recuperação de falhas.
Critérios de aceitação: [spec da v0.1](docs/superpowers/specs/2026-12-25-v0.1-design.md).

## v0.2 — Validação no Windows

O projeto é de **uso pessoal** (decisão de 2026-12-26). Distribuir a outros jogadores exige, antes, registrar o produto na Riot.

- Testar instalação, fullscreen, alerta e medições em uma máquina Windows.
- Medir com `scripts/measure.ps1`.
- Aprovar ou recusar a [leitura local pela LCU](docs/API_CAPABILITIES.md#proposta-para-a-v03-leitura-local).
- **Aceite:** medições do Windows em `PERFORMANCE.md`.

## v0.3 — Leitura (depende da v0.2 e de aprovação)

- `LeagueProvider` atrás de feature flag: conexão, fase da partida e perfil, somente leitura.
- **Aceite:** nenhum token em log; reinício do cliente oficial não corrompe o estado.

## v0.4 — Dados oficiais (depende de chave da Riot)

- Histórico, ranking e Clash pela Riot API, com a chave em um backend próprio e nunca no binário.
- **Aceite:** limites de requisição respeitados; histórico real e simulado separados.

## v0.5 — Ações do jogador (depende de aprovação por recurso)

- Lobby, fila, aceite manual, seleção e chat, um de cada vez, cada um com sua flag.
- **Aceite:** toda ação parte de um clique; desligar a flag remove o recurso.

## Fora do roadmap

Automação de aceite, ban ou escolha; estimativa de MMR; identificação de jogadores ocultos; loja; abrir ou forjar espólios.

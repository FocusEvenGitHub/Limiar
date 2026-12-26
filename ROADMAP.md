# Roadmap

Cada versão só começa depois da aprovação da anterior.

## v0.1 — Fluxo simulado (concluída)

Aplicativo desktop com o ciclo completo simulado, identidade visual e recuperação de falhas.
Critérios de aceitação: [spec da v0.1](specs/001-simulated-flow.md).

## v0.2 — Interface da referência e validação no Windows (atual)

O projeto é de **uso pessoal** (decisão de 2026-12-26). Distribuir a outros jogadores exige, antes, registrar o produto na Riot.

- [x] Barra que avança, Home com novidades e CI ([spec 002](specs/002-advancing-rail.md)).
- [ ] Testar instalação, fullscreen, alerta e medições em uma máquina Windows.
- **Aceite:** medições do Windows em `PERFORMANCE.md`.

## v0.3 — Leitura (adiada pelo Henry em 2026-12-26)

Proposta e limitações em [API_CAPABILITIES.md](docs/API_CAPABILITIES.md#proposta-para-a-v03-leitura-local).

- `LeagueProvider` atrás de feature flag: conexão, fase da partida e perfil, somente leitura.
- **Aceite:** nenhum token em log; reinício do cliente oficial não corrompe o estado.

## v0.4 — Dados oficiais (depende de chave da Riot)

- Histórico, ranking e Clash pela Riot API, com a chave em um backend próprio e nunca no binário.
- **Aceite:** limites de requisição respeitados; histórico real e simulado separados.

## v0.5 — Ações do jogador (depende de aprovação por recurso)

- Lobby, fila, aceite manual, seleção e chat, um de cada vez, cada um com sua flag.
- **Aceite:** toda ação parte de um clique; desligar a flag remove o recurso.

## v0.6 — Loja e conta (pedido do Henry em 2026-12-26)

Limites em [API_CAPABILITIES.md](docs/API_CAPABILITIES.md#loja-e-conta). As partes são independentes; cada uma terá sua spec.

- [x] **Loja simulada** ([spec 003](specs/003-demo-store.md), antecipada com aprovação do Henry): saldos fictícios de Essência Azul (antigo IP) e RP, preços fictícios e compra só na demonstração.
- **Entrar com a Riot (RSO):** login na página da Riot, aberta no navegador. Depende de chave de produção e de backend próprio.
- **Compra real:** sem API oficial conhecida; continua no cliente da Riot.
- **Aceite:** a loja simulada nunca parece uma compra real; o Limiar nunca recebe a senha da Riot.

## Fora do roadmap

Automação de aceite, ban ou escolha; estimativa de MMR; identificação de jogadores ocultos; compra real
dentro do Limiar; formulário próprio que peça a senha da Riot; abrir ou forjar espólios.

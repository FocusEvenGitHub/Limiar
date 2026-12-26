# Roadmap

## Objetivo

O Limiar é um projeto educacional e de portfólio. Ele transforma o conceito de redesign do Studio Fifty em um aplicativo
desktop funcional e **independente**, em Rust e Tauri: contas próprias, progressão, carteira, loja, coleção, amigos, chat,
grupos e o ciclo da partida até o resultado, com regras de negócio reais e dados persistentes.

Não há gameplay, servidores da Riot, execução do League of Legends nem dinheiro real. (Definição do Henry, 2026-12-26.)

Cada versão só começa depois da aprovação da anterior. Cada spec tem um PR.

## Situação

| Sistema | Hoje | Falta |
|---|---|---|
| Contas e login | Contas locais com senha, uma janela por conta | Perfil real: spec 007 |
| Nível e ranking | Nível e ranking por conta, no banco | — |
| Carteira e loja | Extrato e compras por conta, no banco | — |
| Coleção | 20 campeões iniciais e compras no banco; a seleção só oferece esses | — |
| Amigos e chat | Entre contas do mesmo computador, no banco | — |
| Grupo, fila e aceite | Entre contas; simulados completam os lugares | — |
| Bans e seleção | Uma seleção por partida, com visão por conta | — |
| Resultado e histórico | Um resultado por partida, com números coerentes; histórico por conta | — |

## v0.1 — Fluxo simulado (concluída)

- [x] Ciclo completo simulado, identidade visual e recuperação de falhas ([spec 001](specs/001-simulated-flow.md)).

## v0.2 — Interface da referência (atual)

- [x] Barra que avança, Home com novidades e CI ([spec 002](specs/002-advancing-rail.md)).
- [x] Loja de demonstração, em memória ([spec 003](specs/003-demo-store.md)).
- [x] Interface mais fiel à referência ([spec 004](specs/004-reference-fidelity.md)).

## v0.3 — Base independente e contas

- [x] Sem encaixe da Riot e sem fase de jogo: o carregamento leva ao resultado ([spec 005](specs/005-independent-base.md)).
- [x] Contas locais, login do Limiar e várias janelas ([spec 006](specs/006-local-accounts.md)).
- **Aceite:** duas contas no mesmo computador têm perfil, ajustes e histórico separados, e tudo sobrevive a reinício.

## v0.4 — Progressão e economia

- [x] Nível, carteira e recompensas por partida ([spec 007](specs/007-progression-and-wallet.md)).
- [x] Loja e mochila persistentes ([spec 008](specs/008-persistent-store.md)).
- **Aceite:** o saldo é sempre a soma do extrato, e nenhuma repetição, queda ou clique duplo paga ou cobra duas vezes.

## v0.5 — Social

- [x] Amigos, presença e chat entre contas ([spec 009](specs/009-friends-and-chat.md)).
- **Aceite:** duas janelas, com contas diferentes, conversam em tempo real e reencontram a conversa após reinício.

## v0.6 — Partida entre contas

- [x] Grupo, fila e aceite compartilhados ([spec 010](specs/010-shared-lobby-and-queue.md)).
- [x] Banimentos e seleção compartilhados ([spec 011](specs/011-shared-champion-select.md)).
- **Aceite:** duas contas fazem juntas o caminho do convite ao carregamento.

## v0.7 — Resultados

- [x] Resultado único por partida, ranking próprio e histórico ([spec 012](specs/012-results-and-ranking.md)).
- **Aceite:** todos os participantes veem o mesmo resultado, com números coerentes entre os times.

## v1.0 — Portfólio

- [x] Licença Apache-2.0, `NOTICE`, créditos e Rito Gomes ([spec 014](specs/014-license-and-rito-gomes.md)).
- [ ] Instalação, fullscreen, alerta e medições em um PC com Windows.
- [x] README com capturas e um roteiro curto de demonstração com duas contas.

## v1.1 — Limiar Analytics

- [x] Módulo com dados de demonstração e adaptador da Riot desligado ([spec 015](specs/015-limiar-analytics.md)).
- [ ] Consulta real com chave pessoal, só no computador do Henry ([requisitos](docs/RIOT_API.md)).
- **Aceite:** consultar um perfil não muda nada na simulação, e a simulação funciona sem o módulo.

## v1.2 — Partida completa

- [x] Acabamento visual, com cenas próprias ([spec 016](specs/016-visual-finish.md)).
- [x] Treino, partidas contra simulados e personalizadas ([spec 017](specs/017-practice-bots-custom.md)).
- [x] Pós-jogo avançado, honra e destaques ([spec 018](specs/018-advanced-post-game.md)).
- [x] Seleção com filtro por função e emotes ([spec 019](specs/019-select-emotes.md)).
- [x] Polimento visual e movimento ([spec 020](specs/020-visual-polish.md)). Falta a aprovação visual do Henry.
- **Aceite:** os sete modos vão do grupo ao resultado, e o pós-jogo mostra destaque, comparação e honra.

## Fora do escopo

| Item | Motivo |
|---|---|
| Ler ou controlar o cliente da Riot (LCU) e abrir o League of Legends | O projeto é independente. Antes eram as metas v0.3 a v0.5 |
| Riot API fora do Limiar Analytics, e Analytics com dados reais para o público | O público exige chave de produção, domínio e servidor |
| Entrar com a conta Riot (RSO) ou pedir a senha dela | O login é só do Limiar |
| Compra ou recarga com dinheiro real | Não há monetização |
| Gameplay, memória do jogo, injeção e Vanguard | Não há jogo |
| Servidor na internet | Não pedido; a [ADR 0008](docs/adr/0008-um-mundo-local-varias-sessoes.md) diz o que mudaria |

A pesquisa sobre as regras da Riot continua em [API_CAPABILITIES.md](docs/API_CAPABILITIES.md).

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
| Nível e ranking | Nível real, por conta; elo fixo no código | Ranking: spec 012 |
| Carteira e loja | Extrato e compras por conta, no banco | — |
| Coleção | 20 campeões iniciais e compras no banco | Seleção só com campeões da conta: spec 011 |
| Amigos e chat | Seis amigos fictícios que não respondem; memória | Spec 009 |
| Grupo, fila e aceite | Funcionam para um jogador; os demais são simulados | Spec 010 |
| Bans e seleção | Regras completas para um jogador | Spec 011 |
| Resultado e histórico | Resultado aleatório; histórico em SQLite, por conta | Spec 012 |

## v0.1 — Fluxo simulado (concluída)

- [x] Ciclo completo simulado, identidade visual e recuperação de falhas ([spec 001](specs/001-simulated-flow.md)).

## v0.2 — Interface da referência (atual)

- [x] Barra que avança, Home com novidades e CI ([spec 002](specs/002-advancing-rail.md)).
- [x] Loja de demonstração, em memória ([spec 003](specs/003-demo-store.md)).
- [ ] Interface mais fiel à referência ([spec 004](specs/004-reference-fidelity.md)). **Trabalho atual.**

## v0.3 — Base independente e contas

- [x] Sem encaixe da Riot e sem fase de jogo: o carregamento leva ao resultado ([spec 005](specs/005-independent-base.md)).
- [x] Contas locais, login do Limiar e várias janelas ([spec 006](specs/006-local-accounts.md)).
- **Aceite:** duas contas no mesmo computador têm perfil, ajustes e histórico separados, e tudo sobrevive a reinício.

## v0.4 — Progressão e economia

- [x] Nível, carteira e recompensas por partida ([spec 007](specs/007-progression-and-wallet.md)).
- [x] Loja e mochila persistentes ([spec 008](specs/008-persistent-store.md)).
- **Aceite:** o saldo é sempre a soma do extrato, e nenhuma repetição, queda ou clique duplo paga ou cobra duas vezes.

## v0.5 — Social

- [ ] Amigos, presença e chat entre contas ([spec 009](specs/009-friends-and-chat.md)).
- **Aceite:** duas janelas, com contas diferentes, conversam em tempo real e reencontram a conversa após reinício.

## v0.6 — Partida entre contas

- [ ] Grupo, fila e aceite compartilhados ([spec 010](specs/010-shared-lobby-and-queue.md)).
- [ ] Banimentos e seleção compartilhados ([spec 011](specs/011-shared-champion-select.md)).
- **Aceite:** duas contas fazem juntas o caminho do convite ao carregamento.

## v0.7 — Resultados

- [ ] Resultado único por partida, ranking próprio e histórico ([spec 012](specs/012-results-and-ranking.md)).
- **Aceite:** todos os participantes veem o mesmo resultado, com números coerentes entre os times.

## v1.0 — Portfólio

- [ ] Licença do repositório e aviso sobre as artes de terceiros.
- [ ] Instalação, fullscreen, alerta e medições em um PC com Windows.
- [ ] README com capturas e um roteiro curto de demonstração com duas contas.

## Fora do escopo

| Item | Motivo |
|---|---|
| Ler ou controlar o cliente da Riot (LCU), Riot API e abrir o League of Legends | O projeto é independente. Antes eram as metas v0.3 a v0.5 |
| Entrar com a conta Riot (RSO) ou pedir a senha dela | O login é só do Limiar |
| Compra ou recarga com dinheiro real | Não há monetização |
| Gameplay, memória do jogo, injeção e Vanguard | Não há jogo |
| Servidor na internet | Não pedido; a [ADR 0008](docs/adr/0008-um-mundo-local-varias-sessoes.md) diz o que mudaria |

A pesquisa sobre as regras da Riot continua em [API_CAPABILITIES.md](docs/API_CAPABILITIES.md).

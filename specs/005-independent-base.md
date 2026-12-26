# Spec 005 — Base independente

## Metadata

- Status: Implemented
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/005-independent-base`
- Depends on: spec 004; [ADR 0007](../docs/adr/0007-projeto-independente.md)

## Problem

O código ainda reserva lugar para o cliente da Riot e simula 90 segundos de jogo. O objetivo definitivo não tem nenhum dos dois.

## Business rules

1. O fim do carregamento (6 s) leva direto ao resultado. Não há tela, tempo nem botão de partida.
2. A duração exibida no resultado é simulada e identificada assim.
3. Cair durante o carregamento e voltar depois dele mostra o resultado, uma única vez no histórico.

## Affected components

- **Rust:** remover `integration/league.rs`, a feature `league` dos dois `Cargo.toml` e `LIMIAR_PROVIDER` em `main.rs`; remover
  `Phase::InGame`, `Command::EndDemoMatch` e `MATCH_SECS`; em `can_follow`, `Loading → PostGame`. `PROTOCOL` passa a 2.
- **`Capability`:** a lista dos Ajustes deixa de comparar com o cliente da Riot e sai, junto com `Request::Capabilities`.
- **Interface:** remover `InGame` de `flow.tsx`, `types.ts`, `stage.tsx`, `rail.tsx`, `app.tsx`, `social.tsx` e `styles.css`.
- **CI e README:** tirar `limiar/league` dos comandos.

## Data model

Sem migração. Partidas já gravadas continuam legíveis.

## Acceptance criteria

- [x] AC1. O teste do ciclo completo passa de `Loading` a `PostGame` sem comando e sem fase intermediária.
- [x] AC2. `grep -riE "league|InGame|endDemoMatch"` em `crates`, `src-tauri/src` e `src` não acha código da integração nem da fase.
- [x] AC3. A barra cobre a tela ao fim do carregamento e recua no resultado; com movimento reduzido, a troca é imediata.
- [x] AC4. Uma queda no carregamento, com volta após o prazo, mostra o resultado e grava uma só partida.

## Non-goals

Contas, recompensas e coerência dos números do resultado.

## Implementation log

- `Match.ends_at` deixou de ser opcional: só a fase removida não tinha prazo.
- `playwright.config.ts` aceita `E2E_PORT` (padrão 1430; a ponte usa a porta seguinte), para duas rodadas simultâneas.
- A presença "Em partida" de um amigo continua: é um estado social, não a fase.

## Validation evidence

- AC1: `cargo test`, `full_cycle_reaches_history_and_returns_home` (o estado seguinte a `Loading` é `PostGame`).
- AC2: o `grep` só acha a presença `InGame`, o domínio do Data Dragon e a frase que nega contato com o jogo.
- AC3: `npm run e2e` confere a animação no resultado; a parada com movimento reduzido vem da regra geral de `styles.css`, por leitura.
- AC4: `cargo test`, `drop_during_loading_shows_the_result_and_saves_it_once`.

# Spec 005 — Base independente

## Metadata

- Status: Draft
- Created: 2026-12-26
- Owner: Henry
- Related branch: `chore/005-independent-base`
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

- [ ] AC1. O teste do ciclo completo passa de `Loading` a `PostGame` sem comando e sem fase intermediária.
- [ ] AC2. `grep -riE "league|InGame|endDemoMatch"` em `crates`, `src-tauri/src` e `src` não acha código da integração nem da fase.
- [ ] AC3. A barra cobre a tela ao fim do carregamento e recua no resultado; com movimento reduzido, a troca é imediata.
- [ ] AC4. Uma queda no carregamento, com volta após o prazo, mostra o resultado e grava uma só partida.

## Non-goals

Contas, recompensas e coerência dos números do resultado.

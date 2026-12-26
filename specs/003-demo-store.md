# Spec 003 — Loja de demonstração

## Metadata

- Status: Implemented
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/003-demo-store` (parte da `feat/002-advancing-rail`)

> **2026-12-26:** com o objetivo definitivo do projeto, a [spec 008](008-persistent-store.md) substituirá as regras de memória e de
> posse inicial. Até lá, esta spec descreve o que o app faz.

## Problem

Henry quer uma loja com IP e RP. Não encontramos API oficial de compra nem de saldo (`docs/API_CAPABILITIES.md`, "Loja e
conta"), então a loja existe só como demonstração, antecipada da v0.6 com aprovação do Henry.

## Goals

- Página Loja na barra, abaixo da mochila, com campeões e visuais.
- Saldos fictícios de Essência Azul (antigo IP) e RP, com regras no Rust.
- O que for obtido aparece na Coleção.

## Non-goals

- Compra real, recarga de RP, pagamento ou contato com a Riot.
- Login, perfis locais e persistência das compras.

## Acceptance criteria

- [x] AC1. A página diz que os valores são fictícios e que não há dinheiro real.
- [x] AC2. Obter um item desconta o preço uma única vez, mesmo com clique repetido, e o acrescenta à Coleção.
- [x] AC3. Sem saldo, com item inexistente ou visual pago com Essência Azul, nada muda e há uma mensagem de erro.
- [x] AC4. O `LeagueProvider` recusa a loja e as compras.
- [x] AC5. Obter exige dois cliques: abrir o item e escolher a moeda.

## Implementation log

- Compras só em memória: reabrir o app devolve os saldos. Evita uma migração para dados de demonstração.
- Só há visuais à venda de campeões que o jogador já tem, o que dispensa a regra "campeão antes do visual".

## Validation evidence

- AC1 e AC5: `npm run e2e`, teste "chat, painel social e páginas".
- AC2 e AC3: `cargo test`, testes de `store.rs`.
- AC4: por leitura de `integration/league.rs`; sem teste automatizado.

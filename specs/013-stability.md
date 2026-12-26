# Spec 013 — Estabilidade e medições

## Metadata

- Status: Implemented
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/013-stability`
- Depends on: spec 012

## Problem

O painel do grupo cobria os botões das páginas, a segunda abertura do aplicativo sumia sem explicação no Windows, e as specs 006 a
012 não tinham medição.

## Business rules

1. Abrir uma página recolhe o painel do grupo; voltar à Home o mostra de novo.
2. A segunda abertura mostra uma janela pequena dizendo que o Limiar já está aberto. Ela não abre o banco nem tem núcleo.
3. A medição de CPU e memória é feita na Home, com uma conta aberta.

## Acceptance criteria

- [x] AC1. Com a primeira instância aberta, a segunda mostra o aviso, e a primeira continua.
- [x] AC2. Dez contas entram na mesma partida na hora, sem simulados e sem ressincronizar.
- [x] AC3. Há medição nova, contra a versão da spec 004, em `docs/PERFORMANCE.md`.

## Validation evidence

- AC1: conferido no executável Linux, em 2026-12-26. No Windows, falta testar.
- AC2: `ten_accounts_start_at_once_without_simulated_players`.
- A regra 1 não tem teste próprio.

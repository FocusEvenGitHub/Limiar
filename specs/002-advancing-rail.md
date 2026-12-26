# Spec 002 — Barra que avança, Home com novidades e CI

## Metadata

- Status: Implemented
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/002-advancing-rail`

## Problem

A v0.1 foi desenhada a partir de miniaturas da referência e perdeu a ideia central: a barra lateral que acompanha o jogador.
Lobby, fila e aceite eram telas separadas, e a versão Windows nunca tinha sido executada.

## Goals

- Barra que avança da Home até a partida, com um botão principal sempre no mesmo lugar.
- Home sem vitrine de campeões: arte de fundo e novidades. Campeões ficam na mochila (Coleção).
- Barra só com ícones, com o nome ao passar o mouse ou focar pelo teclado.
- CI no GitHub, com o app executado em Windows.

## Non-goals

- Ler ou contatar o cliente da Riot. Decisão do Henry em 2026-12-26: ainda não.
- Fonte real de novidades: nenhuma foi validada. O conteúdo é fictício e identificado nos Ajustes.
- Board no Trello.

## Acceptance criteria

- [x] AC1. Modo, grupo, fila e aceite funcionam sem sair da Home, e dá para navegar durante a fila.
- [x] AC2. A Home não mostra cartões de campeões; as novidades só trocam por clique.
- [x] AC3. Cada ícone tem nome acessível e dica visível em hover e foco.
- [x] AC4. Só uma tela existe por vez (`main` único) e o console não registra erros durante os testes.
- [x] AC5. Seleção cabe em 1024×640 e 2560×1440.
- [x] AC6. O executável Windows abre a janela e relata `startup_ms` no CI.

## Validation evidence

- AC1 a AC5: `npm run e2e`, 7 testes (`e2e/flow.spec.ts`), em 2026-12-26.
- AC6: job `windows` do PR #1, execução 51893522603, `startup_ms` de 611 a 6517 em cinco aberturas.

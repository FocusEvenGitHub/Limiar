# Spec 011 — Banimentos e seleção entre contas

## Metadata

- Status: Draft
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/011-shared-champion-select`
- Depends on: specs 008 e 010

## Problem

As regras de `champion_select.rs` só conhecem um jogador (`me`), aceitam qualquer campeão e qualquer visual.

## Business rules

1. Há uma seleção por partida. Cada conta recebe a sua visão, sempre com o próprio time como aliado.
2. **Funções:** atribuídas por ordem de chegada, com a primeira opção livre, depois a segunda, depois a que sobrar.
3. **Banimentos:** simultâneos, 30 segundos, um por jogador. Os dos outros só aparecem ao fim da fase. Dois jogadores podem banir o
   mesmo campeão. Quem não banir fica sem banimento.
4. **Escolhas:** na ordem de `PICK_ORDER`, com 30 segundos por vez. Um campeão só pode ser escolhido uma vez na partida.
5. Uma conta só escolhe campeão e visual que tem. O visual padrão (número 0) é sempre permitido a quem tem o campeão.
6. A intenção de escolha aparece para o time e nunca para o adversário.
7. **Últimos ajustes:** 15 segundos para visual, feitiços e runas. As escolhas de cada um seguem em `Player` e
   aparecem nas faixas do carregamento (pendência D17 da spec 004).
8. Tempo esgotado sem escolher, sair ou fechar a janela cancela a partida: o grupo da pessoa volta ao lobby, e os demais grupos
   voltam à fila. O app nunca escolhe por uma conta.
9. O chat é por equipe e termina com o carregamento.
10. ARAM segue as mesmas regras, como hoje. Sorteio de campeões fica para outra spec.

## Data model

Sem migração.

## Affected components

- `champion_select.rs`: estado único da partida e `view_for(account)`, que filtra o que cada um pode ver. `me` só existe na visão.
- `Slot` ganha `simulated`. `Picker` recebe os campeões da conta; o `World` confere de novo.

## Acceptance criteria

- [ ] AC1. Duas contas em times opostos: a visão serializada de uma não contém intenção nem banimento oculto da outra.
- [ ] AC2. Campeão ou visual que a conta não tem é recusado no Rust, mesmo com comando direto.
- [ ] AC3. Dois pedidos para o mesmo campeão: um vence, o outro recebe erro.
- [ ] AC4. Tempo esgotado cancela para todos, conforme a regra 8, e não gera histórico nem recompensa.
- [ ] AC5. Queda e volta durante a seleção mostram o estado atual da mesma partida.

## Non-goals

Troca de campeões ou de posição, espectadores e penalidade por abandono.

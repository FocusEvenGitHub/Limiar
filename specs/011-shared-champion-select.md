# Spec 011 — Banimentos e seleção entre contas

## Metadata

- Status: Implemented
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/010-shared-match`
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

- [x] AC1. Duas contas em times opostos: a visão serializada de uma não contém intenção nem banimento oculto da outra.
- [x] AC2. Campeão ou visual que a conta não tem é recusado no Rust, mesmo com comando direto.
- [x] AC3. Dois pedidos para o mesmo campeão: um vence, o outro recebe erro.
- [x] AC4. Tempo esgotado cancela para todos, conforme a regra 8, e não gera histórico nem recompensa.
- [x] AC5. Queda e volta durante a seleção mostram o estado atual da mesma partida.

## Non-goals

Troca de campeões ou de posição, espectadores e penalidade por abandono.

## Implementation log

- Mesma branch e mesmo PR da spec 010.
- Em vez de `Slot.simulated`, os simulados se chamam "Simulado N" e nenhuma conta nova pode usar esse começo de nome.
- O campeão marcado durante os banimentos é o alvo do banimento e não passa para a fase de escolha.
- O visual do adversário só aparece no carregamento.
- Fechar a janela durante o carregamento não cancela: a partida termina e entra no histórico da conta.

## Validation evidence

- AC1, AC3, AC4 e AC5: `opponents_share_the_draft_without_seeing_secrets`.
- AC2: `full_cycle_reaches_history_and_returns_home`.
- Resultado comum: `a_party_plays_together_and_a_closed_window_still_gets_the_result`.

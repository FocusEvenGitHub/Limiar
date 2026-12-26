# Spec 017 — Treino, simulados e personalizadas

## Metadata

- Status: Implemented
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/017-practice-bots-custom` (parte da `feat/016-visual-finish`)
- Depends on: specs 010, 011 e 012

## Problem

Só existem os quatro modos de fila. Não dá para experimentar um campeão, jogar contra simulados nem montar os próprios times.

## Business rules

1. Os três modos são simulados, como os outros: não há gameplay, e nenhum lugar simulado age pelo jogador.
2. Não há fila nem aceite: quem lidera começa, e a partida vai direto para a seleção.
3. **Treino:** uma pessoa contra um simulado da mesma função. Todos os campeões ficam liberados. Não rende nada e não entra no histórico.
4. **Contra simulados:** grupo de até cinco contra cinco simulados. Rende metade de uma partida normal.
5. **Personalizada:** dez lugares. Cada pessoa escolhe o próprio; quem lidera põe e tira simulados e liga ou desliga os banimentos.
   Precisa de alguém em cada time. Entra no histórico e não rende nada, para não virar fonte de moedas.
6. Simulados têm nível fácil, médio ou difícil. O nível só muda a chance de vitória: conta, campeão e compras não influenciam.
7. Nenhum dos três vale pontos de ranking.
8. Sair, ou não escolher a tempo, cancela a partida e devolve o grupo ao lobby, com explicação.

## Design

- `Mode` ganha `Practice`, `Bots` e `Custom`; `Mode::direct()` diz quem pula fila e aceite.
- O lugar vazio é um `Cell` marcado como `empty`. A partida continua com dez posições, e só a visão omite os vazios.
- `Lobby` leva `level`, `seats` (só na personalizada) e `bans`. Comandos novos: `takeSeat`, `setBot`, `setLevel` e `setBans`.
- Chance de um time: a força dele é a soma de 2, 3 ou 4 por simulado fácil, médio ou difícil, e 3 por pessoa. A chance é
  50% mais a diferença das forças sobre a soma, entre 10% e 90%. Times iguais têm 50%, como nas filas.

## Non-goals

Mapa, escolha às cegas, espectador, senha de sala, torneios.

## Acceptance criteria

- [x] AC1. Treino vai do lobby ao resultado sem fila, com um campeão que a conta não tem, sem mudar saldo, XP nem histórico.
- [x] AC2. Contra simulados rende metade e entra no histórico, sem ranking.
- [x] AC3. Duas contas em times opostos de uma personalizada veem resultados opostos, com lugares vazios respeitados.
- [x] AC4. Só quem lidera muda simulados, banimentos e nível; lugar ocupado é recusado; time vazio não começa.
- [x] AC5. Mais vitórias contra fáceis do que contra difíceis, em mil sementes, e 50% com forças iguais.
- [x] AC6. As quatro filas continuam iguais: todos os testes anteriores passam.
- [x] AC7. Capturas dos três lobbies, da seleção com lugares vazios e do resultado do treino.

## Implementation log

- Os três modos usam a mesma partida de dez posições. O lugar vazio é pulado na vez, no placar e na visão.
- A chance de vitória das quatro filas continua 50%, mas o sorteio mudou: uma semente antiga daria outro placar. O histórico não
  muda, porque guarda o resultado inteiro.
- Na personalizada, a função é a do lugar. Quem entra vai para o time com menos gente.
- O treino mostra "Treino concluído", e não vitória ou derrota, porque nada é gravado.

## Evidência

- Núcleo: `practice_starts_at_once…`, `bots_pay_half…`, `custom_match_puts_accounts…`, `leaving_a_custom_select…`,
  `level_changes_only_the_odds` e `empty_places_never_score`.
- Ponta a ponta: um teste por modo, com capturas de lobby, seleção, carregamento e resultado.

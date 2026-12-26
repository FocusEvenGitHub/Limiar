# Spec 012 — Resultado único, ranking e histórico

## Metadata

- Status: Draft
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/012-results-and-ranking`
- Depends on: specs 007 e 011

## Problem

Cada número do resultado é sorteado sozinho: os abates de um time não batem com as mortes do outro. O ranking é fixo no código.

## Business rules

Pontos e faixas são **propostas**, sujeitas ao ok do Henry.

1. O resultado é calculado uma vez por partida, a partir de uma semente gravada, e é o mesmo para todos.
2. O vencedor é sorteado com 50% de chance. Compras, nível e campeão não influenciam.
3. **Coerência:** abates de um time são iguais às mortes do outro; as assistências de um jogador não passam dos abates dos colegas; todos os
   valores são positivos ou zero; a duração fica entre 20 e 40 minutos.
4. Resultado, histórico e recompensas de todas as contas entram na mesma transação.
5. **Ranking** separado para solo/duo e flexível, só nesses modos. Vitória: +20 pontos. Derrota: −15, sem passar de zero.
6. Cada 100 pontos são uma divisão, de IV a I, e quatro divisões são uma faixa: Bronze, Prata, Ouro, Platina, Diamante. Acima de 2.000,
   Diamante I com os pontos à mostra. Sem partidas ranqueadas, "Sem classificação".
7. O ranking é um placar do jogo simulado. A tela não sugere habilidade real nem relação com a conta da Riot.
8. O histórico mostra as 200 partidas mais recentes da conta, com filtro por modo, e abre o placar completo.

## Data model (migração 6)

```sql
CREATE TABLE rankings (
  account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  queue TEXT NOT NULL CHECK (queue IN ('rankedSolo', 'rankedFlex')),
  points INTEGER NOT NULL CHECK (points >= 0),
  wins INTEGER NOT NULL, losses INTEGER NOT NULL,
  PRIMARY KEY (account_id, queue));
```

`history` continua com uma cópia do resultado por conta: o campo `me` muda, e excluir uma conta não altera o histórico das outras.
Partidas antigas não contam para o ranking.

## Affected components

- `result.rs` (novo): cálculo a partir da semente. `storage.rs`: gravação única. `MatchResult` ganha `seed` e `ranking`, opcionais.
- `Profile.queues` vem do banco. Interface: variação de pontos no resultado, filtro e placar no histórico.

## Acceptance criteria

- [ ] AC1. Para mil sementes, a regra 3 vale em todas.
- [ ] AC2. A mesma semente e os mesmos jogadores geram o mesmo resultado.
- [ ] AC3. Duas contas da mesma partida veem placares iguais e vitória ou derrota conforme o time.
- [ ] AC4. Repetir a gravação não duplica histórico, recompensa nem pontos.
- [ ] AC5. Derrota com 10 pontos leva a 0; 90 pontos mais uma vitória levam a Bronze III, com 10 pontos.
- [ ] AC6. Modos não ranqueados não mudam o ranking.

## Non-goals

Temporadas, queda por inatividade, nota de desempenho, "MVP" e replay.

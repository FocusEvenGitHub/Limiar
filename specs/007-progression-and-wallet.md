# Spec 007 — Nível, carteira e recompensas

## Metadata

- Status: Implemented
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/007-progression-and-wallet`
- Depends on: spec 006

## Problem

Nível e saldos são números fixos. Jogar não muda nada na conta.

## Business rules

Todos os valores são **propostas**, sujeitas ao ok do Henry.

| Evento | IP | RP | XP |
|---|---|---|---|
| Conta criada | 1.500 | 1.000 | 0 |
| Vitória | 250 | 0 | 200 |
| Derrota | 150 | 0 | 120 |
| Cada nível alcançado | 0 | 100 | — |

1. A conta começa no nível 1. Ir do nível `n` ao seguinte custa `min(1000, 200 + 50 × (n − 1))` XP. Não há nível máximo.
2. Com 200 XP a conta está no nível 2; com 450, no nível 3; com 449, ainda no 2.
3. O saldo é a soma do extrato. Nenhum saldo é gravado à parte, e nenhum pode ficar negativo.
4. Cada lançamento tem um motivo e uma referência. Repetir o mesmo par não lança de novo.
5. Resultado, XP, IP e prêmios de nível são gravados em uma única transação, na passagem ao resultado. Fechar o app antes disso
   não dá recompensa.
6. RP não é vendido nem recarregado. A tela diz que as moedas são fictícias e sem valor.
7. Contas criadas na spec 006 recebem os valores iniciais ao abrir a versão nova. Partidas antigas não rendem recompensa.

## Data model (migração 3)

```sql
CREATE TABLE ledger (
  id INTEGER PRIMARY KEY,
  account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  kind TEXT NOT NULL CHECK (kind IN ('ip', 'rp', 'xp')),
  amount INTEGER NOT NULL CHECK (amount <> 0),
  reason TEXT NOT NULL, ref TEXT NOT NULL, created_at INTEGER NOT NULL,
  UNIQUE (account_id, kind, reason, ref));
```

Motivos desta spec: `start`, `match` (referência: partida) e `level` (referência: nível).

## Affected components

- `progress.rs` (novo): nível a partir do XP e tabela de recompensas. `storage.rs`: lançar e somar.
- `Profile`: `level`, `xp_in_level`, `xp_to_next`, sem valor fixo. `Request::Wallet` devolve `{ ip, rp, entries }`, com os 50
  últimos lançamentos.
- `MatchResult` ganha `reward: { ip, rp, xp, level_up }`, opcional para ler partidas antigas.
- Interface: barra de nível no perfil, recompensas no resultado, extrato no perfil e saldos na barra.
- `Currency::Essence` passa a `Currency::Ip`.

## Acceptance criteria

- [x] AC1. Conta nova: nível 1, 1.500 IP e 1.000 RP.
- [ ] AC2 (parcial, ver evidência). Os três casos da regra 2 passam, e a subida de vários níveis de uma vez paga cada nível.
- [x] AC3. Processar o mesmo resultado duas vezes, inclusive após queda, não muda saldo nem XP.
- [x] AC4. Se a gravação falhar no meio, nada fica registrado: nem partida, nem recompensa.
- [x] AC5. Saldos e nível são iguais antes e depois de reiniciar.

## Non-goals

Missões, bônus diário, passe, honra e presentes entre contas.

## Implementation log

- Feita junto com a [spec 008](008-persistent-store.md), no mesmo PR: saldo gravado com itens em memória faria a conta perder moedas.
- O resultado só aparece depois de gravado. Se a gravação falhar, a tela mostra a partida e avisa que ela não rendeu nada.
- `Profile` leva `xpInLevel` e `xpToNext`. O elo continua fixo até a spec 012.
- `View` ganhou `unsaved`, para avisar quando o banco não abre e tudo fica só em memória.

## Validation evidence

- AC1: `a_match_pays_once` e `accounts_from_before_the_wallet_get_the_starting_balance`.
- AC2: `nivel_segue_a_tabela` e `partida_rende_e_paga_o_nivel`. Vários níveis de uma vez não ocorrem com os valores atuais (no máximo
  200 XP por partida, e todo nível custa 200 ou mais): o laço existe, mas esse caso não tem teste.
- AC3: `a_match_pays_once` e `drop_during_loading_shows_the_result_and_saves_it_once`.
- AC4: `a_failed_write_leaves_nothing_behind`.
- AC5: `account_survives_a_restart`.

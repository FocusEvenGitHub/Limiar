# Spec 006 — Contas locais

## Metadata

- Status: Implemented
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/006-local-accounts`
- Depends on: spec 005; [ADR 0008](../docs/adr/0008-um-mundo-local-varias-sessoes.md) e [ADR 0009](../docs/adr/0009-login-com-senha-propria.md) aceitas

## Problem

O perfil é fixo ("Visitante"), e ajustes e histórico pertencem ao computador, não a uma pessoa.

## Business rules

1. **Nome:** 3 a 16 letras, números ou espaços internos, com espaços das pontas removidos. Único sem diferenciar maiúsculas.
2. **Senha:** 8 a 128 caracteres. Só o hash Argon2id é gravado. Não há recuperação, e a tela de cadastro avisa isso.
3. Nome inexistente e senha errada dão a mesma mensagem.
4. Cinco erros seguidos para o mesmo nome bloqueiam novas tentativas por 30 segundos. A contagem fica em memória.
5. Sem login, só cadastro, entrada, catálogo e ajustes do computador respondem; o resto devolve o erro `unauthenticated`.
6. Cada conta pode estar aberta em uma janela por vez. Cada janela tem uma conta.
7. Sair ou fechar a janela encerra grupo, fila ou seleção daquela conta.
8. Excluir a conta pede a senha e apaga tudo o que é dela.
9. A primeira conta criada recebe o histórico e os ajustes que já existiam no banco.
10. O formulário diz que a conta é só do Limiar e pede para não usar a senha da Riot.

## Data model (migração 2)

```sql
CREATE TABLE accounts (
  id INTEGER PRIMARY KEY, name TEXT NOT NULL, name_key TEXT NOT NULL UNIQUE,
  password_hash TEXT NOT NULL, created_at INTEGER NOT NULL);
CREATE TABLE account_settings (
  account_id INTEGER PRIMARY KEY REFERENCES accounts(id) ON DELETE CASCADE, json TEXT NOT NULL);
CREATE TABLE history (
  account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  match_id TEXT NOT NULL, played_at INTEGER NOT NULL, json TEXT NOT NULL,
  PRIMARY KEY (account_id, match_id));
CREATE INDEX history_played_at ON history (account_id, played_at DESC);
```

`settings` continua como ajuste do computador antes do login. As linhas de `matches` passam para `history` na transação que
cria a primeira conta. `PRAGMA foreign_keys = ON` é ligado em toda conexão. O limite de 200 partidas passa a ser por conta.

## Affected components

- `account.rs` (novo): validação, hash e bloqueio. `world.rs` (novo): contas abertas e estado comum, a partir do `Sim`.
- `Request`: `SignUp { name, password }`, `SignIn { name, password }`, `SignOut`, `DeleteAccount { password }`. A senha usa um tipo
  com `Debug` oculto. `AppError` ganha `unauthenticated`.
- `View`: `account: Option<{ id, name }>`. O trait `ClientProvider` sai; `Session` fala com o `World`.
- `src-tauri`: uma `Session` por janela, evento `view` só para a janela dona, comando "Abrir outra conta" e trava de instância.
- Ponte: conexões com o mesmo `?world=` compartilham o mundo, para o Playwright testar duas contas.
- **Dependência nova:** `argon2`, autorizada pelo Henry em 2026-12-26.

## Acceptance criteria

- [x] AC1. Criar conta, reiniciar e entrar de novo mostra o mesmo perfil, ajustes e histórico.
- [x] AC2. Duas contas não veem ajustes nem histórico uma da outra.
- [x] AC3. "Ana", " ana " e "ANA" são o mesmo nome; o segundo cadastro é recusado.
- [x] AC4. A senha não aparece no banco, no `Debug` de `Request`, em erros nem no `View` (teste procura o texto).
- [x] AC5. A sexta tentativa em 30 segundos é recusada mesmo com a senha certa.
- [x] AC6. Um banco da v0.2 abre sem perda, e a primeira conta recebe o histórico. A segunda começa vazia.
- [x] AC7. Excluir a conta não deixa linhas dela em nenhuma tabela.
- [x] AC8. Todo `Request` protegido, sem login, devolve `unauthenticated`.

## Non-goals

E-mail, recuperação de senha, "lembrar de mim", login da Riot e contas em outros computadores.

## Implementation log

- **`View` também responde sem login:** é por ele que a interface sabe que não há conta. A regra 5 não o citava.
- **Espaços repetidos no meio do nome viram um só:** "Ana  B" e "Ana B" seriam iguais na tela.
- **Ajustes da segunda conta em diante começam no padrão**, e não nos do computador, para não herdar os da primeira.
- **O `World` grava o resultado**, e não mais a `Session`: a gravação e a mudança de fase ficam na mesma operação.
- **`Sim` virou `Seat`** (`seat.rs`), uma por conta; os nomes e sugestões simulados foram para `bots.rs`. A partida ainda é
  individual: a spec 010 a leva para o `World`.
- **Senha em testes:** mesmos parâmetros do app. `argon2` e `blake2` são compilados com otimização no perfil de desenvolvimento.
- **Segunda abertura:** sai com código 1 e aviso no stderr. No Windows não há mensagem visível; trazer a janela aberta para a frente
  exigiria outra dependência.
- Amigos fictícios, loja e perfil simulado continuam, agora por conta aberta; a loja ainda volta ao início ao sair.

## Validation evidence

- AC1: `account_survives_a_restart` (banco em arquivo, mundo recriado).
- AC2: `two_accounts_are_isolated_and_each_has_one_window` e o teste de ponta a ponta "duas contas em duas janelas do mesmo mundo".
- AC3: `names_are_trimmed_and_compared_without_case` e `refused_entries_say_little_and_block_after_five_errors`.
- AC4: `password_is_hashed_checked_and_never_printed`, `refused_entries_…` (`Request`, erro e `View`) e `account_survives_a_restart`
  (arquivos do banco).
- AC5: `refused_entries_…` e `five_errors_block_the_name_for_thirty_seconds`.
- AC6: `first_account_inherits_a_v02_database_and_the_second_starts_empty`.
- AC7: `deleting_an_account_leaves_no_rows_behind`, que descobre sozinho as tabelas com `account_id`.
- AC8: `protected_requests_need_an_account`.
- App Linux (debug, display virtual): criar conta, abrir a segunda janela, recusa da mesma conta, fechar a primeira e entrar na
  segunda, recusa da segunda instância. Falta conferir no Windows.

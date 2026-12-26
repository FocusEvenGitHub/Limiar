# Spec 006 — Contas locais

## Metadata

- Status: Draft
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
- **Dependência nova:** `argon2`. Só com aprovação.

## Acceptance criteria

- [ ] AC1. Criar conta, reiniciar e entrar de novo mostra o mesmo perfil, ajustes e histórico.
- [ ] AC2. Duas contas não veem ajustes nem histórico uma da outra.
- [ ] AC3. "Ana", " ana " e "ANA" são o mesmo nome; o segundo cadastro é recusado.
- [ ] AC4. A senha não aparece no banco, no `Debug` de `Request`, em erros nem no `View` (teste procura o texto).
- [ ] AC5. A sexta tentativa em 30 segundos é recusada mesmo com a senha certa.
- [ ] AC6. Um banco da v0.2 abre sem perda, e a primeira conta recebe o histórico. A segunda começa vazia.
- [ ] AC7. Excluir a conta não deixa linhas dela em nenhuma tabela.
- [ ] AC8. Todo `Request` protegido, sem login, devolve `unauthenticated`.

## Non-goals

E-mail, recuperação de senha, "lembrar de mim", login da Riot e contas em outros computadores.

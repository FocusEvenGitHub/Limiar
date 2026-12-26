# CLAUDE.md — Limiar

Projeto educacional e de portfólio: o conceito de cliente do Studio Fifty como aplicativo desktop funcional e independente.
Contas, economia, social e regras são reais e persistentes; só a partida é simulada, sem gameplay. Andamento em `PROGRESS.md`.

## Stack (conferida)

Rust 2024, Tauri 2, Tokio, rusqlite (SQLite embutido), Reqwest (Data Dragon e Análise), hyper (só no `gateway`), argon2, React 19, TypeScript 7, Vite 8,
Vitest 5, Playwright 1.66. Sem Electron, sem biblioteca de estado ou de componentes.

## Arquitetura (conferida)

- `crates/client`: núcleo sem janela, com os módulos `core`, `account`, `world`, `seat`, `play`, `result`, `bots`, `gameflow`,
  `matchmaking`, `champion_select`, `social`, `collection`, `store`, `storage` e `session`.
- `World` (um por processo) é dono das contas abertas e do SQLite; `Session` (uma por janela) tem no máximo uma conta.
- `crates/analytics` + `src/analytics`: perfis reais, por um serviço local (`gateway`). Não depende de `limiar-client`, nem o contrário.
- `src-tauri`: módulo `desktop`. Janela, protocolo `art`, alerta. Sem regra de jogo.
- `src`: módulo `ui`. Só exibe o `View` e envia `Command`.
- Fluxo: `World` → `Machine` (`gameflow.rs`) → `watch` → evento `view` → `store.ts`.
- `Session::handle(Request)` é a única entrada, usada pelo Tauri e pela ponte de testes.
- Só `gameflow::Machine` altera o estado exibido. Não criar estado de partida no React.
- `src/types.ts` espelha à mão os tipos do Rust: mudou um, mude o outro.

## Comandos

Tudo no container `dev`; a lista completa está no README. Um teste só:
`docker compose exec -T dev cargo test --features bridge nome_do_teste` ou
`docker compose exec -T dev npx playwright test -g "trecho do nome"`.

## Convenções

- `cargo fmt` e `clippy` sem avisos; `tsc` estrito. Interface, comentários e erros em pt-BR; identificadores em inglês.
- Nomes de campeões e modos seguem o cliente em português.
- Animar só `transform` e `opacity`. Toda animação precisa parar com movimento reduzido.

## Segurança

- **Riot API só no Limiar Analytics**, conforme `docs/RIOT_API.md` e a ADR 0011. Dados reais só com aprovação própria do Henry.
- **Sem LCU, sem RSO** e sem dinheiro real. Retomar exige decisão do Henry e ADR nova. Chave nunca em código, log, erro ou binário.
- Nunca: ler memória, injetar, alterar arquivos do jogo, contornar o Vanguard, automatizar aceite, ban ou escolha.
- Nunca pedir a senha da Riot. Da conta do Limiar, gravar só o hash; senha nunca em log, erro ou `View`.
- Nunca ler ou imprimir `.env`. Schema só por migração nova em `storage.rs`. Commit e push só com pedido.

## Versão e documentação

A versão vem do `ROADMAP.md`. Tag só com confirmação. CHANGELOG, README, docs e ROADMAP são atualizados no mesmo passe.

## Specs e PRs

Fluxo em `specs/README.md`: spec numerada, uma branch e no máximo um PR por spec. Mensagens de commit como no GastroFlow
(`✨ feat(ui): …`, título com até 72 caracteres). O projeto **não usa Trello** (decisão do Henry, 2026-12-26).

## Licença

Código em Apache-2.0; `LICENSE` não se edita. Mudou dependência: `docker compose exec -T dev node scripts/licenses.mjs`.
"Rito Gomes" é o estúdio fictício e sempre aparece com esse aviso. Nada do logotipo da Riot.

## Gerais

Sem dependência nova ou bump sem pedido. Não afirmar que um teste passou sem rodar. Conflito entre código e doc: apontar.

# Progresso

Diário para retomar o trabalho. O plano está no [ROADMAP.md](ROADMAP.md) e o detalhe, em `specs/`.

## Última atividade concluída

Spec 009: amigos, presença e conversas entre contas.

## Em execução

- Spec 010: grupo, convite, fila e aceite entre contas (cópia de trabalho em `.worktrees/core`).

## Próximas tarefas

1. Specs 011 e 012, nesta ordem.

## Bloqueios

- **Licença do repositório:** depende do Henry (sugestão: Apache-2.0, com `NOTICE` excluindo marcas e artes da Riot).
- **PC com Windows:** só há a máquina virtual do CI.

## Testes

| Data | Rust | Interface | Ponta a ponta |
|---|---|---|---|
| 2026-12-26, etapa 1 da 004 | 16 | 5 | 7 |
| 2026-12-26, etapa 2 da 004 | 14 (só o núcleo; sem mudança em Rust) | 5 | 7 |
| 2026-12-26, etapa 3 da 004 | sem mudança em Rust; não repetido | 5 | 7 |
| 2026-12-26, 004 e 005 juntas | 15 (só o núcleo) | 5 | 7 |
| 2026-12-26, spec 006 | 29 | 5 | 9 |
| 2026-12-26, specs 007 e 008 | 36 | 5 | 9 |
| 2026-12-26, spec 009 | 38 | 5 | 10 |

## Commits e PRs

- PR #1 (spec 002) e PR #2 (spec 003): integrados.
- PR #3 (spec 004): pronto para revisão.
- PR #4 (spec 005): empilhado sobre o PR #3.
- PR #5 (spec 006): empilhado sobre o PR #4.
- PR #6 (specs 007 e 008): empilhado sobre o PR #5.
- PR #7 (spec 009): empilhado sobre o PR #6.

## Decisões tomadas autonomamente

- ADRs 0007 a 0010 aceitas: projeto independente, um mundo local com uma janela por conta, senha própria com Argon2id e
  participantes simulados identificados.
- Os nomes RP e IP ficam, como o Henry pediu, sempre marcados como fictícios.
- Conversas entre amigos serão gravadas (até 200 mensagens por conversa); a da equipe fica em memória.
- Valores da economia: os propostos na spec 007.

# Progresso

Diário para retomar o trabalho. O plano está no [ROADMAP.md](ROADMAP.md) e o detalhe, em `specs/`.

## Última atividade concluída

Spec 004 completa em três etapas, em revisão no PR #3 (D17 parcial: runa e feitiços no carregamento ficam para a spec 011).

## Em execução

- Specs 005 e 006, núcleo em Rust (cópia em `.worktrees/core`, branch `feat/005-independent-base`).

## Próximas tarefas

1. Integrar as specs 005 e 006. Depois, 007, 008, 009, 010, 011 e 012, nesta ordem.

## Bloqueios

- **Licença do repositório:** depende do Henry (sugestão: Apache-2.0, com `NOTICE` excluindo marcas e artes da Riot).
- **PC com Windows:** só há a máquina virtual do CI.

## Testes

| Data | Rust | Interface | Ponta a ponta |
|---|---|---|---|
| 2026-12-26, etapa 1 da 004 | 16 | 5 | 7 |
| 2026-12-26, etapa 2 da 004 | 14 (só o núcleo; sem mudança em Rust) | 5 | 7 |
| 2026-12-26, etapa 3 da 004 | sem mudança em Rust; não repetido | 5 | 7 |

## Commits e PRs

- PR #1 (spec 002) e PR #2 (spec 003): integrados.
- PR #3 (spec 004): pronto para revisão.

## Decisões tomadas autonomamente

- ADRs 0007 a 0010 aceitas: projeto independente, um mundo local com uma janela por conta, senha própria com Argon2id e
  participantes simulados identificados.
- Os nomes RP e IP ficam, como o Henry pediu, sempre marcados como fictícios.
- Conversas entre amigos serão gravadas (até 200 mensagens por conversa); a da equipe fica em memória.
- Valores da economia: os propostos na spec 007.

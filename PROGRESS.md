# Progresso

Diário para retomar o trabalho. O plano está no [ROADMAP.md](ROADMAP.md) e o detalhe, em `specs/`.

## Última atividade concluída

Spec 014: licença Apache-2.0, `NOTICE`, créditos e a identidade da Rito Gomes.

## Em execução

Nada. A cópia de trabalho `.worktrees/core` está em `feat/014-license-and-rito-gomes`.

## Próximas tarefas

1. Henry: testar em um PC com Windows (várias janelas, aviso de segunda abertura e medições).

## Bloqueios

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
| 2026-12-26, specs 010 e 011 | 44 | 5 | 11 |
| 2026-12-26, spec 012 | 47 | 5 | 11 |
| 2026-12-26, spec 013 | 48 | 5 | 11 |

## Commits e PRs

- PR #1 (spec 002) e PR #2 (spec 003): integrados.
- PRs #3 a #10 (specs 004 a 013): aprovados pelo Henry. Do #4 em diante, cada um foi integrado no ramo do anterior, e não na `main`.
- PR #11: leva as specs 005 a 013 para a `main`, sem código novo.
- PR #12 (spec 014): licença, créditos e Rito Gomes.

## Decisões tomadas autonomamente

- ADRs 0007 a 0010 aceitas: projeto independente, um mundo local com uma janela por conta, senha própria com Argon2id e
  participantes simulados identificados.
- Os nomes RP e IP ficam, como o Henry pediu, sempre marcados como fictícios.
- Conversas entre amigos são gravadas (até 200 mensagens por conversa); a da equipe fica em memória.
- Valores da economia: os propostos na spec 007. Pontos do ranking: os da spec 012.

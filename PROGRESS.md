# Progresso

Diário para retomar o trabalho. O plano está no [ROADMAP.md](ROADMAP.md) e o detalhe, em `specs/`.

## Última atividade concluída

Spec 013: estabilidade e medições. Com ela, todas as specs do roadmap viável estão implementadas.

## Em execução

Nada. A cópia de trabalho `.worktrees/core` está em `feat/013-stability`.

## Próximas tarefas

1. Henry: revisar e integrar os PRs #3 a #10, nesta ordem.
2. Henry: escolher a licença e testar em um PC com Windows.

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
| 2026-12-26, specs 010 e 011 | 44 | 5 | 11 |
| 2026-12-26, spec 012 | 47 | 5 | 11 |
| 2026-12-26, spec 013 | 48 | 5 | 11 |

## Commits e PRs

- PR #1 (spec 002) e PR #2 (spec 003): integrados.
- PR #3 (spec 004): pronto para revisão.
- PR #4 (spec 005): empilhado sobre o PR #3.
- PR #5 (spec 006): empilhado sobre o PR #4.
- PR #6 (specs 007 e 008): empilhado sobre o PR #5.
- PR #7 (spec 009): empilhado sobre o PR #6.
- PR #8 (specs 010 e 011): empilhado sobre o PR #7.
- PR #9 (spec 012): empilhado sobre o PR #8.
- PR #10 (spec 013): empilhado sobre o PR #9.

## Decisões tomadas autonomamente

- ADRs 0007 a 0010 aceitas: projeto independente, um mundo local com uma janela por conta, senha própria com Argon2id e
  participantes simulados identificados.
- Os nomes RP e IP ficam, como o Henry pediu, sempre marcados como fictícios.
- Conversas entre amigos são gravadas (até 200 mensagens por conversa); a da equipe fica em memória.
- Valores da economia: os propostos na spec 007. Pontos do ranking: os da spec 012.

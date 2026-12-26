# Progresso

Diário para retomar o trabalho. O plano está no [ROADMAP.md](ROADMAP.md) e o detalhe, em `specs/`.

## Última atividade concluída

Spec 020: polimento visual e movimento. Antes dela, as specs 017 a 019 foram consolidadas na `main` (PR #18).

## Em execução

Nada. A cópia de trabalho `.worktrees/core` está em `feat/020-visual-polish`.

## Próximas tarefas

1. Henry: ver a spec 020 em funcionamento e dizer se a aprovação visual (AC1 da spec 004) está dada ou o que falta.
2. Henry: registrar o produto na Riot e obter a chave pessoal. Depois, a etapa 3 da spec 015, com aprovação própria.
3. Henry: testar em um PC com Windows (várias janelas, aviso de segunda abertura e medições).

## Bloqueios

- **Dados reais na Análise:** dependem de a Riot aprovar a chave pessoal.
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
| 2026-12-26, spec 015, etapas 1 e 2 | 67 | 8 | 13 |
| 2026-12-26, spec 016 | 67 | 8 | 14 |
| 2026-12-26, spec 017 | 73 | 8 | 17 |
| 2026-12-26, spec 018 | 76 | 10 | 18 |
| 2026-12-26, spec 019 | 77 | 12 | 19 |
| 2026-12-26, spec 020 | 77 | 14 | 19 |

## Commits e PRs

- PR #1 (spec 002) e PR #2 (spec 003): integrados.
- PRs #3 a #10 (specs 004 a 013): aprovados pelo Henry. Do #4 em diante, cada um foi integrado no ramo do anterior, e não na `main`.
- PR #11: levou as specs 005 a 013 para a `main`. PR #12: spec 014. Ambos integrados.
- PR #13 (spec 015) e PR #14 (spec 016): integrados. #15 a #17 (specs 017 a 019) entraram no ramo anterior; o PR #18 levou os três
  para a `main`, com a árvore conferida. A spec 020 parte da `main` e tem PR direto para ela.

## Decisões tomadas autonomamente

- ADRs 0007 a 0010 aceitas: projeto independente, um mundo local com uma janela por conta, senha própria com Argon2id e
  participantes simulados identificados.
- Os nomes RP e IP ficam, como o Henry pediu, sempre marcados como fictícios.
- Conversas entre amigos são gravadas (até 200 mensagens por conversa); a da equipe fica em memória.
- Valores da economia: os propostos na spec 007. Pontos do ranking: os da spec 012.

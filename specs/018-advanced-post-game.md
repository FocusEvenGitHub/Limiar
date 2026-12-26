# Spec 018 — Pós-jogo avançado, honra e estatísticas

## Metadata

- Status: Implemented
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/018-advanced-post-game` (parte da `feat/017-practice-bots-custom`)
- Depends on: specs 012 e 017

## Problem

O resultado mostra só o time e o placar. Não há comparação entre jogadores, destaque da partida nem forma de reconhecer um colega,
e o perfil lista partidas sem resumi-las.

## Business rules

1. **MVP:** a melhor soma de participação nos abates, parcela do dano e parcela do ouro do time, menos a parcela das mortes. O melhor
   do time vencedor é o MVP; o do outro, o "Melhor da derrota". Time de uma pessoa não tem destaque.
2. **Estatísticas:** dano, ouro, tropas e participação nos abates, por jogador, lado a lado.
3. **Honra:** depois de uma partida gravada, cada conta reconhece um colega do próprio time, uma vez, por calma, parceria ou
   liderança. Não rende moeda, experiência nem ranking.
4. Honra a uma conta aparece no perfil dela, sem dizer de quem veio. Honra a um simulado só fica no próprio resultado.
   Simulados não honram ninguém.
5. No placar do resultado dá para pedir amizade a contas que ainda não são amigas.
6. **Perfil:** aproveitamento, KDA, dano e tropas por minuto, e os campeões mais usados, seguindo o filtro de modo.

## Design

- Migração 7: tabela `honors`, com uma linha por conta e partida. `MatchResult` ganha `honor`, gravado no histórico de quem honrou.
- MVP e estatísticas são contas sobre números já gravados, em `src/format.ts`. Não entram no banco e valem para partidas antigas.

## Non-goals

Nível de honra, prêmios, denúncias, linha do tempo de partida (a simulação não tem minuto a minuto).

## Acceptance criteria

- [x] AC1. Honrar grava uma vez, mesmo com clique duplo, e sobrevive ao reinício.
- [x] AC2. A conta honrada vê a contagem no perfil; saldo e experiência das duas não mudam.
- [x] AC3. Adversário, a própria conta, posição inexistente e partida não gravada são recusados.
- [x] AC4. Cada time com mais de uma pessoa tem um destaque, coerente com a regra 1.
- [x] AC5. O resumo do perfil bate com o histórico e segue o filtro.
- [x] AC6. Bancos anteriores abrem com a migração nova, sem perder dados.
- [x] AC7. Capturas do resultado, das estatísticas e do perfil.

## Implementation log

- A segunda honra na mesma partida devolve a primeira, sem erro: um clique duplo não assusta nem troca a escolha.
- Excluir a conta honrada apaga o vínculo, não o reconhecimento dado: ele continua no histórico de quem honrou.
- A contagem do perfil é buscada ao abrir a página. Não há aviso no momento em que a honra chega.
- As tabelas do resultado ganharam fundo: sobre artes claras os números sumiam.

## Evidência

- Núcleo: `honor_is_given_once_and_shows_on_the_profile`, `practice_and_solo_teams_have_no_one_to_honor` e
  `honor_needs_a_saved_match_and_survives_upgrade_and_reopen`.
- Interface: testes de destaque e de resumo em `src/store.test.ts`.
- Ponta a ponta: ciclo inteiro, e "honra e pedido de amizade entre contas". Capturas em 1280×800 e 1024×640.

# Spec 004 — Interface mais fiel à referência

## Metadata

- Status: In Review (três etapas prontas; D17 concluído na spec 011)
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/004-reference-fidelity` (parte da `feat/003-demo-store`)

## Problem

A interface segue as ideias da referência, mas não a composição: lado a lado, as duas não parecem o mesmo projeto.
Fontes: captura do Henry (Home, 1920×1080) e quadros do vídeo de 5:06 a 6:48, guardados só localmente.

## Diferenças por tela

Medidas aproximadas, em % da largura (L) ou altura (A) da tela.

### Barra
- [x] D1. Reta, com 6% L e uma linha fina na borda. Hoje: inclinada a 8 graus e mais larga.
- [x] D2. Jogar é um losango com a largura da barra, centrado a 44% A, com hastes acima e abaixo (27% a 60% A) e uma seta dupla para a direita.
- [x] D3. No grupo, a haste vira uma cápsula com cinco vagas, as funções e, na fila, o tempo decorrido e o estimado.
- [x] D4. Saldos fictícios em um bloco mais escuro no pé da barra, e Ajustes em outro bloco, abaixo.

### Home
- [x] D5. Três cards em pé (9% L × 23% A) a partir de 57% A, com nome embaixo e "Ver tudo" ao lado. Aqui serão novidades, não campeões à venda.
- [x] D6. Embaixo deles: traço curto, categoria, título em maiúsculas e pontos redondos.
- [x] D7. Escolha de modo: painel com linhas divisórias, preso à seta do botão, e "Última partida" em destaque no fim.

### Perfil e amigos
- [x] D8. Perfil com avatar redondo, status, fila e elo, e barra de nível.
- [x] D9. Painel de amigos com 27% L. Cada linha tem avatar, status e ícones de convidar e conversar.
- [x] D10. Cabeçalho "Amigos" como faixa de cor cheia, entre a lista (acima) e a conversa (abaixo), visíveis juntas.

### Aceite
- [x] D11. A tela escurece, e uma faixa horizontal com "Partida encontrada" e o modo sai da barra na altura do botão.

### Seleção
- [x] D12. Faixa superior com 11% A: banimentos redondos nos dois lados e, no centro, a vez e o tempo com seta para o lado que escolhe.
- [x] D13. Times em colunas de 26% L, com faixas retas de cantos arredondados (10% A), feitiços na ponta e ícone da função.
- [x] D14. Escolha: grade de retratos com filtro por função em uma coluna lateral. Depois dela, arte cheia com anel central, nome do visual e carrossel.
- [x] D15. Rodapé único com runas e feitiços; conversa da equipe embaixo do time.

### Carregamento
- [x] D16. Barra de progresso no topo, com porcentagem. A dica fica logo abaixo, e "VS" no centro.
- [x] D17. Faixas de 36% L nos dois lados, com arte, visual, nome, runa e feitiços; conversa da equipe no canto inferior esquerdo.

### Resultado
- [x] D18. Faixa de título com resultado, modo e duração; perfil e barra visíveis.
- [x] D19. Faixas de 41% L com placar e dano à esquerda, visual, nome e destaque à direita. O destaque passa para dentro da faixa.
- [x] D20. "Jogar de novo" no losango; abas de texto no pé da tela.

### Demais páginas
- [x] D21. Coleção, Loja, Clash e Ajustes com as mesmas molduras finas, títulos em maiúsculas e espaçamentos.

## Decisões (aprovadas pelo Henry em 2026-12-26)

- **Cores:** ameixa no lugar do azul-marinho, osso no lugar do dourado e brasa no lugar do turquesa, com o mesmo contraste.
- **Letras:** Cinzel nos títulos (livre, OFL). Dependência nova: `@fontsource-variable/cinzel`. Só em títulos e destaques; licença e acentos conferidos.
- **Avatares:** desenhos próprios, com a cor derivada do nome.

## Non-goals

- Logotipos, moedas, emblemas e ícones da Riot; TFT; "MVP" e honra; "Detalhes avançados" do resultado.
- "First pick", saldo de vitórias, GameID, download de replay e emotes: a simulação não tem esses dados.
- Contato com o cliente da Riot.

## Acceptance criteria

- [ ] AC1. Cada item aprovado de D1 a D21 aparece em captura 1920×1080 ao lado do quadro da referência, aprovada pelo Henry.
- [x] AC2. A barra continua avançando da Home até cobrir a tela ao fim do carregamento, só com `transform` e `opacity`.
  A tela de partida continua como está até a [spec 005](005-independent-base.md) removê-la; não vale refazê-la aqui.
- [x] AC3. Seleção cabe em 1024×640 e 2560×1440.
- [x] AC4. Tudo funciona pelo teclado, os ícones têm nome acessível e o movimento reduzido para as animações.
- [x] AC5. Testes do Rust, da interface e de ponta a ponta passam.

## Implementation plan

1. Barra, Home, perfil e amigos (D1 a D10). Mostrar ao Henry.
2. Aceite, seleção e carregamento (D11 a D17). Mostrar ao Henry.
3. Resultado e demais páginas (D18 a D21).
4. ADR 0006, ARCHITECTURE, README, CHANGELOG e medições.

## Implementation log

- Etapa 1: a fonte de títulos anterior (Bricolage Grotesque) saiu, porque ficou sem uso.
- D5: no lugar de "Ver tudo" há "Abrir Clash" ou "Abrir Coleção", pois não existe uma página com mais novidades.
- D3: `Queue` passou a levar os membros do grupo, para as vagas continuarem visíveis na fila. As funções aparecem só no grupo.
- D9: convidar fica visível, mas desativado, enquanto não há grupo.
- Só o fundo do botão Aceitar pulsa: com o alvo inteiro em movimento, o clique dos testes chegava depois do prazo.
- D14: o filtro da coluna lateral é por classe (lutador, tanque, mago…), o dado que o catálogo tem. Ele não traz a função de cada campeão.
- D17 parcial: faltam runa e feitiços nas faixas do carregamento. `Player` não leva esses dados; entraram com a spec 011.
- As faixas do topo se posicionam pela própria seção: a animação de entrada mudava a referência e as empurrava para baixo. O teste de ponta a ponta agora confere isso.
- D19: faixas de 43% L, e não 41%, para caber o visual e o destaque em 1024×640. Função fora da faixa: `Player` não a leva.

## Revisão dos critérios (2026-12-26)

- **AC1: pendente.** Os itens D1 a D21 estão prontos, e o Henry aprovou as etapas e, depois, os oito ajustes da spec 016. A aprovação
  item a item, com capturas lado a lado em 1920×1080, não foi registrada. Só ele pode fechar.
  Em 2026-12-26 ele disse que a aprovação visual ainda não é definitiva e pediu a [spec 020](020-visual-polish.md).
- AC2: a barra avança em cada etapa (`data-phase`) e as folhas cobrem a tela no fim do carregamento; o teste do ciclo confere
  `cover-left`. A spec 016 trocou a cena do carregamento sem mudar esse movimento. Todos os `@keyframes` usam só `transform` e `opacity`.
- AC3: "seleção cabe em 1024×640" e "2560×1440".
- AC4: "só com o teclado, com nomes acessíveis e sem movimento". A barra de tempo é a exceção (ver spec 019).
- AC5: regressão completa em `PROGRESS.md`.
- "MVP", honra e emotes, que eram non-goals aqui, vieram depois, por pedido do Henry, nas specs 018 e 019.

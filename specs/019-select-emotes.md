# Spec 019 — Seleção refinada e emotes

## Metadata

- Status: Implemented
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/019-select-emotes` (parte da `feat/018-advanced-post-game`)
- Depends on: specs 009, 011 e 016

## Problem

A seleção filtra só por classe, não mostra o que os colegas pretendem na grade e a conversa aceita só texto.

## Business rules

1. **Função:** filtro por topo, selva, meio, atirador e suporte, somado ao de classe e à busca. Começa desligado: o app não sugere campeão.
2. As funções de cada campeão são uma tabela do Limiar, com uma ou duas por campeão. Não vêm da Riot e não limitam a escolha.
3. Enter na busca pré-seleciona o primeiro campeão livre da lista. Confirmar continua sendo outra ação.
4. Um campeão pretendido por um colega mostra o avatar dele na grade.
5. **Emotes:** seis desenhos do Limiar, livres para todas as contas, na conversa da equipe e entre amigos. Na seleção, aparecem também por
   alguns segundos sobre a faixa de quem enviou. Simulados não enviam emotes.

## Design

- `src/roles.ts` guarda a tabela; um teste exige que ela cubra o catálogo inteiro.
- Emote é a mensagem que contém só um atalho, como `:festa:`. O protocolo e o banco não mudam, os limites da conversa valem, e um
  atalho desconhecido aparece como texto.

## Non-goals

Emotes à venda, animados ou da Riot; roda de emotes; sugestão de campeão.

## Acceptance criteria

- [x] AC1. Função, classe e busca se somam, e a tela diz como sair de um filtro vazio.
- [x] AC2. Todo campeão do catálogo tem ao menos uma função.
- [x] AC3. Enter pré-seleciona e não confirma.
- [x] AC4. Um emote enviado em uma janela aparece na outra, na conversa e sobre a faixa, e continua na conversa entre amigos após reabrir.
- [x] AC5. Com movimento reduzido, o emote aparece só na conversa. Tudo funciona pelo teclado e tem nome acessível.
- [x] AC6. A seleção continua cabendo em 1024×640 e 2560×1440.

## Implementation log

- O filtro de função fica ao lado da busca, e o de classe continua na coluna.
- Quem reabre a janela não revê sobre a faixa os emotes antigos, só na conversa.
- O painel de modos animava `padding`; passou a animar `transform`, como manda a convenção.
- **Conflito apontado:** o `CLAUDE.md` diz que toda animação para com movimento reduzido, mas a barra de tempo continua, por
  exceção escrita em `styles.css`. Mantida, porque mostra o prazo; o número ao lado diz o mesmo. **Resolvido na spec 020:** o Henry decidiu que ela não se
  anima; anda uma vez por segundo.

## Evidência

- Interface: "todo campeão do catálogo tem uma ou mais funções" e "só um atalho conhecido e sozinho vira emote".
- Ponta a ponta: ciclo inteiro (filtros e Enter), grupo por convite e amizade (emotes entre janelas), honra (intenção do colega),
  "só com o teclado, com nomes acessíveis e sem movimento" e "seleção cabe em…".

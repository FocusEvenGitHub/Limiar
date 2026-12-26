# Spec 016 — Acabamento visual

## Metadata

- Status: Implemented
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/016-visual-finish`
- Depends on: spec 004

## Problem

A estrutura das telas segue a referência, mas o acabamento não: cards lisos com ícone, carregamento preso a uma coluna, runas em
texto, Home escura e um botão de demonstração sobre quase toda tela.

## Business rules

1. O vídeo orienta a experiência, não a identidade: cenas, ícones e emblemas são desenhos próprios do Limiar.
2. A paleta não muda: ameixa, osso e brasa. O violeta é o lado adversário, como já era na seleção.
3. Nada que funciona hoje deixa de funcionar. A arte de fundo escolhida pelo jogador continua valendo.
4. Só `transform` e `opacity` são animados, e tudo para com movimento reduzido.

## Design

- [x] F1. **Home:** três cenas originais (portal, arena e relicário). O card escolhido leva a cena dele ao fundo da tela, enquanto o
  jogador não escolher um visual como fundo. Contas novas começam com as cenas; "Usar as cenas do Limiar" fica em Ajustes.
- [x] F2. **Carregamento:** o vale ocupa a tela toda. As folhas fecham ao sair da seleção, abrem na cena e fecham de novo no fim.
- [x] F3. **Runas:** um símbolo próprio para cada página, nas faixas e na seleção.
- [x] F4. **Emblemas:** cada faixa do carregamento tem no topo a classe do campeão, em uma moldura alada.
- [x] F5. **Partida encontrada:** a onda sai do botão como um anel de luz, sem cobrir a tela de cor chapada.
- [x] F6. **Seleção:** a busca é um ícone que abre o campo, e o banimento vazio tem um elmo.
- [x] F7. **Luz:** artes mais claras e saturadas, com sombra só atrás do texto. A troca de fundo é cruzada, sem piscar.
- [x] F8. **Demonstração:** o painel passa para Ajustes.

As cenas são código (`scripts/scenes.glsl`), renderizado por `scripts/scenes.sh` em WebP.

## Non-goals

Função nova, som, logotipos e emblemas da Riot, retrato gerado de personagem.

## Acceptance criteria

- [x] AC1. Capturas de todas as telas alteradas, vistas em 1280×800, 1024×640 e 2560×1440.
- [x] AC2. A Home sem fundo escolhido não mostra campeão, e trocar de card troca a cena.
- [x] AC3. O fundo escolhido antes desta spec continua igual, e dá para voltar às cenas.
- [x] AC4. A demonstração funciona em Ajustes e não aparece em outra tela.
- [x] AC5. Busca e runas têm nome acessível e funcionam pelo teclado.
- [x] AC6. Testes do Rust, da interface e de ponta a ponta passam; medições registradas.

## Implementation log

- As cenas são renderizadas fora do Docker, no Chrome, porque pedem placa de vídeo. O resultado fica versionado: o app não renderiza nada.
- O emblema do topo é a classe do campeão, dado que o catálogo já tem. Nível e maestria dos outros não existem na simulação.
- O padrão do fundo mudou de um campeão para as cenas. Quem já tem conta mantém o que estava gravado e troca em Ajustes.
- No teste de queda, a falha passou a ser provocada com o grupo aberto: durante o aceite, a tela atrás dele fica inerte.

## Evidência

- Capturas de Home (três cenas), carregamento, seleção, aceite, resultado, demonstração e coleção, em 1280×800, 1024×640 e 2560×1440.
- Onda e folhas conferidas com a animação congelada no meio do movimento.
- Teste "Home mostra as cenas do Limiar até o jogador escolher um visual" cobre AC2 e AC3.

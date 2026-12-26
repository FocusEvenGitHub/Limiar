# Spec 014 — Licença, créditos e Rito Gomes

## Metadata

- Status: Implemented
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/014-license-and-rito-gomes`
- Depends on: spec 013

## Problem

O repositório era público e sem licença, e nada dizia o que é do Limiar e o que é da Riot. A demonstração também não tinha um
estúdio próprio no lugar da Riot.

## Business rules

1. O código original do Limiar usa a Apache-2.0, com o texto oficial sem mudanças em `LICENSE`.
2. O `NOTICE` exclui marcas, personagens, imagens e demais propriedades da Riot, e credita a Studio Fifty pela inspiração conceitual.
3. Fontes e bibliotecas mantêm as próprias licenças, reunidas em `licenses/` e levadas no instalador.
4. "Rito Gomes" é um estúdio fictício do universo da demonstração. Limiar continua sendo o nome do projeto.
5. A assinatura da Rito Gomes sempre vem com o aviso de que é fictícia e não tem vínculo com a Riot Games.
6. A identidade é original: nada do punho, das letras ou da composição do logotipo da Riot.

## Design

"RG" são as iniciais e também o documento de identidade brasileiro. O símbolo é um RG com uma vela de ritual no lugar da foto e
uma digital no canto, nas cores do Limiar (`src/assets/rito-gomes.svg`). Aparece na entrada, no card da temporada e em Ajustes.
O nome também está na copa e nas dicas do carregamento.

## Acceptance criteria

- [x] AC1. `LICENSE` é idêntico a https://www.apache.org/licenses/LICENSE-2.0.txt.
- [x] AC2. Entrada e Ajustes mostram o aviso de que o estúdio é fictício.
- [x] AC3. O instalador leva `LICENSE`, `NOTICE` e `licenses/`.

## Implementation log

- As duas imagens "Rito" da pasta de capturas do Henry não foram usadas: uma traz o punho da Riot, e a outra imita as letras do
  logotipo. Serviram só como referência do nome.
- `scripts/licenses.mjs` gera `licenses/THIRD_PARTY.txt`. É preciso rodá-lo depois de mudar dependências; o CI não confere.
- Sete bibliotecas não trazem o texto da licença no pacote. A lista as marca, com a licença declarada e o repositório.

## Validation evidence

- AC1: comparação byte a byte. AC2: testes de ponta a ponta "duas contas em duas janelas" e "painel social vazio e páginas".
- AC3: `bundle.resources` em `src-tauri/tauri.conf.json`, conferido na compilação.

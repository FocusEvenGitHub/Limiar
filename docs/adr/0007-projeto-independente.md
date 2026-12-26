# 0007 — O Limiar é independente da Riot

**Status: Aceito** (2026-12-26, na autonomia dada pelo Henry). Aceito, substitui o [0005](0005-integracao-real-bloqueada.md).

**Contexto.** O objetivo definitivo é um ecossistema próprio, sem integração real. O código ainda tem um encaixe para ela:
o `LeagueProvider`, a feature `league` e a variável `LIMIAR_PROVIDER`.

**Decisão proposta**

- **`LeagueProvider` e feature `league`:** remover. Só respondem "não autorizado" e não terão uso.
- **`MockProvider`:** deixa de ser imitação de outro cliente e vira o núcleo do produto, dividido por domínio conforme as
  specs 006 a 012 avançam (ver [0008](0008-um-mundo-local-varias-sessoes.md)).
- **Trait `ClientProvider`:** remover na spec 006, quando restar uma implementação. `Session` passa a usar o tipo concreto.
- **`Envelope`, `Signal`, `Snapshot` e `Machine`:** manter. Garantem coerência entre janelas, o painel Demonstração os
  exercita e serviriam a um servidor futuro.
- **Fase `InGame`:** remover. `Loading` leva direto a `PostGame`. Saem também `EndDemoMatch` e a tela de partida.

**Alternativa.** Manter o trait e o encaixe "para o futuro": custo pequeno, mas o código sugere uma meta que não existe.

**Consequência.** A barra passa a cobrir a tela ao fim do carregamento, e não durante a partida. A independência não elimina
as regras da Riot sobre marcas e artes: ver [API_CAPABILITIES.md](../API_CAPABILITIES.md).

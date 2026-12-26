# Spec 008 — Loja e mochila persistentes

## Metadata

- Status: Implemented
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/008-persistent-store`
- Depends on: spec 007. Substitui as regras de posse e memória da [spec 003](003-demo-store.md)

## Problem

As compras somem ao fechar o app, a posse inicial é de dois terços do catálogo e os espólios são enfeite.

## Business rules

Preços são **propostas**, sujeitas ao ok do Henry.

1. Toda conta tem 20 campeões iniciais: os quatro primeiros de cada função em `POOL`. No pior caso, 10 banimentos e 9 escolhas
   tiram 19 do jogador, então sempre sobra um.
2. Estão à venda todos os campeões que a conta não tem e todos os visuais dos campeões que ela tem.
3. **Campeão:** 1.500, 3.000 ou 4.500 IP, ou 300, 600 ou 900 RP, conforme a faixa que a spec 003 já calcula.
4. **Visual:** só RP; 400, 800 ou 1.200 conforme `número % 3`. Exige ter o campeão.
5. O preço vem do servidor local (`World`), nunca da interface. O extrato guarda o valor pago.
6. Compra é uma transação: conferir posse, conferir saldo, lançar o débito e gravar o item. Repetir não cobra de novo.
7. Não há devolução, desconto promocional nem recarga de RP.
8. A mochila mostra só o que a conta tem; "Todos" mostra o catálogo, com os que faltam apagados.
9. O fundo da Home continua livre para qualquer visual: é preferência, não posse.
10. Os espólios fictícios saem da Coleção.

## Data model (migração 4)

```sql
CREATE TABLE inventory (
  account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  champion TEXT NOT NULL, skin INTEGER NOT NULL, acquired_at INTEGER NOT NULL,
  PRIMARY KEY (account_id, champion, skin));
```

`skin` 0 é o campeão. Os iniciais vêm do código e não ocupam linhas. O débito usa o motivo `purchase` e a referência
`campeão:visual` no extrato.

## Affected components

- `store.rs`: oferta e preço viram funções puras; saldo e posse vêm do `storage.rs`. `Command::BuyDemo` passa a `Buy`.
- `Collection`: `champions` e `skins` da conta; `Loot` sai.
- Interface: `screens/store.tsx` (busca, por causa do número de itens) e `screens/collection.tsx`.

## Acceptance criteria

- [x] AC1. Comprar, reiniciar e abrir a mochila mostra o item; o saldo é o anterior menos o preço.
- [x] AC2. Dois cliques, ou duas compras em sequência do mesmo item, geram um só débito.
- [x] AC3. Sem saldo, sem o campeão, com item inexistente ou visual em IP: erro, sem débito e sem item.
- [x] AC4. Uma compra em uma conta não aparece na outra.
- [x] AC5. Com quaisquer 10 banimentos e 9 escolhas, sobra um campeão inicial (teste sobre a lista).

## Non-goals

Rotação gratuita, baús, presentes e promoções.

## Implementation log

- A recusa por item desconhecido ou visual em IP acontece ao calcular o preço, antes de tocar no banco.
- O filtro da seleção por campeões da conta fica para a spec 011; hoje ela ainda oferece o catálogo inteiro.
- Uma coleção completa deixa cerca de 1.700 visuais na lista: `content-visibility` evita desenhar os que estão fora da tela.

## Validation evidence

- AC1: `account_survives_a_restart` e o teste de ponta a ponta "chat, painel social e páginas".
- AC2 e AC3: `buying_charges_once_and_refusals_change_nothing` e `unknown_items_have_no_price`.
- AC4: `two_accounts_are_isolated_and_each_has_one_window`.
- AC5: `a_starter_always_survives_the_draft`.

# Spec 009 — Amigos e chat entre contas

## Metadata

- Status: Implemented
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/009-friends-and-chat`
- Depends on: spec 006

## Problem

Os seis amigos são inventados, têm presença fixa e nunca respondem.

## Business rules

1. O pedido de amizade é feito pelo nome exato da conta. Nome inexistente dá erro; pedido a si mesmo também.
2. Se os dois já pediram um ao outro, a amizade é aceita na hora. Repetir um pedido pendente não cria outro.
3. Quem recebe pode aceitar ou recusar. Recusar apaga o pedido e permite outro no futuro.
4. Limites: 100 amigos e 20 pedidos enviados pendentes por conta.
5. **Presença:** offline sem janela aberta; em partida da seleção ao resultado; em grupo no lobby e na fila; online no resto. "Ausente"
   sai, porque nenhuma regra o define.
6. Só amigos conversam. Mensagem: 1 a 500 caracteres. Para amigo offline, ela fica guardada e aparece na próxima entrada.
7. Cada conversa guarda as 200 mensagens mais recentes. Mensagens não lidas são contadas até a conversa ser aberta.
8. Desfazer a amizade apaga a conversa dos dois lados, com confirmação.
9. O chat da equipe continua só em memória e termina com o carregamento.

## Regra atual em conflito

O `CLAUDE.md` e o `SECURITY.md` dizem que o chat não vai para o disco. O objetivo pede persistência. **Proposta:** gravar só a
conversa entre amigos, sem criptografia, e informar isso na tela. A regra muda no mesmo PR, se aprovada.

## Data model (migração 5)

```sql
CREATE TABLE friendships (
  low INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  high INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  requested_by INTEGER NOT NULL, accepted_at INTEGER,
  PRIMARY KEY (low, high), CHECK (low < high));
CREATE TABLE messages (
  id INTEGER PRIMARY KEY,
  sender INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  recipient INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  text TEXT NOT NULL, sent_at INTEGER NOT NULL, read_at INTEGER);
CREATE INDEX messages_pair ON messages (min(sender, recipient), max(sender, recipient), id);
```

## Affected components

- `social.rs`: regras e presença. `Command`: `RequestFriend { name }`, `AnswerFriend { id, accept }`, `RemoveFriend { id }`,
  `ReadMessages { friend }`; `SendMessage` continua.
- `Friend` ganha `unread` e o estado do pedido. Os amigos fictícios saem.
- Interface: pedir amizade, pedidos recebidos, contador e estado vazio que explica como abrir outra conta.

## Acceptance criteria

- [x] AC1. Duas sessões no mesmo mundo: pedido, aceite e mensagem aparecem na outra sem recarregar.
- [x] AC2. Mensagem a amigo offline aparece como não lida quando ele entra, inclusive após reinício.
- [x] AC3. Quem não é amigo não envia mensagem nem vê presença.
- [x] AC4. A 201ª mensagem apaga a mais antiga daquela conversa, e só dela.
- [x] AC5. Pedidos cruzados viram uma única amizade.
- [x] AC6. Desfazer a amizade remove amizade e mensagens nas duas contas.

## Non-goals

Bloqueio, grupos de conversa, imagens, edição de mensagens e chat entre computadores.

## Implementation log

- Gravação da conversa: adotada como proposta, na autonomia dada pelo Henry em 2026-12-26.
- `OpenChat { friend }` no lugar de `ReadMessages`: o `View` leva só a conversa aberta, e o núcleo sabe se a mensagem foi vista.
- Fechar o painel de amigos fecha a conversa; o que chegar depois conta como não lido.
- Pedidos mostram presença offline no núcleo, e a tela não a exibe.
- O convite para o grupo saiu junto com os amigos fictícios: ele punha a pessoa no grupo sem perguntar. Volta na spec 010.

## Validation evidence

- AC1, AC2 e AC6: `friends_talk_across_windows_and_restarts` e o teste de ponta a ponta "amizade e conversa entre duas janelas".
- AC3, AC4 e AC5: `friendships_and_messages_belong_to_the_pair`. Limites: `friend_and_request_limits`.

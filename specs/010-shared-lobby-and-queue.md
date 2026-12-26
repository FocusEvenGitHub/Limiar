# Spec 010 — Grupo, fila e aceite entre contas

## Metadata

- Status: Implemented
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/010-shared-match`
- Depends on: spec 009; [ADR 0010](../docs/adr/0010-participantes-simulados.md) aceita

## Problem

O convite põe o amigo no grupo sem perguntar, e a fila só conhece uma pessoa.

## Business rules

1. Cada conta está em no máximo um grupo. Quem cria é o líder.
2. O líder escolhe o modo, convida, remove, inicia e cancela a fila. Se sair, a liderança passa a quem entrou primeiro.
3. Só amigos com presença "online" são convidados. O convite vale 30 segundos e pode ser aceito ou recusado.
4. Limites atuais: 2 na ranqueada solo/duo, 5 nos demais modos. Trocar para um modo menor que o grupo é recusado, em vez de
   remover pessoas como hoje.
5. Cada membro define as próprias duas funções, diferentes entre si.
6. A fila junta grupos do mesmo modo por ordem de chegada, sem separar um grupo. Com dez pessoas, a partida é formada na hora.
7. Após 8 segundos do grupo mais antigo, os lugares vagos são preenchidos com participantes simulados.
8. O aceite dura 12 segundos e é individual. Os simulados aceitam sempre.
9. Se alguém recusar ou não responder, o grupo dessa pessoa volta ao lobby com aviso. Os outros grupos voltam à fila, mantendo o
   tempo de espera.
10. Sair, fechar a janela ou excluir a conta durante a fila tira o grupo inteiro dela.

Os 8, 12 e 30 segundos são **propostas** (os dois primeiros já são os valores atuais aproximados).

## Data model

Sem migração: grupo, convite e fila ficam em memória, como diz a ADR 0008.

## Affected components

- `world.rs` e `matchmaking.rs`: grupos, convites e fila comuns. A formação da partida é uma função pura e testável.
- `Lobby`: `leader`, funções por membro. `View`: `invites`. `ReadyCheck`: quantos já aceitaram.
- `Command`: `AnswerInvite { party, accept }`; `Kick`, `SetRoles` e `StartQueue` passam a conferir quem pede.
- Interface: convite recebido, líder no grupo e botão desabilitado, com motivo, para quem não lidera.

## Acceptance criteria

- [x] AC1. Duas contas entram no mesmo grupo por convite e veem as mudanças uma da outra.
- [x] AC2. Comando de líder enviado por outro membro é recusado no Rust.
- [x] AC3. Dois grupos do mesmo modo caem na mesma partida; de modos diferentes, não.
- [x] AC4. Sozinha, uma conta encontra partida em até 9 segundos, com nove simulados identificados.
- [x] AC5. Recusa de uma pessoa: o grupo dela volta ao lobby, e o outro continua na fila.
- [x] AC6. Convite vencido não coloca ninguém no grupo.

## Non-goals

Emparelhar por habilidade, penalidade por recusa e grupos abertos.

## Implementation log

- 010 e 011 saíram juntas, na branch `feat/010-shared-match`: um aceite comum seguido de seleções separadas não faria sentido.
- `play.rs` guarda grupos, convites, fila e partidas. Cada janela recebe o que `Play::phase` calcula para a conta dela; `seat.rs`
  ficou só com a conexão e as conversas.
- Os dois primeiros grupos ficam em times opostos. Todas as combinações de até dez grupos são tentadas antes de usar simulados.
- Regra 9: quem volta à fila mantém o tempo mostrado, mas ganha 8 segundos novos antes dos simulados. Sem isso, outra partida
  apareceria no mesmo instante, sem a pessoa entender o que houve.
- `Lobby.leader` virou `Member.leader`. Quem ainda vê o resultado impede o líder de iniciar a fila; o líder pode remover a pessoa.

## Validation evidence

- AC1, AC2 e AC6: `a_party_needs_consent_and_obeys_its_leader`.
- AC3, AC4 e AC5: `groups_meet_in_the_same_match_only_in_the_same_mode`, `groups_are_never_split`.
- Ponta a ponta: "grupo por convite, mesma partida e seleção compartilhada".

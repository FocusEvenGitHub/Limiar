# Spec 010 — Grupo, fila e aceite entre contas

## Metadata

- Status: Draft
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/010-shared-lobby-and-queue`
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

- [ ] AC1. Duas contas entram no mesmo grupo por convite e veem as mudanças uma da outra.
- [ ] AC2. Comando de líder enviado por outro membro é recusado no Rust.
- [ ] AC3. Dois grupos do mesmo modo caem na mesma partida; de modos diferentes, não.
- [ ] AC4. Sozinha, uma conta encontra partida em até 9 segundos, com nove simulados identificados.
- [ ] AC5. Recusa de uma pessoa: o grupo dela volta ao lobby, e o outro continua na fila.
- [ ] AC6. Convite vencido não coloca ninguém no grupo.

## Non-goals

Emparelhar por habilidade, penalidade por recusa e grupos abertos.

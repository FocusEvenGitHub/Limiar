# Arquitetura

```
ClientProvider ──Signal──▶ Session ──▶ Machine ──View──▶ Tauri (evento "view") ──▶ store.ts ──▶ telas
      ▲                      │ │
      └──────Command─────────┘ └──▶ Storage (SQLite)
```

| Módulo pedido | Onde está |
|---|---|
| `core` | `crates/client/src/core.rs`: tipos e erros compartilhados |
| `integration` | `integration/`: trait `ClientProvider`, `MockProvider`, `LeagueProvider` |
| `gameflow` | `gameflow.rs`: máquina de estados |
| `matchmaking` | `matchmaking.rs`: modos, lobby, fila, confirmação |
| `champion-select` | `champion_select.rs`: regras de ban, escolha, feitiços e runas |
| `social` | `social.rs`: amigos e chat |
| `collection` | `collection.rs`: catálogo, perfil, espólios, Clash |
| `storage` | `storage.rs`: configurações e histórico |
| `desktop` | `src-tauri`: janela, cache de imagens, alerta |
| `ui` | `src`: React |

`session.rs` liga as partes e é a única entrada da interface.

## Ciclo da partida

Home → Lobby → Matchmaking → ReadyCheck → ChampionSelect → Loading → InGame → PostGame → Home ou Lobby.
Saídas previstas: cancelar a fila, recusar ou perder o aceite e esgotar o tempo de escolha, todas para o Lobby.
A tabela completa é `can_follow`, em `gameflow.rs`.

## Coerência do estado

Cada evento traz `epoch` (muda a cada conexão) e `seq` (cresce de um em um).

| Situação | Reação |
|---|---|
| Evento repetido ou atrasado | Descartado |
| Salto de `seq`, `epoch` nova ou transição impossível | Evento não é aplicado; o estado inteiro é trocado por um snapshot |
| Snapshot mais antigo que o estado | Descartado |
| Queda | Mantém a última tela, bloqueia ações e pede snapshot ao voltar |
| Tipo de evento desconhecido | Ignorado e contado, sem abrir lacuna |
| Versão de protocolo diferente | Mantém a tela e bloqueia ações |

Uma integração real precisará gerar `seq` localmente, porque não há garantia de que a LCU numere eventos.
Nesse caso, a reconexão com snapshot continua válida, mas a detecção de lacunas não.

## Interface

- `share()` preserva a identidade das partes iguais do `View`; cada componente só redesenha quando o trecho dele muda.
- Perfil, Coleção, Clash e Ajustes são carregados sob demanda.
- O fundo (`stage.tsx`) é permanente: duas folhas inclinadas abrem e fecham conforme a fase, só com `transform`.

## Ponte de desenvolvimento

`bin/bridge.rs` expõe `Session::handle` por WebSocket em 127.0.0.1, para o Playwright testar a interface contra o
núcleo real. Exige a feature `bridge` e não entra no executável distribuído. O código correspondente em
`transport.ts` só existe em modo de desenvolvimento.

# Arquitetura

```
              janela A: Session ──▶ Machine ──View──▶ evento "view" ──▶ store.ts ──▶ telas
World ──Signal──▶┤
 │  ▲         janela B: Session ──▶ …
 │  └──────Command, por conta──────┘
 └──▶ Storage (SQLite)
```

| Módulo pedido | Onde está |
|---|---|
| `core` | `crates/client/src/core.rs`: tipos e erros compartilhados |
| — | `world.rs`: contas abertas, prazos e banco; todo comando passa por ele, um de cada vez |
| — | `seat.rs`: a conexão de uma conta aberta, com `epoch`, `seq` e canal próprios |
| — | `play.rs`: grupos, convites, fila e partidas; calcula a fase que cada conta vê |
| — | `account.rs`: nome, senha (Argon2id) e bloqueio de tentativas |
| — | `result.rs`: placar de uma partida, a partir da semente |
| — | `bots.rs`: participantes simulados, que não são contas |
| `gameflow` | `gameflow.rs`: máquina de estados |
| `matchmaking` | `matchmaking.rs`: modos, lobby, fila, confirmação |
| `champion-select` | `champion_select.rs`: regras de ban, escolha, feitiços e runas |
| `social` | `social.rs`: amigos e chat |
| `collection` | `collection.rs`: catálogo, perfil, Clash |
| — | `store.rs`: ofertas e preços; `progress.rs`: nível, recompensas e ranking. Funções puras: quem grava é o `storage.rs` |
| `storage` | `storage.rs`: contas, ajustes, histórico, migrações e trava de instância |
| `desktop` | `src-tauri`: uma janela por conta, cache de imagens, alerta |
| `ui` | `src`: React |

`session.rs` liga uma janela ao `World` e é a única entrada da interface.

## Limiar Analytics

```
src/analytics ──comando `analytics`──▶ src-tauri/analytics.rs ──HTTP local──▶ gateway ──▶ demo | Riot API
                                                                                 └──▶ SQLite próprio
```

- `crates/analytics` não depende de `limiar-client`, nem o contrário; um teste confere. Motivo: [ADR 0011](adr/0011-analytics-isolado-com-gateway.md).
- `riot.rs` (rotas e transporte), `limit.rs` (limites), `demo.rs`, `game.rs` (reduz a partida), `stats.rs` (métricas puras),
  `cache.rs`, `service.rs` (junta tudo) e `server.rs` (HTTP).
- A tela pede as partidas de cinco em cinco. O `gateway` responde sempre com o conjunto e as métricas dele; o que já foi visto vem do cache.
- A página não usa `store.ts` nem o `View`. Em desenvolvimento, o Vite repassa `/analytics` ao `gateway`.

## Contas e janelas

- O processo tem um `World`; cada janela tem uma `Session`, com no máximo uma conta. Uma conta fica em uma janela por vez.
- Sem conta, só `View`, catálogo, ajustes do computador, cadastro e entrada respondem. O resto devolve `unauthenticated`.
- Entrar cria uma `Machine` nova. Sair, ou fechar a janela, fecha o canal da conta e encerra grupo, fila ou seleção.
- O resultado é gravado pelo `World` na mesma operação que muda a fase, e não pela janela.
- O evento `view` vai só para a janela dona, que o escuta pelo próprio rótulo.
- Um segundo processo é recusado pela trava `limiar.lock`, ao lado do banco. Motivos: [ADR 0008](adr/0008-um-mundo-local-varias-sessoes.md)
  e [ADR 0009](adr/0009-login-com-senha-propria.md).

## Ciclo da partida

Home → Lobby → Matchmaking → ReadyCheck → ChampionSelect → Loading → PostGame → Home ou Lobby.
Treino, contra simulados e personalizada (`Mode::direct`) vão do Lobby direto para a seleção. Lugares vazios são `Cell.empty`.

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

## Interface

- `share()` preserva a identidade das partes iguais do `View`; cada componente só redesenha quando o trecho dele muda.
- A Análise é uma aba do Perfil, com estilos aninhados em `.analytics`; o ranking simulado some enquanto ela está aberta.
- Perfil, Análise, Coleção, Loja, Clash e Ajustes são carregados sob demanda.
- **A barra avança** (`stage.tsx` e `rail.tsx`): fina na Home, abre para o time na seleção, avança no carregamento, cobre
  a tela no fim dele e recua no resultado. Só `transform`; as posições por fase são `--l` e `--r`, em `styles.css`. Motivo: [ADR 0006](adr/0006-barra-que-avanca.md).
- **Um botão, um lugar** (`Dock`): jogar, procurar, aceitar e jogar de novo. Lobby, fila e aceite não trocam de tela.
- **Zonas fixas:** navegação à esquerda, perfil no canto superior direito, social no inferior direito.
- **Entrar e sair** (`controls.tsx`): `Presence` mantém o que sai até a animação terminar, já inerte; `turn` cobre a troca de página e
  de etapa com a View Transitions API. `store.ts` muda o estado antes e só atrasa o aviso à tela.
- **Seletores** usam `Choices`. Lista nativa só onde os nomes são muitos, como os servidores da Análise.
- **`Banner`** é a mesma faixa de jogador na seleção, no carregamento e no resultado.

## Ponte de desenvolvimento

`bin/bridge.rs` expõe `Session::handle` por WebSocket em 127.0.0.1, para o Playwright testar a interface contra o
núcleo real. Conexões com o mesmo `?world=nome` são janelas do mesmo mundo; no navegador, o nome vem da URL da página
(`dev`, se faltar). Exige a feature `bridge` e não entra no executável distribuído. O código correspondente em
`transport.ts` só existe em modo de desenvolvimento.

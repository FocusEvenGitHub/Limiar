# Spec 015 — Limiar Analytics

## Metadata

- Status: In Progress (etapas 1 e 2 prontas; a 3 espera a chave pessoal e aprovação própria)
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/015-limiar-analytics`
- Depends on: spec 014, [ADR 0011](../docs/adr/0011-analytics-isolado-com-gateway.md), [requisitos da Riot](../docs/RIOT_API.md)

## Problem

O Limiar só mostra números simulados. Falta consultar um perfil real de League of Legends por Riot ID e servidor, com análises
úteis, sem login na Riot e sem misturar esses dados com a simulação.

## Business rules

1. **Entrada:** Riot ID (`Nome#TAG`) e servidor. Nada de senha, login ou token da Riot.
2. **Separação:** nenhum dado consultado altera nível, saldo, ranking, histórico, amigos ou coleção do Limiar, nem o contrário.
3. **Identidade:** consultar um perfil não prova que ele é seu. Não existe "meu perfil", vínculo com a conta local nem selo. A página
   diz isso.
4. **Origem visível:** todo painel mostra se os dados são "Riot Games" ou "Demonstração", e a hora da consulta.
5. **Filas aceitas:** 400, 420, 430, 440, 450, 480 e 490. O resto não aparece: personalizadas exigem consentimento, e Arena e modos
   com aprimoramentos têm regra própria. Uma fila nova só entra por decisão.
6. **Outros jogadores:** dos demais participantes, guarda e mostra só campeão, time e placar. Nunca o nome.
7. **Sem nota própria:** nada de MMR, ELO, pontuação ou "melhor build".
8. **Offline:** sem rede ou sem `gateway`, todo o simulador funciona. Sem rede, o `gateway`
   mostra o último resultado em cache, com a idade. Sem o `gateway`, a página explica o motivo e mantém só o que já estava aberto na janela.
9. **Chave:** só no ambiente do `gateway`. Nunca em argumento, log, erro, resposta, repositório ou executável.

## Métricas

| Métrica | Definição |
|---|---|
| Taxa de vitória | Vitórias ÷ partidas, sem as encerradas por rendição antecipada (remake) |
| KDA | (abates + assistências) ÷ mortes, sobre as somas do período; sem mortes, mostra "Perfeito" |
| Farm | (tropas + monstros neutros) ÷ minutos, sobre as somas; não se aplica ao ARAM |
| Participação em abates | (abates + assistências) ÷ abates do time |
| Dano e visão | Dano a campeões e placar de visão por minuto |
| Evolução | Média móvel de 5 partidas, na ordem em que foram jogadas |
| Ranking no tempo | Um registro por dia em que o perfil foi consultado; a Riot não fornece o passado |

Com menos de 5 partidas no recorte, a porcentagem vem com "amostra pequena" e o número de partidas.

## Experience

Página **Análise** na barra, com ícone próprio. Usa ameixa, osso e brasa, Cinzel só em títulos, e as molduras das outras páginas.
A composição segue o Limiar: não copia abas, cartões coloridos nem disposição do OP.GG ou do Porofessor.

```
ANÁLISE      [ Nome#TAG            ] [ Brasil v ] ( Consultar )
----------------------------------------------------------------
NOME #TAG   Nível 210 · Brasil     Origem: Riot Games · há 2 min
Solo/duo: Ouro II, 45 PdL, 52 V 48 D      Flex: sem classificação

( Todas | Solo/duo | Flex | Normal | ARAM )   Últimas 20 partidas

EVOLUÇÃO                              CAMPEÕES
 linha: KDA, farm ou dano             partidas · vitórias · KDA
 ponto cheio = vitória, vazado = derrota   maestria ao lado

PARTIDAS
 | V  Campeão   7/2/9   8,1 farm/min   itens   runas   28 min
 | D  Campeão   ...          abre: ouro e farm por minuto, compras
```

- A linha do tempo de vitórias e derrotas é a barra lateral deitada: a brasa avança a cada vitória. É o elemento próprio da tela.
- Gráficos em SVG próprio, sem biblioteca. Vitória e derrota diferem por forma e texto, não só por cor. Cada gráfico tem tabela
  equivalente para leitor de tela.
- As partidas aparecem conforme chegam. Itens e runas têm nome ao focar.

## Design

- `crates/analytics`: `source` (trait com `demo` e `riot`), `limit`, `cache`, `stats` (funções puras) e o binário `gateway`.
- `gateway`: HTTP em `127.0.0.1`, só leitura, mais apagar um perfil. Exige o cabeçalho `x-limiar` e `Host` local, e
  recusa qualquer `Origin`, para que um site aberto no navegador não o use.
- `src-tauri/src/analytics.rs`: repassa os pedidos ao `gateway`, por um comando do Tauri separado do `call`. A interface nunca fala
  com a rede.
- `src/analytics/`: página, gráficos e tipos próprios. Não usa `store.ts` nem o `View`.
- **Limites:** por região e por método, começando em 10 a cada 10 s e 100 a cada 2 min, e seguindo os cabeçalhos da resposta. Um 429
  para a fila pelo tempo de `Retry-After`. Pedidos iguais simultâneos viram um só.
- **Cache:** conta 24 h, ranking 10 min, maestria 1 h, lista de partidas 2 min. Partida não muda e é guardada já reduzida. Perfil sem
  consulta há 30 dias é apagado com tudo que é dele.
- **Erros:** Riot ID inexistente, limite atingido (com o tempo de espera), chave recusada ou vencida, Riot fora do ar e resposta
  parcial, cada um com texto próprio.
- **Dependência nova:** só `httpdate`, que o `hyper` exige no modo servidor. O `hyper` o Tauri já trazia. Nenhuma vai no app.

## Steps

1. **Base sem Riot:** crate, métricas, cache, `gateway` com a fonte `demo`, página e gráficos.
2. **Adaptador da Riot, desligado:** rotas, limites e erros, testados contra um servidor falso local. Nenhuma chamada à Riot.
3. **Ligar com chave pessoal:** só no computador do Henry, depois da lista "Antes de ligar" e de uma aprovação própria.

As etapas 1 e 2 formam o PR. A etapa 3 é configuração, sem código novo.

## Acceptance criteria

- [x] AC1. Um perfil de demonstração mostra ranking, histórico, maestria, KDA, vitórias, farm, itens, runas, evolução e gráficos.
- [x] AC2. Consultar perfis não muda nenhuma linha do banco das contas, e os dois crates não dependem um do outro.
- [x] AC3. Sem `gateway`, os testes de ponta a ponta do simulador passam sem mudança.
- [x] AC4. As métricas batem com partidas de exemplo calculadas à mão, incluindo zero mortes, remake e lista vazia.
- [x] AC5. O limitador nunca passa do limite contra o servidor falso, e respeita `Retry-After`.
- [x] AC6. Uma chave de teste não aparece em log, erro, resposta, pacote da interface nem executável do app.
- [x] AC7. Partida personalizada, de Arena ou de fila desconhecida nunca aparece, e nenhum outro jogador tem nome na resposta.
- [x] AC8. "Apagar este perfil" remove tudo que é dele do cache.
- [x] AC9. A página funciona por teclado, com movimento reduzido e em 1024×640.
- [ ] AC10. Consulta real conferida com a chave pessoal (etapa 3).

## Out of scope

Servidor público e chave de produção, RSO, LCU, partida ao vivo, dados durante o jogo, comparação com a média de outros jogadores,
recomendações, partidas personalizadas, Arena e TFT.

## Implementation log

- A fonte `demo` responde no formato da Riot. Assim, redução, cache e métricas são os mesmos nas duas fontes; só o transporte muda.
- A demonstração só conhece três perfis inventados. Um Riot ID qualquer responde "não existe": números falsos sob o nome de alguém
  real enganariam.
- Runas aparecem por nome, sem imagem. O ícone de invocador não é mostrado.
- Remakes ficam fora de todas as métricas, não só da taxa de vitória.
- O selo "Demonstração" do simulador e o perfil da conta não aparecem na página, para não ficarem ao lado de um ranking real.
- Os campos de compra da linha do tempo (`itemId`, `beforeId`) não estão na referência oficial. O código os lê se existirem; conferir
  na etapa 3.

## Validation evidence

Em 2026-12-26, sem nenhuma chamada à Riot:

- AC1, AC9: ponta a ponta "análise de um perfil de demonstração, separada da conta", com teclado e 1024×640. O movimento reduzido usa a
  regra geral do app: a página não tem animação própria.
- AC2: `the_simulation_and_the_analytics_do_not_depend_on_each_other`, e o teste acima compara a carteira antes e depois.
- AC3: os testes do simulador não usam o `gateway`; "análise explica perfil inexistente, limite e serviço parado" abre um grupo com ele
  inacessível.
- AC4: `stats.rs`. AC5: `the_server_limit_is_never_exceeded` e `a_429_stops_everything_until_the_time_given`.
- AC6: `failures_have_their_own_text_and_never_the_key`, e busca no executável e no pacote da interface.
- AC7: `hidden_queues_and_other_names_never_leave_the_gateway`. AC8: `forgetting_and_time_erase_everything_of_the_profile`.
- Executável Linux de release: consulta feita com o `gateway` de demonstração e tela sem ele conferidas. No Windows, falta testar.
- AC10: não feito.

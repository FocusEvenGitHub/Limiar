# Riot API: permissões e requisitos

Pré-requisito da [spec 015](../specs/015-limiar-analytics.md). Lido em 2026-12-26 nas páginas oficiais. Reler antes de ligar a
integração: a Riot muda as regras e cobra que o desenvolvedor acompanhe.

Fontes: [políticas gerais](https://developer.riotgames.com/policies/general), [portal](https://developer.riotgames.com/docs/portal),
[Docs LoL](https://developer.riotgames.com/docs/lol), [termos da API](https://developer.riotgames.com/terms),
[perguntas frequentes](https://developer.riotgames.com/docs/faqs) e a referência de cada API em
[developer.riotgames.com/apis](https://developer.riotgames.com/apis).

## Qual chave permite o quê

| Chave | Para quê | Limite por região | Serve ao Limiar? |
|---|---|---|---|
| Desenvolvimento | Testar e fazer protótipo; expira a cada 24 h | Ver a nota abaixo | Só para desenvolver |
| Pessoal | O próprio desenvolvedor ou uma comunidade pequena e privada; exige registrar o produto | 20 por segundo e 100 a cada 2 minutos | Sim, no computador do Henry |
| Produção | Produto aberto ao público | 500 a cada 10 s e 30.000 a cada 10 min | Obrigatória para distribuir |

- "You may not run your application for public consumption using a personal key", nem em alfa ou beta abertos.
- **Conflito entre as fontes:** os termos limitam a chave de desenvolvimento a 10 chamadas a cada 10 s; o portal não repete esse
  número. O Limiar começa pelo menor e passa a seguir os cabeçalhos de limite da resposta.

## Regras que moldam o módulo

| Regra | Efeito no Limiar |
|---|---|
| A chave não pode estar no código nem no binário, e não pode ser cedida a terceiros | Só o serviço `gateway` a conhece, por variável de ambiente |
| Partidas personalizadas de um jogador só aparecem com consentimento dele | Fora do histórico |
| Proibido mostrar taxa de vitória de aprimoramentos ou itens do modo Arena | Arena e modos com aprimoramentos ficam fora |
| Proibido calcular MMR, ELO ou outra alternativa ao ranking oficial | Só elo, pontos, vitórias e derrotas oficiais; nenhuma nota própria |
| Proibido identificar ou analisar quem o jogo esconde | Os outros nove jogadores aparecem só como campeões, sem nome nem ligação |
| Proibido ditar decisões | Mostra o que o jogador usou, nunca "a melhor build" |
| Proibido ser intermediário de dados para outra empresa | O `gateway` atende só o Limiar |
| Pedidos de exclusão de dados pessoais são repassados aos desenvolvedores | Cache com prazo e comando para apagar um perfil |
| Aviso legal visível | Em Ajustes, completo; na Análise, o resumo do rodapé e a origem dos dados |
| Todo produto que atende jogadores deve ser registrado, e recursos novos também | Tarefa do Henry, abaixo |

## Pontos em aberto, que só a Riot responde

1. **Consultar qualquer perfil.** Os usos aprovados citam "Showing (self) player stats", ver o próprio histórico e estatísticas
   agregadas "(no specific players)". Buscar outra pessoa pelo Riot ID não está na lista de aprovados nem na de recusados. OP.GG e
   Porofessor fazem isso, mas não sabemos em que condições. O registro precisa descrever esse uso com todas as letras.
2. **Semelhança.** "Products cannot closely resemble Riot's games or products in style or function." O Limiar é um conceito de
   cliente de LoL, e isso pode levar à recusa do produto inteiro. Os termos proíbem esconder funções no registro. Se houver recusa,
   a saída provável é a Análise como produto separado.

## Dados disponíveis

| Análise | API | Observação |
|---|---|---|
| Riot ID → PUUID | account-v1 `by-riot-id` | Rota regional |
| Nível e ícone | summoner-v4 `by-puuid` | Rota do servidor |
| Ranking atual | league-v4 `entries/by-puuid` | Só o momento atual; não há histórico |
| Maestria | champion-mastery-v4 `by-puuid` | Rota do servidor |
| Histórico, KDA, farm, itens, runas | match-v5 `by-puuid/ids` e `matches/{id}` | Uma chamada por partida, rota regional |
| Gráficos por minuto e ordem de compra | match-v5 `matches/{id}/timeline` | Só ao abrir a partida |
| Nomes e imagens de itens e runas | Data Dragon | Sem chave, não conta no limite |

Um perfil novo com 20 partidas custa 22 chamadas regionais e 3 no servidor. Com a chave pessoal, cabem cerca de **quatro perfis
novos a cada dois minutos** por região. O cache existe por isso.

## Antes de ligar

- [ ] Henry entra no portal com a própria conta e registra o produto como pessoal, descrevendo a busca por Riot ID, o `gateway` e o
      simulador. O Limiar não participa desse login.
- [ ] Riot aprova a chave pessoal. A chave de desenvolvimento, de 24 h, serve só aos testes durante a espera.
- [ ] Henry grava a chave no próprio computador, fora do repositório.
- [ ] As regras acima foram relidas, e a verificação de segredo no executável passou.

### Como ligar

Só depois da lista acima. O `gateway` roda no mesmo computador que o app:

```bash
docker compose exec dev cargo build --release -p limiar-analytics --bin gateway
LIMIAR_SOURCE=riot LIMIAR_ANALYTICS_DIR=~/.local/share/limiar-analytics ./target/release/gateway
```

A chave vai na variável `RIOT_API_KEY`, definida fora do repositório e do histórico do terminal. O serviço nunca a mostra. Para voltar
à demonstração, basta abri-lo sem `LIMIAR_SOURCE`.

Para distribuir com dados reais, faltariam ainda: chave de produção, domínio próprio verificado com página do produto, termos de
uso e política de privacidade (o GitHub não é aceito), e um servidor público. Isso é outra spec.

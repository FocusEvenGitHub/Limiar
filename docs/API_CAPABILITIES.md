# Matriz de viabilidade das integrações

Pesquisa feita em 2026-12-25. Reconferir antes de habilitar qualquer integração real.

## O que as fontes oficiais dizem

| Tema | Regra ou fato | Fonte |
|---|---|---|
| Semelhança | "Products cannot closely resemble Riot's games or products in style or function." | [Docs LoL](https://developer.riotgames.com/docs/lol) |
| Registro | Todo produto que atenda jogadores deve ser registrado, mesmo sem usar APIs documentadas. | [Docs LoL](https://developer.riotgames.com/docs/lol) |
| League Client API (LCU) | "Not officially supported for use with third party applications"; sem garantia de documentação, disponibilidade ou aviso de mudança. A Riot quer saber quais endpoints são usados e como. | [Docs LoL](https://developer.riotgames.com/docs/lol#league-client) |
| Endpoints da LCU | Em 2019, só os de uma "approved list" eram permitidos. O link para a lista hoje leva aos docs gerais, **sem lista**. Situação atual: indefinida. | [DevRel, jan/2019](https://www.riotgames.com/en/DevRel/changes-to-the-lcu-api-policy) |
| Decisões do jogador | Proibido remover ou ditar decisões e identificar jogadores ocultos pelo jogo. | [Docs LoL](https://developer.riotgames.com/docs/lol) |
| Automação | "Taking actions on your behalf (botting or scripting)" é exemplo de vantagem indevida. | [Suporte](https://support.riotgames.com/en-us/riot/events/third-party-applications) |
| MMR/ELO | Proibido criar alternativas ao ranking oficial. | [Docs LoL](https://developer.riotgames.com/docs/lol) |
| Memória do jogo | Bloqueada para apps desconhecidos desde 2026-10-06. A página não diz se a LCU é afetada. | [Suporte](https://support.riotgames.com/en-us/riot/performance/game-memory-access-removed-for-third-party-apps) |
| Chave de API | Não pode estar no código nem no binário distribuído. | [Docs LoL](https://developer.riotgames.com/docs/lol) |
| RSO | Só com chave de produção. | [Docs LoL](https://developer.riotgames.com/docs/lol) |
| Data Dragon | Dados e imagens estáticos podem ser usados por terceiros, com o aviso legal visível. | [Docs LoL](https://developer.riotgames.com/docs/lol) |

Não encontramos regra que cite nominalmente clientes alternativos, lobby, fila, aceite, chat ou espólios.
Ausência de regra **não** é autorização.

## Matriz

Viabilidade: **Oficial** (API suportada), **Só LCU** (tecnicamente conhecida, sem suporte e sem autorização confirmada),
**Vedada** (contraria regra ou decisão do projeto).

| Funcionalidade | Caminho real | Viabilidade | Risco | v0.1 |
|---|---|---|---|---|
| Detectar o cliente oficial | Lockfile + LCU | Só LCU | Médio | Simulada |
| Perfil e ranking | Riot API (com backend próprio para a chave) ou LCU | Oficial | Baixo | Simulada |
| Histórico de partidas | Riot API (match) ou LCU | Oficial | Baixo | Simulada, gravada em SQLite |
| Amigos, presença e chat | LCU | Só LCU | Alto (privacidade) | Simulada |
| Lobby e grupo | LCU | Só LCU | Alto (função do cliente oficial) | Simulada |
| Seleção de modo | LCU | Só LCU | Alto | Simulada |
| Fila | LCU | Só LCU | Alto | Simulada |
| Aceite manual | LCU | Só LCU | Alto | Simulada |
| Aceite automático | — | Vedada | — | Não existe |
| Campeões, bans, runas e feitiços | LCU | Só LCU | Alto (competitivo) | Simulada |
| Escolha ou ban automáticos | — | Vedada | — | Não existe |
| Coleção de campeões e skins | Catálogo no Data Dragon; posse só na LCU | Só LCU | Médio | Catálogo real, posse simulada |
| Espólios | LCU | Só LCU | Muito alto (itens com valor) | Somente leitura, simulada |
| Pré-partida | LCU | Só LCU | Médio | Simulada |
| Dados durante a partida | Live Client Data API (local) | Oficial, com restrições de integridade | Médio | Simulada |
| Pós-partida | Riot API (match) ou LCU | Oficial | Baixo | Simulada |
| Loja e saldos (Essência Azul e RP) | Nenhuma API oficial encontrada | Só simulada; compra real vedada | Muito alto (dinheiro) | Não existe |
| Entrar com a conta Riot | RSO, com backend próprio | Oficial, só com chave de produção | Médio | Não existe |
| Clash | Riot API (clash), leitura; inscrição só na LCU | Oficial para leitura | Médio | Somente leitura, simulada |
| Notificações locais | Sistema operacional | Oficial | Baixo | Alerta na barra de tarefas |

A coluna "Só LCU" vem do conhecimento geral da comunidade sobre a LCU, não de documentação da Riot. Nenhum endpoint foi testado.

## Loja e conta

Conferido em 2026-12-26 nos [Docs LoL](https://developer.riotgames.com/docs/lol) e nas
[políticas gerais](https://developer.riotgames.com/policies/general).

- **Loja:** não encontramos API de compra nem de saldo de RP ou Essência Azul. Parte da página dos Docs LoL foi lida só em
  resumo. A loja do Limiar pode existir como demonstração; a compra real fica no cliente da Riot.
- **Conta:** o caminho oficial é o RSO. O jogador é levado a `auth.riotgames.com`, entra lá e volta ao aplicativo com uma
  autorização, sem que o Limiar veja a senha. "This access is only available to developers with Production Level API Keys."
- **Chave de produção:** a Riot a descreve como "meant for larger-size, professional projects" e avalia o produto antes.
  Um projeto de uso pessoal provavelmente não a obtém.
- **O que o RSO entrega:** identifica quem entrou. Não encontramos indicação de que permita comprar, entrar na fila ou abrir o jogo.
- **Tela de login própria:** vedada pelo projeto, que não coleta credenciais da Riot.

## Portões para sair da simulação

O projeto é de uso pessoal (decisão de 2026-12-26).

1. Apresentar as limitações ao Henry e obter aprovação por integração.
2. Começar por leitura; ações vêm depois e sempre partem de um clique do jogador.
3. **Antes de distribuir a qualquer outra pessoa:** registrar o produto no Developer Portal, descrever os endpoints e
   perguntar expressamente sobre a regra de semelhança "in style or function".

Uso pessoal reduz a exposição, mas não é uma isenção: não encontramos exceção para ele nas regras da LCU, e o risco
para a conta é de quem usa. Em caso de dúvida, consultar a Riot antes de habilitar ações.

## Proposta para a v0.3: leitura local

**Estado: adiada pelo Henry em 2026-12-26 ("ainda não"). Nada implementado.**

O cliente oficial aberto grava um arquivo local (lockfile) com porta e senha temporária. O app leria esse arquivo e faria
consultas em `127.0.0.1`. Primeira etapa, só leitura: conexão, fase da partida, nome do invocador e ranking.

Limitações:

- **O cliente oficial precisa continuar aberto.** O Limiar seria outra tela para ele, não um substituto.
- **A senha do lockfile dá acesso à sessão da conta.** Ficaria só na memória do Rust, sem log e sem chegar à interface.
- **Sem suporte da Riot.** Endpoints podem mudar em qualquer atualização; a versão desconhecida bloquearia o recurso.
- **Risco para a conta.** Não encontramos autorização nem exceção para uso pessoal. Não é possível garantir ausência de punição.
- **Só dá para testar no Windows**, com o jogo instalado. O computador de desenvolvimento é Linux.
- **Sem numeração de eventos garantida.** A perda de um evento só seria corrigida na próxima mudança ou reconexão.

Ficaria de fora: qualquer escrita (lobby, fila, aceite, seleção, chat) e qualquer dado de jogadores ocultos.

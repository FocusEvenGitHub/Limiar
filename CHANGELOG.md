# Changelog

## v1.2 (em andamento) — polimento visual e movimento (spec 020)

- **Honra na faixa:** clique no colega e escolha a medalha. O selo entra com animação de confirmação.
- Seletores visuais no lugar das listas: funções, nível dos adversários, lugares da personalizada, runas, feitiços, modo e animações.
- Ícones próprios para modos, níveis, honras e conta.
- **Análise** virou seção do Perfil, com a arte do campeão de maior maestria e partidas em faixas. O campo de busca, que a folha de
  estilos da seleção escondia, voltou a aparecer.
- Transições entre páginas, painéis que abrem e recolhem, e passagem contínua entre seleção, carregamento e resultado.
- Retorno animado em compra, escolha de campeão, recompensa e honra.
- Com movimento reduzido nada se anima: a barra de tempo anda uma vez por segundo.

## v1.2 (em andamento) — seleção e emotes (spec 019)

- Filtro por função na seleção, somado ao de classe e à busca, com atalho para limpar tudo. Enter pré-seleciona o primeiro.
- O campeão que um colega pretende mostra o avatar dele na grade.
- Seis emotes próprios na conversa da equipe e entre amigos. Na seleção, aparecem também sobre a faixa de quem enviou.

## v1.2 (em andamento) — pós-jogo, honra e estatísticas (spec 018)

- MVP e melhor da derrota, calculados com os números do placar. Valem também para partidas antigas.
- Aba **Estatísticas** no resultado: dano, ouro, tropas e participação, jogador a jogador.
- **Honra:** um reconhecimento por partida a um colega de time. Aparece no perfil de quem recebe e não rende nada.
- Pedido de amizade direto do placar.
- Perfil com aproveitamento, KDA, médias por minuto e campeões mais usados, conforme o modo.

## v1.2 (em andamento) — treino, simulados e personalizadas (spec 017)

- **Treino:** um contra um, com todos os campeões liberados. Não rende nada e não entra no histórico.
- **Contra simulados:** grupo de até cinco contra adversários fáceis, médios ou difíceis. Rende metade.
- **Personalizada:** dez lugares, simulados à escolha, banimentos opcionais e amigos em times opostos. Não rende recompensa.
- Os três começam direto, sem fila nem aceite.

## v1.2 (em andamento) — acabamento visual (spec 016)

- Home com três cenas originais do Limiar. O card escolhido leva a cena ao fundo da tela, e o visual escolhido na Coleção continua valendo.
- Carregamento em tela cheia, no vale entre os dois lados. As folhas fecham ao sair da seleção e abrem na cena.
- Símbolo próprio para cada página de runas, emblema com a classe do campeão e elmo nos banimentos vazios.
- A partida encontrada chega como um anel de luz que sai do botão. A troca de fundo é cruzada.
- A busca da seleção é um ícone que abre o campo. A demonstração passou para Ajustes.

## v1.1 (em andamento) — Limiar Analytics (spec 015)

- Página **Análise**: perfil por Riot ID e servidor, com ranking, histórico, maestria, KDA, vitórias, farm, itens, runas, evolução e
  gráficos de cada partida.
- Serviço local `gateway`, em Rust, com cache, limites da Riot e métricas. Por enquanto, só perfis inventados.
- Adaptador da Riot API pronto e desligado, testado contra um servidor falso.
- Nada da Análise toca contas, saldos ou ranking da simulação.

## v1.0 (em andamento) — licença e Rito Gomes (spec 014)

- Código sob a licença Apache-2.0. O `NOTICE` separa o que é da Riot Games e credita a Studio Fifty pela inspiração.
- Licenças de fontes e bibliotecas reunidas em `licenses/`, que vai junto com o instalador.
- "Rito Gomes", estúdio fictício com símbolo próprio, assina a temporada e a copa da demonstração, sempre com o aviso de que não
  existe nem tem vínculo com a Riot Games.

## v0.7 — estabilidade (spec 013)

- Abrir o Limiar pela segunda vez mostra um aviso, em vez de fechar em silêncio.
- O painel do grupo sai da frente ao abrir uma página.
- `scripts/measure.sh` cria uma conta temporária e mede a Home, com a memória de cada processo.

## v0.7 — resultado, ranking e histórico (spec 012)

- Os números da partida saem de uma semente gravada e batem entre os times: abates de um são as mortes do outro.
- Resultado, recompensas e ranking de todas as contas da partida são gravados juntos, ou nenhum é.
- Ranking próprio para solo/duo e flexível, de Bronze IV a Diamante I: +20 por vitória, −15 por derrota.
- Histórico com filtro por modo e placar completo de cada partida.
- Sai o elo fictício fixo e a etiqueta "#DEMO" do perfil.

## v0.6 — grupo, fila e seleção entre contas (specs 010 e 011)

- Convite de grupo para amigos online, válido por 30 segundos, com direito de recusar. O grupo tem líder, e cada um define as
  próprias funções.
- Fila comum: grupos do mesmo modo caem na mesma partida. Após 8 segundos, participantes "Simulado" completam os lugares.
- Aceite individual, com a contagem de quem já aceitou. Se alguém recusa ou some, só o grupo dessa pessoa sai da fila.
- Banimentos e seleção compartilhados. Banimento oculto e intenção de escolha nunca chegam ao adversário.
- Cada conta só escolhe campeões e visuais da própria mochila.
- A intenção de escolha dos aliados aparece no time; a conversa da equipe mostra quem escreveu.
- Carregamento com runas e feitiços dos dez jogadores, o que conclui a spec 004.
- Uma partida tem um só resultado, visto por cada conta a partir do próprio time.
- Nomes que começam com "Simulado" são reservados. Sai a mensagem automática "Boa sorte, time!".

## v0.5 — amigos, presença e conversas (spec 009)

- Pedido de amizade pelo nome da conta, com aceitar, recusar, cancelar e desfazer.
- Presença real: online, em um grupo, em partida ou offline, conforme a janela da outra conta.
- Conversa entre duas janelas na hora; para quem está offline, a mensagem espera e aparece como não lida.
- As conversas entre amigos passam a ser gravadas neste computador (200 mensagens cada), sem criptografia. A da equipe, não.
- Saem os seis amigos fictícios. Convidar para o grupo volta na spec 010, com a pessoa convidada podendo recusar.

## v0.4 — nível, carteira, loja e mochila (specs 007 e 008)

- Cada partida simulada rende IP e experiência; cada nível alcançado rende RP. O resultado mostra os ganhos.
- Carteira por conta, com extrato no perfil. O saldo é a soma dos lançamentos, e nada é gravado pela metade.
- Loja com todos os campeões que faltam e os visuais dos que a conta tem, com busca. As compras ficam guardadas.
- Coleção dividida entre "Minha mochila" e "Todos". Toda conta começa com 20 campeões, 1.500 IP e 1.000 RP.
- Aviso na tela quando o banco local não abre e nada será guardado.
- Saem os espólios fictícios e a Essência Azul, que virou IP. Moedas continuam sem valor real.

## v0.3 — contas locais (spec 006)

- Criar conta, entrar, sair, trocar e excluir, com nome e senha só do Limiar. A senha é guardada como hash Argon2id.
- "Abrir outra conta" abre outra janela: duas contas ao mesmo tempo, cada uma com seus ajustes, histórico, grupo e loja.
- A primeira conta criada recebe o histórico e os ajustes que já existiam no computador.
- Cinco senhas erradas seguidas bloqueiam o nome por 30 segundos.
- Uma segunda abertura do aplicativo é recusada.
- Dependência nova: `argon2`.

## v0.3 — base independente (spec 005)

- O fim do carregamento leva direto ao resultado: saem a fase, a tela e o botão de partida em andamento.
- A barra cobre a tela ao fim do carregamento e recua no resultado. A duração aparece como simulada.
- Saem o encaixe para o cliente da Riot (`LeagueProvider`, feature `league`) e a lista de recursos dos Ajustes.
- A porta dos testes de ponta a ponta é configurável por `E2E_PORT`.

## v0.2 — interface mais fiel à referência (spec 004)

- Barra reta e estreita, com o botão Jogar em losango, vagas do grupo, tempo de fila e saldos fictícios.
- Home com cards de novidades; perfil com avatar, status e nível; amigos e conversa visíveis juntos.
- Aceite em faixa horizontal, seleção com arte central e carrossel de visuais, carregamento com porcentagem e dica.
- Resultado com faixa de título e destaque dentro da faixa do jogador; páginas com as mesmas molduras.
- Avatares próprios e títulos em Cinzel (OFL), no lugar da Bricolage Grotesque.
- `measure.sh` não deixa mais processos `dbus-daemon` para trás.

## v0.2 — loja (spec 003)

- Loja de demonstração: campeões e visuais com saldos e preços fictícios de Essência Azul e RP.
- Itens obtidos aparecem na Coleção até o app ser fechado.
- Aviso legal legível sobre as páginas com rolagem.

## v0.2 — em andamento (spec 002)

- Interface refeita a partir da referência: a barra lateral avança da Home até a partida.
- Modo, grupo, fila e aceite na própria barra; dá para navegar enquanto procura partida.
- Faixas com arte para os jogadores, banimentos dos dois times e conversa da equipe.
- Resultado com um destaque por aliado e placar completo em aba separada.
- Home com novidades (fictícias) no lugar de campeões; o fundo é escolhido na Coleção.
- Barra só com ícones próprios e dica com o nome.
- CI no GitHub, com o app executado em Windows.
- Testes de ponta a ponta em portas próprias, sem disputar com o app aberto.
- Script de medição para Windows (`scripts/measure.ps1`).
- Proposta de leitura local, com limitações, adiada.

## v0.1 — não lançada

- Ciclo completo simulado, da Home ao resultado, com aceite, ban e escolha sempre manuais.
- Recuperação de quedas, eventos fora de ordem, duplicados ou desconhecidos e versão incompatível.
- Painel "Demonstração" para provocar essas falhas.
- Perfil, coleção, espólios e Clash com dados fictícios; catálogo real de campeões do Data Dragon.
- Amigos, convites e chat simulados.
- Configurações e histórico em SQLite; cache de imagens limitado a 150 MB.
- Fullscreen, movimento reduzido e arte própria quando não há rede.

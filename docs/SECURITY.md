# Segurança e conformidade

## O que o app faz hoje

- Não lê o lockfile, não abre conexão com o cliente da Riot e não pede a conta da Riot.
- Rede: `https://ddragon.leagueoflegends.com`, por GET, a partir do Rust, e o serviço da Análise em `127.0.0.1:1422`. O tipo e o nome da imagem são validados
  antes de formar a URL.
- Disco: contas (nome e hash da senha), configurações, partidas simuladas, extrato de moedas fictícias, itens e cache de imagens, nas pastas de dados e cache do usuário. Conversas entre amigos, sem criptografia; a da equipe, só em memória.
- WebView: CSP restrita, sem scripts externos; a única permissão do Tauri concedida é a de eventos.
- `unsafe` proibido em todo o workspace.

## Limiar Analytics

- A chave da Riot existe só na memória do `gateway`, lida de `RIOT_API_KEY`. O tipo que a guarda não tem `Debug`, o cabeçalho é
  marcado como sensível, redirecionamentos são recusados e os erros nunca levam o texto original.
- O aplicativo distribuído não contém o `gateway`, o endereço da Riot API nem a chave.
- O `gateway` só escuta em endereço local. Exige um cabeçalho próprio e recusa `Host` e `Origin` de fora, o que impede um site de
  usá-lo. Outro programa do mesmo usuário consegue: ele não tem senha.
- O cache guarda Riot ID, PUUID e partidas reduzidas do perfil consultado, sem criptografia. Dos outros jogadores, só campeão e placar.
  Some ao apagar o perfil ou após 30 dias sem consulta.
- Consultar um perfil não prova identidade e não se liga à conta local.

## Proibido no projeto

Leitura de memória, injeção, alteração de arquivos ou processos do jogo, contorno do Vanguard, coleta de credenciais,
automação de aceite, ban ou escolha, estimativa de MMR e identificação de jogadores ocultos.

O tempo esgotado na seleção **não** confirma o campeão pré-selecionado. Há teste para isso
(`timeouts_never_decide_for_the_player`).

## Contas locais

- A senha é só do Limiar. O banco guarda o hash Argon2id com sal próprio, nos parâmetros padrão da biblioteca (19 MiB, 2 passagens).
- O tipo `Password` não mostra o conteúdo no `Debug`. Há teste que procura a senha no banco, no `Request`, nos erros e no `View`.
- Nome inexistente e senha errada têm a mesma resposta e o mesmo cálculo de hash. Cinco erros seguidos bloqueiam o nome por
  30 segundos; a contagem é feita antes da conferência e vive na memória, então reabrir o app a zera.
- O cadastro ainda revela se um nome existe ("já está em uso"): é inevitável com nomes únicos.
- Nenhum campo pede e-mail, Riot ID ou senha da Riot, e o formulário diz para não usá-la.
- Excluir a conta pede a senha e apaga as linhas dela em cascata.

## Exigências para as próximas specs (007 a 012, ainda não implementadas)

- Toda regra é conferida no Rust: posse, preço, saldo, liderança do grupo e vez de escolher. A interface não é confiável.
- Cada sessão recebe só o que a sua conta pode ver. Intenção de escolha e banimento oculto não saem para o adversário.
- Dinheiro fictício tem o mesmo cuidado de dinheiro: transação única, extrato e repetição sem efeito.
- Toda tabela nova com dono usa `account_id … ON DELETE CASCADE`; o teste de exclusão a encontra sozinho.
- **Chat:** a conversa entre amigos é gravada sem criptografia, até 200 mensagens, e a tela informa isso. Quem tem acesso ao
  arquivo do banco consegue lê-la. Desfazer a amizade ou excluir uma das contas apaga a conversa. A da equipe nunca vai ao disco.

## Limitações conhecidas

- O executável não é assinado; o Windows SmartScreen deve alertar.
- `cargo audit` e `npm audit` ainda não fazem parte da rotina.
- O banco local não é criptografado: quem acessa os arquivos do usuário do sistema consegue lê-lo.

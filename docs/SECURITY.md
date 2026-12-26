# Segurança e conformidade

## O que o app faz hoje

- Não lê o lockfile, não abre conexão com o cliente da Riot e não pede login.
- Rede: apenas `https://ddragon.leagueoflegends.com`, por GET, a partir do Rust. O tipo e o nome da imagem são validados
  antes de formar a URL.
- Disco: configurações, partidas simuladas e cache de imagens, nas pastas de dados e cache do usuário. Chat só em memória.
- WebView: CSP restrita, sem scripts externos; a única permissão do Tauri concedida é a de eventos.
- `unsafe` proibido em todo o workspace.

## Proibido no projeto

Leitura de memória, injeção, alteração de arquivos ou processos do jogo, contorno do Vanguard, coleta de credenciais,
automação de aceite, ban ou escolha, estimativa de MMR e identificação de jogadores ocultos.

O tempo esgotado na seleção **não** confirma o campeão pré-selecionado. Há teste para isso
(`timeouts_never_decide_for_the_player`).

## Exigências para as contas locais (specs 006 a 012, ainda não implementadas)

- Senha só do Limiar, guardada como hash Argon2id com sal; nunca em log, erro, evento ou `View`. Nenhum campo pede e-mail, Riot ID ou
  senha da Riot.
- Toda regra é conferida no Rust: posse, preço, saldo, liderança do grupo e vez de escolher. A interface não é confiável.
- Cada sessão recebe só o que a sua conta pode ver. Intenção de escolha e banimento oculto não saem para o adversário.
- Dinheiro fictício tem o mesmo cuidado de dinheiro: transação única, extrato e repetição sem efeito.
- Excluir a conta apaga os dados dela.
- **Chat:** hoje fica só em memória. A spec 009 propõe gravar a conversa entre amigos; a regra muda apenas se for aprovada.

A feature `league` ainda existe e só responde "não autorizado". A spec 005 a remove.

## Limitações conhecidas

- O executável não é assinado; o Windows SmartScreen deve alertar.
- `cargo audit` e `npm audit` ainda não fazem parte da rotina.
- O banco local não é criptografado: quem acessa os arquivos do usuário do sistema consegue lê-lo.

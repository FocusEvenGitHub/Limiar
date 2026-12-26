# Segurança e conformidade

## O que o app faz na v0.1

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

## Exigências para uma integração real

- Token da sessão só em memória, em um tipo cujo `Debug` não o revele, e nunca enviado à interface.
- Conexão restrita a 127.0.0.1, com validação do certificado raiz publicado pela Riot.
- Uma feature flag por recurso, desligada por padrão, e lista fechada de endpoints.
- Chave da Riot API somente em backend próprio.

A feature `league` já existe, mas o `LeagueProvider` só responde "não autorizado".

## Limitações conhecidas

- O executável não é assinado; o Windows SmartScreen deve alertar.
- `cargo audit` e `npm audit` ainda não fazem parte da rotina.

# Limiar

Projeto educacional e de portfólio, **não oficial**: transforma o [conceito de redesign do cliente de League of Legends](https://www.youtube.com/watch?v=ujFNxy8Wc2o)
do Studio Fifty em um aplicativo desktop funcional, com Rust, Tauri 2 e React. "Limiar" é um nome provisório.

O Limiar é independente: não usa servidores da Riot, não abre o League of Legends, não pede a conta da Riot e não envolve
dinheiro real. A única rede usada é o Data Dragon, para imagens de campeões.

**Hoje:** contas locais com senha própria, uma janela por conta. As contas do mesmo computador viram amigas, conversam, formam
grupo e jogam a mesma partida, do convite ao resultado; participantes simulados completam os lugares. Também há treino, partidas contra simulados e personalizadas. Jogar rende experiência,
moedas fictícias e pontos de ranking, e as moedas compram campeões e visuais. Não há gameplay: o carregamento leva ao resultado.
**A caminho:** testes em um PC com Windows. A ordem está no [roadmap](ROADMAP.md).

## Demonstração com duas contas

1. Crie uma conta e, em Ajustes, escolha "Abrir outra conta". Crie a segunda na janela nova.
2. Em Amigos, peça amizade pelo nome; aceite na outra janela e troque mensagens.
3. Em uma delas, Jogar → Escolha alternada → convide pela lista de amigos. A outra tem 30 segundos para entrar.
4. Procure partida e aceite nas duas janelas. Bana, escolha e veja o mesmo resultado nas duas.
5. Gaste os ganhos na Loja e confira nível, ranking, histórico e extrato no Perfil.

## Telas

| Home, amigos e conversa | Grupo |
|---|---|
| ![Home com novidades, lista de amigos e conversa aberta](docs/screenshots/home.jpg) | ![Painel do grupo ao lado da barra](docs/screenshots/grupo.jpg) |
| **Seleção de campeões** | **Resultado** |
| ![Seleção com os dois times, visuais e feitiços](docs/screenshots/selecao.jpg) | ![Resultado com as faixas do time e as medalhas de honra](docs/screenshots/resultado.jpg) |
| **Loja** | **Coleção** |
| ![Loja com saldos e preços fictícios](docs/screenshots/loja.jpg) | ![Coleção de campeões](docs/screenshots/colecao.jpg) |
| **Entrada** | **Perfil e extrato** |
| ![Tela de entrada com nome e senha do Limiar](docs/screenshots/entrada.jpg) | ![Perfil com nível, histórico e extrato](docs/screenshots/perfil.jpg) |
| **Análise, com perfil inventado** | **Carregamento** |
| ![Página de análise com ranking, evolução, campeões e itens](docs/screenshots/analise.jpg) | ![Carregamento no vale, com os dois times](docs/screenshots/carregamento.jpg) |
| **Partida personalizada** | **Estatísticas da partida** |
| ![Dez lugares, com simulados e níveis à escolha](docs/screenshots/personalizada.jpg) | ![Ouro de cada jogador, em barras, nos dois times](docs/screenshots/estatisticas.jpg) |

### Em movimento

| Da seleção ao resultado | Honra |
|---|---|
| ![As folhas se fecham, abrem no vale e recuam no resultado](docs/motion/partida.webp) | ![Clique na faixa, escolha da medalha e selo](docs/motion/honra.webp) |
| **Entre páginas** | **Painéis e seletores** |
| ![Troca entre Home, Loja, Perfil e Análise](docs/motion/paginas.webp) | ![Painel de modos, grupo e nível dos adversários](docs/motion/paineis.webp) |

Dados, saldos e jogadores são fictícios. As artes de campeões são da Riot Games, obtidas pelo Data Dragon. As cenas da Home e do
carregamento são originais do Limiar: código em `scripts/scenes.glsl`, renderizado por `scripts/scenes.sh`.

## Rodar

Só é preciso Docker. Na raiz do projeto:

```bash
docker compose up -d --build dev
docker compose exec dev npm install
```

**No navegador, com o núcleo Rust real** (um comando por terminal; abra http://127.0.0.1:1420):

```bash
docker compose exec -e LIMIAR_BRIDGE=0.0.0.0:1421 dev cargo run -p limiar-client --features bridge --bin bridge
docker compose exec dev npm run dev
```

Abas com o mesmo endereço são janelas do mesmo mundo; `?world=outro` cria um separado. Os dados duram até a ponte parar.

**Limiar Analytics** (opcional; sem ele, só a aba Análise, no Perfil, fica indisponível):

```bash
docker compose exec dev cargo run -p limiar-analytics --bin gateway
```

Mostra perfis inventados. Para o aplicativo desktop, rode `./target/debug/gateway` fora do container. Dados reais exigem uma chave da
Riot e os passos de [RIOT_API.md](docs/RIOT_API.md); o app distribuído não os inclui.

**Aplicativo desktop:**

```bash
docker compose exec dev npx tauri build --no-bundle
./target/release/limiar
```

**Windows** (compilação cruzada; o CI também compila e abre o app em um Windows virtual, mas falta testar em um PC real):

```bash
docker compose exec dev npx tauri build --target x86_64-pc-windows-gnu --bundles nsis
```

O instalador, sem assinatura, sai em `target/x86_64-pc-windows-gnu/release/bundle/nsis/`.

**Demonstração**, em Ajustes, provoca quedas e eventos defeituosos.

## Testes

```bash
docker compose exec dev cargo test --features bridge     # núcleo
docker compose exec dev cargo test -p limiar-analytics   # análise, contra uma Riot falsa
docker compose exec dev cargo test -p limiar             # desktop (antes: npm run build)
docker compose exec dev npm test                         # interface
docker compose exec dev npm run e2e                      # ponta a ponta, sem rede externa
docker compose exec dev cargo clippy --workspace --all-targets --features limiar-client/bridge
docker compose exec dev scripts/measure.sh               # RAM, CPU e inicialização
```

## Documentos

[Arquitetura](docs/ARCHITECTURE.md) · [Regras da Riot](docs/API_CAPABILITIES.md) · [Riot API](docs/RIOT_API.md) · [Segurança](docs/SECURITY.md) ·
[Performance](docs/PERFORMANCE.md) · [Decisões](docs/adr/) · [Specs](specs/README.md) · [Roadmap](ROADMAP.md) · [Changelog](CHANGELOG.md)

## Rito Gomes

<img src="src/assets/rito-gomes.svg" width="120" alt="Carteira de identidade com uma vela no lugar da foto">

A temporada e a copa da demonstração são "da" Rito Gomes, um estúdio fictício e uma brincadeira com o nome da Riot Games. Ela não
existe e não tem vínculo com a Riot. O símbolo é original: um RG com uma vela de ritual no lugar da foto.

## Créditos e licença

- Conceito visual inspirado no [redesign publicado pela Studio Fifty](https://www.youtube.com/watch?v=ujFNxy8Wc2o), que não participa
  do projeto nem o endossa.
- Código original sob a [Apache-2.0](LICENSE). Ela **não** cobre marcas, personagens, imagens e demais propriedades da Riot Games,
  inclusive as artes nas capturas acima: veja o [NOTICE](NOTICE).
- Fontes e bibliotecas mantêm as próprias licenças, em [licenses/](licenses/).

## Aviso legal

O Limiar é um projeto educacional, independente e não oficial.


Limiar is not endorsed by Riot Games and does not reflect the views or opinions of Riot Games or anyone officially
involved in producing or managing Riot Games properties. Riot Games and all associated properties are trademarks or
registered trademarks of Riot Games, Inc.

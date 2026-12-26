# Limiar

Cliente desktop alternativo e **não oficial** para League of Legends, em Rust, Tauri 2 e React. Projeto de uso pessoal.
"Limiar" é um nome provisório.

> **v0.1: tudo é simulado.** O app não procura, lê nem contata o cliente da Riot. A única rede usada é o
> Data Dragon, para imagens de campeões. O que cada integração real exigiria está em
> [docs/API_CAPABILITIES.md](docs/API_CAPABILITIES.md).

## Telas

| Home, amigos e conversa | Grupo |
|---|---|
| ![Home com novidades, lista de amigos e conversa aberta](docs/screenshots/home.jpg) | ![Painel do grupo ao lado da barra](docs/screenshots/grupo.jpg) |
| **Seleção de campeões** | **Resultado** |
| ![Seleção com os dois times, visuais e feitiços](docs/screenshots/selecao.jpg) | ![Resultado com as faixas do time](docs/screenshots/resultado.jpg) |
| **Loja** | **Coleção** |
| ![Loja com saldos e preços fictícios](docs/screenshots/loja.jpg) | ![Coleção de campeões](docs/screenshots/colecao.jpg) |

Dados, saldos e jogadores são fictícios. As artes de campeões são da Riot Games, obtidas pelo Data Dragon.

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

**Aplicativo desktop:**

```bash
docker compose exec dev npx tauri build --no-bundle
./target/release/limiar
```

**Windows** (compilação cruzada, ainda não testada em uma máquina Windows):

```bash
docker compose exec dev npx tauri build --target x86_64-pc-windows-gnu --bundles nsis
```

O instalador, sem assinatura, sai em `target/x86_64-pc-windows-gnu/release/bundle/nsis/`.

O selo **Demonstração**, no canto superior direito, provoca quedas e eventos defeituosos.

## Testes

```bash
docker compose exec dev cargo test --features bridge     # núcleo
docker compose exec dev cargo test -p limiar             # desktop (antes: npm run build)
docker compose exec dev npm test                         # interface
docker compose exec dev npm run e2e                      # ponta a ponta, sem rede externa
docker compose exec dev cargo clippy --workspace --all-targets --features limiar-client/bridge,limiar/league
docker compose exec dev scripts/measure.sh               # RAM, CPU e inicialização
```

## Documentos

[Arquitetura](docs/ARCHITECTURE.md) · [Viabilidade](docs/API_CAPABILITIES.md) · [Segurança](docs/SECURITY.md) ·
[Performance](docs/PERFORMANCE.md) · [Decisões](docs/adr/) · [Specs](specs/README.md) · [Roadmap](ROADMAP.md) · [Changelog](CHANGELOG.md)

## Aviso legal

Limiar is not endorsed by Riot Games and does not reflect the views or opinions of Riot Games or anyone officially
involved in producing or managing Riot Games properties. Riot Games and all associated properties are trademarks or
registered trademarks of Riot Games, Inc.

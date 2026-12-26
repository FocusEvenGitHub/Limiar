# Limiar v0.1: desenho

Aprovado em 2026-12-25. "Limiar" é um nome provisório.

**Intenção.** Jogar LoL com uma experiência melhor que a do cliente oficial. A v0.1 prova o fluxo, a arquitetura
e a identidade visual com dados simulados, sem tocar no cliente da Riot.

**Fora do escopo.** LCU, Riot API, RSO, automação, loja, TFT, instalador assinado, auto-update.

**Falharia se:** parecesse uma cópia do cliente oficial, escolhesse pelo jogador ou ficasse em estado incoerente após uma queda.

## Abordagens

1. **Estado no Rust, UI só exibe (escolhida).** Uma única verdade; reconexão testável sem janela.
2. Estado no React, Rust como proxy. Menos código no início, mas a ordenação de eventos fica espalhada pela UI.
3. Um crate por módulo. Isolamento maior, sem ganho com um único consumidor.

## Critérios de aceitação

- [x] Percorrer Home → Lobby → Matchmaking → ReadyCheck → ChampionSelect → Loading → InGame → PostGame → Home.
- [x] Aceite, ban e escolha só ocorrem por ação do jogador; tempo esgotado volta ao lobby, sem escolher por ele.
- [x] Evento duplicado ou atrasado é descartado; lacuna ou transição inválida provoca ressincronização por snapshot.
- [x] Queda mantém a última tela, bloqueia ações e volta ao estado correto após reconectar.
- [x] Evento desconhecido é ignorado e contado; protocolo incompatível bloqueia ações com aviso claro.
- [x] Selo de demonstração sempre visível; aviso legal da Riot visível.
- [x] Fullscreen por F11 conferido na janela real (Linux, Openbox), inclusive ao reabrir.
- [x] Modo janela; utilizável em 1024×640 e 2560×1440; movimento reduzido respeitado.
- [x] Histórico e configurações sobrevivem a reinício; histórico e cache de imagens têm limite.
- [x] RAM, CPU e inicialização medidos e registrados.
- [x] Executável Linux abre a janela; o binário Windows compila.
- [ ] Execução validada em uma máquina Windows.

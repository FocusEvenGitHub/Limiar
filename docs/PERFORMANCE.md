# Performance

## Medições

`scripts/measure.sh`, 2026-12-26, interface da v0.2 (release) em container Linux, 8 núcleos, 1280×800, display virtual **sem GPU**.
Imagem de fundo já em cache.

| Medida | Resultado |
|---|---|
| Processo iniciado até a primeira tela | 432 a 613 ms (5 execuções, mediana 491 ms) |
| CPU parado na Home, 15 s | 0,33% de um núcleo |
| Memória na Home (PSS, app + WebKit) | 370 MB |
| Executável Linux | 10,5 MB |
| Instalador Windows | 3,9 MB |
| JavaScript inicial | 76 KB gzip |

Quase toda a memória é do motor web, e não do Rust: usar Tauri reduz o tamanho do app, mas não elimina esse custo.
O Windows usa outro motor (WebView2), então **estes números não valem para ele**. Falta medir, com `scripts/measure.ps1` (escrito, ainda não executado no Windows):

- [ ] Inicialização, RAM e CPU no Windows, na Home, na seleção e durante a partida.
- [ ] Impacto no FPS do jogo com o app aberto.
- [ ] Fluidez das transições com GPU real.

Metas propostas para o Windows, a confirmar: primeira tela em até 1,5 s, CPU parada abaixo de 1% e RAM abaixo de 300 MB.

## O que já limita o consumo

- Sem polling: a simulação dorme até o próximo prazo, e a interface recebe eventos.
- `watch` entrega só o estado mais recente; `share()` evita redesenhar partes iguais.
- Telas secundárias e imagens de lista carregam sob demanda; `content-visibility` nas grades de campeões.
- Durante a partida, o fundo e o painel social são desmontados; resta um relógio que atualiza a cada segundo.
- Limites: imagens em disco 150 MB (descarta as menos usadas), 4 MB por imagem, 6 downloads simultâneos,
  200 partidas e 200 mensagens.

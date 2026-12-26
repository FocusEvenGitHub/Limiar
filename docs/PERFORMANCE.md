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

Spec 004, etapa 1, medida logo depois da versão anterior na mesma máquina (2026-12-26):

| Medida | Antes | Depois |
|---|---|---|
| Primeira tela, mediana de 5 | 598 ms | 588 ms |
| CPU parado na Home, 15 s | 0,33% | 0,27% |
| Memória na Home (PSS) | 360 MB | 369 MB |
| JavaScript inicial, gzip | 77,0 KB | 78,3 KB |
| CSS, gzip | 9,6 KB | 10,5 KB |
| Fontes | 183 KB | 84 KB |

Uma rodada por versão: diferenças pequenas podem ser variação da medição.

Spec 004 completa, contra a versão anterior a ela, medidas em sequência (2026-12-26):

| Medida | Antes | Depois |
|---|---|---|
| Primeira tela, mediana de 5 | 404 ms | 428 ms |
| CPU parado na Home, 15 s | 0,13% | 0,27% |
| Memória na Home (PSS) | 358 MB | 370 MB |
| JavaScript inicial, gzip | 77,0 KB | 79,0 KB |
| CSS, gzip | 9,6 KB | 11,6 KB |

Havia outra compilação na máquina durante a medição. O tempo absoluto não se compara com o da tabela anterior; a memória
subiu cerca de 10 MB nas duas.

Specs 005 a 012, contra a versão da spec 004, alternando as duas na mesma máquina (2026-12-26, duas rodadas):

| Medida | Antes | Depois |
|---|---|---|
| Primeira tela, mediana de 5 | 418 e 414 ms (Home) | 368 e 370 ms (tela de entrada) |
| CPU parado na Home, 15 s | 0,20% e 0,33% | 0,33% e 0,33% |
| Memória na Home (PSS) | 371 e 367 MB | 393 e 394 MB |
| Memória na tela de entrada (PSS) | não existia | 342 MB |
| JavaScript inicial, gzip | 79,0 KB | 85,2 KB |
| CSS, gzip | 11,6 KB | 12,1 KB |
| Executável Linux | 10,5 MB | 10,9 MB |

A primeira tela agora é a de entrada, mais simples: os tempos não provam que o app ficou mais rápido. A memória da Home subiu
cerca de 6%, no processo do motor web; o processo em Rust ficou igual (97 e 98 MB).

Quase toda a memória é do motor web, e não do Rust: usar Tauri reduz o tamanho do app, mas não elimina esse custo.
O Windows usa outro motor (WebView2), então **estes números não valem para ele**.

Windows, `scripts/measure.ps1` no CI do GitHub (máquina virtual, 2026-12-26, uma rodada):

| Medida | Resultado |
|---|---|
| Processo iniciado até a primeira tela | 6.517 ms na primeira abertura, 3.416 ms na segunda; depois 611 a 784 ms |
| CPU parado na Home, 15 s | 0,52% de um núcleo |
| Memória privada na Home | 106 MB |

As duas primeiras aberturas passam da meta de 1,5 s; a causa não foi investigada. Memória privada e PSS são medidas
diferentes: não compare os 106 MB com os 370 MB do Linux. Falta, em um PC real:

- [ ] Inicialização, RAM e CPU, na Home, na seleção e durante a partida.
- [ ] Impacto no FPS do jogo com o app aberto.
- [ ] Fluidez das transições com GPU real.

Metas propostas para o Windows, a confirmar: primeira tela em até 1,5 s, CPU parada abaixo de 1% e RAM abaixo de 300 MB.

Spec 015, Home sem abrir a Análise, 3 execuções (2026-12-26). "Antes" é a medição da spec 013, feita em outro momento:

| Medida | Antes | Depois |
|---|---|---|
| Primeira tela, mediana | cerca de 370 ms | 537 ms |
| CPU parado na Home, 15 s | 0,33% | 0,40% |
| Memória na Home (PSS) | 394 MB | 393 MB |
| JavaScript inicial, gzip | 85,2 KB | 87,1 KB |
| CSS, gzip | 12,1 KB | 12,3 KB |
| Executável Linux | 10,9 MB | 11,0 MB |

A página Análise soma 7,5 KB gzip, carregados só ao abri-la. A primeira tela varia entre sessões na mesma máquina (a spec 014 mediu
579 ms em uma execução), então a diferença de tempo não foi atribuída a esta spec.

## O que já limita o consumo

- Sem polling: a simulação dorme até o próximo prazo, e a interface recebe eventos.
- `watch` entrega só o estado mais recente; `share()` evita redesenhar partes iguais.
- Telas secundárias e imagens de lista carregam sob demanda; `content-visibility` nas grades de campeões.
- Durante a partida, o fundo e o painel social são desmontados; resta um relógio que atualiza a cada segundo.
- Limites: imagens em disco 150 MB (descarta as menos usadas), 4 MB por imagem, 6 downloads simultâneos,
  200 partidas e 200 mensagens.

Spec 016, cenas próprias na Home e no carregamento (2026-12-26). Versões alternadas na mesma máquina, com o executável de
desenvolvimento e a mesma origem dos arquivos; o release foi medido em seguida:

| Medida | Antes | Depois |
|---|---|---|
| Primeira tela, alternadas, 1ª rodada | 413 a 434 ms | 431 a 483 ms |
| Primeira tela, alternadas, 2ª rodada | 536 a 597 ms | 521 a 654 ms |
| Primeira tela no release, mediana de 5 | 537 ms (spec 015) | 605 ms |
| CPU parado na Home, 15 s | 0,40% | 0,27% |
| Memória na Home (PSS) | 393 MB | 407 MB |
| JavaScript inicial, gzip | 87,1 KB | 87,8 KB |
| Executável Linux | 11,0 MB | 11,3 MB |

As cenas somam 333 KB em WebP. Uma medição feita logo depois de compilar deu 1,5 s nas duas versões: o estado da máquina pesa mais
do que a mudança, e só a comparação alternada vale.

Specs 017 a 019, release (2026-12-26), nas mesmas condições: primeira tela 619 ms (mediana de 5), CPU parado 0,27%, memória 403 MB,
JavaScript inicial 91,9 KB gzip, executável 11,4 MB. A diferença na primeira tela está dentro da variação da máquina.

Spec 020, polimento e movimento (2026-12-26). Os dois executáveis release medidos alternadamente, na mesma sessão:

| Medida | Spec 019 | Spec 020 |
|---|---|---|
| Primeira tela, mediana de 6 | 431 ms | 434 ms |
| Primeira tela, faixa | 423 a 443 ms | 425 a 507 ms |
| CPU parado na Home, 15 s, uma medição | 0,27% | 0,07% |
| Memória na Home (PSS), três medições | 409 a 411 MB | 406 a 413 MB |
| JavaScript inicial, gzip | 91,9 KB | 93,7 KB |
| CSS inicial, gzip | 13,5 KB | 15,2 KB |
| Executável Linux | 11,4 MB | 11,4 MB |

Sem regressão mensurável: as diferenças cabem na variação da máquina. Nenhuma animação nova fica em repetição.

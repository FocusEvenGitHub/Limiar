# Spec 020 — Visual Polish & Motion Design

## Metadata

- Status: Implemented
- Created: 2026-12-26
- Owner: Henry
- Related branch: `feat/020-visual-polish`
- Depends on: specs 015 a 019, na `main`

## Problem

O Henry não considera definitiva a aprovação visual da spec 004. A Análise parece um painel administrativo e herda por engano o estilo
da busca da seleção. Honra, funções, níveis, runas e feitiços usam listas nativas. Páginas e painéis entram com animação, mas somem de
repente, e compra, escolha, recompensa e honra quase não respondem.

## Escopo pedido

1. **Análise:** corrigir os conflitos de CSS, integrá-la ao cliente como seção secundária do Perfil, sem cara de dashboard genérico.
2. **Honra:** sem lista; clica-se na faixa do jogador, as categorias são ícones com dica e retorno visual, e há animação de confirmação.
3. **Interface:** iconografia original, seletores visuais no lugar de listas desnecessárias, texto onde a compreensão ou a acessibilidade
   pedem, hierarquia e espaçamento coerentes.
4. **Movimento:** transições entre páginas; abertura e recolhimento de painéis; retorno em compra, escolha, recompensa e honra;
   transições cinematográficas entre seleção, carregamento e resultado; microinterações de ponteiro, foco e seleção.
5. **Movimento reduzido:** nada contínuo. A barra de tempo anda uma vez por segundo, sem preenchimento animado.
6. **Validação:** specs 017 a 019 na `main` antes da branch; funções e testes preservados; capturas, gravações e benchmarks.

## Business rules

1. A Análise continua isolada (ADR 0011). A aba fica no Perfil, mas a página diz que são perfis de fora e esconde o ranking e o nível
   simulados. O módulo não passa a depender da simulação, nem o contrário.
2. Um clique em uma faixa só abre as categorias; a honra é dada ao escolher uma. Continua sendo uma por partida, e sem recompensa.
3. Todo controle só com ícone tem nome acessível e dica ao passar o ponteiro ou focar.
4. Nenhuma animação atrasa um comando nem segura o clique: o que sai da tela já não recebe foco nem ponteiro.
5. Só `transform` e `opacity` se movem. Cor e contorno podem mudar sem deslocar nada.

## Design

- `src/controls.tsx`: `Choices` (seletor visual) e `Presence` (mantém o que sai até terminar a animação).
- A lista nativa fica só no servidor da Análise, com dezesseis nomes que ícone nenhum explica.
- Estilos da Análise aninhados em `.analytics`. Os nomes repetidos em `styles.css` mudam: `.search` vira `.finder`, e `.teams`, `.seats`.
- Sem biblioteca de animação.

## Non-goals

Som, vídeo de fundo, partículas em tela inteira, animação contínua de enfeite, mudança de regra ou de banco.

## Acceptance criteria

- [x] AC1. Nenhuma classe da Análise recebe regra da simulação por acidente, nem o contrário; um teste confere os dois sentidos.
- [x] AC2. A Análise abre pelo Perfil, com volta em um clique, e o ranking simulado não aparece junto.
- [x] AC3. Honrar funciona por ponteiro e teclado sem lista, com confirmação animada, e segue gravando uma vez.
- [x] AC4. Fora o servidor da Análise, não há lista nativa.
- [x] AC5. Páginas, painéis, compra, escolha, recompensa e honra têm transição; gravações registradas.
- [x] AC6. Com movimento reduzido nada se move por animação, e a barra de tempo segue correta.
- [x] AC7. As telas cabem em 1024×640 e 2560×1440, com capturas.
- [x] AC8. Testes anteriores preservados; benchmarks comparados com os da spec 019.

## Implementation log

- **Conflito raiz:** a regra global `.search`, da seleção, deixava o campo da Análise transparente e fora do lugar. Tudo da Análise
  está aninhado em `.analytics`, e `src/styles.test.ts` recusa nome repetido fora de uma lista curta de peças comuns.
- **Troca de tela** com a View Transitions API do navegador, sem dependência. O estado muda na hora; só o aviso à tela passa pela
  transição, para que nenhum `View` velho passe na frente de um novo. Sem suporte, a troca é direta.
- **Honra:** clicar na faixa abre as medalhas, Escape fecha e devolve o foco. Depois de honrar, o foco vai para a confirmação.
- **Movimento reduzido:** a regra antiga não alcançava `::before` e `::after`, e a onda do aceite ainda se movia. Corrigido.
- A caixa de marcar virou interruptor só no desenho; continua sendo a caixa nativa.
- Dizer "quem é honrado" pela cor não basta: o selo tem nome acessível, e a frase de confirmação repete a escolha.

## Evidência

- Rust 77, Vitest 14 e Playwright 19, todos passando em 2026-12-26. `fmt`, `clippy` e `tsc` sem avisos.
- AC1: `src/styles.test.ts`. AC3: "honra" pelo teclado, no teste do ciclo completo. AC6: o teste só com o teclado confere que não há
  animação em curso e que a barra de tempo anda. AC4: busca por `<select>` só encontra o servidor.
- AC5: [páginas](../docs/motion/paginas.webp), [painéis](../docs/motion/paineis.webp), [partida](../docs/motion/partida.webp) e
  [honra](../docs/motion/honra.webp), gravados da tela em funcionamento. Compra e escolha foram gravadas e conferidas, sem publicação.
- AC7: Perfil, Análise, partidas, personalizada, simulados, equipamento e honra em 1024×640 e 2560×1440, sem rolagem lateral.
- AC8: tabela em [PERFORMANCE.md](../docs/PERFORMANCE.md). As transições foram conferidas também no executável Linux (WebKitGTK).
- **A aprovação visual é do Henry:** esta spec não fecha a AC1 da spec 004.

# 0011 — Análise de perfis reais, isolada e atrás de um gateway

**Status: Aceito** (2026-12-26, pelo Henry). Altera em parte o [0007](0007-projeto-independente.md): a leitura da Riot API passa a
ser permitida só neste módulo. LCU, RSO, compras e qualquer ação no jogo continuam fora.

**Contexto.** O Henry pediu consulta de perfis reais por Riot ID e servidor. A chave da Riot não pode ir no binário, e a simulação
precisa continuar independente e offline.

| Opção | Ganha | Perde |
|---|---|---|
| A. O app chama a Riot com a chave embutida | Nada para operar | Proibido pela Riot; a chave seria extraída |
| B. Cada pessoa cola a própria chave no app | Sem servidor | Os termos exigem uma conta de desenvolvedor por pessoa, e o uso público pede chave de produção |
| **C. `gateway` em Rust guarda a chave; o app fala com ele** | Chave, limites e cache em um lugar só; pode virar serviço público depois | Mais um processo |

**Decisão: C.**

- Crate novo `crates/analytics`, com biblioteca e binário `gateway`. Ele e `limiar-client` **não dependem um do outro**.
- O `gateway` escuta só no próprio computador e usa um arquivo SQLite dele, separado do banco das contas.
- O app instalado traz o módulo sem chave e sem endereço público. Sem `gateway`, a página explica o motivo, e o resto funciona igual.
- O servidor HTTP é `hyper`, que o Tauri já trazia para o projeto. Entra só um pacote pequeno novo, `httpdate`, exigido por ele
  no modo servidor, e fora do aplicativo distribuído.
- A fonte é escolhida na abertura do `gateway`: `demo` (padrão, dados inventados) ou `riot` (exige a chave).

**Consequência.** O portfólio público mostra o módulo com dados de demonstração. Dados reais existem só no computador do Henry até
haver chave de produção, domínio e servidor.

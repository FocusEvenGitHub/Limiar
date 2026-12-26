# 0008 — Um mundo local, várias sessões

**Status: Aceito** (2026-12-26, na autonomia dada pelo Henry).

**Contexto.** Amigos, chat e grupos "entre contas locais" só parecem vivos se duas contas estiverem abertas ao mesmo tempo.

| Opção | Ganha | Perde |
|---|---|---|
| A. Uma conta por vez | Mais simples | Chat vira recado; não há grupo nem fila entre pessoas |
| **B. Um processo, um mundo, uma janela por conta** | Tempo real, sem rede nem processo extra | Só no mesmo computador |
| C. Servidor próprio, com clientes pela rede local | Contas em PCs diferentes | Protocolo autenticado, implantação, firewall, dependências de rede no app |
| D. Várias instâncias sobre o mesmo SQLite | Nenhum processo central | Consulta repetida ao banco e regras disputadas entre processos |

**Decisão proposta: B.** Um `World` por processo é o dono das regras e do SQLite. Cada janela tem uma `Session` ligada a uma
conta. "Abrir outra conta" cria outra janela do Tauri. `Session::handle(Request)` continua sendo a única entrada.

- Comandos passam pelo `World` um de cada vez; a gravação no banco e a mudança em memória ficam na mesma operação.
- Uma segunda abertura do aplicativo é recusada por uma trava de arquivo ao lado do banco.
- Grupo, fila e seleção ficam só em memória: fechar o app os encerra. Contas, economia, amizades, chat e resultados persistem.

**Rever quando** houver pedido de jogar entre computadores. O `World` iria para trás de um WebSocket, como a ponte de testes já
faz, somando autenticação por token e criptografia. Isso é a opção C e merece spec própria.

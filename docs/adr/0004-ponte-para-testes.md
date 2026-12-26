# 0004 — Playwright contra o núcleo real, por uma ponte local

**Decisão.** Em desenvolvimento, a interface fala com o núcleo Rust por WebSocket em 127.0.0.1.

**Motivo.** O Playwright não controla o WebKitGTK. Um simulador em TypeScript duplicaria as regras e divergiria do Rust.

**Consequência.** A camada `src-tauri` não é coberta pelo Playwright; tem testes próprios e verificação manual da janela.

import { defineConfig } from '@playwright/test'

// Portas próprias: os testes rodam mesmo com o app aberto em 1420/1421. `E2E_PORT` separa duas rodadas simultâneas.
const web = Number(process.env.E2E_PORT ?? 1430)
const bridge = web + 1
const gateway = web + 2

export default defineConfig({
  testDir: 'e2e',
  timeout: process.env.SHOTS ? 90_000 : 45_000,
  fullyParallel: true,
  workers: 4,
  use: { baseURL: `http://127.0.0.1:${web}`, viewport: { width: 1280, height: 800 }, locale: 'pt-BR', screenshot: 'only-on-failure' },
  webServer: [
    { command: `LIMIAR_BRIDGE=127.0.0.1:${bridge} LIMIAR_SPEED=${process.env.SHOTS ? 3 : 6} cargo run -q -p limiar-client --features bridge --bin bridge`, port: bridge, reuseExistingServer: false, timeout: 180_000 },
    { command: `LIMIAR_SOURCE=demo LIMIAR_GATEWAY=127.0.0.1:${gateway} cargo run -q -p limiar-analytics --bin gateway`, port: gateway, reuseExistingServer: false, timeout: 180_000 },
    { command: `LIMIAR_GATEWAY=127.0.0.1:${gateway} VITE_BRIDGE=ws://127.0.0.1:${bridge} npm run dev -- --port ${web} --bypass-lock`, port: web, reuseExistingServer: false },
  ],
})

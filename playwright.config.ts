import { defineConfig } from '@playwright/test'

// Portas próprias: os testes rodam mesmo com o app aberto em 1420/1421.
export default defineConfig({
  testDir: 'e2e',
  timeout: 45_000,
  fullyParallel: true,
  workers: 4,
  use: { baseURL: 'http://127.0.0.1:1430', viewport: { width: 1280, height: 800 }, locale: 'pt-BR', screenshot: 'only-on-failure' },
  webServer: [
    { command: 'LIMIAR_BRIDGE=127.0.0.1:1431 LIMIAR_SPEED=6 cargo run -q -p limiar-client --features bridge --bin bridge', port: 1431, reuseExistingServer: false, timeout: 180_000 },
    { command: 'VITE_BRIDGE=ws://127.0.0.1:1431 npm run dev -- --port 1430 --bypass-lock', port: 1430, reuseExistingServer: false },
  ],
})

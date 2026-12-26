import { defineConfig } from '@playwright/test'

export default defineConfig({
  testDir: 'e2e',
  timeout: 45_000,
  fullyParallel: true,
  workers: 4,
  use: { baseURL: 'http://127.0.0.1:1420', viewport: { width: 1280, height: 800 }, locale: 'pt-BR', screenshot: 'only-on-failure' },
  webServer: [
    { command: 'LIMIAR_SPEED=6 cargo run -q -p limiar-client --features bridge --bin bridge', port: 1421, reuseExistingServer: false, timeout: 180_000 },
    { command: 'npm run dev', port: 1420, reuseExistingServer: true },
  ],
})

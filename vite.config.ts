import type { ClientRequest } from 'node:http'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vitest/config'

/** A Análise em desenvolvimento: o `gateway` recusa pedidos com `Origin` ou `Host` de fora. */
const analytics = {
  target: `http://${process.env.LIMIAR_GATEWAY ?? '127.0.0.1:1422'}`,
  changeOrigin: true,
  configure: (proxy: { on(event: 'proxyReq', listener: (request: ClientRequest) => void): unknown }) => { proxy.on('proxyReq', request => request.removeHeader('origin')) },
  rewrite: (path: string) => path.replace('/analytics', '/v1'),
}

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { host: '0.0.0.0', port: 1420, strictPort: true, proxy: { '^/analytics/': analytics }, watch: { ignored: ['**/target/**', '**/src-tauri/**'] } },
  build: { target: 'es2022' },
  test: { include: ['src/**/*.test.ts'] },
})

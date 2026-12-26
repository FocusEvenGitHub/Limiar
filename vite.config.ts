import react from '@vitejs/plugin-react'
import { defineConfig } from 'vitest/config'

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { host: '0.0.0.0', port: 1420, strictPort: true, watch: { ignored: ['**/target/**', '**/src-tauri/**'] } },
  build: { target: 'es2022' },
  test: { include: ['src/**/*.test.ts'] },
})

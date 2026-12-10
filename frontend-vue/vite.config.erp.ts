import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import { fileURLToPath } from 'node:url'

// ERP interne (erp.ciacems.net) : application séparée du site public, même dépôt.
// En dev, /api est relayé vers erp-api (cargo run) en conservant l'en-tête Origin.
export default defineConfig({
  root: fileURLToPath(new URL('./erp', import.meta.url)),
  plugins: [vue()],
  server: {
    port: 5174,
    strictPort: true,
    proxy: { '/api': { target: process.env.ERP_API_URL || 'http://127.0.0.1:8080' } },
  },
  preview: { port: 5174, strictPort: true },
  build: { outDir: fileURLToPath(new URL('./dist-erp', import.meta.url)), emptyOutDir: true },
})

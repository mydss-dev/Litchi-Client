import react from '@vitejs/plugin-react'
import tailwindcss from '@tailwindcss/vite'
import { defineConfig } from 'vite'
// @ts-expect-error Local Node middleware is implemented in JavaScript.
import { fileCheckPlugin } from './file-check.mjs'
import path from 'node:path'

export default defineConfig({
  plugins: [react(), tailwindcss(), fileCheckPlugin()],
  resolve: { alias: { '@': path.resolve(import.meta.dirname, './src') } },
  server: { host: '127.0.0.1', port: 5173, strictPort: true },
})

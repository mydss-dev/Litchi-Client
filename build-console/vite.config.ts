import react from '@vitejs/plugin-react'
import tailwindcss from '@tailwindcss/vite'
import { defineConfig } from 'vite'
// @ts-expect-error Local Node middleware is implemented in JavaScript.
import { fileCheckPlugin } from './file-check.mjs'
import path from 'node:path'
import { readFile, writeFile } from 'node:fs/promises'

const bundleWorker = {
  name: 'bundle-pages-worker',
  async closeBundle() {
    const root = import.meta.dirname
    const api = await readFile(path.join(root, 'public/build-api.js'), 'utf8')
    const worker = await readFile(path.join(root, 'public/_worker.js'), 'utf8')
    await writeFile(path.join(root, 'dist/_worker.js'), api.replace('export async function handleBuild', 'async function handleBuild').replaceAll('reply(', 'buildReply(').replace('const reply =', 'const buildReply =') + '\n' + worker.replace("import { handleBuild } from './build-api.js'", ''))
  },
}

export default defineConfig({
  plugins: [react(), tailwindcss(), fileCheckPlugin(), bundleWorker],
  resolve: { alias: { '@': path.resolve(import.meta.dirname, './src') } },
  server: { host: '127.0.0.1', port: 5173, strictPort: true },
})

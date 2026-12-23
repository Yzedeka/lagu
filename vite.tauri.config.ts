import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import react from '@vitejs/plugin-react'
import { defineConfig, type Plugin } from 'vite'

/** Inline the shared Rust/WASM core the same way the Electron renderer does. */
function wasmInlinePlugin(): Plugin {
  return {
    name: 'lagu-wasm-inline',
    enforce: 'pre',
    load(id) {
      const [file, query] = id.split('?')
      if (query !== 'inline' || !file.endsWith('.wasm')) return null
      this.addWatchFile(file)
      const base64 = readFileSync(file).toString('base64')
      return `export default "data:application/wasm;base64,${base64}"`
    }
  }
}

export default defineConfig({
  root: resolve('src/renderer'),
  plugins: [wasmInlinePlugin(), react()],
  resolve: {
    alias: {
      '@shared': resolve('src/shared'),
      '@renderer': resolve('src/renderer/src')
    }
  },
  server: { port: 5173, strictPort: true },
  build: {
    outDir: resolve('out/tauri-renderer'),
    emptyOutDir: true
  }
})

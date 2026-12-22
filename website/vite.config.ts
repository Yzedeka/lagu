import { resolve } from 'node:path'
import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'

export default defineConfig({
  plugins: [react()],
  resolve: {
    alias: { '@': resolve(import.meta.dirname, 'src') }
  },
  // The docs page imports Markdown files from ../docs, outside the website root.
  server: { fs: { allow: ['..'] } },
  build: { outDir: 'dist', emptyOutDir: true }
})

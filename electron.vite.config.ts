import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { defineConfig, externalizeDepsPlugin } from 'electron-vite'
import react from '@vitejs/plugin-react'
import type { Plugin } from 'vite'

// Content Security Policy for the packaged renderer. Local media and artwork
// come through lagu://; URL tracks may stream from any http(s) host. Only
// injected into production builds, since the dev server relies on inline
// scripts and a websocket for HMR.
const CSP = [
  "default-src 'self'",
  "script-src 'self' 'wasm-unsafe-eval'",
  "style-src 'self' 'unsafe-inline'",
  "img-src 'self' lagu: data: blob: https:",
  "font-src 'self' data:",
  "media-src 'self' lagu: blob: http: https:",
  "connect-src 'self' lagu:",
  "object-src 'none'",
  "frame-src 'none'",
  "base-uri 'none'",
  "form-action 'none'"
].join('; ')

function cspPlugin(): Plugin {
  return {
    name: 'lagu-csp',
    apply: 'build',
    transformIndexHtml: () => [
      {
        tag: 'meta',
        attrs: { 'http-equiv': 'Content-Security-Policy', content: CSP },
        injectTo: 'head-prepend'
      }
    ]
  }
}

/** Inline the Rust/WASM core as a base64 data URL so the renderer works from file:// too. */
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
  main: {
    // Bundle music-metadata (ESM-only) into the CJS main bundle to avoid
    // require(ESM) interop issues at runtime.
    plugins: [wasmInlinePlugin(), externalizeDepsPlugin({ exclude: ['music-metadata'] })],
    resolve: {
      alias: {
        '@shared': resolve('src/shared')
      }
    }
  },
  preload: {
    plugins: [externalizeDepsPlugin()],
    resolve: {
      alias: {
        '@shared': resolve('src/shared')
      }
    }
  },
  renderer: {
    resolve: {
      alias: {
        '@shared': resolve('src/shared'),
        '@renderer': resolve('src/renderer/src')
      }
    },
    plugins: [wasmInlinePlugin(), react(), cspPlugin()]
  }
})

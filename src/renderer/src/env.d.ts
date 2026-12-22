/// <reference types="vite/client" />

declare module '*.wasm?inline' {
  const src: string
  export default src
}

import type { LaguApi } from '@shared/ipc'

declare global {
  interface Window {
    lagu: LaguApi
  }
}

export {}

/// <reference types="vite/client" />

declare module '*.wasm?inline' {
  const src: string
  export default src
}

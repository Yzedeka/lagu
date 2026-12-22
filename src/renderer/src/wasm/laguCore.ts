import wasmInline from './lagu_core.wasm?inline'

interface CoreExports {
  memory: WebAssembly.Memory
  alloc(len: number): number
  dealloc(ptr: number, len: number): void
  out_len(): number
  out_ptr(): number
  build_albums(ptr: number, len: number): number
  build_artists(ptr: number, len: number): number
  build_folders(ptr: number, len: number): number
  album_key_of(ptr: number, len: number): number
  sort_albums(ptr: number, len: number, sort: number, desc: number): number
  queue_current_id(ptr: number, len: number, index: number): number
  queue_nav(index: number, count: number, dir: number, repeatAll: number): number
  shuffle_items(ptr: number, len: number, seed: number): number
  unshuffle_order(orderPtr: number, orderLen: number, originalPtr: number, originalLen: number): number
  move_item(ptr: number, len: number, from: number, to: number): number
  palette_from_color(ptr: number, len: number, isLight: number): number
  extract_palette(ptr: number, len: number, isLight: number): number
}

const base64 = wasmInline.slice(wasmInline.indexOf(',') + 1)
const binary = atob(base64)
const bytes = new Uint8Array(binary.length)
for (let i = 0; i < binary.length; i += 1) bytes[i] = binary.charCodeAt(i)

// Top-level await: dependent modules only evaluate once the WASM core is ready.
const { instance } = await WebAssembly.instantiate(bytes, {})
const core = instance.exports as unknown as CoreExports
const encoder = new TextEncoder()
const decoder = new TextDecoder()

function readOut(ptr: number): string {
  const length = core.out_len()
  if (length === 0) return ''
  return decoder.decode(new Uint8Array(core.memory.buffer, ptr, length))
}

/** Copy UTF-8 input into WASM memory and run `fn`, decoding the output. */
export function withInput<T>(text: string, fn: (ptr: number, len: number) => T): T {
  const input = encoder.encode(text)
  const ptr = core.alloc(Math.max(1, input.length))
  if (input.length > 0) new Uint8Array(core.memory.buffer, ptr, input.length).set(input)
  try {
    return fn(ptr, input.length)
  } finally {
    core.dealloc(ptr, input.length)
  }
}

export function encodeField(value: string): string {
  return encodeURIComponent(value)
}

export function decodeOutput(ptr: number): string {
  return readOut(ptr)
}

export const wasmCore = core

export function paletteFromColorCore(hex: string, isLight: boolean): unknown {
  const input = encoder.encode(hex)
  const ptr = core.alloc(Math.max(1, input.length))
  if (input.length > 0) new Uint8Array(core.memory.buffer, ptr, input.length).set(input)
  const outPtr = core.palette_from_color(ptr, input.length, isLight ? 1 : 0)
  core.dealloc(ptr, input.length)
  return JSON.parse(readOut(outPtr))
}

export function extractPaletteCore(pixels: Uint8ClampedArray, isLight: boolean): unknown {
  const input = new Uint8Array(pixels.buffer, pixels.byteOffset, pixels.byteLength)
  const ptr = core.alloc(Math.max(1, input.length))
  if (input.length > 0) new Uint8Array(core.memory.buffer, ptr, input.length).set(input)
  const outPtr = core.extract_palette(ptr, input.length, isLight ? 1 : 0)
  core.dealloc(ptr, input.length)
  const text = readOut(outPtr)
  return JSON.parse(text)
}

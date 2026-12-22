/**
 * Main-process access to the shared Rust/WebAssembly core (`rust/lagu-core`).
 *
 * The same compiled module used by the renderer is inlined into the main
 * bundle so discovery runs through one Rust implementation. Node can compile
 * and instantiate the module synchronously, which keeps the scan-time planning
 * helper simple. Pure discovery logic stays in Rust; only network transport
 * lives in the host.
 */
import wasmInline from '../renderer/src/wasm/lagu_core.wasm?inline'

interface WasmMemory {
  readonly buffer: ArrayBuffer
}

interface WasmRuntime {
  Module: new (bytes: Buffer) => unknown
  Instance: new (
    module: unknown,
    imports: Record<string, unknown>
  ) => { exports: unknown }
}

interface CoreExports {
  memory: WasmMemory
  alloc(len: number): number
  dealloc(ptr: number, len: number): void
  out_len(): number
  out_ptr(): number
  discovery_plan(ptr: number, len: number): number
  discovery_evaluate(ptr: number, len: number): number
}

const wasm = (
  globalThis as unknown as { WebAssembly: WasmRuntime }
).WebAssembly

export interface DiscoveryPlanCore {
  mode: 'artist-title' | 'title-album' | 'title-only'
  query: string
  needsLookup: boolean
  missing: string[]
  caseHints: string[]
  title: string
  artist: string
  album: string
  duration: number | null
  limit: number
}

export interface DiscoveryMatchCore {
  title?: string
  artist?: string
  album?: string
  albumArtist?: string
  year?: number | null
  trackNo?: number | null
  genre?: string[]
  duration?: number | null
}

export interface DiscoveryOutcomeCore {
  found: boolean
  reason: string
  confidence: number
  provider?: string
  providerId?: string
  match?: DiscoveryMatchCore | null
  patch?: Record<string, unknown>
  filled?: string[]
  detail?: { provider?: string; id?: string } | null
}

let core: CoreExports | null = null

function getCore(): CoreExports {
  if (core) return core
  const base64 = wasmInline.slice(wasmInline.indexOf(',') + 1)
  const bytes = Buffer.from(base64, 'base64')
  const module = new wasm.Module(bytes)
  const instance = new wasm.Instance(module, {})
  core = instance.exports as CoreExports
  return core
}

function callJson<T>(input: string, call: (core: CoreExports, ptr: number, len: number) => number): T {
  const instance = getCore()
  const data = Buffer.from(input, 'utf8')
  const length = data.length
  const ptr = instance.alloc(Math.max(1, length))
  try {
    if (length > 0) new Uint8Array(instance.memory.buffer, ptr, length).set(data)
    const outPtr = call(instance, ptr, length)
    const outLen = instance.out_len()
    const output = Buffer.from(instance.memory.buffer, outPtr, outLen).toString('utf8')
    return JSON.parse(output) as T
  } finally {
    instance.dealloc(ptr, length)
  }
}

/** Build the discovery plan (query, mode and missing fields) for a track. */
export function planDiscoveryCore(trackJson: string): DiscoveryPlanCore {
  return callJson<DiscoveryPlanCore>(trackJson, (instance, ptr, len) =>
    instance.discovery_plan(ptr, len)
  )
}

/** Score provider payloads and build the metadata patch in Rust. */
export function evaluateDiscoveryCore(inputJson: string): DiscoveryOutcomeCore {
  return callJson<DiscoveryOutcomeCore>(inputJson, (instance, ptr, len) =>
    instance.discovery_evaluate(ptr, len)
  )
}

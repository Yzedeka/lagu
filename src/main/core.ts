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
  lyrics_parse_lrc(ptr: number, len: number): number
  lyrics_parse_embedded(ptr: number, len: number): number
  lyrics_pick_search(ptr: number, len: number): number
  lyrics_pick_exact(ptr: number, len: number): number
  cover_plan(ptr: number, len: number): number
  cover_pick(ptr: number, len: number): number
  filename_infer(ptr: number, len: number): number
  pick_folder_art(ptr: number, len: number): number
  queue_apply(ptr: number, len: number): number
  vinyl_spec(ptr: number, len: number): number
  build_catalog(ptr: number, len: number): number
  mime_for(ptr: number, len: number): number
  parse_range(ptr: number, len: number): number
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

function callText(input: string, call: (core: CoreExports, ptr: number, len: number) => number): string {
  const instance = getCore()
  const data = Buffer.from(input, 'utf8')
  const length = data.length
  const ptr = instance.alloc(Math.max(1, length))
  let outPtr = 0
  let outLen = 0
  try {
    if (length > 0) new Uint8Array(instance.memory.buffer, ptr, length).set(data)
    outPtr = call(instance, ptr, length)
    outLen = instance.out_len()
  } finally {
    instance.dealloc(ptr, length)
  }
  // Read after dealloc so a grown memory buffer is always current.
  return Buffer.from(instance.memory.buffer, outPtr, outLen).toString('utf8')
}

function callJson<T>(input: string, call: (core: CoreExports, ptr: number, len: number) => number): T {
  return JSON.parse(callText(input, call)) as T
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

interface ParsedLyricsCore {
  synced: boolean
  enhanced?: boolean
  lines: {
    time: number | null
    text: string
    words?: { time: number; text: string }[]
  }[]
  plain?: string
}

interface ParsedEmbeddedLyricsCore extends ParsedLyricsCore {
  found: boolean
}

interface SearchLyricsCore {
  found: boolean
  empty: boolean
  lyrics: string
  score: number
  synced?: boolean
  enhanced?: boolean
}

interface CoverPlanCore {
  valid: boolean
  term: string
  entity: 'album' | 'song'
}

interface CoverPickCore {
  url: string
  id: string
  ext: string
  score: number
}

interface FilenameInferCore {
  artist: string | null
  title: string
  trackNo: number | null
}

export function parseLrcCore(content: string): ParsedLyricsCore {
  return callJson<ParsedLyricsCore>(content, (instance, ptr, len) =>
    instance.lyrics_parse_lrc(ptr, len)
  )
}

export function parseEmbeddedLyricsCore(tagsJson: string): ParsedEmbeddedLyricsCore {
  return callJson<ParsedEmbeddedLyricsCore>(tagsJson, (instance, ptr, len) =>
    instance.lyrics_parse_embedded(ptr, len)
  )
}

export function pickSearchLyricsCore(inputJson: string): SearchLyricsCore {
  return callJson<SearchLyricsCore>(inputJson, (instance, ptr, len) =>
    instance.lyrics_pick_search(ptr, len)
  )
}

export function pickExactLyricsCore(raw: string): string {
  return callText(raw, (instance, ptr, len) => instance.lyrics_pick_exact(ptr, len))
}

export function coverPlanCore(inputJson: string): CoverPlanCore {
  return callJson<CoverPlanCore>(inputJson, (instance, ptr, len) =>
    instance.cover_plan(ptr, len)
  )
}

export function coverPickCore(inputJson: string): CoverPickCore | null {
  return callJson<CoverPickCore | null>(inputJson, (instance, ptr, len) =>
    instance.cover_pick(ptr, len)
  )
}

export function inferFilenameCore(base: string): FilenameInferCore {
  return callJson<FilenameInferCore>(base, (instance, ptr, len) =>
    instance.filename_infer(ptr, len)
  )
}

export function pickFolderArtCore(inputJson: string): string | null {
  const result = callJson<unknown>(inputJson, (instance, ptr, len) =>
    instance.pick_folder_art(ptr, len)
  )
  return typeof result === 'string' && result.length > 0 ? result : null
}

export function buildCatalogCore(input: string): { albums: unknown[]; artists: unknown[] } {
  return callJson<{ albums: unknown[]; artists: unknown[] }>(input, (instance, ptr, len) =>
    instance.build_catalog(ptr, len)
  )
}

/** MIME type for a media file path (Rust protocol helper). */
export function mimeForCore(filePath: string): string {
  return callText(filePath, (instance, ptr, len) => instance.mime_for(ptr, len))
}

/** Parse an HTTP Range header against a file size in Rust. */
export function parseRangeCore(
  range: string,
  size: number
): { status: number; start: number; end: number } {
  return callJson<{ status: number; start: number; end: number }>(
    JSON.stringify({ range, size }),
    (instance, ptr, len) => instance.parse_range(ptr, len)
  )
}

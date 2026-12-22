// Smoke tests for the prebuilt Rust/WASM core (no browser or Rust toolchain needed).
import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const wasmPath = fileURLToPath(new URL('../src/renderer/src/wasm/lagu_core.wasm', import.meta.url))
const bytes = readFileSync(wasmPath)
const { instance } = await WebAssembly.instantiate(bytes, {})
const core = instance.exports
const encoder = new TextEncoder()
const decoder = new TextDecoder()

function withInput(text, fn) {
  const input = encoder.encode(text)
  const ptr = core.alloc(Math.max(1, input.length))
  if (input.length > 0) new Uint8Array(core.memory.buffer, ptr, input.length).set(input)
  try {
    return fn(ptr, input.length)
  } finally {
    core.dealloc(ptr, input.length)
  }
}

function out(ptr) {
  return decoder.decode(new Uint8Array(core.memory.buffer, ptr, core.out_len()))
}

function assert(condition, message) {
  if (!condition) throw new Error(`FAIL: ${message}`)
}

const encodeList = (items) => items.map(encodeURIComponent).join('\n')
const readJson = (text, fn) => JSON.parse(withInput(text, fn))

// --- Visualizer gradient sampling -----------------------------------------
const viz = readJson(encodeList(['#000000', '#ffffff']), (p, l) =>
  out(core.visualizer_colors(p, l, 3))
)
assert(
  JSON.stringify(viz) ===
    JSON.stringify(['rgb(0, 0, 0)', 'rgb(128, 128, 128)', 'rgb(255, 255, 255)']),
  `two-stop gradient: ${JSON.stringify(viz)}`
)
const fallback = readJson('', (p, l) => out(core.visualizer_colors(p, l, 2)))
assert(
  JSON.stringify(fallback) ===
    JSON.stringify(['rgb(125, 151, 184)', 'rgb(125, 151, 184)']),
  'fallback gradient'
)
const single = readJson(encodeList(['#b18cff']), (p, l) => out(core.visualizer_colors(p, l, 2)))
assert(
  JSON.stringify(single) === JSON.stringify(['rgb(177, 140, 255)', 'rgb(177, 140, 255)']),
  'single-stop gradient'
)
const endpoints = readJson(
  encodeList(['not-a-colour', '#000000', '#ff0000', '#0000ff', '#00ff00']),
  (p, l) => out(core.visualizer_colors(p, l, 4))
)
assert(
  endpoints[0] === 'rgb(0, 0, 0)' && endpoints[3] === 'rgb(0, 255, 0)',
  `gradient endpoints: ${JSON.stringify(endpoints)}`
)
assert(
  readJson('', (p, l) => out(core.visualizer_colors(p, l, 0))).length === 0,
  'zero-count gradient'
)

// --- Tracks -> albums / artists / folders ---------------------------------
// Fields: locator, title, album, albumArtist, artist, trackNo, discNo, year, duration, addedAt, folder
const trackLine = (locator, title, artist, album) =>
  [locator, title, album, artist, artist, '1', '', '2020', '200', '1', '/music']
    .map(encodeURIComponent)
    .join('\t')
const tracks = [
  trackLine('/music/a.mp3', 'One', 'Artist A', 'Record'),
  trackLine('/music/b.mp3', 'Two', 'Artist A feat. Guest', 'Record')
].join('\n')

const albums = readJson(tracks, (p, l) => out(core.build_albums(p, l)))
assert(albums.length === 1, `album count: ${albums.length}`)
assert(
  albums[0].artist === 'Artist A' && JSON.stringify(albums[0].trackIndices) === '[0,1]',
  `album merge: ${JSON.stringify(albums[0])}`
)
assert(albums[0].duration === 400, `album duration: ${albums[0].duration}`)

const withLoose = `${tracks}\n${trackLine('/music/loose.mp3', 'Loose', 'Artist B', 'Unknown Album')}`
const namedAlbums = readJson(withLoose, (p, l) => out(core.build_albums(p, l)))
assert(
  namedAlbums.length === 1 && namedAlbums[0].name === 'Record',
  `unknown albums are hidden: ${JSON.stringify(namedAlbums.map((a) => a.name))}`
)
const looseArtists = readJson(withLoose, (p, l) => out(core.build_artists(p, l)))
assert(
  looseArtists.artists.length === 2 &&
    looseArtists.artists.some((a) => a.name === 'Artist B' && a.trackCount === 1),
  'artist grouping keeps tracks without an album'
)

const artists = readJson(tracks, (p, l) => out(core.build_artists(p, l)))
assert(
  artists.artists.length === 1 && artists.artists[0].trackCount === 2,
  'artist grouping'
)

const folders = readJson(tracks, (p, l) => out(core.build_folders(p, l)))
assert(
  folders.length === 1 && folders[0].path === '/music' && folders[0].trackCount === 2,
  'folder grouping'
)

const key = readJson(
  trackLine('C:\\Music\\Artist\\Album\\CD1\\a.mp3', 'One', 'Artist A', 'Record'),
  (p, l) => out(core.album_key_of(p, l))
)
assert(typeof key === 'string' && key.includes('Artist A'), `album key: ${key}`)

// --- Queue helpers --------------------------------------------------------
const shuffled = readJson(encodeList(['a', 'b', 'c']), (p, l) =>
  out(core.shuffle_items(p, l, 42))
)
assert(
  shuffled.length === 3 && ['a', 'b', 'c'].every((id) => shuffled.includes(id)),
  'shuffle preserves items'
)
const orderText = encodeList(['c', 'a', 'b'])
const originalText = encodeList(['a', 'b', 'c'])
const restored = withInput(orderText, (orderPtr, orderLen) =>
  withInput(originalText, (originalPtr, originalLen) =>
    JSON.parse(out(core.unshuffle_order(orderPtr, orderLen, originalPtr, originalLen)))
  )
)
assert(
  JSON.stringify(restored) === JSON.stringify(['a', 'b', 'c']),
  `unshuffle: ${JSON.stringify(restored)}`
)

// --- Palette --------------------------------------------------------------
const palette = readJson(encodeURIComponent('#7d97b8'), (p, l) =>
  out(core.palette_from_color(p, l, 0))
)
assert(palette.accent === '#7d97b8', `palette accent: ${palette.accent}`)

console.log(
  `[lagu] WASM smoke tests passed (${viz.length} gradient stops checked, ${albums.length} album, ${artists.artists.length} artist, ${folders.length} folder)`
)

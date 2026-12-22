/**
 * Online album-art lookup.
 *
 * The main process fetches raw iTunes Search / Deezer responses; query
 * planning, tokenisation, scoring and confidence thresholds live in the Rust
 * core (`rust/lagu-core/src/coverart.rs`). A wrong cover is worse than no
 * cover, so both sides keep matching conservative.
 */
import { coverPickCore, coverPlanCore } from './core'

interface CoverQuery {
  artist?: string
  album?: string
  title?: string
}

interface CoverResult {
  url: string
  provider: 'itunes' | 'deezer'
  id: string
  ext: string
}

interface PickedArt {
  url: string
  id: string
  ext: string
}

const USER_AGENT = 'Lagu Music Player (local)'
const REQUEST_TIMEOUT_MS = 8000

async function fetchText(url: string): Promise<string | null> {
  const controller = new AbortController()
  const timer = setTimeout(() => controller.abort(), REQUEST_TIMEOUT_MS)
  try {
    const response = await fetch(url, {
      signal: controller.signal,
      headers: { 'User-Agent': USER_AGENT }
    })
    if (!response.ok) return null
    const text = await response.text()
    return text.length > 0 ? text : null
  } catch {
    return null
  } finally {
    clearTimeout(timer)
  }
}

function pick(
  mode: 'cover' | 'artist',
  provider: 'itunes' | 'deezer',
  query: { artist: string; album: string; title: string; name: string },
  payload: string
): PickedArt | null {
  const result = coverPickCore(JSON.stringify({ mode, provider, query, payload }))
  return result ? { url: result.url, id: result.id, ext: result.ext } : null
}

export async function searchCover(query: CoverQuery): Promise<CoverResult | null> {
  const raw = {
    artist: query.artist ?? '',
    album: query.album ?? '',
    title: query.title ?? ''
  }
  const plan = coverPlanCore(JSON.stringify(raw))
  if (!plan.valid) return null
  const term = encodeURIComponent(plan.term)
  const pickQuery = { ...raw, name: '' }

  // --- iTunes ---------------------------------------------------------------
  const itunes = await fetchText(
    `https://itunes.apple.com/search?term=${term}&entity=${plan.entity}&limit=8`
  )
  if (itunes) {
    const hit = pick('cover', 'itunes', pickQuery, itunes)
    if (hit) return { url: hit.url, provider: 'itunes', id: hit.id, ext: hit.ext }
  }

  // --- Deezer fallback ------------------------------------------------------
  const deezer = await fetchText(`https://api.deezer.com/search?q=${term}&limit=8`)
  if (!deezer) return null
  const hit = pick('cover', 'deezer', pickQuery, deezer)
  return hit ? { url: hit.url, provider: 'deezer', id: hit.id, ext: hit.ext } : null
}

/** Download cover bytes. Returns null on any failure. */
export async function downloadCover(url: string): Promise<Buffer | null> {
  const controller = new AbortController()
  const timer = setTimeout(() => controller.abort(), 12000)
  try {
    const response = await fetch(url, {
      signal: controller.signal,
      headers: { 'User-Agent': 'Lagu Music Player (local)' }
    })
    if (!response.ok) return null
    const arrayBuffer = await response.arrayBuffer()
    if (arrayBuffer.byteLength === 0 || arrayBuffer.byteLength > 15_000_000) return null
    return Buffer.from(arrayBuffer)
  } catch {
    return null
  } finally {
    clearTimeout(timer)
  }
}

/**
 * Find an artist profile picture. Deezer's artist search exposes artist images
 * (the iTunes musicArtist entity does not), so it is used here.
 */
export async function searchArtistImage(
  name: string
): Promise<{ url: string; ext: string } | null> {
  if (!name.trim()) return null
  const raw = await fetchText(
    `https://api.deezer.com/search/artist?q=${encodeURIComponent(name)}&limit=5`
  )
  if (!raw) return null
  const hit = pick(
    'artist',
    'deezer',
    { artist: '', album: '', title: '', name },
    raw
  )
  return hit ? { url: hit.url, ext: hit.ext } : null
}

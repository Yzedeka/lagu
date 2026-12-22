import { promises as fs } from 'node:fs'
import path from 'node:path'
import { parseFile } from 'music-metadata'
import type { Lyrics, Track } from '@shared/types'
import type { Store } from './store'
import {
  parseEmbeddedLyricsCore,
  parseLrcCore,
  pickExactLyricsCore,
  pickSearchLyricsCore
} from './core'

/**
 * Parse an LRC document, including Enhanced LRC word timings. The parser and
 * sorting rules live in Rust (`rust/lagu-core/src/lyrics.rs`).
 */
function parseLrc(content: string): Lyrics {
  return { ...parseLrcCore(content), source: 'lrc-file' }
}

async function readSidecarLrc(filePath: string): Promise<string | null> {
  const dir = path.dirname(filePath)
  const base = path.basename(filePath, path.extname(filePath))
  for (const name of [`${base}.lrc`, `${base}.LRC`]) {
    try {
      return await fs.readFile(path.join(dir, name), 'utf8')
    } catch {
      /* try next */
    }
  }
  return null
}

/**
 * Resolve lyrics for a track, preferring (in order):
 * user-imported .lrc -> sidecar .lrc next to the file -> embedded tags ->
 * cached online lyrics.
 */
export async function getLyrics(track: Track, store: Store): Promise<Lyrics> {
  const imported = await store.readImportedLyrics(track.id)
  if (imported) {
    const parsed = parseLrc(imported)
    if (parsed.lines.length > 0 || parsed.plain) {
      return { ...parsed, source: 'lrc-file', imported: true }
    }
  }

  const sidecar = await readSidecarLrc(track.locator)
  if (sidecar) {
    const parsed = parseLrc(sidecar)
    if (parsed.lines.length > 0 || parsed.plain) {
      return { ...parsed, source: 'lrc-file' }
    }
  }

  try {
    const meta = await parseFile(track.locator, { skipCovers: true, duration: false })
    const tags = JSON.stringify(meta.common.lyrics ?? [])
    const { found, ...embedded } = parseEmbeddedLyricsCore(tags)
    if (found) {
      return { ...embedded, source: 'embedded' }
    }
  } catch {
    /* ignore */
  }

  // Fall back to lyrics fetched online earlier (cached, never overwritten).
  const online = await store.readOnlineLyrics(track.id)
  if (online) {
    const parsed = parseLrc(online)
    if (parsed.lines.length > 0 || parsed.plain) {
      return { ...parsed, source: 'online' }
    }
  }

  return { synced: false, source: 'none', lines: [] }
}

// --- online lyrics (LRCLIB) ------------------------------------------------

const USER_AGENT = 'Lagu Music Player (local music player)'

async function fetchText(url: string, timeoutMs = 8000): Promise<string | null> {
  const controller = new AbortController()
  const timer = setTimeout(() => controller.abort(), timeoutMs)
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

/**
 * Look up lyrics online. Prefers timestamped (and word-level "Enhanced") LRC
 * from LRCLIB, falling back to plain lyrics. Candidate scoring and selection
 * happen in Rust; this function only builds URLs and fetches responses.
 */
export async function fetchOnlineLyrics(query: {
  artist: string
  title: string
  album?: string
  duration?: number
}): Promise<string | null> {
  const artist = query.artist && query.artist.toLowerCase() !== 'unknown artist' ? query.artist : ''
  const title = query.title ?? ''
  if (!title && !artist) return null

  // 1. Exact endpoint (needs artist + track + album).
  const exactParams = new URLSearchParams()
  if (artist) exactParams.set('artist_name', artist)
  if (title) exactParams.set('track_name', title)
  if (query.album) exactParams.set('album_name', query.album)
  const exactRaw = await fetchText(`https://lrclib.net/api/get?${exactParams.toString()}`)
  if (exactRaw) {
    const exact = pickExactLyricsCore(exactRaw)
    if (exact) return exact
  }

  // 2. Search + best match (scored in Rust).
  const searchParams = new URLSearchParams()
  if (title) searchParams.set('track_name', title)
  if (artist) searchParams.set('artist_name', artist)
  const pick = (payload: string | null) =>
    pickSearchLyricsCore(
      JSON.stringify({
        artist,
        title,
        duration: query.duration ?? 0,
        payload: payload ?? ''
      })
    )

  let picked = pick(
    await fetchText(`https://lrclib.net/api/search?${searchParams.toString()}`)
  )
  if (!picked.found && picked.empty) {
    const fallback = await fetchText(
      `https://lrclib.net/api/search?q=${encodeURIComponent(`${artist} ${title}`.trim())}`
    )
    if (fallback) picked = pick(fallback)
  }
  return picked.found ? picked.lyrics : null
}

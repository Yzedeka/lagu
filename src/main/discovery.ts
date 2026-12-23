/**
 * Online metadata discovery (host/transport side).
 *
 * The search plan, provider parsing, candidate scoring, duration matching,
 * popularity tie-breaks and fill-only patch rules all live in Rust
 * (`rust/lagu-core/src/discovery.rs`, exported through WASM). This module only
 * transports requests and validates the returned JSON before it reaches the
 * library. A future Tauri backend can call the same Rust functions directly or
 * keep using this small fetch adapter.
 */
import type {
  DiscoveredMetadata,
  DiscoveryProvider,
  MetadataDiscoveryResult,
  MetadataPatch,
  Track
} from '@shared/types'
import { isMusicVideoTrack } from '@shared/media'
import {
  evaluateDiscoveryCore,
  planDiscoveryCore,
  type DiscoveryMatchCore,
  type DiscoveryOutcomeCore,
  type DiscoveryPlanCore
} from './core'

const USER_AGENT = 'Lagu Music Player (local music player)'
const REQUEST_TIMEOUT_MS = 9000
const MAX_RESPONSE_CHARS = 2_000_000

const ITUNES_SEARCH = 'https://itunes.apple.com/search'
const DEEZER_SEARCH = 'https://api.deezer.com/search/track'
const DEEZER_TRACK = 'https://api.deezer.com/track'

function trackPayload(track: Track): Record<string, unknown> {
  return {
    title: track.title ?? '',
    artist: track.artist ?? '',
    album: track.album ?? '',
    albumArtist: track.albumArtist ?? '',
    year: track.year ?? null,
    trackNo: track.trackNo ?? null,
    genre: Array.isArray(track.genre) ? track.genre : [],
    duration: typeof track.duration === 'number' ? track.duration : null,
    isVideo: isMusicVideoTrack(track)
  }
}

/** Rust-built search plan: query, mode (title-only vs artist/title) and gaps. */
export function planForTrack(track: Track): DiscoveryPlanCore {
  return planDiscoveryCore(JSON.stringify(trackPayload(track)))
}

async function fetchText(url: string): Promise<string | null> {
  const controller = new AbortController()
  const timer = setTimeout(() => controller.abort(), REQUEST_TIMEOUT_MS)
  try {
    const response = await fetch(url, {
      signal: controller.signal,
      headers: { 'User-Agent': USER_AGENT, Accept: 'application/json' }
    })
    if (!response.ok) return null
    const text = await response.text()
    if (text.length === 0 || text.length > MAX_RESPONSE_CHARS) return null
    return text
  } catch {
    return null
  } finally {
    clearTimeout(timer)
  }
}

function itunesUrl(query: string, limit: number): string {
  return `${ITUNES_SEARCH}?term=${encodeURIComponent(query)}&entity=song&limit=${limit}`
}

function deezerUrl(query: string, limit: number): string {
  // RANKING order puts popular recordings first, which drives the title-only
  // rule (pick the most popular song with that name) and provides Deezer's
  // popularity rank for tie-breaks.
  return `${DEEZER_SEARCH}?q=${encodeURIComponent(query)}&order=RANKING&limit=${limit}`
}

function cleanText(value: unknown): string | undefined {
  if (typeof value !== 'string') return undefined
  const trimmed = value.replace(/\0/g, ' ').trim()
  return trimmed.length > 0 ? trimmed : undefined
}

function cleanYear(value: unknown): number | undefined {
  if (typeof value !== 'number' || !Number.isFinite(value)) return undefined
  const year = Math.trunc(value)
  return year >= 1850 && year <= 2100 ? year : undefined
}

function cleanTrackNo(value: unknown): number | undefined {
  if (typeof value !== 'number' || !Number.isFinite(value)) return undefined
  const trackNo = Math.trunc(value)
  return trackNo > 0 && trackNo < 1000 ? trackNo : undefined
}

function cleanGenre(value: unknown): string[] | undefined {
  if (!Array.isArray(value)) return undefined
  const list = value.map(cleanText).filter((item): item is string => Boolean(item))
  return list.length > 0 ? list : undefined
}

function toPatch(raw: Record<string, unknown> | undefined): MetadataPatch {
  const patch: MetadataPatch = {}
  if (!raw) return patch
  const title = cleanText(raw.title)
  if (title) patch.title = title
  const artist = cleanText(raw.artist)
  if (artist) patch.artist = artist
  const album = cleanText(raw.album)
  if (album) patch.album = album
  const albumArtist = cleanText(raw.albumArtist)
  if (albumArtist) patch.albumArtist = albumArtist
  const year = cleanYear(raw.year)
  if (year !== undefined) patch.year = year
  const trackNo = cleanTrackNo(raw.trackNo)
  if (trackNo !== undefined) patch.trackNo = trackNo
  const genre = cleanGenre(raw.genre)
  if (genre) patch.genre = genre
  return patch
}

function toMatch(raw: DiscoveryMatchCore | null | undefined): DiscoveredMetadata | undefined {
  if (!raw) return undefined
  const match: DiscoveredMetadata = {}
  const title = cleanText(raw.title)
  if (title) match.title = title
  const artist = cleanText(raw.artist)
  if (artist) match.artist = artist
  const album = cleanText(raw.album)
  if (album) match.album = album
  const albumArtist = cleanText(raw.albumArtist)
  if (albumArtist) match.albumArtist = albumArtist
  const year = cleanYear(raw.year)
  if (year !== undefined) match.year = year
  const trackNo = cleanTrackNo(raw.trackNo)
  if (trackNo !== undefined) match.trackNo = trackNo
  const genre = cleanGenre(raw.genre)
  if (genre) match.genre = genre
  if (typeof raw.duration === 'number' && Number.isFinite(raw.duration) && raw.duration > 0) {
    match.duration = raw.duration
  }
  return Object.keys(match).length > 0 ? match : undefined
}

function cleanProvider(value: unknown): DiscoveryProvider | undefined {
  return value === 'itunes' || value === 'deezer' || value === 'merged' ? value : undefined
}

function evaluate(
  track: Track,
  sources: { itunes?: string; deezer?: string; deezerDetail?: string },
  overwrite: boolean
): DiscoveryOutcomeCore {
  return evaluateDiscoveryCore(
    JSON.stringify({ track: trackPayload(track), overwrite, sources })
  )
}

/**
 * Look up one track and return the matched metadata plus the patch to apply.
 * Nothing is persisted here; `LibraryService` decides whether to write the
 * patch as a user-visible override.
 */
export async function discoverTrack(
  track: Track,
  overwrite = false
): Promise<MetadataDiscoveryResult> {
  const plan = planForTrack(track)
  if (!plan.query) {
    return { trackId: track.id, found: false, confidence: 0, reason: 'no-query', applied: false }
  }

  const limit = Math.max(1, Math.min(50, Math.trunc(Number(plan.limit)) || 15))
  const [itunes, deezer] = await Promise.all([
    fetchText(itunesUrl(plan.query, limit)),
    fetchText(deezerUrl(plan.query, limit))
  ])

  let outcome = evaluate(
    track,
    { itunes: itunes ?? undefined, deezer: deezer ?? undefined },
    overwrite
  )

  // Deezer search results omit release year and track position. When the
  // chosen release is a Deezer entry and those gaps matter, enrich it from the
  // track detail endpoint and evaluate once more.
  const detail = outcome.detail
  if (
    detail?.provider === 'deezer' &&
    typeof detail.id === 'string' &&
    /^\d+$/.test(detail.id)
  ) {
    const raw = await fetchText(`${DEEZER_TRACK}/${detail.id}`)
    if (raw) {
      outcome = evaluate(
        track,
        {
          itunes: itunes ?? undefined,
          deezer: deezer ?? undefined,
          deezerDetail: raw
        },
        overwrite
      )
    }
  }

  const found = Boolean(outcome.found)
  const result: MetadataDiscoveryResult = {
    trackId: track.id,
    found,
    confidence:
      typeof outcome.confidence === 'number' && Number.isFinite(outcome.confidence)
        ? outcome.confidence
        : 0,
    reason:
      typeof outcome.reason === 'string'
        ? outcome.reason
        : found
          ? 'matched'
          : 'no-match',
    applied: false
  }

  if (found) {
    const provider = cleanProvider(outcome.provider)
    if (provider) result.provider = provider
    const match = toMatch(outcome.match)
    if (match) result.match = match
    const patch = toPatch(outcome.patch)
    if (Object.keys(patch).length > 0) result.patch = patch
  }

  return result
}

import { useEffect, useState } from 'react'
import { api } from '@renderer/lib/laguApi'

const urls = new Map<string, string | null>()
const staleUrls = new Map<string, string | null>()
const pending = new Map<string, Promise<string | null>>()
let version = 0
const listeners = new Set<() => void>()

function notifyAll(): void {
  for (const notify of listeners) notify()
}

/**
 * Invalidate cached artwork URLs. Called when the library changes (e.g. after
 * an online cover lookup), so components re-request the current artwork. The
 * previous URLs stay available as a fallback so covers do not flash away while
 * the updated URL resolves.
 */
export function bumpArtworkVersion(): void {
  version += 1
  for (const [id, url] of urls) {
    if (url) staleUrls.set(id, url)
  }
  urls.clear()
  pending.clear()
  notifyAll()
}

interface ArtworkTrack {
  id: string
  artworkFile?: string
}

/**
 * Seed artwork URLs synchronously from library state so the first render of a
 * grid or album page already has the real artwork instead of a fallback tile.
 */
export function seedArtworkUrls(
  tracks: readonly ArtworkTrack[],
  baseUrl?: string | null
): void {
  if (!baseUrl) return
  let changed = false
  for (const track of tracks) {
    const next = track.artworkFile ? baseUrl + encodeURIComponent(track.artworkFile) : null
    if (!urls.has(track.id) || urls.get(track.id) !== next) {
      urls.set(track.id, next)
      changed = true
    }
  }
  if (changed) notifyAll()
}

function ensureArtwork(trackId: string): void {
  if (urls.has(trackId) || pending.has(trackId)) return
  const epoch = version
  const entry = api.track.artworkUrl(trackId).catch(() => null).then((result) => {
    if (epoch !== version) return result
    pending.delete(trackId)
    urls.set(trackId, result)
    if (result) staleUrls.set(trackId, result)
    notifyAll()
    return result
  })
  pending.set(trackId, entry)
}

export function useArtwork(trackId: string | null | undefined): string | null {
  const [revision, setRevision] = useState(0)

  useEffect(() => {
    const notify = (): void => setRevision((value) => value + 1)
    listeners.add(notify)
    return () => {
      listeners.delete(notify)
    }
  }, [])

  useEffect(() => {
    if (trackId) ensureArtwork(trackId)
  }, [trackId, revision])

  if (!trackId) return null
  if (urls.has(trackId)) return urls.get(trackId) ?? null
  return staleUrls.get(trackId) ?? null
}

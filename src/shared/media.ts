import type { Track } from './types'

/** Custom privileged scheme used to stream local files into the renderer. */
export const MEDIA_SCHEME = 'lagu'

/** Build a renderer-safe URL for an absolute local file path. */
export function mediaUrlFor(absolutePath: string): string {
  return `${MEDIA_SCHEME}://local/${encodeURIComponent(absolutePath)}`
}

interface TauriInternals {
  convertFileSrc?: (filePath: string, protocol?: string) => string
}

/** Resolve the URL an <audio> element should load for a track. */
export function playableUrl(track: Track): string {
  const tauri = (globalThis as { __TAURI_INTERNALS__?: TauriInternals }).__TAURI_INTERNALS__
  if (typeof tauri?.convertFileSrc === 'function') {
    return tauri.convertFileSrc(track.locator, 'asset')
  }
  return mediaUrlFor(track.locator)
}

const MUSIC_VIDEO_EXTENSIONS = new Set(['mp4', 'mov', 'm4v'])

/** True when the track's file is a music video container (MP4, MOV or M4V). */
export function isMusicVideoTrack(track: Track | null | undefined): boolean {
  if (!track) return false
  const clean = track.locator.split(/[?#]/, 1)[0] ?? track.locator
  const dot = clean.lastIndexOf('.')
  if (dot < 0) return false
  return MUSIC_VIDEO_EXTENSIONS.has(clean.slice(dot + 1).toLowerCase())
}

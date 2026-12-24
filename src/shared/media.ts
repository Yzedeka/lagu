import { convertFileSrc } from '@tauri-apps/api/core'
import type { Track } from './types'

/** Resolve the URL an <audio> or <video> element should load for a track. */
export function playableUrl(track: Track): string {
  return convertFileSrc(track.locator, 'asset')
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

import { useEffect, useRef } from 'react'
import type { Track } from '@shared/types'
import { playableUrl } from '@shared/media'
import { usePlaybackTime } from '@renderer/state/usePlaybackTime'

interface MusicVideoProps {
  track: Track
  playing: boolean
}

/**
 * Displays the current track's video in the Now Playing stage. The audio
 * engine remains the single audio source (so seek, crossfade, 8D audio and
 * the visualizer keep working); the muted video element follows its clock.
 */
export function MusicVideo({ track, playing }: MusicVideoProps) {
  const videoRef = useRef<HTMLVideoElement | null>(null)
  const time = usePlaybackTime()
  const src = playableUrl(track)

  const syncPlayback = (): void => {
    const video = videoRef.current
    if (!video) return
    // The engine is the only audio source; keep the video element silent even
    // if the browser's native media controls are involved.
    video.muted = true
    video.volume = 0
    if (video.readyState >= 1 && Math.abs(video.currentTime - time) > 0.25) {
      try {
        video.currentTime = time
      } catch {
        /* not seekable yet */
      }
    }
    if (playing) void video.play().catch(() => undefined)
    else video.pause()
  }

  useEffect(() => {
    const video = videoRef.current
    if (!video) return
    video.muted = true
    video.volume = 0
    if (playing) void video.play().catch(() => undefined)
    else video.pause()
  }, [playing, src])

  useEffect(() => {
    const video = videoRef.current
    if (!video || video.readyState < 1) return
    if (Math.abs(video.currentTime - time) > 0.35) {
      try {
        video.currentTime = time
      } catch {
        /* not seekable yet */
      }
    }
  }, [time, src])

  return (
    <video
      ref={videoRef}
      className="player-video__el"
      src={src}
      muted
      playsInline
      preload="auto"
      onLoadedMetadata={syncPlayback}
      onCanPlay={syncPlayback}
    />
  )
}

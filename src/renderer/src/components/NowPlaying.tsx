import type { KeyboardEvent, ReactNode } from 'react'
import type { Track } from '@shared/types'
import type { VisualizerBars, VisualizerStyle } from '@shared/types'
import { AlbumArt } from './AlbumArt'
import { MusicVideo } from './MusicVideo'
import { Visualizer } from './Visualizer'

interface NowPlayingProps {
  track: Track | null
  playing: boolean
  error: string | null
  showVisualizer: boolean
  visualizerStyle: VisualizerStyle
  visualizerBars: VisualizerBars
  /** When true the lyrics replace the disc or appear under a music video. */
  showLyrics: boolean
  /** When true the music video replaces the artwork in the centre stage. */
  showVideo: boolean
  /** Spin the artwork as a vinyl record; otherwise show a rounded album cover. */
  disc: boolean
  coverShape: 'rounded' | 'circle'
  /** Ordered artwork colours used by the visualizer. */
  colors: string[]
  lyricsSlot: ReactNode
  onOpenArtist: (name: string) => void
  onToggle: () => void
}

export function NowPlaying({
  track,
  playing,
  error,
  showVisualizer,
  visualizerStyle,
  visualizerBars,
  showLyrics,
  showVideo,
  disc,
  coverShape,
  colors,
  lyricsSlot,
  onOpenArtist,
  onToggle
}: NowPlayingProps) {
  const playHandlers = (): {
    role: 'button'
    tabIndex: number
    title: string
    'aria-label': string
    onClick: () => void
    onKeyDown: (event: KeyboardEvent<HTMLDivElement>) => void
  } => ({
    role: 'button',
    tabIndex: track ? 0 : -1,
    title: track ? (playing ? 'Pause' : 'Play') : 'Nothing playing',
    'aria-label': track ? (playing ? 'Pause' : 'Play') : 'Nothing playing',
    onClick: () => {
      if (track) onToggle()
    },
    onKeyDown: (event) => {
      if (track && (event.key === 'Enter' || event.key === ' ')) {
        event.preventDefault()
        onToggle()
      }
    }
  })

  const both = showVideo && showLyrics

  return (
    <div
      className={`player-screen ${showLyrics ? 'player-screen--lyrics' : ''} ${
        showVideo ? 'player-screen--video' : ''
      } ${both ? 'player-screen--video-lyrics' : ''}`}
    >
      <div className="player-stage">
        {showVideo && track ? (
          <div className={showLyrics ? 'player-video-lyrics' : 'player-disc-area'}>
            <div className="player-video" {...playHandlers()}>
              <MusicVideo key={track.id} track={track} playing={playing} />
            </div>
            {showLyrics && <div className="player-lyrics player-lyrics--split">{lyricsSlot}</div>}
          </div>
        ) : showLyrics ? (
          <div className="player-lyrics">{lyricsSlot}</div>
        ) : (
          <div className="player-disc-area">
            <div className="player-disc-wrap">
              {disc ? (
                <div
                  className={`player-vinyl ${playing ? 'player-vinyl--spinning' : ''} ${
                    track ? '' : 'player-vinyl--idle'
                  }`}
                  {...playHandlers()}
                >
                  <div className="player-vinyl__label">
                    <AlbumArt trackId={track?.id} className="player-vinyl__art" iconSize={64} />
                  </div>
                </div>
              ) : (
                <div
                  className={`player-cover ${track ? '' : 'player-cover--idle'} ${
                    coverShape === 'circle' ? 'player-cover--circle' : ''
                  }`}
                  {...playHandlers()}
                >
                  <AlbumArt trackId={track?.id} className="player-cover__art" iconSize={64} />
                </div>
              )}
            </div>
          </div>
        )}
      </div>

      <div className="player-meta">
        <h1 className="player-title" title={track?.title}>
          {track ? track.title : 'Nothing playing'}
        </h1>
        <div className="player-sub">
          {track ? (
            <>
              <button
                type="button"
                className="player-artist"
                title={`Open ${track.albumArtist || track.artist}`}
                onClick={() => onOpenArtist(track.albumArtist || track.artist)}
              >
                {track.artist}
              </button>
              {track.album && track.album !== 'Unknown Album' && (
                <span className="player-album"> - {track.album}</span>
              )}
            </>
          ) : (
            'Select a track from your library'
          )}
        </div>
      </div>

      {error && <div className="player-error">{error}</div>}

      {showVisualizer && (
        <div className="player-visualizer">
          <Visualizer
            playing={playing}
            colors={colors}
            style={visualizerStyle}
            barCount={visualizerBars}
          />
        </div>
      )}
    </div>
  )
}

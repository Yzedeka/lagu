import type { RepeatMode, Track } from '@shared/types'
import { AlbumArt } from './AlbumArt'
import {
  LyricsIcon,
  NextIcon,
  PauseIcon,
  PlayIcon,
  PrevIcon,
  QueueIcon,
  RepeatIcon,
  RepeatOneIcon,
  ShuffleIcon,
  VideoIcon,
  VolumeIcon,
  VolumeMuteIcon
} from '@renderer/icons'
import { Range } from './Range'
import { SeekBar } from './SeekBar'

interface BottomBarProps {
  track: Track | null
  playing: boolean
  duration: number
  volume: number
  muted: boolean
  shuffle: boolean
  repeat: RepeatMode
  queueOpen: boolean
  lyricsOpen: boolean
  videoAvailable: boolean
  videoOpen: boolean
  onToggle: () => void
  onNext: () => void
  onPrev: () => void
  onToggleShuffle: () => void
  onCycleRepeat: () => void
  onSeek: (seconds: number) => void
  onSetVolume: (value: number) => void
  onToggleMute: () => void
  onToggleQueue: () => void
  onToggleLyrics: () => void
  onToggleVideo: () => void
}

/**
 * Player bar: artwork with the play button over it, metadata and transport
 * controls on the left, the centred timeline, then volume and panel buttons.
 */
export function BottomBar({
  track,
  playing,
  duration,
  volume,
  muted,
  shuffle,
  repeat,
  queueOpen,
  lyricsOpen,
  videoAvailable,
  videoOpen,
  onToggle,
  onNext,
  onPrev,
  onToggleShuffle,
  onCycleRepeat,
  onSeek,
  onSetVolume,
  onToggleMute,
  onToggleQueue,
  onToggleLyrics,
  onToggleVideo
}: BottomBarProps) {
  const effectiveDuration = track?.duration && track.duration > 0 ? track.duration : duration || 0

  return (
    <footer className="player-bar" data-tour="player-bar">
      <div className="player-bar__now">
        <div className="player-bar__artwrap">
          <AlbumArt trackId={track?.id} className="player-bar__art" iconSize={20} />
          <button
            type="button"
            className="player-bar__play"
            title={playing ? 'Pause (Space)' : 'Play (Space)'}
            aria-label={playing ? 'Pause' : 'Play'}
            onClick={onToggle}
            disabled={!track}
          >
            {playing ? <PauseIcon size={20} /> : <PlayIcon size={20} />}
          </button>
        </div>
        <div className="player-bar__meta">
          <span className="player-bar__title" title={track?.title}>
            {track?.title ?? 'Nothing playing'}
          </span>
          <span className="player-bar__sub">{track?.artist ?? '-'}</span>
        </div>
        <div className="player-bar__transport" aria-label="Playback controls">
          <button
            type="button"
            className={`player-bar__ctl ${shuffle ? 'is-active' : ''}`}
            title={`Shuffle: ${shuffle ? 'on' : 'off'}`}
            aria-label="Shuffle"
            onClick={onToggleShuffle}
          >
            <ShuffleIcon size={19} />
          </button>
          <button
            type="button"
            className="player-bar__ctl"
            title="Previous (P)"
            aria-label="Previous"
            onClick={onPrev}
            disabled={!track}
          >
            <PrevIcon size={23} />
          </button>
          <button
            type="button"
            className="player-bar__ctl"
            title="Next (N)"
            aria-label="Next"
            onClick={onNext}
            disabled={!track}
          >
            <NextIcon size={23} />
          </button>
          <button
            type="button"
            className={`player-bar__ctl ${repeat !== 'off' ? 'is-active' : ''}`}
            title={`Repeat: ${repeat}`}
            aria-label="Repeat"
            onClick={onCycleRepeat}
          >
            {repeat === 'one' ? <RepeatOneIcon size={19} /> : <RepeatIcon size={19} />}
          </button>
        </div>
      </div>

      <div className="player-bar__center">
        <div className="player-bar__timeline">
          <SeekBar
            timeClass="player-bar__time"
            duration={effectiveDuration}
            onSeek={onSeek}
            disabled={!track || effectiveDuration <= 0}
          />
        </div>
      </div>

      <div className="player-bar__right">
        <div className="player-bar__volume">
          <button
            type="button"
            className="player-bar__icon"
            title={muted ? 'Unmute' : 'Mute'}
            aria-label={muted ? 'Unmute' : 'Mute'}
            onClick={onToggleMute}
          >
            {muted || volume === 0 ? <VolumeMuteIcon size={22} /> : <VolumeIcon size={22} />}
          </button>
          <Range
            className="range--volume range--gradient player-bar__vol-range"
            value={muted ? 0 : volume}
            max={1}
            onChange={(v) => {
              if (muted && v > 0) onToggleMute()
              onSetVolume(v)
            }}
            ariaLabel="Volume"
          />
        </div>

        <div className="player-bar__actions">
          {videoAvailable && (
            <button
              type="button"
              className={`player-bar__icon player-bar__video ${videoOpen ? 'is-active' : ''}`}
              title={videoOpen ? 'Hide music video' : 'Watch music video'}
              aria-label={videoOpen ? 'Hide music video' : 'Watch music video'}
              onClick={onToggleVideo}
            >
              <VideoIcon size={22} />
            </button>
          )}
          <button
            type="button"
            className={`player-bar__icon ${queueOpen ? 'is-active' : ''}`}
            title="Queue (Q)"
            aria-label="Queue"
            data-tour="queue"
            onClick={onToggleQueue}
          >
            <QueueIcon size={22} />
          </button>
          <button
            type="button"
            className={`player-bar__lyrics ${lyricsOpen ? 'is-active' : ''}`}
            title={lyricsOpen ? 'Hide lyrics (L)' : 'Show lyrics (L)'}
            aria-label={lyricsOpen ? 'Hide lyrics' : 'Show lyrics'}
            data-tour="lyrics"
            onClick={onToggleLyrics}
            disabled={!track}
          >
            <LyricsIcon size={22} />
          </button>
        </div>
      </div>
    </footer>
  )
}

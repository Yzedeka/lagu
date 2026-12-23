import { useMemo, useState } from 'react'
import type { Track } from '@shared/types'
import type { Album } from '@renderer/lib/album'
import { AlbumArt } from './AlbumArt'
import { VinylDisc } from './VinylDisc'
import { PauseIcon, PlayIcon } from '@renderer/icons'
import { ProfileSearch } from './ProfileSearch'
import { TrackList } from './TrackList'
import { formatTotalDuration } from '@renderer/lib/format'

interface AlbumViewProps {
  album: Album
  playing: boolean
  currentTrackId: string | null
  onPlayContext: (tracks: Track[], index: number) => void
  onToggle: () => void
  onPlayNext: (track: Track) => void
  onAddToQueue: (track: Track) => void
  onFindCover?: (track: Track) => void
  onContextMenu: (track: Track, x: number, y: number) => void
  onOpenArtist: (name: string) => void
  vinylAlbums?: boolean
}

export function AlbumView({
  album,
  playing,
  currentTrackId,
  onPlayContext,
  onToggle,
  onPlayNext,
  onAddToQueue,
  onFindCover,
  onContextMenu,
  onOpenArtist,
  vinylAlbums = true
}: AlbumViewProps) {
  const [query, setQuery] = useState('')
  const artTrack = album.tracks.find((t) => t.hasArtwork) ?? album.tracks[0]
  const playingHere = playing && album.tracks.some((t) => t.id === currentTrackId)

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase()
    if (!q) return album.tracks
    return album.tracks.filter(
      (t) => t.title.toLowerCase().includes(q) || t.artist.toLowerCase().includes(q)
    )
  }, [album.tracks, query])

  return (
    <div className="profile profile--album">
      <header className="profile__hero">
        {vinylAlbums ? (
          <div className="profile__artwrap profile__artwrap--vinyl">
            <VinylDisc seed={album.key} trackId={artTrack?.id} alwaysSpin />
            <div className="profile__art--vinyl-cover">
              <AlbumArt trackId={artTrack?.id} className="album-tile__img" iconSize={56} />
            </div>
          </div>
        ) : (
          <div className="profile__artwrap">
            <AlbumArt trackId={artTrack?.id} className="profile__art" iconSize={56} />
          </div>
        )}
        <div className="profile__info">
          <h1 className="profile__name">{album.name}</h1>
          <div className="profile__meta">
            <button
              type="button"
              className="profile__artist-link"
              onClick={() => onOpenArtist(album.artist)}
            >
              {album.artist}
            </button>
            {album.year ? (
              <>
                <span className="profile__meta-dot">{'\u00b7'}</span>
                <span>{album.year}</span>
              </>
            ) : null}
            <span className="profile__meta-dot">{'\u00b7'}</span>
            <span>
              {album.tracks.length} track{album.tracks.length === 1 ? '' : 's'}
            </span>
            <span className="profile__meta-dot">{'\u00b7'}</span>
            <span>{formatTotalDuration(album.duration)}</span>
          </div>
          <div className="profile__actions">
            <button
              type="button"
              className="play-btn"
              title={playingHere ? 'Pause' : 'Play album'}
              disabled={album.tracks.length === 0}
              onClick={() => (playingHere ? onToggle() : onPlayContext(album.tracks, 0))}
            >
              {playingHere ? <PauseIcon size={21} /> : <PlayIcon size={21} />}
            </button>
          </div>
        </div>
      </header>

      <div className="profile__toolbar">
        <ProfileSearch
          value={query}
          placeholder="Search this album..."
          onChange={setQuery}
          onClear={() => setQuery('')}
        />
      </div>

      <div className="profile__body">
        <TrackList
          tracks={filtered}
          currentTrackId={currentTrackId}
          showAlbum={false}
          showArtwork={false}
          onPlay={(i) => onPlayContext(filtered, i)}
          onPlayNext={onPlayNext}
          onAddToQueue={onAddToQueue}
          onFindCover={onFindCover}
          onContextMenu={onContextMenu}
          emptyMessage={query ? 'No matching tracks.' : 'No tracks.'}
        />
      </div>
    </div>
  )
}

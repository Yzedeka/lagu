import { useMemo, useState } from 'react'
import type { Track } from '@shared/types'
import type { Album } from '@renderer/lib/album'
import { AlbumArt } from './AlbumArt'
import { PauseIcon, PlayIcon, SearchIcon } from '@renderer/icons'
import { SearchBar } from './SearchBar'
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
  onOpenArtist
}: AlbumViewProps) {
  const [query, setQuery] = useState('')
  const [searchOpen, setSearchOpen] = useState(false)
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
        <div className="profile__artwrap">
          <AlbumArt trackId={artTrack?.id} className="profile__art" iconSize={56} />
        </div>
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
        {searchOpen ? (
          <SearchBar
            value={query}
            placeholder="Search this album..."
            compact
            autoFocus
            onChange={setQuery}
            onSubmit={() => undefined}
            onClear={() => {
              setQuery('')
              setSearchOpen(false)
            }}
          />
        ) : (
          <button
            type="button"
            className="profile__search-btn"
            title="Search this album"
            aria-label="Search this album"
            onClick={() => setSearchOpen(true)}
          >
            <SearchIcon size={18} />
          </button>
        )}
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

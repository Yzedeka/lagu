import type { Track } from '@shared/types'
import type { Album } from '@renderer/lib/album'
import { AlbumArt } from './AlbumArt'
import { VinylDisc } from './VinylDisc'
import { PlayIcon } from '@renderer/icons'

interface AlbumGridProps {
  albums: Album[]
  /** Show a vinyl record peeking out from behind each cover. */
  vinylAlbums?: boolean
  onOpen: (album: Album) => void
  onPlay: (album: Album) => void
  onContextMenu?: (album: Album, x: number, y: number) => void
}

function artworkTrack(album: Album): string {
  const withArt = album.tracks.find((t: Track) => t.hasArtwork)
  return (withArt ?? album.tracks[0])?.id ?? ''
}

export function AlbumGrid({ albums, vinylAlbums = true, onOpen, onPlay, onContextMenu }: AlbumGridProps) {
  return (
    <div className={`album-grid${vinylAlbums ? ' album-grid--vinyl' : ''}`}>
      {albums.map((album) => (
        <div
          key={album.key}
          className={`album-tile${vinylAlbums ? ' album-tile--vinyl' : ''}`}
          role="button"
          tabIndex={0}
          onClick={() => onOpen(album)}
          onContextMenu={(e) => {
            if (!onContextMenu) return
            e.preventDefault()
            onContextMenu(album, e.clientX, e.clientY)
          }}
          onKeyDown={(e) => {
            if (e.key === 'Enter') onOpen(album)
          }}
        >
          <div
            className={`album-tile__art ${
              vinylAlbums ? 'album-tile__art--vinyl' : 'album-tile__art--cover'
            }`}
          >
            {vinylAlbums && <VinylDisc seed={album.key} trackId={artworkTrack(album)} />}
            {vinylAlbums ? (
              <div className="album-tile__cover">
                <AlbumArt trackId={artworkTrack(album)} className="album-tile__img" iconSize={28} />
              </div>
            ) : (
              <AlbumArt trackId={artworkTrack(album)} className="album-tile__img" iconSize={28} />
            )}
            <button
              type="button"
              className="album-tile__play"
              title="Play album"
              aria-label={`Play ${album.name}`}
              onClick={(e) => {
                e.stopPropagation()
                onPlay(album)
              }}
            >
              <PlayIcon size={13} filled />
            </button>
          </div>
          <div className="album-tile__name" title={album.name}>
            {album.name}
          </div>
          <div className="album-tile__artist" title={album.artist}>
            {album.artist}
          </div>
        </div>
      ))}
    </div>
  )
}

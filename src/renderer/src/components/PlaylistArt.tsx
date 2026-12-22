import type { Playlist, Track } from '@shared/types'
import { AlbumArt } from './AlbumArt'
import { PlaylistIcon } from '@renderer/icons'
import { usePlaylistCover } from '@renderer/state/usePlaylistCover'

interface PlaylistArtProps {
  playlist: Playlist
  byId: Map<string, Track>
  className: string
  iconSize?: number
}

/**
 * Playlist cover: the custom cover if set, otherwise a 2x2 mosaic of the first
 * four track/album covers (similar to Spotify's playlist fallback).
 */
export function PlaylistArt({ playlist, byId, className, iconSize = 28 }: PlaylistArtProps) {
  const custom = usePlaylistCover(playlist.cover)

  if (custom) {
    return <img className={`art ${className}`} src={custom} alt="" draggable={false} />
  }

  const tracks = playlist.trackIds
    .map((id) => byId.get(id))
    .filter((track): track is Track => Boolean(track))
    .slice(0, 4)

  if (tracks.length > 0) {
    const tileIcon = Math.max(12, Math.round(iconSize / 3))
    return (
      <div className={`playlist-mosaic ${className}`}>
        {[0, 1, 2, 3].map((slot) => {
          const track = tracks[slot]
          return track ? (
            <AlbumArt key={slot} trackId={track.id} className="playlist-mosaic__tile" iconSize={tileIcon} />
          ) : (
            <div key={slot} className="playlist-mosaic__tile playlist-mosaic__tile--empty" />
          )
        })}
      </div>
    )
  }

  return (
    <div className={`art art--fallback ${className}`}>
      <PlaylistIcon size={iconSize} />
    </div>
  )
}

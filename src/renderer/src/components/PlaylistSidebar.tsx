import type { Playlist, Track } from '@shared/types'
import { PlaylistArt } from './PlaylistArt'

interface PlaylistSidebarProps {
  playlists: Playlist[]
  byId: Map<string, Track>
  activeId: string | null
  onOpen: (id: string) => void
}

/** Compact left panel listing the user's playlists (shown only when enabled). */
export function PlaylistSidebar({ playlists, byId, activeId, onOpen }: PlaylistSidebarProps) {
  return (
    <aside className="playlist-sidebar" aria-label="Playlists">
      <div className="playlist-sidebar__list">
        {playlists.map((playlist) => (
          <button
            key={playlist.id}
            type="button"
            className={`playlist-sidebar__item ${playlist.id === activeId ? 'is-active' : ''}`}
            title={playlist.name}
            onClick={() => onOpen(playlist.id)}
          >
            <PlaylistArt
              playlist={playlist}
              byId={byId}
              className="playlist-sidebar__art"
              iconSize={15}
            />
            <span className="playlist-sidebar__name">{playlist.name}</span>
          </button>
        ))}
      </div>
    </aside>
  )
}

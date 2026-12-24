import simpleLaguIcon from '@renderer/icons/simple-lagu-icon.png'
import { FolderIcon, SettingsIcon } from '@renderer/icons'
import type { Playlist, Track } from '@shared/types'
import type { SidebarSelection } from '@renderer/lib/navigation'
import { GlobalSearch } from './GlobalSearch'

interface TopBarProps {
  selection: SidebarSelection
  onNowPlaying: () => void
  onSettings: () => void
  onLibrary: () => void
  tracks: Track[]
  playlists: Playlist[]
  onPlayTrack: (track: Track) => void
  onOpenAlbum: (albumKey: string) => void
  onOpenArtist: (name: string) => void
  onOpenPlaylist: (id: string) => void
}

const BROWSE: SidebarSelection[] = ['library', 'albums', 'artists', 'playlists', 'folders']

/** Slim top bar: settings + library on the left, brand mark centred, live search on the right. */
export function TopBar({
  selection,
  onNowPlaying,
  onSettings,
  onLibrary,
  tracks,
  playlists,
  onPlayTrack,
  onOpenAlbum,
  onOpenArtist,
  onOpenPlaylist
}: TopBarProps) {
  return (
    <header className="topbar">
      <div className="topbar__side topbar__side--left">
        <button
          type="button"
          className={`topbar__icon ${selection === 'settings' ? 'is-active' : ''}`}
          title="Settings (Ctrl+,)"
          aria-label="Settings"
          data-tour="settings"
          onClick={onSettings}
        >
          <SettingsIcon size={27} />
        </button>
        <button
          type="button"
          className={`topbar__icon ${BROWSE.includes(selection) ? 'is-active' : ''}`}
          title="Library"
          aria-label="Library"
          data-tour="library"
          onClick={onLibrary}
        >
          <FolderIcon size={27} />
        </button>
      </div>

      <button
        type="button"
        className="topbar__brand"
        title="Now Playing"
        aria-label="Now Playing"
        data-tour="now-playing"
        onClick={onNowPlaying}
      >
        <img src={simpleLaguIcon} alt="Lagu" draggable={false} />
      </button>

      <div className="topbar__side topbar__side--right">
        <GlobalSearch
          tracks={tracks}
          playlists={playlists}
          onPlayTrack={onPlayTrack}
          onOpenAlbum={onOpenAlbum}
          onOpenArtist={onOpenArtist}
          onOpenPlaylist={onOpenPlaylist}
        />
      </div>
    </header>
  )
}

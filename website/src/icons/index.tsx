import tuxUrl from '@/assets/tux.svg'
import { Icon, type IconProps } from './Icon'

export const PaletteIcon = (p: IconProps) => <Icon name="palette" {...p} />
export const LibraryIcon = (p: IconProps) => <Icon name="library_music" {...p} />
export const SearchIcon = (p: IconProps) => <Icon name="search" {...p} />
export const QueueIcon = (p: IconProps) => <Icon name="queue_music" {...p} />
export const PlaylistIcon = (p: IconProps) => <Icon name="playlist_play" {...p} />
export const LyricsIcon = (p: IconProps) => <Icon name="lyrics" {...p} />
export const SettingsIcon = (p: IconProps) => <Icon name="settings" {...p} />
export const GraphicEqIcon = (p: IconProps) => <Icon name="graphic_eq" {...p} />
export const KeyboardIcon = (p: IconProps) => <Icon name="keyboard" {...p} />
export const LayersIcon = (p: IconProps) => <Icon name="layers" {...p} />
export const BoltIcon = (p: IconProps) => <Icon name="bolt" {...p} />
export const ShieldIcon = (p: IconProps) => <Icon name="shield" {...p} />
export const DownloadIcon = (p: IconProps) => <Icon name="download" {...p} />
export const MusicIcon = (p: IconProps) => <Icon name="music_note" {...p} />
export const WindowsIcon = (p: IconProps) => <Icon name="desktop_windows" {...p} />
export const AppleIcon = (p: IconProps) => <Icon name="laptop_mac" {...p} />
/** Tux - the official mascot art (Tux.svg, public domain, via Wikimedia). */
export const LinuxIcon = ({ size = 18, className, style }: IconProps) => (
  <img
    src={tuxUrl}
    alt=""
    aria-hidden
    draggable={false}
    className={className}
    style={{ height: size, width: 'auto', display: 'block', ...style }}
  />
)

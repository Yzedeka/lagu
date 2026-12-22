import type { ComponentType } from 'react'
import type { IconProps } from '@/icons/Icon'
import {
  BoltIcon,
  LibraryIcon,
  LyricsIcon,
  PaletteIcon,
  PlaylistIcon,
  QueueIcon,
  SearchIcon,
  SettingsIcon,
  ShieldIcon
} from '@/icons'

interface Feature {
  icon: ComponentType<IconProps>
  title: string
  text: string
}

const FEATURES: Feature[] = [
  {
    icon: PaletteIcon,
    title: 'Colours from the cover',
    text: 'The playing artwork drives the accent, visualizer, timeline gradient and text contrast. You can also pin one colour you like.'
  },
  {
    icon: LibraryIcon,
    title: 'A library that stays yours',
    text: 'Point Lagu at folders you already own. It scans tags, artwork and durations into a local index; files are never moved, renamed or rewritten.'
  },
  {
    icon: SearchIcon,
    title: 'Search that keeps up',
    text: 'One button grows into a live search field. Songs, albums, artists and playlists appear as you type.'
  },
  {
    icon: QueueIcon,
    title: 'A queue you can shape',
    text: 'Reorder, remove, play next or add to queue. Shuffle keeps an order you can come back to.'
  },
  {
    icon: PlaylistIcon,
    title: 'Playlists with real covers',
    text: 'Pick a custom cover or let Lagu build a 2×2 mosaic from the first four tracks. Toggle the sidebar with V.'
  },
  {
    icon: LyricsIcon,
    title: 'Lyrics that follow',
    text: 'Synced LRC and embedded lyrics, per-track offsets, simple .lrc import and optional online lookup.'
  },
  {
    icon: SettingsIcon,
    title: 'Make it feel like yours',
    text: 'Four themes, corner radius, density, fonts, zoom and rebindable keys. Every option changes the app live.'
  },
  {
    icon: ShieldIcon,
    title: 'Plays offline, stays local',
    text: 'No account, no cloud, no lock-in. Your library, playlists, covers and settings live on your machine.'
  },
  {
    icon: BoltIcon,
    title: 'Small Rust/WASM core',
    text: 'Library grouping, queue logic and artwork palettes run in a compact Rust core compiled to WebAssembly.'
  }
]

export function Features() {
  return (
    <section className="section" id="features">
      <div className="section-head-row">
        <h2 className="section-title">Features</h2>
      </div>

      <div className="features-grid">
        {FEATURES.map(({ icon: Icon, title, text }) => (
          <article className="feature" key={title}>
            <div className="feature__head">
              <span className="feature__icon">
                <Icon size={18} />
              </span>
              <h3>{title}</h3>
            </div>
            <p>{text}</p>
          </article>
        ))}
      </div>
    </section>
  )
}

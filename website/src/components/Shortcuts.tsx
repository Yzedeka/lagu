import type { ComponentType } from 'react'
import type { IconProps } from '@/icons/Icon'
import { GraphicEqIcon, KeyboardIcon, LayersIcon } from '@/icons'

interface Shortcut {
  /** One entry per alternative; each entry lists the keys pressed together. */
  combos: string[][]
  label: string
}

interface ShortcutGroup {
  title: string
  icon: ComponentType<IconProps>
  items: Shortcut[]
}

const GROUPS: ShortcutGroup[] = [
  {
    title: 'Player',
    icon: GraphicEqIcon,
    items: [
      { combos: [['Space']], label: 'Play / pause' },
      { combos: [['N']], label: 'Next track' },
      { combos: [['P']], label: 'Previous track' },
      { combos: [['M']], label: 'Mute / unmute' },
      { combos: [['S']], label: 'Toggle shuffle' },
      { combos: [['R']], label: 'Cycle repeat mode' }
    ]
  },
  {
    title: 'Views',
    icon: LayersIcon,
    items: [
      { combos: [['L']], label: 'Show / hide lyrics' },
      { combos: [['Q']], label: 'Show / hide queue' },
      { combos: [['B']], label: 'Toggle library view' },
      { combos: [['V']], label: 'Toggle playlists sidebar' },
      { combos: [['F']], label: 'Fullscreen' },
      { combos: [['0']], label: 'Go to Now Playing' },
      { combos: [['1']], label: 'Library (Songs)' },
      { combos: [['2']], label: 'Albums' },
      { combos: [['3']], label: 'Artists' },
      { combos: [['4']], label: 'Folders' },
      { combos: [['?']], label: 'Show / hide shortcut help' }
    ]
  },
  {
    title: 'Fixed controls',
    icon: KeyboardIcon,
    items: [
      { combos: [['←'], ['→']], label: 'Seek back / forward 5s' },
      { combos: [['↑'], ['↓']], label: 'Volume up / down' },
      { combos: [['Ctrl', '←'], ['Ctrl', '→']], label: 'Previous / next track' },
      { combos: [['Ctrl', ',']], label: 'Open settings' },
      { combos: [['Ctrl', '='], ['Ctrl', '-']], label: 'Zoom in / out' },
      { combos: [['Ctrl', '0']], label: 'Reset zoom' },
      { combos: [['Esc']], label: 'Close overlay / exit fullscreen' }
    ]
  }
]

function Keys({ combos }: { combos: string[][] }) {
  return (
    <span className="keys">
      {combos.map((combo, comboIndex) => (
        <span className="keys__combo" key={comboIndex}>
          {comboIndex > 0 && <span className="keys__or">/</span>}
          {combo.map((key) => (
            <kbd key={key}>{key}</kbd>
          ))}
        </span>
      ))}
    </span>
  )
}

export function Shortcuts() {
  return (
    <section className="section" id="shortcuts">
      <div className="section-head-row">
        <h2 className="section-title">Shortcuts</h2>
      </div>

      <div className="shortcuts-grid">
        {GROUPS.map(({ title, icon: Icon, items }) => (
          <div className="keys-group" key={title}>
            <h3 className="keys-group__title">
              <Icon size={16} />
              {title}
            </h3>
            <div className="keys-list">
              {items.map((item) => (
                <div className="key-row" key={item.label}>
                  <span className="key-row__label">{item.label}</span>
                  <Keys combos={item.combos} />
                </div>
              ))}
            </div>
          </div>
        ))}
      </div>
    </section>
  )
}

import type { ComponentProps } from 'react'
import type { PinnedItem } from '@shared/types'
import type { BrowseSection } from '@renderer/lib/navigation'
import { Browse } from './Browse'
import { PinIcon } from '@renderer/icons'

type BrowseProps = ComponentProps<typeof Browse>

interface LibraryViewProps extends BrowseProps {
  onSectionChange: (section: BrowseSection) => void
  pinned: PinnedItem[]
  onActivatePin: (pin: PinnedItem) => void
  /** Bumped to remount the inner browser when navigating from outside. */
  resetKey: number
}

const TABS: { id: BrowseSection; label: string }[] = [
  { id: 'library', label: 'Songs' },
  { id: 'albums', label: 'Albums' },
  { id: 'artists', label: 'Artists' },
  { id: 'playlists', label: 'Playlists' },
  { id: 'folders', label: 'Folders' }
]

/** Library browser reached from the folder button in the top bar. */
export function LibraryView(props: LibraryViewProps) {
  const { onSectionChange, pinned, onActivatePin, resetKey, section, ...browse } = props

  return (
    <div className="library-view">
      <div className="library-view__bar">
        <nav className="library-view__tabs" role="tablist" aria-label="Library sections">
          {TABS.map((tab) => (
            <button
              key={tab.id}
              type="button"
              role="tab"
              aria-selected={section === tab.id}
              className={`library-tab ${section === tab.id ? 'is-active' : ''}`}
              onClick={() => onSectionChange(tab.id)}
            >
              {tab.label}
            </button>
          ))}
        </nav>
      </div>

      {pinned.length > 0 && (
        <div className="library-view__pins">
          {pinned.map((pin) => (
            <button
              key={pin.id}
              type="button"
              className="library-pin"
              title={pin.subtitle ? `${pin.label} - ${pin.subtitle}` : pin.label}
              onClick={() => onActivatePin(pin)}
            >
              <PinIcon size={13} />
              <span>{pin.label}</span>
            </button>
          ))}
        </div>
      )}

      <Browse key={resetKey} section={section} {...browse} />
    </div>
  )
}

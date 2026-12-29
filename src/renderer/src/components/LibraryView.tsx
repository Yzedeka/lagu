import type { ComponentProps } from 'react'
import type { BrowseSection } from '@renderer/lib/navigation'
import { Browse } from './Browse'

type BrowseProps = ComponentProps<typeof Browse>

interface LibraryViewProps extends BrowseProps {
  onSectionChange: (section: BrowseSection) => void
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
  const { onSectionChange, resetKey, section, ...browse } = props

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

      <Browse key={resetKey} section={section} {...browse} />
    </div>
  )
}

import { useEffect, useRef, useState, type CSSProperties, type ReactNode } from 'react'
import {
  CheckIcon,
  FolderIcon,
  QueueIcon,
  SearchIcon,
  SettingsIcon
} from '@renderer/icons'
import appIconUrl from '@renderer/icons/app_icon.png'

interface TourStep {
  id: string
  title: string
  body: string
  icon: ReactNode
  targets?: string[]
}

const STEPS: TourStep[] = [
  {
    id: 'welcome',
    title: 'Welcome to Lagu',
    body: 'A fast local music player for the files you already own. No account, no cloud, no streaming. Here is the quick tour.',
    icon: <img className="quick-tour__logo" src={appIconUrl} alt="" draggable={false} />
  },
  {
    id: 'folders',
    title: 'Add your music',
    body: 'Point Lagu at a folder and it scans tags, covers and durations automatically. Click Add folder, choose a folder, and your songs are ready to play. Already have music? Use Library to browse it or add more folders later.',
    icon: <FolderIcon size={24} />,
    targets: ['[data-tour="add-folder"]', '[data-tour="library"]']
  },
  {
    id: 'player',
    title: 'Play and follow lyrics',
    body: 'Use the player bar to play, seek, shuffle or cycle repeat. Turn on lyrics to see synced lines, or open the queue to jump around your listening session.',
    icon: <QueueIcon size={24} />,
    targets: ['[data-tour="player-bar"]']
  },
  {
    id: 'search',
    title: 'Find anything fast',
    body: 'Search jumps straight to songs, albums, artists and playlists from anywhere in the app. Press ? at any time to see all keyboard shortcuts.',
    icon: <SearchIcon size={24} />,
    targets: ['[data-tour="search"]']
  },
  {
    id: 'settings',
    title: 'Make it yours',
    body: 'Themes, artwork-driven colours, album sorting, keybindings and online lookup switches all live in Settings. Everything is saved locally in your Lagu data folder, and your audio files are never modified.',
    icon: <SettingsIcon size={24} />,
    targets: ['[data-tour="settings"]']
  }
]

interface RectBox {
  top: number
  left: number
  width: number
  height: number
  bottom: number
}

function sameRect(a: RectBox | null, b: RectBox | null): boolean {
  if (a === b) return true
  if (!a || !b) return false
  return (
    Math.abs(a.top - b.top) < 1 &&
    Math.abs(a.left - b.left) < 1 &&
    Math.abs(a.width - b.width) < 1 &&
    Math.abs(a.height - b.height) < 1
  )
}

interface QuickTourProps {
  onClose: () => void
}

/** First-run quick tour highlighting the main areas of the app. */
export function QuickTour({ onClose }: QuickTourProps) {
  const [index, setIndex] = useState(0)
  const [rect, setRect] = useState<RectBox | null>(null)
  const cardRef = useRef<HTMLDivElement | null>(null)
  const step = STEPS[index]
  const isLast = index === STEPS.length - 1

  const next = (): void => {
    if (isLast) onClose()
    else setIndex((value) => Math.min(STEPS.length - 1, value + 1))
  }

  const back = (): void => setIndex((value) => Math.max(0, value - 1))

  useEffect(() => {
    const targets = step.targets
    if (!targets || targets.length === 0) {
      setRect(null)
      return
    }
    let cancelled = false
    const update = (): void => {
      if (cancelled) return
      let element: Element | null = null
      for (const selector of targets) {
        element = document.querySelector(selector)
        if (element) break
      }
      if (!element) {
        setRect((prev) => (prev === null ? prev : null))
        return
      }
      const box = element.getBoundingClientRect()
      const nextRect: RectBox = {
        top: box.top,
        left: box.left,
        width: box.width,
        height: box.height,
        bottom: box.bottom
      }
      setRect((prev) => (sameRect(prev, nextRect) ? prev : nextRect))
    }
    update()
    const timer = window.setInterval(update, 150)
    window.addEventListener('resize', update)
    window.addEventListener('scroll', update, true)
    return () => {
      cancelled = true
      window.clearInterval(timer)
      window.removeEventListener('resize', update)
      window.removeEventListener('scroll', update, true)
    }
  }, [index, step.targets])

  useEffect(() => {
    const onKey = (event: KeyboardEvent): void => {
      if (event.key === 'Escape') {
        event.preventDefault()
        event.stopPropagation()
        onClose()
      } else if (event.key === 'ArrowRight') {
        event.preventDefault()
        event.stopPropagation()
        next()
      } else if (event.key === 'ArrowLeft') {
        event.preventDefault()
        event.stopPropagation()
        back()
      }
    }
    window.addEventListener('keydown', onKey, true)
    return () => window.removeEventListener('keydown', onKey, true)
  })

  const cardWidth = Math.min(360, window.innerWidth - 32)
  const cardHeight = cardRef.current?.offsetHeight ?? 236
  let cardStyle: CSSProperties
  if (rect) {
    const spaceBelow = window.innerHeight - rect.bottom
    const below = spaceBelow >= cardHeight + 24 || spaceBelow >= rect.top
    const maxLeft = Math.max(16, window.innerWidth - cardWidth - 16)
    const left = Math.min(Math.max(16, rect.left + rect.width / 2 - cardWidth / 2), maxLeft)
    const rawTop = below ? rect.bottom + 16 : rect.top - cardHeight - 16
    const top = Math.min(Math.max(16, rawTop), Math.max(16, window.innerHeight - cardHeight - 16))
    cardStyle = { top, left, width: cardWidth }
  } else {
    cardStyle = { width: cardWidth }
  }

  return (
    <div className="quick-tour" role="dialog" aria-modal="true" aria-label="Quick tour">
      {rect ? (
        <div
          className="quick-tour__spotlight"
          style={{
            top: Math.max(0, rect.top - 6),
            left: Math.max(0, rect.left - 6),
            width: rect.width + 12,
            height: rect.height + 12
          }}
        />
      ) : (
        <div className="quick-tour__backdrop" />
      )}

      <div
        ref={cardRef}
        className={`quick-tour__card ${rect ? '' : 'quick-tour__card--center'}`}
        style={cardStyle}
      >
        <div className="quick-tour__head">
          <span className="quick-tour__eyebrow">Quick tour</span>
          <button type="button" className="quick-tour__skip" onClick={onClose}>
            Skip
          </button>
        </div>

        <div className="quick-tour__icon">{step.icon}</div>
        <h2 className="quick-tour__title">{step.title}</h2>
        <p className="quick-tour__body">{step.body}</p>

        <div className="quick-tour__footer">
          <div className="quick-tour__dots" aria-hidden>
            {STEPS.map((entry, dot) => (
              <span
                key={entry.id}
                className={`quick-tour__dot ${dot === index ? 'is-active' : ''} ${
                  dot < index ? 'is-done' : ''
                }`}
              />
            ))}
          </div>
          <div className="quick-tour__actions">
            {index > 0 && (
              <button type="button" className="ghost-btn" onClick={back}>
                Back
              </button>
            )}
            <button type="button" className="primary-btn" onClick={next} autoFocus>
              {isLast ? (
                <>
                  <CheckIcon size={15} /> Get started
                </>
              ) : (
                'Next'
              )}
            </button>
          </div>
        </div>
      </div>
    </div>
  )
}

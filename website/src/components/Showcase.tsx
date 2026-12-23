import { useEffect, useState } from 'react'

interface View {
  id: string
  label: string
  title: string
  blurb: string
  image: string
}

const VIEWS: View[] = [
  {
    id: 'now',
    label: 'Now Playing',
    title: 'Now Playing',
    blurb:
      'A slightly rounded album cover or an optional spinning vinyl disc, artwork-matched colours and a calm spectrum visualizer that moves with the track.',
    image: '/screenshots/now-playing.png'
  },
  {
    id: 'library',
    label: 'Library',
    title: 'Songs',
    blurb:
      'Every track from your folders with artwork, artist, album and duration. Switch between grid and list views, or jump to albums, artists, playlists and folders from one bar.',
    image: '/screenshots/library.png'
  },
  {
    id: 'search',
    label: 'Search',
    title: 'Search',
    blurb:
      'The search button grows into a live field. Songs, albums, artists and playlists show up as you type. Click a result to play it or open it.',
    image: '/screenshots/search.png'
  },
  {
    id: 'queue',
    label: 'Queue',
    title: 'Queue',
    blurb:
      'A resizable panel showing what plays next. Reorder, remove or jump straight to a track, and pick the queue up again next time you open Lagu.',
    image: '/screenshots/queue.png'
  },
  {
    id: 'playlists',
    label: 'Playlists',
    title: 'Playlists',
    blurb:
      'Give a playlist its own cover or let Lagu build a 2×2 mosaic from the first four tracks. Toggle the playlists sidebar with V to keep collections one click away.',
    image: '/screenshots/playlists.png'
  },
  {
    id: 'lyrics',
    label: 'Lyrics',
    title: 'Lyrics',
    blurb:
      'Line-synced lyrics light up the current line on Now Playing, and can sit right under a music video. Fine-tune the offset, import an .lrc file or use the pencil actions to edit or clear them.',
    image: '/screenshots/lyrics.png'
  },
  {
    id: 'albums',
    label: 'Albums',
    title: 'Albums',
    blurb:
      'Your library grouped into albums, sorted the way you like. Artwork comes from your files first, with optional online lookups when something is missing.',
    image: '/screenshots/albums.png'
  },
  {
    id: 'artists',
    label: 'Artists',
    title: 'Artists',
    blurb:
      'Artist cards built from the tags in your library, with photos fetched online when artwork lookups are enabled.',
    image: '/screenshots/artists.png'
  },
  {
    id: 'settings',
    label: 'Settings',
    title: 'Settings',
    blurb:
      'Themes, accent colour, corner radius, density, fonts, zoom, lyrics options, keybinds and storage. Every switch is wired up and changes the app live.',
    image: '/screenshots/settings.png'
  }
]

const INTERVAL_MS = 5000

/** A hands-on tour of real 2560 × 1440 captures from the app. */
export function Showcase() {
  const [activeId, setActiveId] = useState(VIEWS[0].id)
  const index = Math.max(
    0,
    VIEWS.findIndex((entry) => entry.id === activeId)
  )
  const view = VIEWS[index]

  useEffect(() => {
    const timer = window.setTimeout(() => {
      setActiveId((current) => {
        const currentIndex = VIEWS.findIndex((entry) => entry.id === current)
        return VIEWS[(currentIndex + 1) % VIEWS.length].id
      })
    }, INTERVAL_MS)
    return () => window.clearTimeout(timer)
  }, [activeId])

  return (
    <section className="section showcase" id="screens">
      <div className="showcase__bar">
        <div className="showcase__tabs" role="tablist" aria-label="App screenshots">
          {VIEWS.map((entry) => (
            <button
              key={entry.id}
              type="button"
              role="tab"
              aria-selected={entry.id === view.id}
              className={`showcase__tab${entry.id === view.id ? ' is-active' : ''}`}
              onClick={() => setActiveId(entry.id)}
            >
              {entry.label}
            </button>
          ))}
        </div>
        <span className="showcase__count" aria-live="polite">
          {index + 1}:{VIEWS.length}
        </span>
      </div>

      <div className="showcase__stage" role="tabpanel">
        <div className="showcase__frame">
          <img
            key={view.id}
            className="showcase__img"
            src={view.image}
            width={2560}
            height={1440}
            alt={`Lagu ${view.title} screen`}
            draggable={false}
          />
        </div>
        <div className="showcase__caption">
          <h3 className="showcase__title">{view.title}</h3>
          <p className="showcase__text">{view.blurb}</p>
        </div>
      </div>
    </section>
  )
}

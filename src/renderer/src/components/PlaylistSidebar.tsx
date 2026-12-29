import { useRef, useState, type DragEvent, type KeyboardEvent, type ReactNode } from 'react'
import type { PinnedItem, Playlist, Track } from '@shared/types'
import { ArtistIcon, CloseIcon, DiscIcon, PlaylistIcon, QueueIcon } from '@renderer/icons'
import { PlaylistArt } from './PlaylistArt'

interface PlaylistSidebarProps {
  pins: PinnedItem[]
  playlists: Playlist[]
  byId: Map<string, Track>
  activeId: string | null
  onOpen: (id: string) => void
  onActivatePin: (pin: PinnedItem) => void
  onReorderPins: (from: number, to: number) => void
  onUnpin: (id: string) => void
}

function PinKindIcon({ kind }: { kind: PinnedItem['kind'] }): ReactNode {
  if (kind === 'album') return <DiscIcon size={17} />
  if (kind === 'artist') return <ArtistIcon size={17} />
  if (kind === 'playlist') return <PlaylistIcon size={17} />
  return <QueueIcon size={17} />
}

/** Left panel listing pinned tracks, albums, artists and playlists plus playlists. */
export function PlaylistSidebar({
  pins,
  playlists,
  byId,
  activeId,
  onOpen,
  onActivatePin,
  onReorderPins,
  onUnpin
}: PlaylistSidebarProps) {
  const [dragIndex, setDragIndex] = useState<number | null>(null)
  const [overIndex, setOverIndex] = useState<number | null>(null)
  const dragIndexRef = useRef<number | null>(null)
  const suppressClickRef = useRef(false)

  const resetDrag = (): void => {
    dragIndexRef.current = null
    setDragIndex(null)
    setOverIndex(null)
  }

  const handleDragStart = (event: DragEvent, index: number, pin: PinnedItem): void => {
    suppressClickRef.current = true
    dragIndexRef.current = index
    setDragIndex(index)
    event.dataTransfer.effectAllowed = 'move'
    event.dataTransfer.setData('text/plain', pin.id)
  }

  const handleDrop = (event: DragEvent, to: number): void => {
    event.preventDefault()
    const from = dragIndexRef.current ?? dragIndex
    if (from != null && from !== to) onReorderPins(from, to)
    resetDrag()
  }

  const handleDragEnd = (): void => {
    resetDrag()
    window.setTimeout(() => {
      suppressClickRef.current = false
    }, 0)
  }

  const handleKeyDown = (event: KeyboardEvent, pin: PinnedItem): void => {
    if (event.target !== event.currentTarget) return
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault()
      onActivatePin(pin)
    }
  }

  return (
    <aside className="playlist-sidebar" aria-label="Pinned items and playlists">
      <div className="playlist-sidebar__scroll">
        {pins.length > 0 && (
          <section className="playlist-sidebar__section" aria-label="Pinned">
            <div className="playlist-sidebar__heading">Pinned</div>
            <div className="playlist-sidebar__list">
              {pins.map((pin, index) => {
                const showing =
                  dragIndex === index
                    ? 'is-dragging'
                    : overIndex === index && dragIndex !== null
                      ? 'is-over'
                      : ''
                const tip = pin.subtitle ? `${pin.label} - ${pin.subtitle}` : pin.label
                return (
                  <div
                    key={pin.id}
                    className={`playlist-sidebar__item playlist-sidebar__pin ${showing}`}
                    title={`${tip} (drag to reorder)`}
                    role="button"
                    tabIndex={0}
                    draggable
                    onDragStart={(event) => handleDragStart(event, index, pin)}
                    onDragOver={(event) => {
                      event.preventDefault()
                      event.dataTransfer.dropEffect = 'move'
                      if (overIndex !== index) setOverIndex(index)
                    }}
                    onDrop={(event) => handleDrop(event, index)}
                    onDragEnd={handleDragEnd}
                    onClick={() => {
                      if (suppressClickRef.current) return
                      onActivatePin(pin)
                    }}
                    onKeyDown={(event) => handleKeyDown(event, pin)}
                  >
                    <span className="playlist-sidebar__pin-art" aria-hidden>
                      <PinKindIcon kind={pin.kind} />
                    </span>
                    <span className="playlist-sidebar__pin-meta">
                      <span className="playlist-sidebar__pin-label">{pin.label}</span>
                      {pin.subtitle && (
                        <span className="playlist-sidebar__pin-sub">{pin.subtitle}</span>
                      )}
                    </span>
                    <button
                      type="button"
                      className="playlist-sidebar__unpin"
                      title="Unpin"
                      aria-label={`Unpin ${pin.label}`}
                      onClick={(event) => {
                        event.stopPropagation()
                        onUnpin(pin.id)
                      }}
                    >
                      <CloseIcon size={13} />
                    </button>
                  </div>
                )
              })}
            </div>
          </section>
        )}

        {playlists.length > 0 && (
          <section className="playlist-sidebar__section" aria-label="Playlists">
            <div className="playlist-sidebar__heading">Playlists</div>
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
          </section>
        )}

        {pins.length === 0 && playlists.length === 0 && (
          <div className="playlist-sidebar__empty">
            Right-click a song, album or artist and choose Pin to sidebar.
          </div>
        )}
      </div>
    </aside>
  )
}

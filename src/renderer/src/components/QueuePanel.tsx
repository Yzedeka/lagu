import { useMemo, useRef, useState, type DragEvent, type PointerEvent as ReactPointerEvent } from 'react'
import type { QueueMode, QueueState, Track } from '@shared/types'
import { AlbumArt } from './AlbumArt'
import { VirtualList } from './VirtualList'
import { CloseIcon, QueueIcon } from '@renderer/icons'
import { formatTime } from '@renderer/lib/format'

// Must match the `.queue-item` heights in redesign.css.
const ROW_HEIGHT = 54
const COMPACT_ROW_HEIGHT = 34

type QueueEntry = { id: string; index: number; track: Track }

interface QueuePanelProps {
  queue: QueueState
  resolve: (id: string) => Track | undefined
  width: number
  mode: QueueMode
  onResize: (width: number) => void
  onResizeEnd: (width: number) => void
  onJump: (index: number) => void
  onRemove: (index: number) => void
  onMove: (from: number, to: number) => void
  onClose?: () => void
}

export function QueuePanel({
  queue,
  resolve,
  width,
  mode,
  onResize,
  onResizeEnd,
  onJump,
  onRemove,
  onMove,
  onClose
}: QueuePanelProps) {
  const [dragIndex, setDragIndex] = useState<number | null>(null)
  const [overIndex, setOverIndex] = useState<number | null>(null)
  const startX = useRef(0)
  const startWidth = useRef(width)

  const clamp = (value: number): number => Math.min(560, Math.max(210, value))
  const narrow = width < 190

  const beginResize = (e: ReactPointerEvent): void => {
    e.preventDefault()
    startX.current = e.clientX
    startWidth.current = Math.max(210, width)
    const move = (ev: PointerEvent): void => {
      onResize(clamp(startWidth.current - (ev.clientX - startX.current)))
    }
    const up = (ev: PointerEvent): void => {
      window.removeEventListener('pointermove', move)
      window.removeEventListener('pointerup', up)
      onResizeEnd(clamp(startWidth.current - (ev.clientX - startX.current)))
    }
    window.addEventListener('pointermove', move)
    window.addEventListener('pointerup', up)
  }

  const items = useMemo(
    () =>
      queue.order
        .map((id, index) => ({ id, index, track: resolve(id) }))
        .filter((entry): entry is QueueEntry => Boolean(entry.track)),
    [queue.order, resolve]
  )

  const handleDrop = (event: DragEvent, to: number): void => {
    event.preventDefault()
    if (dragIndex != null && dragIndex !== to) onMove(dragIndex, to)
    setDragIndex(null)
    setOverIndex(null)
  }

  return (
    <aside
      className={`queue-panel queue-panel--${mode}`}
      style={{ width: Math.max(210, width) }}
      data-narrow={narrow ? 'true' : undefined}
    >
      <div
        className="queue-panel__resizer"
        title="Drag to resize"
        onPointerDown={beginResize}
        role="separator"
        aria-orientation="vertical"
      />

      <header className="queue-panel__header">
        <span className="queue-panel__title">
          <QueueIcon size={17} />
          <span>Up Next</span>
        </span>
        <span className="queue-panel__right">
          {onClose && (
            <button
              type="button"
              className="queue-panel__close"
              title="Close queue"
              aria-label="Close queue"
              onClick={onClose}
            >
              <CloseIcon size={16} />
            </button>
          )}
        </span>
      </header>

      {items.length === 0 ? (
        <div className="queue-panel__empty">Queue is empty.</div>
      ) : (
        <VirtualList
          className="queue-panel__list"
          items={items}
          rowHeight={mode === 'compact' ? COMPACT_ROW_HEIGHT : ROW_HEIGHT}
          getKey={(entry) => `${entry.id}:${entry.index}`}
          renderRow={(entry) => {
            const isCurrent = entry.index === queue.index
            return (
              <div
                className={`queue-item ${isCurrent ? 'is-current' : ''} ${
                  overIndex === entry.index && dragIndex !== entry.index ? 'is-over' : ''
                }`}
                draggable
                onDragStart={() => setDragIndex(entry.index)}
                onDragOver={(e) => {
                  e.preventDefault()
                  setOverIndex(entry.index)
                }}
                onDragEnd={() => {
                  setDragIndex(null)
                  setOverIndex(null)
                }}
                onDrop={(e) => handleDrop(e, entry.index)}
                onClick={() => onJump(entry.index)}
              >
                <AlbumArt trackId={entry.track.id} className="queue-item__art" iconSize={16} />
                <div className="queue-item__meta">
                  <span className="queue-item__title" title={entry.track.title}>
                    {entry.track.title}
                  </span>
                  <span className="queue-item__sub" title={entry.track.artist}>
                    {entry.track.artist}
                  </span>
                </div>
                <span className="queue-item__dur">{formatTime(entry.track.duration)}</span>
                <button
                  type="button"
                  className="queue-item__remove"
                  title="Remove from queue"
                  aria-label="Remove from queue"
                  onClick={(e) => {
                    e.stopPropagation()
                    onRemove(entry.index)
                  }}
                >
                  <CloseIcon size={14} />
                </button>
              </div>
            )
          }}
        />
      )}
    </aside>
  )
}

import { useEffect, useState } from 'react'
import type { Lyrics } from '@shared/types'
import { CloseIcon, LyricsIcon, LyricsImportIcon, LyricsRemoveIcon } from '@renderer/icons'
import { api } from '@renderer/lib/laguApi'

const MAX_SECONDS = 600
const STEP_SECONDS = 0.1

interface LyricsDialogProps {
  trackId: string
  /** Per-track offset in ms, or null when using the default. */
  trackOffset: number | null
  /** Global default offset in ms. */
  defaultOffset: number
  onImport: () => void
  onClear: () => void
  onSetOffset: (ms: number | null) => void
  onClose: () => void
}

/** Import / remove a .lrc and nudge the timing for a single track. */
export function LyricsDialog({
  trackId,
  trackOffset,
  defaultOffset,
  onImport,
  onClear,
  onSetOffset,
  onClose
}: LyricsDialogProps) {
  const [lyrics, setLyrics] = useState<Lyrics | null>(null)
  const [text, setText] = useState(((trackOffset ?? defaultOffset) / 1000).toString())

  const reload = (): void => {
    void api.track.lyrics(trackId).then(setLyrics)
  }

  useEffect(reload, [trackId])

  useEffect(() => {
    setText(((trackOffset ?? defaultOffset) / 1000).toString())
  }, [trackOffset, defaultOffset])

  const parsed = Number(text.replace(',', '.'))
  const valid = text.trim() !== '' && Number.isFinite(parsed)
  const current = valid ? parsed : (trackOffset ?? defaultOffset) / 1000
  const toMs = (seconds: number): number =>
    Math.round(Math.max(-MAX_SECONDS, Math.min(MAX_SECONDS, seconds)) * 1000)

  const nudge = (delta: number): void => {
    const next = Math.max(-MAX_SECONDS, Math.min(MAX_SECONDS, current + delta))
    setText(Number(next.toFixed(1)).toString())
  }

  const statusKind =
    !lyrics || (lyrics.lines.length === 0 && !lyrics.plain)
      ? 'empty'
      : lyrics.synced
        ? 'synced'
        : 'plain'
  const status =
    statusKind === 'empty'
      ? 'No lyrics for this track'
      : statusKind === 'synced'
        ? 'Synchronized lyrics'
        : 'Plain lyrics, not synchronized'

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div
        className="modal lyrics-dialog"
        role="dialog"
        aria-modal="true"
        aria-label="Lyrics timing and options"
        onClick={(e) => e.stopPropagation()}
      >
        <header className="modal__header">
          <span className="modal__title">
            <span className="lyrics-dialog__title-icon">
              <LyricsIcon size={16} />
            </span>
            Lyrics timing &amp; options
          </span>
          <button type="button" className="icon-btn" title="Close" aria-label="Close" onClick={onClose}>
            <CloseIcon size={16} />
          </button>
        </header>

        <div className="modal__body lyrics-dialog__body">
          <div className={`lyrics-dialog__status lyrics-dialog__status--${statusKind}`}>
            <span className="lyrics-dialog__status-dot" />
            <span>{status}</span>
          </div>

          {lyrics?.synced && (
            <section className="lyrics-offset-card">
              <div className="lyrics-offset-card__head">
                <div>
                  <div className="lyrics-offset-card__title">Timing offset</div>
                  <div className="lyrics-offset-card__desc">
                    Positive values delay the lyrics for this track only.
                  </div>
                </div>
                {trackOffset != null && <span className="lyrics-pill">Track override</span>}
              </div>
              <div className="lyrics-offset-card__control">
                <button
                  type="button"
                  className="lyrics-step-btn"
                  title="Earlier by 0.1 seconds"
                  aria-label="Earlier by 0.1 seconds"
                  onClick={() => nudge(-STEP_SECONDS)}
                >
                  -0.1
                </button>
                <label className="lyrics-offset-field">
                  <input
                    type="number"
                    step="0.1"
                    min={-MAX_SECONDS}
                    max={MAX_SECONDS}
                    value={text}
                    aria-label="Timing offset for this track in seconds"
                    onChange={(e) => setText(e.target.value)}
                  />
                  <span>s</span>
                </label>
                <button
                  type="button"
                  className="lyrics-step-btn"
                  title="Later by 0.1 seconds"
                  aria-label="Later by 0.1 seconds"
                  onClick={() => nudge(STEP_SECONDS)}
                >
                  +0.1
                </button>
              </div>
            </section>
          )}

          <section className="lyrics-dialog__section">
            <div className="lyrics-dialog__section-title">Lyrics file</div>
            <div className="lyrics-dialog__actions">
              <button
                type="button"
                className="lyrics-action-card"
                onClick={() => {
                  onImport()
                  setTimeout(reload, 300)
                }}
              >
                <span className="lyrics-action-card__icon">
                  <LyricsImportIcon size={17} />
                </span>
                <span className="lyrics-action-card__text">
                  <strong>Import .lrc</strong>
                  <small>Add synchronized or plain lyrics for this track</small>
                </span>
              </button>
              {lyrics?.imported && (
                <button
                  type="button"
                  className="lyrics-action-card lyrics-action-card--danger"
                  onClick={() => {
                    onClear()
                    setTimeout(reload, 300)
                  }}
                >
                  <span className="lyrics-action-card__icon">
                    <LyricsRemoveIcon size={17} />
                  </span>
                  <span className="lyrics-action-card__text">
                    <strong>Remove imported lyrics</strong>
                    <small>Fall back to sidecar, embedded or online lyrics</small>
                  </span>
                </button>
              )}
            </div>
          </section>

          <p className="lyrics-dialog__hint">
            Lyrics are stored inside Lagu. Your music files are never changed.
          </p>
        </div>

        <footer className="modal__footer lyrics-dialog__footer">
          {lyrics?.synced ? (
            <>
              <button
                type="button"
                className="ghost-btn"
                disabled={trackOffset == null}
                onClick={() => {
                  onSetOffset(null)
                  onClose()
                }}
              >
                Use default
              </button>
              <div className="modal__spacer" />
              <button type="button" className="ghost-btn" onClick={onClose}>
                Cancel
              </button>
              <button
                type="button"
                className="primary-btn"
                disabled={!valid}
                onClick={() => {
                  onSetOffset(toMs(parsed))
                  onClose()
                }}
              >
                Save
              </button>
            </>
          ) : (
            <>
              <div className="modal__spacer" />
              <button type="button" className="ghost-btn" onClick={onClose}>
                Close
              </button>
            </>
          )}
        </footer>
      </div>
    </div>
  )
}

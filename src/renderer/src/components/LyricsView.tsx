import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from 'react'
import type { Lyrics } from '@shared/types'
import { usePlaybackTime } from '@renderer/state/usePlaybackTime'
import { EditIcon } from '@renderer/icons'
import { api } from '@renderer/lib/laguApi'

interface LyricsViewProps {
  trackId: string | null
  /** Effective timing offset in ms (per-track override or the global default). */
  offset: number
  /** Bump to force a reload (after importing via the pencil). */
  revision?: number
  /** Keep the active lyric line centred as playback advances. */
  autoScroll?: boolean
  /** Seek to a line's timestamp (in seconds from the start of the track). */
  onSeek?: (seconds: number) => void
  /** Optional actions (find online, upload .lrc, timing) shown with the lyrics. */
  actions?: ReactNode
}

/** Synchronized lyrics rendered on the background - no chrome, no boxes. */
export function LyricsView({
  trackId,
  offset,
  revision = 0,
  autoScroll = true,
  onSeek,
  actions
}: LyricsViewProps) {
  const currentTime = usePlaybackTime()
  const [lyrics, setLyrics] = useState<Lyrics | null>(null)
  const [loading, setLoading] = useState(false)
  const scrollerRef = useRef<HTMLDivElement | null>(null)
  const lineRefs = useRef<(HTMLButtonElement | null)[]>([])
  const lastLyricsRef = useRef<Lyrics | null>(null)
  const [hovering, setHovering] = useState(false)
  const userScrollUntilRef = useRef(0)

  // Stop an in-flight smooth auto-scroll immediately. Smooth scrolling moves
  // lines under a resting cursor, which made clicks land on whichever line
  // happened to slide beneath the pointer.
  const stopAutoScrollAnimation = useCallback(() => {
    const scroller = scrollerRef.current
    if (!scroller) return
    scroller.scrollTo({ top: scroller.scrollTop, behavior: 'instant' as ScrollBehavior })
  }, [])

  const pauseAutoScroll = useCallback(
    (ms: number) => {
      userScrollUntilRef.current = Date.now() + ms
      stopAutoScrollAnimation()
    },
    [stopAutoScrollAnimation]
  )

  useEffect(() => {
    let cancelled = false
    if (!trackId) {
      setLyrics(null)
      setLoading(false)
      return
    }
    setLoading(true)
    void api.track.lyrics(trackId).then((value) => {
      if (cancelled) return
      setLyrics(value)
      setLoading(false)
    })
    return () => {
      cancelled = true
    }
  }, [trackId, revision])

  const matchMs = currentTime * 1000 - offset

  const activeIndex = useMemo(() => {
    if (!lyrics?.synced) return -1
    let index = -1
    for (let i = 0; i < lyrics.lines.length; i += 1) {
      const t = lyrics.lines[i].time
      if (t != null && t <= matchMs) index = i
      else break
    }
    return index
  }, [lyrics, matchMs])

  const wordIndex = useMemo(() => {
    const line = activeIndex >= 0 ? lyrics?.lines[activeIndex] : undefined
    if (!line?.words) return -1
    let index = -1
    for (let i = 0; i < line.words.length; i += 1) {
      if (line.words[i].time <= matchMs) index = i
      else break
    }
    return index
  }, [lyrics, activeIndex, matchMs])

  useEffect(() => {
    if (activeIndex < 0 || !autoScroll || hovering) return
    if (Date.now() < userScrollUntilRef.current) return
    const el = lineRefs.current[activeIndex]
    const scroller = scrollerRef.current
    if (!el || !scroller) return
    const instant = lastLyricsRef.current !== lyrics
    lastLyricsRef.current = lyrics
    const top = el.offsetTop - scroller.clientHeight / 2 + el.clientHeight / 2
    scroller.scrollTo({ top: Math.max(0, top), behavior: instant ? 'auto' : 'smooth' })
  }, [activeIndex, lyrics, autoScroll, hovering])

  const hasLyrics = Boolean(lyrics && (lyrics.synced || lyrics.plain))
  const fab = actions ? (
    <div className="lyrics-fab">
      <button type="button" className="lyrics-fab__trigger" title="Lyrics options" aria-label="Lyrics options">
        <EditIcon size={16} />
      </button>
      <div className="lyrics-fab__options">{actions}</div>
    </div>
  ) : null

  if (loading) {
    return (
      <div className="lyrics-box lyrics-box--empty">
        <div className="lyrics-empty">Loading…</div>
      </div>
    )
  }

  if (!hasLyrics) {
    return (
      <div className="lyrics-box lyrics-box--empty">
        <div className="lyrics-empty">No lyrics for this track.</div>
        {fab}
      </div>
    )
  }

  if (!lyrics?.synced) {
    return (
      <div className="lyrics-box">
        <div className="lyrics-plain" ref={scrollerRef}>
          {lyrics?.plain}
        </div>
        {fab}
      </div>
    )
  }

  return (
    <div className="lyrics-box">
      <div
        className="lyrics-lines"
        ref={scrollerRef}
        onPointerEnter={(event) => {
          if (event.pointerType !== 'mouse') return
          setHovering(true)
          stopAutoScrollAnimation()
        }}
        onPointerLeave={(event) => {
          if (event.pointerType !== 'mouse') return
          setHovering(false)
        }}
        onPointerDownCapture={(event) => {
          if (event.pointerType === 'mouse') stopAutoScrollAnimation()
        }}
        onWheel={() => pauseAutoScroll(4000)}
        onTouchStart={() => pauseAutoScroll(4000)}
      >
        {lyrics.lines.map((line, i) => (
          <button
            key={`${line.time}-${i}`}
            type="button"
            ref={(el) => {
              lineRefs.current[i] = el
            }}
            className={`lyric-line ${i === activeIndex ? 'lyric-line--active' : i < activeIndex ? 'lyric-line--past' : ''}`}
            title="Jump to this line"
            aria-current={i === activeIndex ? 'true' : undefined}
            onClick={() => {
              if (line.time == null || !onSeek) return
              userScrollUntilRef.current = 0
              stopAutoScrollAnimation()
              onSeek(Math.max(0, (line.time + offset) / 1000))
            }}
          >
            {i === activeIndex && line.words ? (
              line.words.map((word, w) => (
                <span
                  key={`${word.time}-${w}`}
                  className={`lyric-word ${
                    w < wordIndex ? 'lyric-word--done' : w === wordIndex ? 'lyric-word--current' : ''
                  }`}
                >
                  {word.text}{' '}
                </span>
              ))
            ) : (
              line.text || '\u00A0'
            )}
          </button>
        ))}
      </div>
      {fab}
    </div>
  )
}

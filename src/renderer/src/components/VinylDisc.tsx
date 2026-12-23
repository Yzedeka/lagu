import { useMemo, type CSSProperties } from 'react'
import { AlbumArt } from './AlbumArt'
import { vinylSpecCore } from '@renderer/wasm/laguCore'

interface VinylDiscProps {
  /** Seed passed to the Rust vinyl spec. */
  seed: string
  /** Artwork shown as the circular centre label and as the sleeve. */
  trackId?: string | null
  /** Extra class for the album cover sleeve. */
  coverClassName?: string
  iconSize?: number
  /** Spin continuously instead of waiting for a tile hover. */
  alwaysSpin?: boolean
}

/**
 * Original Lagu `cover3d` layout: square sleeve on the left over a same-height
 * vinyl record whose circular label is the album artwork. Geometry, groove
 * pattern, tilt and rotation come from the Rust core (`vinyl.rs`).
 */
export function VinylDisc({
  seed,
  trackId,
  coverClassName = '',
  iconSize = 28,
  alwaysSpin = false
}: VinylDiscProps) {
  const spec = useMemo(() => vinylSpecCore(seed), [seed])
  const style = {
    '--vinyl-disc-bg': spec.discBackground,
    '--vinyl-spin': `${spec.spinSeconds}s`,
    '--vinyl-perspective': `${spec.perspectivePx}px`,
    '--vinyl-tilt': `${spec.tiltDegrees}deg`,
    '--vinyl-label-size': `${spec.labelPercent}%`,
    '--vinyl-cover-width': `${spec.coverPercent}%`,
    '--vinyl-disc-left': `${spec.discLeftPercent}%`,
    '--vinyl-disc-width': `${spec.coverPercent}%`
  } as CSSProperties

  return (
    <div className={`cover3d${alwaysSpin ? ' cover3d--always' : ''}`} style={style}>
      <div className="cover3d__disc" aria-hidden>
        <AlbumArt trackId={trackId} className="cover3d__label" iconSize={18} />
      </div>
      <AlbumArt
        trackId={trackId}
        className={`cover3d__sleeve ${coverClassName}`.trim()}
        iconSize={iconSize}
      />
    </div>
  )
}

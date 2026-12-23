import { useId, useMemo, type CSSProperties } from 'react'
import { vinylSpecCore } from '@renderer/wasm/laguCore'
import { useArtwork } from '@renderer/state/useArtwork'

interface VinylDiscProps {
  /** Stable seed (album key), hashed in Rust for palette and groove variety. */
  seed: string
  /** Artwork shown as the circular centre label of the record. */
  trackId?: string | null
  /** Spin continuously instead of waiting for a tile hover. */
  alwaysSpin?: boolean
}

/**
 * Album vinyl record that peeks out from behind the cover. The Rust core
 * generates the label palette, groove rings and curved glints; this component
 * maps that specification to SVG. The disc pauses by default and spins while
 * the album tile is hovered or focused.
 */
export function VinylDisc({ seed, trackId, alwaysSpin = false }: VinylDiscProps) {
  const spec = useMemo(() => vinylSpecCore(seed), [seed])
  const coverUrl = useArtwork(trackId)
  const uid = useId().replace(/:/g, '')
  const rimId = `vinyl-rim-${uid}`
  const labelId = `vinyl-label-${uid}`
  const labelClipId = `vinyl-label-clip-${uid}`
  const sheenId = `vinyl-sheen-${uid}`
  const style = { '--vinyl-spin': `${spec.spinSeconds}s` } as CSSProperties

  return (
    <div className={`album-vinyl${alwaysSpin ? ' album-vinyl--always' : ''}`} aria-hidden>
      <svg className="album-vinyl__disc" viewBox="0 0 200 200" style={style}>
        <defs>
          <radialGradient id={rimId} cx="50%" cy="50%" r="50%">
            <stop offset="0%" stopColor="#181818" />
            <stop offset="55%" stopColor="#101010" />
            <stop offset="82%" stopColor="#080808" />
            <stop offset="94%" stopColor="#191919" />
            <stop offset="100%" stopColor="#040404" />
          </radialGradient>
          <radialGradient id={labelId} cx="36%" cy="32%" r="82%">
            <stop offset="0%" stopColor={spec.labelBright} />
            <stop offset="58%" stopColor={spec.label} />
            <stop offset="100%" stopColor={spec.labelDark} />
          </radialGradient>
          <linearGradient id={sheenId} x1="0.1" y1="0" x2="0.9" y2="1">
            <stop offset="0%" stopColor="#ffffff" stopOpacity="0.65" />
            <stop offset="34%" stopColor="#ffffff" stopOpacity="0.1" />
            <stop offset="64%" stopColor="#ffffff" stopOpacity="0" />
            <stop offset="100%" stopColor="#ffffff" stopOpacity="0.25" />
          </linearGradient>
          <clipPath id={labelClipId}>
            <circle cx="100" cy="100" r={spec.labelRadius} />
          </clipPath>
        </defs>

        <circle cx="100" cy="100" r="96" fill={`url(#${rimId})`} />

        <g className="album-vinyl__rotor">
          {spec.grooves.map((groove, index) => (
            <circle
              key={index}
              cx="100"
              cy="100"
              r={groove.r}
              fill="none"
              stroke="#ffffff"
              strokeOpacity={groove.opacity}
              strokeWidth={groove.width}
            />
          ))}
          {spec.glints.map((glint, index) => (
            <path
              key={index}
              d={glint.d}
              fill="none"
              stroke="#ffffff"
              strokeOpacity={glint.opacity}
              strokeWidth={glint.width}
              strokeLinecap="round"
            />
          ))}

          {coverUrl ? (
            <>
              <image
                href={coverUrl}
                x={100 - spec.labelRadius}
                y={100 - spec.labelRadius}
                width={spec.labelRadius * 2}
                height={spec.labelRadius * 2}
                preserveAspectRatio="xMidYMid slice"
                clipPath={`url(#${labelClipId})`}
              />
              <circle
                cx="100"
                cy="100"
                r={spec.labelRadius}
                fill="none"
                stroke="rgba(0, 0, 0, 0.55)"
                strokeWidth="1.2"
              />
              <circle
                cx="100"
                cy="100"
                r={spec.labelRadius - 1.4}
                fill="none"
                stroke="rgba(0, 0, 0, 0.28)"
                strokeWidth="0.7"
              />
            </>
          ) : (
            <>
              <circle
                cx="100"
                cy="100"
                r={spec.labelRadius}
                fill={`url(#${labelId})`}
                stroke="rgba(0, 0, 0, 0.45)"
                strokeWidth="0.9"
              />
              <circle
                cx="100"
                cy="100"
                r={spec.labelRadius - 3.2}
                fill="none"
                stroke={spec.labelInk}
                strokeOpacity="0.22"
                strokeWidth="0.7"
              />
              <g
                fill={spec.labelInk}
                fontFamily="Inter, 'Inter Variable', sans-serif"
                textAnchor="middle"
              >
                <text x="100" y="83" fontSize="12.5" fontWeight="800" letterSpacing="2.6">
                  LAGU
                </text>
                <line
                  x1="72"
                  y1="88.5"
                  x2="128"
                  y2="88.5"
                  stroke={spec.labelInk}
                  strokeOpacity="0.42"
                  strokeWidth="0.65"
                />
                <text x="100" y="96.5" fontSize="5.2" fontWeight="700" letterSpacing="0.8">
                  33⅓ RPM
                </text>
                <text x="100" y="114" fontSize="5" fontWeight="700" letterSpacing="1.2" opacity="0.82">
                  SIDE A
                </text>
                <line
                  x1="80"
                  y1="119"
                  x2="120"
                  y2="119"
                  stroke={spec.labelInk}
                  strokeOpacity="0.4"
                  strokeWidth="0.6"
                />
                <text x="100" y="126.5" fontSize="4" fontWeight="700" letterSpacing="1.4" opacity="0.62">
                  STEREO
                </text>
              </g>
            </>
          )}

          <circle cx="100" cy="100" r={spec.holeRadius} fill="#070707" />
          <circle
            cx="100"
            cy="100"
            r={spec.holeRadius + 1.3}
            fill="none"
            stroke={spec.labelInk}
            strokeOpacity="0.4"
            strokeWidth="0.6"
          />
        </g>

        {/* Static light sheen stays fixed while the record spins underneath. */}
        <path
          d="M 27 46 A 92 92 0 0 1 173 54 L 154 67 A 72 72 0 0 0 45 59 Z"
          fill={`url(#${sheenId})`}
          opacity="0.17"
        />
        <path
          d="M 152 163 A 91 91 0 0 1 45 153 L 58 140 A 73 73 0 0 0 140 148 Z"
          fill={`url(#${sheenId})`}
          opacity="0.08"
        />
        <circle cx="100" cy="100" r="95.5" fill="none" stroke="rgba(255,255,255,0.16)" strokeWidth="0.8" />
        <circle cx="100" cy="100" r="93.8" fill="none" stroke="rgba(0,0,0,0.6)" strokeWidth="1.2" />
      </svg>
    </div>
  )
}

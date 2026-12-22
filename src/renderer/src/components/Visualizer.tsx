import { useEffect, useRef } from 'react'
import { engine } from '@renderer/player/engine'

const BAR_COUNT = 52

interface VisualizerProps {
  playing: boolean
  /** Ordered colours sampled from the current artwork. */
  colors: string[]
}

interface Rgb {
  r: number
  g: number
  b: number
}

function parseHex(hex: string): Rgb | null {
  const clean = hex.replace('#', '').trim()
  if (clean.length !== 3 && clean.length !== 6 && clean.length !== 8) return null
  const full =
    clean.length === 3
      ? clean
          .split('')
          .map((c) => c + c)
          .join('')
      : clean.slice(0, 6)
  const value = Number.parseInt(full, 16)
  if (!Number.isFinite(value)) return null
  return { r: (value >> 16) & 255, g: (value >> 8) & 255, b: value & 255 }
}

/** Sample a multi-stop gradient at `t` (0..1). */
function sampleGradient(stops: Rgb[], t: number): string {
  if (stops.length === 0) return 'rgb(125, 151, 184)'
  if (stops.length === 1) return `rgb(${stops[0].r}, ${stops[0].g}, ${stops[0].b})`
  const scaled = Math.min(1, Math.max(0, t)) * (stops.length - 1)
  const index = Math.min(stops.length - 2, Math.floor(scaled))
  const local = scaled - index
  const a = stops[index]
  const b = stops[index + 1]
  const r = Math.round(a.r + (b.r - a.r) * local)
  const g = Math.round(a.g + (b.g - a.g) * local)
  const bl = Math.round(a.b + (b.b - a.b) * local)
  return `rgb(${r}, ${g}, ${bl})`
}

/**
 * Wide spectrum visualizer. Bars are coloured by the artwork palette and grow
 * from the baseline; when no audio analyser is available (streams, idle) they
 * settle into a quiet resting shape.
 */
export function Visualizer({ playing, colors }: VisualizerProps) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null)

  useEffect(() => {
    const canvas = canvasRef.current
    if (!canvas) return
    const ctx = canvas.getContext('2d')
    if (!ctx) return

    let raf = 0
    let width = 1
    let height = 1

    const resize = (): void => {
      const dpr = window.devicePixelRatio || 1
      const rect = canvas.getBoundingClientRect()
      width = Math.max(1, Math.floor(rect.width))
      height = Math.max(1, Math.floor(rect.height))
      canvas.width = Math.max(1, Math.floor(width * dpr))
      canvas.height = Math.max(1, Math.floor(height * dpr))
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
    }
    resize()
    const observer = new ResizeObserver(resize)
    observer.observe(canvas)

    const palette = colors
      .map(parseHex)
      .filter((color): color is Rgb => color !== null)

    const analyser = engine.analyser
    const bins = analyser ? analyser.frequencyBinCount : 0
    const data = analyser ? new Uint8Array(bins) : null
    const levels = new Float32Array(BAR_COUNT)

    // A calm, varied silhouette when nothing is driving the analyser, so the
    // bar area still reads as a visualizer while paused or idle.
    const idleLevel = (i: number, now: number): number => {
      const t = now / 1000
      const wave =
        0.5 +
        0.34 * Math.sin(i * 0.55 + t * 0.8) +
        0.2 * Math.sin(i * 1.31 - t * 0.55 + 1.7) +
        0.14 * Math.sin(i * 0.23 + t * 0.32 + 0.4)
      return Math.max(0.06, Math.min(0.54, 0.05 + wave * 0.3))
    }
    for (let i = 0; i < BAR_COUNT; i += 1) levels[i] = idleLevel(i, performance.now())

    // Logarithmic band mapping across the audible spectrum.
    const minBin = 2
    const maxBin = bins > 0 ? Math.max(minBin + 1, Math.floor(bins * 0.72)) : 1
    const binFor = (i: number): number => {
      const t = i / (BAR_COUNT - 1)
      return Math.min(bins - 1, Math.round(minBin * (maxBin / minBin) ** t))
    }

    const draw = (): void => {
      raf = requestAnimationFrame(draw)
      ctx.clearRect(0, 0, width, height)

      const gap = Math.max(2, Math.min(10, width * 0.0085))
      const barWidth = Math.max(1.5, (width - gap * (BAR_COUNT - 1)) / BAR_COUNT)
      const radius = Math.min(barWidth / 2, 2)

      if (analyser && data) analyser.getByteFrequencyData(data)

      for (let i = 0; i < BAR_COUNT; i += 1) {
        let target: number
        if (analyser && data && playing) {
          const centre = binFor(i)
          const lo = Math.max(0, centre - 1)
          const hi = Math.min(bins - 1, centre + 2)
          let sum = 0
          for (let b = lo; b <= hi; b += 1) sum += data[b] ?? 0
          target = sum / (hi - lo + 1) / 255
          target = Math.min(1, Math.pow(target, 1.15) * 1.12)
        } else {
          target = idleLevel(i, performance.now())
        }
        // Ease toward the target so bars settle instead of flickering.
        levels[i] += (target - levels[i]) * (target > levels[i] ? 0.5 : 0.16)
        const level = Math.max(0.02, Math.min(1, levels[i]))
        const barHeight = Math.max(3, level * height)
        const x = i * (barWidth + gap)
        const y = height - barHeight
        ctx.fillStyle = sampleGradient(palette, i / (BAR_COUNT - 1))
        ctx.beginPath()
        if (typeof ctx.roundRect === 'function') {
          ctx.roundRect(x, y, barWidth, barHeight, radius)
        } else {
          ctx.rect(x, y, barWidth, barHeight)
        }
        ctx.fill()
      }
    }

    draw()
    return () => {
      cancelAnimationFrame(raf)
      observer.disconnect()
    }
  }, [playing, colors])

  return <canvas ref={canvasRef} className="visualizer" aria-hidden />
}

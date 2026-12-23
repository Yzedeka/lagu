import { useEffect, useMemo, useRef } from 'react'
import type { VisualizerStyle } from '@shared/types'
import { engine } from '@renderer/player/engine'
import { visualizerColors } from '@renderer/theme/palette'

const FALLBACK_COLOR = 'rgb(125, 151, 184)'

interface VisualizerProps {
  playing: boolean
  /** Ordered colours sampled from the current artwork. */
  colors: string[]
  /** Shape of the spectrum visualizer. */
  style?: VisualizerStyle
  /** How many bars, dots or wave samples to draw. */
  barCount?: number
}

/**
 * Wide spectrum visualizer. Bars are coloured by the artwork palette and grow
 * from the baseline; when no audio analyser is available (paused or idle) they
 * settle into a quiet resting shape. Supports plain bars, round caps, mirrored
 * bars, dots and a smooth wave.
 */
export function Visualizer({ playing, colors, style = 'mirror', barCount = 52 }: VisualizerProps) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null)
  const count = Math.max(2, Math.min(160, Math.floor(barCount) || 52))
  const barColors = useMemo(() => visualizerColors(colors, count), [colors, count])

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

    const analyser = engine.analyser
    const bins = analyser ? analyser.frequencyBinCount : 0
    const data = analyser ? new Uint8Array(bins) : null
    const levels = new Float32Array(count)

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
    for (let i = 0; i < count; i += 1) levels[i] = idleLevel(i, performance.now())

    // Logarithmic band mapping across the audible spectrum.
    const minBin = 2
    const maxBin = bins > 0 ? Math.max(minBin + 1, Math.floor(bins * 0.72)) : 1
    const binFor = (i: number): number => {
      const t = i / (count - 1)
      return Math.min(bins - 1, Math.round(minBin * (maxBin / minBin) ** t))
    }

    const trace = (x: number, y: number, w: number, h: number, radius: number): void => {
      ctx.beginPath()
      if (typeof ctx.roundRect === 'function') {
        ctx.roundRect(x, y, w, h, radius)
      } else {
        ctx.rect(x, y, w, h)
      }
    }

    const draw = (): void => {
      raf = requestAnimationFrame(draw)
      ctx.clearRect(0, 0, width, height)
      ctx.globalAlpha = 1

      if (analyser && data) analyser.getByteFrequencyData(data)
      const now = performance.now()

      for (let i = 0; i < count; i += 1) {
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
          target = idleLevel(i, now)
        }
        // Ease toward the target so bars settle instead of flickering.
        levels[i] += (target - levels[i]) * (target > levels[i] ? 0.5 : 0.16)
      }

      if (style === 'wave') {
        const points: { x: number; y: number }[] = []
        for (let i = 0; i < count; i += 1) {
          const level = Math.max(0.03, Math.min(1, levels[i]))
          points.push({
            x: (i / (count - 1)) * width,
            y: height - level * height * 0.9
          })
        }
        const topPath = (): void => {
          ctx.beginPath()
          ctx.moveTo(points[0].x, points[0].y)
          for (let i = 1; i < points.length - 1; i += 1) {
            const xc = (points[i].x + points[i + 1].x) / 2
            const yc = (points[i].y + points[i + 1].y) / 2
            ctx.quadraticCurveTo(points[i].x, points[i].y, xc, yc)
          }
          const last = points[points.length - 1]
          ctx.lineTo(last.x, last.y)
        }
        const gradient = ctx.createLinearGradient(0, 0, width, 0)
        gradient.addColorStop(0, barColors[0] ?? FALLBACK_COLOR)
        gradient.addColorStop(0.5, barColors[Math.floor(count / 2)] ?? FALLBACK_COLOR)
        gradient.addColorStop(1, barColors[count - 1] ?? FALLBACK_COLOR)

        topPath()
        ctx.lineTo(width, height)
        ctx.lineTo(0, height)
        ctx.closePath()
        ctx.fillStyle = gradient
        ctx.globalAlpha = 0.22
        ctx.fill()

        ctx.globalAlpha = 1
        topPath()
        ctx.strokeStyle = gradient
        ctx.lineWidth = Math.max(1.5, Math.min(3, width / 420))
        ctx.lineJoin = 'round'
        ctx.lineCap = 'round'
        ctx.stroke()
        return
      }

      const gap = Math.max(2, Math.min(10, width * 0.0085))
      const barWidth = Math.max(1.5, (width - gap * (count - 1)) / count)
      const radius = style === 'bars' ? Math.min(barWidth / 2, 2) : barWidth / 2

      if (style === 'dots') {
        const dotRadius = Math.max(1.5, Math.min(barWidth * 0.34, 3.5))
        const step = dotRadius * 2 + Math.max(2.5, dotRadius * 1.1)
        const slots = Math.max(1, Math.floor((height - 2) / step))
        for (let i = 0; i < count; i += 1) {
          const cx = i * (barWidth + gap) + barWidth / 2
          const level = Math.max(0.02, Math.min(1, levels[i]))
          const lit = Math.max(1, Math.round(level * slots))
          ctx.fillStyle = barColors[i] ?? FALLBACK_COLOR
          for (let s = 0; s < slots; s += 1) {
            const cy = height - dotRadius - s * step
            ctx.globalAlpha = s < lit ? 0.28 + 0.72 * ((s + 1) / slots) : 0.08
            ctx.beginPath()
            ctx.arc(cx, cy, dotRadius, 0, Math.PI * 2)
            ctx.fill()
          }
        }
        ctx.globalAlpha = 1
        return
      }

      for (let i = 0; i < count; i += 1) {
        const level = Math.max(0.02, Math.min(1, levels[i]))
        const x = i * (barWidth + gap)
        ctx.fillStyle = barColors[i] ?? FALLBACK_COLOR
        if (style === 'mirror') {
          const half = height / 2
          const barHeight = Math.max(2, level * half * 0.94)
          trace(x, half - barHeight, barWidth, barHeight * 2, radius)
        } else {
          const barHeight = Math.max(3, level * height)
          trace(x, height - barHeight, barWidth, barHeight, radius)
        }
        ctx.fill()
      }
    }

    draw()
    return () => {
      cancelAnimationFrame(raf)
      observer.disconnect()
    }
  }, [playing, barColors, style])

  return <canvas ref={canvasRef} className="visualizer" aria-hidden />
}

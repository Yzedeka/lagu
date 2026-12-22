import type { AccentMode, Density, ThemeMode } from '@shared/types'
import {
  extractPaletteCore,
  paletteFromColorCore,
  visualizerColorsCore
} from '@renderer/wasm/laguCore'

export interface Palette {
  /** Primary accent, ready to use as a CSS color. */
  accent: string
  /** Variant for hover/active states. */
  accentBright: string
  /** Low-alpha accent for subtle fills. */
  accentSoft: string
  /** A tint of the accent for panel washes. */
  tint: string
  /** Text color that stays readable on top of `accent`. */
  contrast: string
  /** Ordered stops sampled from the artwork for gradients/visualizers. */
  colors: string[]
}

function paletteFromColor(hex: string, isLight: boolean): Palette {
  return paletteFromColorCore(hex, isLight) as Palette
}

/** Precompute the visualizer's `rgb(...)` bar colours from the palette stops. */
export function visualizerColors(colors: string[], count: number): string[] {
  return visualizerColorsCore(colors, count)
}

export function isLightTheme(theme: ThemeMode): boolean {
  return theme === 'light' || theme === 'grey'
}

/**
 * Extract a small, restrained palette from artwork using a coarse colour
 * histogram (computed by the Rust/WASM core). Returns null when nothing usable
 * is found (caller falls back).
 */
export async function extractPalette(url: string, isLight: boolean): Promise<Palette | null> {
  const bitmap = await loadImage(url)
  if (!bitmap) return null

  try {
    const size = 48
    const canvas = document.createElement('canvas')
    canvas.width = size
    canvas.height = size
    const ctx = canvas.getContext('2d', { willReadFrequently: true })
    if (!ctx) return null
    ctx.drawImage(bitmap, 0, 0, size, size)
    const { data } = ctx.getImageData(0, 0, size, size)
    const palette = extractPaletteCore(data, isLight) as Palette | null
    return palette && palette.accent ? palette : null
  } catch {
    return null
  }
}

function loadImage(url: string): Promise<HTMLImageElement | null> {
  return new Promise((resolve) => {
    const img = new Image()
    img.crossOrigin = 'anonymous'
    img.onload = () => resolve(img)
    img.onerror = () => resolve(null)
    img.src = url
  })
}

/** Fallback accents per theme, used when artwork is missing or extraction fails. */
const FALLBACK_ACCENTS: Record<ThemeMode, string> = {
  dark: '#7d97b8',
  light: '#3f6ea5',
  grey: '#3f6ea5',
  black: '#7d97b8'
}

interface ApplyThemeOptions {
  theme: ThemeMode
  radius: number
  fontFamily: string
  density: Density
  animations: boolean
  performance: boolean
  palette: Palette
}

const DEFAULT_FONT_STACK =
  "'Inter Variable', -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif"

/** Push theme + accent + layout customisation into CSS custom properties. */
export function applyTheme({
  theme,
  radius,
  fontFamily,
  density,
  animations,
  performance,
  palette
}: ApplyThemeOptions): void {
  const root = document.documentElement
  root.dataset.theme = theme
  root.dataset.density = density
  root.style.setProperty('--font', fontFamily || DEFAULT_FONT_STACK)
  root.dataset.animations = animations ? 'on' : 'off'
  root.dataset.performance = performance ? 'on' : 'off'
  root.style.setProperty('--radius', `${radius}px`)
  root.style.setProperty('--accent', palette.accent)
  root.style.setProperty('--accent-bright', palette.accentBright)
  root.style.setProperty('--accent-soft', palette.accentSoft)
  root.style.setProperty('--tint', palette.tint)
  root.style.setProperty('--accent-contrast', palette.contrast)
  root.style.setProperty('--cover-gradient', `linear-gradient(90deg, ${palette.colors.join(', ')})`)
}

/** Resolve the effective palette for the current settings + artwork. */
export function resolvePalette(
  theme: ThemeMode,
  accentMode: AccentMode,
  accentColor: string,
  artworkPalette: Palette | null
): Palette {
  const light = isLightTheme(theme)
  if (accentMode === 'fixed') return paletteFromColor(accentColor, light)
  return artworkPalette ?? paletteFromColor(FALLBACK_ACCENTS[theme], light)
}

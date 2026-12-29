import { useEffect, useState, type ReactNode } from 'react'
import type {
  AlbumSort,
  AppSettings,
  LyricsAlign,
  ThemeMode
} from '@shared/types'
import { ACCENT_PRESETS } from '@renderer/state/defaults'
import {
  AnimationIcon,
  CloudDownloadIcon,
  FolderIcon,
  GraphicEqIcon,
  ImageIcon,
  KeyboardIcon,
  LayersIcon,
  LibraryIcon,
  LyricsIcon,
  PaletteIcon,
  SettingsIcon,
  TextFieldsIcon,
  ZoomInIcon,
  ZoomOutIcon
} from '@renderer/icons'
import { Range } from './Range'
import { SearchBar } from './SearchBar'
import { KEYBIND_ACTIONS, defaultBindings, keyLabel, normalizeKey } from '@renderer/lib/keybinds'
import { api } from '@renderer/lib/laguApi'

interface SettingsViewProps {
  settings: AppSettings
  update: (patch: Partial<AppSettings>) => void
  zoom: number
  onZoom: (delta: number) => void
  onResetZoom: () => void
  onOpenShortcuts: () => void
  trackCount: number
  artworkProgress: { done: number; total: number } | null
  onFetchMissingArtwork: () => void
  discoveryProgress: { done: number; total: number } | null
  onFetchMissingMetadata: () => void
  hiddenCount: number
  onRestoreHidden: () => void
  onResetSettings: () => Promise<void>
}

type CategoryId =
  | 'appearance'
  | 'customization'
  | 'panels'
  | 'playback'
  | 'lyrics'
  | 'library'
  | 'artwork'
  | 'metadata'
  | 'keybinds'
  | 'data'
  | 'help'

const THEMES: { id: ThemeMode; label: string }[] = [
  { id: 'dark', label: 'Dark' },
  { id: 'light', label: 'Light' },
  { id: 'grey', label: 'Grey' },
  { id: 'black', label: 'Black' }
]

const FONTS: { label: string; value: string }[] = [
  { label: 'Inter (default)', value: '' },
  {
    label: 'System UI',
    value:
      'system-ui, -apple-system, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif'
  },
  { label: 'Serif', value: 'Georgia, "Times New Roman", Times, serif' },
  { label: 'Monospace', value: 'ui-monospace, SFMono-Regular, Menlo, Consolas, monospace' },
  { label: 'Rounded', value: '"Trebuchet MS", "Segoe UI", system-ui, sans-serif' }
]

const ALBUM_SORTS: { id: AlbumSort; label: string }[] = [
  { id: 'artist', label: 'Artist' },
  { id: 'name', label: 'Album name' },
  { id: 'year', label: 'Year' },
  { id: 'added', label: 'Recently added' },
  { id: 'tracks', label: 'Track count' }
]

const CATEGORIES: { id: CategoryId; label: string; icon: typeof PaletteIcon }[] = [
  { id: 'appearance', label: 'Appearance', icon: PaletteIcon },
  { id: 'customization', label: 'Customization', icon: SettingsIcon },
  { id: 'playback', label: 'Playback', icon: GraphicEqIcon },
  { id: 'panels', label: 'Panels', icon: AnimationIcon },
  { id: 'lyrics', label: 'Lyrics', icon: LyricsIcon },
  { id: 'library', label: 'Library', icon: LibraryIcon },
  { id: 'artwork', label: 'Artwork', icon: ImageIcon },
  { id: 'metadata', label: 'Metadata', icon: TextFieldsIcon },
  { id: 'keybinds', label: 'Keybinds', icon: KeyboardIcon },
  { id: 'data', label: 'Data', icon: FolderIcon },
  { id: 'help', label: 'Help', icon: LayersIcon }
]

interface RowDef {
  id: string
  category: CategoryId
  label: string
  desc?: string
  keywords?: string
  control: ReactNode
}

function Segmented<T extends string | number>({
  value,
  options,
  onChange
}: {
  value: T
  options: { id: T; label: string }[]
  onChange: (value: T) => void
}) {
  return (
    <div className="segmented">
      {options.map((option) => (
        <button
          key={option.id}
          type="button"
          className={option.id === value ? 'button--active' : ''}
          onClick={() => onChange(option.id)}
        >
          {option.label}
        </button>
      ))}
    </div>
  )
}

function Switch({ on, onChange }: { on: boolean; onChange: (value: boolean) => void }) {
  return (
    <button
      type="button"
      className={`switch ${on ? 'switch--on' : ''}`}
      role="switch"
      aria-checked={on}
      onClick={() => onChange(!on)}
    />
  )
}

export function SettingsView({
  settings,
  update,
  zoom,
  onZoom,
  onResetZoom,
  onOpenShortcuts,
  trackCount,
  artworkProgress,
  onFetchMissingArtwork,
  discoveryProgress,
  onFetchMissingMetadata,
  hiddenCount,
  onRestoreHidden,
  onResetSettings
}: SettingsViewProps) {
  const zoomPercent = Math.round(100 * 1.2 ** zoom)

  const [query, setQuery] = useState('')
  const [active, setActive] = useState<CategoryId>('appearance')
  const [dataFolder, setDataFolder] = useState('')
  const [offsetText, setOffsetText] = useState((settings.lyricsOffset / 1000).toString())
  const [busy, setBusy] = useState<string | null>(null)
  const [note, setNote] = useState('')

  useEffect(() => {
    setOffsetText((settings.lyricsOffset / 1000).toString())
  }, [settings.lyricsOffset])

  useEffect(() => {
    void api.app.dataFolder().then(setDataFolder)
  }, [])

  const row = (
    category: CategoryId,
    id: string,
    label: string,
    control: ReactNode,
    desc?: string,
    keywords?: string
  ): RowDef => ({ category, id, label, desc, keywords, control })

  const rows: RowDef[] = [
    // --- Appearance -------------------------------------------------------
    row(
      'appearance',
      'theme',
      'Theme',
      <Segmented value={settings.theme} options={THEMES} onChange={(theme) => update({ theme })} />,
      'Charcoal, light, light grey or near-black.'
    ),
    row(
      'appearance',
      'accent-mode',
      'Accent colour',
      <Segmented
        value={settings.accentMode}
        options={[
          { id: 'artwork', label: 'Artwork' },
          { id: 'fixed', label: 'Fixed' }
        ]}
        onChange={(accentMode) => update({ accentMode })}
      />,
      'Follow the playing artwork, or pick a fixed colour.',
      'accent tint colour theme'
    ),
    ...(settings.accentMode === 'fixed'
      ? [
          row(
            'appearance',
            'accent-color',
            'Accent',
            <div className="swatches">
              {ACCENT_PRESETS.map((preset) => (
                <button
                  key={preset.value}
                  type="button"
                  title={preset.name}
                  className={`swatch ${
                    settings.accentColor.toLowerCase() === preset.value.toLowerCase()
                      ? 'swatch--active'
                      : ''
                  }`}
                  style={{ background: preset.value }}
                  onClick={() => update({ accentColor: preset.value })}
                />
              ))}
              <input
                type="color"
                className="color-input"
                value={settings.accentColor}
                onChange={(e) => update({ accentColor: e.target.value })}
              />
            </div>,
            undefined,
            'accent tint colour theme'
          )
        ]
      : []),
    row(
      'appearance',
      'radius',
      'Corner radius',
      <div className="settings__slider">
        <Range
          value={settings.radius}
          max={8}
          onChange={(v) => update({ radius: Math.round(v) })}
          ariaLabel="Corner radius"
        />
      </div>,
      `${settings.radius}px - 0 keeps everything sharp.`,
      'rounded corners'
    ),
    row(
      'appearance',
      'density',
      'Density',
      <Segmented
        value={settings.density}
        options={[
          { id: 'comfortable', label: 'Comfortable' },
          { id: 'compact', label: 'Compact' }
        ]}
        onChange={(density) => update({ density })}
      />,
      'Row height and spacing.'
    ),
    row(
      'appearance',
      'font',
      'Font',
      <select
        className="select"
        value={settings.fontFamily}
        aria-label="Interface font"
        onChange={(e) => update({ fontFamily: e.target.value })}
      >
        {FONTS.map((font) => (
          <option key={font.label} value={font.value}>
            {font.label}
          </option>
        ))}
      </select>,
      'The typeface used across the app.',
      'typeface typography text font'
    ),
    row(
      'appearance',
      'zoom',
      'Interface zoom',
      <div className="swatches">
        <button type="button" className="icon-btn" title="Zoom out" onClick={() => onZoom(-1)}>
          <ZoomOutIcon size={16} />
        </button>
        <span className="settings__value">{zoomPercent}%</span>
        <button type="button" className="icon-btn" title="Zoom in" onClick={() => onZoom(1)}>
          <ZoomInIcon size={16} />
        </button>
        <button type="button" className="ghost-btn" onClick={onResetZoom}>
          Reset
        </button>
      </div>,
      'Ctrl + / Ctrl − / Ctrl 0',
      'scale size'
    ),

    // --- Customization ----------------------------------------------------
    row(
      'customization',
      'now-playing-art',
      'Now Playing artwork',
      <Segmented
        value={settings.nowPlayingDisc ? 'disc' : 'cover'}
        options={[
          { id: 'cover', label: 'Cover' },
          { id: 'disc', label: 'Vinyl disc' }
        ]}
        onChange={(mode) => update({ nowPlayingDisc: mode === 'disc' })}
      />,
      'Show a slightly rounded album cover or a spinning vinyl record.',
      'vinyl record disc spin cover artwork'
    ),
    row(
      'customization',
      'cover-shape',
      'Album cover shape',
      <Segmented
        value={settings.coverShape}
        options={[
          { id: 'rounded', label: 'Rounded' },
          { id: 'circle', label: 'Circle' }
        ]}
        onChange={(coverShape) => update({ coverShape })}
      />,
      'Shape of the album cover on the Now Playing screen.',
      'circle round square artwork'
    ),
    row(
      'customization',
      'vinyl-albums',
      'Vinyl Albums',
      <Switch on={settings.vinylAlbums} onChange={(vinylAlbums) => update({ vinylAlbums })} />,
      'Show a vinyl record peeking out from behind album covers in the Albums tab. Hover a cover to spin its disc.',
      'vinyl record disc album cover spin albums tab'
    ),
    row(
      'customization',
      'visualizer',
      'Audio visualizer',
      <Switch on={settings.visualizer} onChange={(visualizer) => update({ visualizer })} />,
      'React to the playing audio.'
    ),
    row(
      'customization',
      'visualizer-style',
      'Visualizer style',
      <Segmented
        value={settings.visualizerStyle}
        options={[
          { id: 'mirror', label: 'Mirror' },
          { id: 'bars', label: 'Bars' },
          { id: 'round', label: 'Round' },
          { id: 'dots', label: 'Dots' },
          { id: 'wave', label: 'Wave' }
        ]}
        onChange={(visualizerStyle) => update({ visualizerStyle })}
      />,
      'Shape of the spectrum: Mirror (default), Bars, Round pills, Dots or Wave.',
      'visualizer equalizer spectrum shape round bars dots wave mirror'
    ),
    row(
      'customization',
      'visualizer-bars',
      'Visualizer bars',
      <Segmented
        value={settings.visualizerBars}
        options={[
          { id: 28, label: 'Sparse' },
          { id: 52, label: 'Normal' },
          { id: 80, label: 'Dense' }
        ]}
        onChange={(visualizerBars) => update({ visualizerBars })}
      />,
      'How many bars, dots or wave samples are drawn across the spectrum.',
      'density count resolution samples'
    ),
    row(
      'customization',
      'track-artwork',
      'Track list artwork',
      <Switch
        on={settings.showTrackArtwork}
        onChange={(showTrackArtwork) => update({ showTrackArtwork })}
      />,
      'Show artwork thumbnails in song and playlist track lists.',
      'cover thumbnails images'
    ),
    row(
      'customization',
      'track-numbers',
      'Show track numbers',
      <Switch
        on={settings.showTrackNumbers}
        onChange={(showTrackNumbers) => update({ showTrackNumbers })}
      />,
      'Show the number column in track lists.'
    ),
    row(
      'customization',
      'progress-style',
      'Progress bar',
      <Segmented
        value={settings.progressStyle}
        options={[
          { id: 'gradient', label: 'Gradient' },
          { id: 'solid', label: 'Solid' }
        ]}
        onChange={(progressStyle) => update({ progressStyle })}
      />,
      'Gradient stretches artwork colours across the track; Solid uses the accent colour.',
      'timeline accent gradient colour'
    ),
    row(
      'customization',
      'progress-thickness',
      'Progress bar thickness',
      <Segmented
        value={settings.progressThickness}
        options={[
          { id: 'thin', label: 'Thin' },
          { id: 'normal', label: 'Normal' },
          { id: 'thick', label: 'Thick' }
        ]}
        onChange={(progressThickness) => update({ progressThickness })}
      />,
      'How tall the bottom-bar progress track is.',
      'timeline seek bar size height fat slim thicker thinner'
    ),
    row(
      'customization',
      'animations',
      'Animations',
      <Switch on={settings.animations} onChange={(animations) => update({ animations })} />,
      'Transitions and view effects.',
      'motion reduce'
    ),
    row(
      'customization',
      'performance',
      'Performance mode',
      <Switch
        on={settings.performanceMode}
        onChange={(performanceMode) => update({ performanceMode })}
      />,
      'Disable every animation, transition and visual extra for the smoothest experience.',
      'motion reduce speed low end'
    ),
    row(
      'customization',
      'fullscreen-button',
      'Fullscreen button',
      <Switch
        on={settings.showFullscreenButton}
        onChange={(showFullscreenButton) => update({ showFullscreenButton })}
      />,
      'Show the fullscreen button at the bottom right. Press F to toggle fullscreen at any time.',
      'hide expand fullscreen'
    ),
    row(
      'customization',
      'fullscreen-auto-hide',
      'Auto-hide player bar in fullscreen',
      <Switch
        on={settings.fullscreenAutoHide}
        onChange={(fullscreenAutoHide) => update({ fullscreenAutoHide })}
      />,
      'Tuck the player bar away in fullscreen Now Playing until the pointer nears the bottom edge.',
      'fullscreen immersive bar'
    ),

    // --- Playback ---------------------------------------------------------
    row(
      'playback',
      'eight-d',
      '8D audio',
      <Switch on={settings.eightD} onChange={(eightD) => update({ eightD })} />,
      'Rotate the sound around your head (local files).',
      'spatial surround'
    ),
    row(
      'playback',
      'crossfade',
      'Crossfade',
      <div className="settings__number">
        <input
          type="number"
          className="text-input text-input--number"
          min={0}
          max={20}
          step={1}
          value={settings.crossfade}
          aria-label="Crossfade seconds"
          onChange={(e) =>
            update({ crossfade: Math.max(0, Math.min(20, Number(e.target.value) || 0)) })
          }
        />
        <span className="settings__unit">s</span>
      </div>,
      'Blend the end of a track into the next one, in seconds (0 disables).',
      'fade gapless'
    ),
    row(
      'playback',
      'seek-step',
      'Seek step',
      <Segmented
        value={settings.seekStep}
        options={[
          { id: 5, label: '5s' },
          { id: 10, label: '10s' },
          { id: 15, label: '15s' },
          { id: 30, label: '30s' }
        ]}
        onChange={(seekStep) => update({ seekStep })}
      />,
      'How far the left and right arrow keys jump.',
      'arrow keyboard skip seconds'
    ),
    row(
      'playback',
      'volume-step',
      'Volume step',
      <Segmented
        value={settings.volumeStep}
        options={[
          { id: 2, label: '2%' },
          { id: 5, label: '5%' },
          { id: 10, label: '10%' }
        ]}
        onChange={(volumeStep) => update({ volumeStep })}
      />,
      'How much the up and down arrow keys change the volume.',
      'arrow keyboard volume'
    ),
    row(
      'playback',
      'scan-startup',
      'Scan on startup',
      <Switch on={settings.scanOnStartup} onChange={(scanOnStartup) => update({ scanOnStartup })} />,
      'Rescan your library folders each time Lagu launches.',
      'startup refresh rescan'
    ),

    // --- Panels -----------------------------------------------------------
    row(
      'panels',
      'show-queue',
      'Show queue',
      <Switch on={settings.showQueue} onChange={(showQueue) => update({ showQueue })} />,
      'Toggle the Queue panel (Q).'
    ),
    row(
      'panels',
      'show-playlists-sidebar',
      'Show pins and playlists on the left',
      <Switch
        on={settings.showPlaylistsSidebar}
        onChange={(showPlaylistsSidebar) => update({ showPlaylistsSidebar })}
      />,
      'Show pinned tracks, albums and artists alongside playlists on the left (V).',
      'pins playlist sidebar left panel'
    ),
    row(
      'panels',
      'queue-mode',
      'Queue style',
      <Segmented
        value={settings.queueMode}
        options={[
          { id: 'normal', label: 'Normal' },
          { id: 'compact', label: 'Compact' }
        ]}
        onChange={(queueMode) => update({ queueMode })}
      />,
      'How dense the queue rows are.',
      'queue density compact normal'
    ),
    row(
      'panels',
      'queue-width',
      'Queue width',
      <div className="settings__slider">
        <Range
          value={settings.queueWidth}
          min={210}
          max={560}
          onChange={(v) => update({ queueWidth: Math.round(v) })}
          ariaLabel="Queue width"
        />
      </div>,
      `${Math.round(settings.queueWidth)}px`,
      'panel width resize'
    ),
    // --- Lyrics -----------------------------------------------------------
    row(
      'lyrics',
      'auto-lyrics',
      'Auto-scan lyrics online',
      <Switch on={settings.autoLyrics} onChange={(autoLyrics) => update({ autoLyrics })} />,
      'Look up lyrics for tracks that have none. Prefers word-by-word (Enhanced LRC).'
    ),
    row(
      'lyrics',
      'lyrics-follow',
      'Auto-scroll lyrics',
      <Switch
        on={settings.lyricsAutoScroll}
        onChange={(lyricsAutoScroll) => update({ lyricsAutoScroll })}
      />,
      'Keep the active lyric line centred as the track plays.',
      'center follow scroll'
    ),
    row(
      'lyrics',
      'lyrics-offset',
      'Timing offset',
      <div className="settings__number">
        <input
          type="number"
          className="text-input text-input--number"
          step="0.1"
          min={-600}
          max={600}
          value={offsetText}
          aria-label="Lyrics timing offset in seconds"
          onChange={(e) => {
            setOffsetText(e.target.value)
            const seconds = Number(e.target.value)
            if (e.target.value.trim() !== '' && Number.isFinite(seconds)) {
              update({
                lyricsOffset: Math.max(-600000, Math.min(600000, Math.round(seconds * 1000)))
              })
            }
          }}
          onBlur={() => setOffsetText((settings.lyricsOffset / 1000).toString())}
        />
        <span className="settings__unit">s</span>
        <button
          type="button"
          className="ghost-btn"
          onClick={() => update({ lyricsOffset: 0 })}
          disabled={settings.lyricsOffset === 0}
        >
          Reset
        </button>
      </div>,
      'Default shift in seconds. Positive delays lyrics. Per-track overrides live in Edit .lrc.'
    ),
    row(
      'lyrics',
      'lyrics-size',
      'Text size',
      <div className="settings__slider">
        <Range
          value={settings.lyricsFontSize}
          min={11}
          max={30}
          onChange={(v) => update({ lyricsFontSize: Math.round(v) })}
          ariaLabel="Lyrics text size"
        />
      </div>,
      `${Math.round(settings.lyricsFontSize)}px`,
      'font size'
    ),
    row(
      'lyrics',
      'lyrics-align',
      'Alignment',
      <Segmented
        value={settings.lyricsAlign}
        options={[
          { id: 'center', label: 'Center' },
          { id: 'left', label: 'Left' }
        ]}
        onChange={(lyricsAlign: LyricsAlign) => update({ lyricsAlign })}
      />,
      'How lyric lines are aligned in the Now Playing view.'
    ),

    // --- Library ----------------------------------------------------------
    row(
      'library',
      'album-sort',
      'Default album sort',
      <select
        className="select"
        value={settings.albumSort}
        aria-label="Default album sort"
        onChange={(e) => update({ albumSort: e.target.value as AlbumSort })}
      >
        {ALBUM_SORTS.map((option) => (
          <option key={option.id} value={option.id}>
            {option.label}
          </option>
        ))}
      </select>,
      'How the Albums grid is ordered when you open it.'
    ),
    row(
      'library',
      'album-sort-dir',
      'Sort direction',
      <Segmented
        value={settings.albumSortDesc ? 'desc' : 'asc'}
        options={[
          { id: 'asc', label: 'Ascending' },
          { id: 'desc', label: 'Descending' }
        ]}
        onChange={(dir) => update({ albumSortDesc: dir === 'desc' })}
      />
    ),

    row(
      'library',
      'track-count',
      'Tracks',
      <span className="settings__value">{trackCount}</span>,
      'Songs currently in your library.'
    ),
    row(
      'library',
      'hidden',
      'Hidden items',
      <div className="swatches">
        <span className="settings__value">{hiddenCount}</span>
        <button type="button" className="ghost-btn" onClick={onRestoreHidden} disabled={hiddenCount === 0}>
          Restore
        </button>
      </div>,
      'Tracks you removed from the library. Their files are untouched.'
    ),
    // --- Artwork ----------------------------------------------------------
    row(
      'artwork',
      'fetch-online',
      'Look up covers online',
      <Switch
        on={settings.fetchArtworkOnline}
        onChange={(fetchArtworkOnline) => update({ fetchArtworkOnline })}
      />,
      'Search iTunes / Deezer for missing album art. Requires a network connection.'
    ),
    row(
      'artwork',
      'fetch-missing',
      'Fetch missing covers',
      <div className="swatches">
        {artworkProgress && (
          <span className="settings__value">
            {artworkProgress.done}/{artworkProgress.total}
          </span>
        )}
        <button
          type="button"
          className="ghost-btn"
          onClick={onFetchMissingArtwork}
          disabled={!settings.fetchArtworkOnline || Boolean(artworkProgress)}
        >
          <CloudDownloadIcon size={14} />
          {artworkProgress ? 'Fetching…' : 'Fetch now'}
        </button>
      </div>,
      'Look up artwork for every track that has none. Runs gently in the background.'
    ),

    // --- Metadata ---------------------------------------------------------
    row(
      'metadata',
      'discover-online',
      'Look up missing metadata online',
      <Switch
        on={settings.discoverMetadataOnline}
        onChange={(discoverMetadataOnline) => update({ discoverMetadataOnline })}
      />,
      'Search iTunes and Deezer to fill missing album, artist, year, genre and track details. Existing tags are never overwritten.',
      'metadata tags album year genre artist track title discover itunes deezer online'
    ),
    row(
      'metadata',
      'discover-missing',
      'Fill missing metadata',
      <div className="swatches">
        {discoveryProgress && (
          <span className="settings__value">
            {discoveryProgress.done}/{discoveryProgress.total}
          </span>
        )}
        <button
          type="button"
          className="ghost-btn"
          onClick={onFetchMissingMetadata}
          disabled={!settings.discoverMetadataOnline || Boolean(discoveryProgress)}
        >
          <CloudDownloadIcon size={14} />
          {discoveryProgress ? 'Searching…' : 'Search now'}
        </button>
      </div>,
      'Look up every track with missing details or lowercase tags. Matches are saved as Lagu edits; your files are untouched.',
      'metadata tags fill missing search online'
    ),

    // --- Keybinds ---------------------------------------------------------
    ...KEYBIND_ACTIONS.map((action) =>
      row(
        'keybinds',
        `key-${action.id}`,
        action.label,
        <KeybindRecorder
          value={settings.keybindings[action.id] ?? ''}
          onChange={(key) =>
            update({ keybindings: { ...settings.keybindings, [action.id]: key } })
          }
        />,
        action.group,
        'keybind shortcut hotkey key'
      )
    ),
    row(
      'keybinds',
      'key-reset',
      'Reset keybinds',
      <button
        type="button"
        className="ghost-btn"
        onClick={() => update({ keybindings: defaultBindings() })}
      >
        Reset
      </button>,
      'Restore every shortcut to its default key.',
      'defaults'
    ),

    // --- Data -------------------------------------------------------------
    row(
      'data',
      'data-folder',
      'Data folder',
      <button type="button" className="ghost-btn" onClick={() => void api.app.openDataFolder()}>
        <FolderIcon size={14} /> Open
      </button>,
      dataFolder || 'Loading…',
      'location config storage'
    ),
    row(
      'data',
      'clear-artwork',
      'Clear cover cache',
      <button
        type="button"
        className="ghost-btn"
        disabled={busy !== null}
        onClick={async () => {
          setBusy('artwork')
          const removed = await api.artwork.clearCache()
          setBusy(null)
          setNote(`Removed ${removed} cached cover${removed === 1 ? '' : 's'}.`)
        }}
      >
        Clear
      </button>,
      'Delete cached cover images. They are re-fetched when needed.',
      'artwork thumbnails'
    ),
    row(
      'data',
      'clear-lyrics',
      'Clear lyrics cache',
      <button
        type="button"
        className="ghost-btn"
        disabled={busy !== null}
        onClick={async () => {
          setBusy('lyrics')
          const removed = await api.library.clearLyricsCache()
          setBusy(null)
          setNote(`Removed ${removed} cached lyrics file${removed === 1 ? '' : 's'}.`)
        }}
      >
        Clear
      </button>,
      'Delete downloaded lyrics. Imported .lrc files are kept.'
    ),
    row(
      'data',
      'reset-settings',
      'Reset all settings',
      <button
        type="button"
        className="danger-btn"
        disabled={busy !== null}
        onClick={async () => {
          setBusy('reset')
          await onResetSettings()
          setBusy(null)
          setNote('Settings restored to defaults.')
        }}
      >
        Reset
      </button>,
      'Restore every option on this page to its default value.',
      'factory default'
    ),

    // --- Help -------------------------------------------------------------
    row(
      'help',
      'shortcuts',
      'Keyboard shortcuts',
      <button type="button" className="ghost-btn" onClick={onOpenShortcuts}>
        <KeyboardIcon size={14} /> View
      </button>,
      'See everything you can trigger from the keyboard.'
    ),
    row(
      'help',
      'about',
      'About',
      <span className="settings__value">Lagu</span>,
      'A minimalist local music player. Source available on GitHub.',
      'version'
    )
  ]

  const q = query.trim().toLowerCase()
  const matches = (r: RowDef): boolean =>
    !q ||
    `${r.label} ${r.desc ?? ''} ${r.keywords ?? ''}`.toLowerCase().includes(q)

  const filtered = rows.filter(matches)
  const groups = q
    ? [{ id: 'results' as const, label: 'Results', icon: PaletteIcon, rows: filtered }]
    : CATEGORIES.map((category) => ({
        ...category,
        rows: rows.filter((r) => r.category === category.id)
      })).filter((group) => group.rows.length > 0)

  return (
    <div className="settings-view">
      {!q && (
        <div className="settings-view__bar">
          <nav className="settings-tabs" role="tablist" aria-label="Settings sections">
            {CATEGORIES.map((category) => (
              <button
                key={category.id}
                type="button"
                role="tab"
                aria-selected={active === category.id}
                className={`library-tab ${active === category.id ? 'is-active' : ''}`}
                onClick={() => setActive(category.id)}
              >
                {category.label}
              </button>
            ))}
          </nav>
        </div>
      )}

      <div className="settings-view__head">
        <h2 className="settings-title">Settings</h2>
        <div className="settings-view__search">
          <SearchBar
            value={query}
            placeholder="Search settings…"
            compact
            onChange={setQuery}
            onSubmit={() => undefined}
            onClear={() => setQuery('')}
          />
        </div>
      </div>

      <div className="settings-view__scroll">
        <div className="settings-view__body">
          {note && (
            <div className="settings-note">
              {note}
              <button type="button" className="icon-btn" onClick={() => setNote('')}>
                ✕
              </button>
            </div>
          )}

          {page(groups, q, active)}
        </div>
      </div>
    </div>
  )
}

function page(
  groups: { id: string; label: string; icon: typeof PaletteIcon; rows: RowDef[] }[],
  searching: string,
  active: CategoryId
): ReactNode {
  const visible = searching
    ? groups
    : groups.filter((group) => group.id === active)

  if (visible.every((group) => group.rows.length === 0)) {
    return <div className="empty-state">No settings match your search.</div>
  }

  return visible.map((group) => (
    <section key={group.id} className="settings__section">
      <h3 className="settings__section-title">
        <group.icon size={13} /> {group.label}
      </h3>
      {group.rows.map((r) => (
        <div key={r.id} className="settings__row">
          <div className="settings__text">
            <div className="settings__label">{r.label}</div>
            {r.desc && <div className="settings__desc">{r.desc}</div>}
          </div>
          <div className="settings__control">{r.control}</div>
        </div>
      ))}
    </section>
  ))
}

function KeybindRecorder({ value, onChange }: { value: string; onChange: (key: string) => void }) {
  const [recording, setRecording] = useState(false)

  useEffect(() => {
    if (!recording) return
    const onKey = (e: KeyboardEvent): void => {
      e.preventDefault()
      e.stopPropagation()
      if (e.key === 'Escape') {
        setRecording(false)
        return
      }
      onChange(normalizeKey(e.key))
      setRecording(false)
    }
    window.addEventListener('keydown', onKey, true)
    return () => window.removeEventListener('keydown', onKey, true)
  }, [recording, onChange])

  return (
    <button
      type="button"
      className={`keybind ${recording ? 'keybind--recording' : ''}`}
      title="Click, then press a key"
      onClick={() => setRecording((v) => !v)}
    >
      {recording ? 'Press a key…' : keyLabel(value)}
    </button>
  )
}

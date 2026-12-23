/**
 * Shared domain types used by both the Electron main process and the renderer.
 * Keep this file dependency-free so it can be imported from anywhere.
 */

export interface Track {
  /** Stable identifier - the absolute filesystem path. */
  id: string
  /** Absolute filesystem path. */
  locator: string
  title: string
  artist: string
  album: string
  albumArtist: string
  trackNo?: number
  discNo?: number
  year?: number
  genre: string[]
  /** Duration in seconds, when known. */
  duration?: number
  /** True when embedded artwork was found and cached. */
  hasArtwork: boolean
  /** Cached artwork file name (relative to the artwork cache dir). */
  artworkFile?: string
  artworkMime?: string
  /** Effective per-track lyrics offset in ms (from a user override), if any. */
  lyricsOffset?: number
  /** Library folder that produced this track (empty for loose files opened from the OS). */
  folder: string
  addedAt: number
  /** File modification time (ms) and size when the tags were last read; lets rescans skip unchanged files. */
  fileMtime?: number
  fileSize?: number
}

export interface LibraryFolder {
  id: string
  path: string
  addedAt: number
}

export type RepeatMode = 'off' | 'all' | 'one'

/** Visual themes. `dark` is the default charcoal, `black` is near-AMOLED. */
export type ThemeMode = 'dark' | 'light' | 'grey' | 'black'

export type AccentMode = 'artwork' | 'fixed'

export type Density = 'comfortable' | 'compact'

export type AlbumSort = 'artist' | 'name' | 'year' | 'added' | 'tracks'

export type VisualizerStyle = 'bars' | 'round' | 'mirror' | 'dots' | 'wave'

export type VisualizerBars = 28 | 52 | 80

type SeekStep = 5 | 10 | 15 | 30

type VolumeStep = 2 | 5 | 10

type CoverShape = 'rounded' | 'circle'

type ProgressStyle = 'gradient' | 'solid'

export type ProgressThickness = 'thin' | 'normal' | 'thick'

/** An item pinned to the sidebar for quick access. */
export interface PinnedItem {
  id: string
  kind: 'track' | 'album' | 'artist' | 'playlist'
  /** trackId for tracks, album key for albums, artist name for artists, playlist id for playlists. */
  ref: string
  label: string
  subtitle?: string
}

/** A user-made collection of tracks. */
export interface Playlist {
  id: string
  name: string
  trackIds: string[]
  createdAt: number
  /** Custom cover image (artwork-cache file name), when the user set one. */
  cover?: string
}

/**
 * User edits applied on top of the scanned tags. Stored in the app, never
 * written back to the user's files.
 */
export interface TrackOverride {
  title?: string
  artist?: string
  album?: string
  albumArtist?: string
  year?: number
  trackNo?: number
  genre?: string[]
  coverFile?: string
  coverMime?: string
  /** Where the cover came from - manual picks are never auto-overwritten. */
  coverSource?: 'user' | 'online'
  /** Per-track lyrics timing offset in ms, overriding the global setting. */
  lyricsOffset?: number
}

export interface MetadataPatch {
  title?: string
  artist?: string
  album?: string
  albumArtist?: string
  year?: number | null
  trackNo?: number | null
  genre?: string[]
}

/** Metadata found for a track by online discovery. */
export interface DiscoveredMetadata {
  title?: string
  artist?: string
  album?: string
  albumArtist?: string
  year?: number
  trackNo?: number
  genre?: string[]
  duration?: number
}

export type DiscoveryProvider = 'itunes' | 'deezer' | 'merged'

/** Outcome of one online metadata discovery lookup. */
export interface MetadataDiscoveryResult {
  trackId: string
  found: boolean
  /** 0..1 weighted match confidence. */
  confidence: number
  /** Short machine-readable status: matched, duration-mismatch, no-candidates, ... */
  reason: string
  provider?: DiscoveryProvider
  /** Best matching recording, whether or not its fields were applied. */
  match?: DiscoveredMetadata
  /** Fields to apply (missing fields plus case-only fixes, or all on overwrite). */
  patch?: MetadataPatch
  /** True when a non-empty patch was written to the track's stored overrides. */
  applied: boolean
}

export interface AppSettings {
  volume: number
  muted: boolean
  shuffle: boolean
  repeat: RepeatMode
  visualizer: boolean
  /** Shape of the Now Playing spectrum visualizer. */
  visualizerStyle: VisualizerStyle
  /** Number of bars/dots/wave samples drawn across the spectrum. */
  visualizerBars: VisualizerBars
  showQueue: boolean
  showLyrics: boolean
  /** Visual theme. */
  theme: ThemeMode
  /** Derive the accent from artwork, or use a fixed colour. */
  accentMode: AccentMode
  /** Accent used when accentMode is 'fixed'. */
  accentColor: string
  /** Corner radius in px (0 keeps everything sharp). */
  radius: number
  /** Interface font stack ('' uses the bundled Inter default). */
  fontFamily: string
  density: Density
  /** Master switch for UI transitions/animations. */
  animations: boolean
  /** Crossfade between tracks, in seconds (0 disables). */
  crossfade: number
  /** Rotating 8D spatial audio effect. */
  eightD: boolean
  /** Look up lyrics online (enhanced LRC, falling back to plain). */
  autoLyrics: boolean
  /** Global lyrics timing offset in ms. Positive delays lyrics. */
  lyricsOffset: number
  /** Scroll the lyric column to keep the active line centred. */
  lyricsAutoScroll: boolean
  /** Right queue panel width in px (user-resizable). */
  queueWidth: number
  /** Look up missing album art online (opt-in network feature). */
  fetchArtworkOnline: boolean
  /** Look up missing song metadata online (iTunes / Deezer; fill-only by default). */
  discoverMetadataOnline: boolean
  /** Album grid sort field. */
  albumSort: AlbumSort
  /** Album grid sort direction (true = descending). */
  albumSortDesc: boolean
  /** Persisted renderer zoom level (Electron zoom level, 0 = 100%). */
  zoom: number
  /** Lyrics text size in px. */
  lyricsFontSize: number
  /** Lyrics text alignment. */
  lyricsAlign: LyricsAlign
  /** Show the track number column in track lists. */
  showTrackNumbers: boolean
  /** Show artwork thumbnails in song and playlist track lists. */
  showTrackArtwork: boolean
  /** Rescan library folders automatically on launch. */
  scanOnStartup: boolean
  /** User-configurable keyboard bindings (action id -> key). */
  keybindings: Record<string, string>
  /** Performance mode: strip animations, transitions and visual extras. */
  performanceMode: boolean
  /** Spin the artwork as a record in Now Playing instead of the album cover. */
  nowPlayingDisc: boolean
  /** Shape of the album cover in Now Playing. */
  coverShape: CoverShape
  /** Show a vinyl record peeking out from behind covers in the Albums tab. */
  vinylAlbums: boolean
  /** Gradient or solid accent fill for the bottom-bar progress track. */
  progressStyle: ProgressStyle
  /** Height of the bottom-bar progress track. */
  progressThickness: ProgressThickness
  /** Show the playlists sidebar on the left when playlists exist. */
  showPlaylistsSidebar: boolean
  /** Queue row density. */
  queueMode: QueueMode
  /** Show the fullscreen button at the bottom right of the main area. */
  showFullscreenButton: boolean
  /** Hide the player bar in fullscreen Now Playing until the pointer nears it. */
  fullscreenAutoHide: boolean
  /** Seconds skipped by the left/right arrow keys. */
  seekStep: SeekStep
  /** Volume percentage changed by the up/down arrow keys. */
  volumeStep: VolumeStep
}

export type QueueMode = 'normal' | 'compact'

export type LyricsAlign = 'center' | 'left'

export interface QueueState {
  /** Track ids in play order. */
  order: string[]
  /** Index into `order` of the current track, or -1 when idle. */
  index: number
  /** Order before shuffle was applied, so turning shuffle off can restore it. */
  original?: string[]
}

export interface PersistedState {
  folders: LibraryFolder[]
  settings: AppSettings
  tracks: Track[]
  queue: QueueState
  /** Track ids removed from the library (kept out of view, files untouched). */
  hidden: string[]
  /** Items pinned to the sidebar. */
  pinned: PinnedItem[]
  /** User-written artist bios, keyed by artist name. */
  artistBio: Record<string, string>
  /** User-made playlists. */
  playlists: Playlist[]
}

export interface ScanError {
  path: string
  message: string
}

export interface ScanProgress {
  scanning: boolean
  scanned: number
  /** Total files discovered so far (grows as directories are walked). */
  total: number
  current?: string
  folderId?: string
}

export interface UnsupportedFile {
  path: string
  extension: string
}

interface LyricWord {
  /** Milliseconds from start. */
  time: number
  text: string
}

interface LyricsLine {
  /** Milliseconds from start, or null for unsynchronized lyrics. */
  time: number | null
  text: string
  /** Word-level timings from Enhanced LRC (`<mm:ss.xx>` tags), when present. */
  words?: LyricWord[]
}

export interface Lyrics {
  /** True only when every line carries a timestamp. */
  synced: boolean
  source: 'lrc-file' | 'embedded' | 'online' | 'none'
  /** True when the lyrics came from a user-imported .lrc. */
  imported?: boolean
  /** True when word-level (Enhanced LRC) timings are available. */
  enhanced?: boolean
  lines: LyricsLine[]
  /** Plain text used when no timestamps are available. */
  plain?: string
}

type UpdatePhase =
  | 'idle'
  | 'checking'
  | 'available'
  | 'downloading'
  | 'ready'
  | 'none'
  | 'error'

export interface UpdateStatus {
  phase: UpdatePhase
  version?: string
  percent?: number
  error?: string
}

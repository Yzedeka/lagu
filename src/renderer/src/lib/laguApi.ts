import type { LaguApi } from '@shared/ipc'
import type {
  AppSettings,
  MetadataDiscoveryResult,
  QueueState,
  UpdateStatus
} from '@shared/types'
import { convertFileSrc, invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'

/** Subscribe to a Tauri event with the same synchronous unsubscribe shape as preload. */
function subscribe<T>(event: string, cb: (payload: T) => void): () => void {
  let unlisten: UnlistenFn | null = null
  let disposed = false
  void listen<T>(event, (entry) => cb(entry.payload))
    .then((off) => {
      if (disposed) off()
      else unlisten = off
    })
    .catch(() => undefined)
  return () => {
    disposed = true
    if (unlisten) {
      unlisten()
      unlisten = null
    }
  }
}


/**
 * Incremental Tauri adapter. Settings, queue persistence, data folder and
 * window fullscreen are wired to Rust commands; the rest of the API keeps the
 * app booting with an empty library until each slice is ported.
 */
const tauriApi: LaguApi = {
  library: {
    state: () => invoke('library_state'),
    pickFolder: async () => null,
    addFolder: async () => null,
    removeFolder: async () => [],
    rescan: async () => undefined,
    remove: async () => undefined,
    trash: async () => 0,
    restoreHidden: async () => undefined,
    openFile: async () => [],
    clearLyricsCache: () => invoke('cache_clear_lyrics')
  },
  track: {
    artworkUrl: async (trackId) => {
      const path = await invoke<string | null>('track_artwork_url', { trackId })
      return path ? convertFileSrc(path, 'asset') : null
    },
    lyrics: (trackId) => invoke('track_lyrics', { trackId }),
    importLyrics: async () => null,
    clearLyrics: (trackId) => invoke('track_clear_lyrics', { trackId }),
    autoFetchLyrics: async () => undefined
  },
  settings: {
    get: () => invoke<AppSettings>('settings_get'),
    set: (patch) => invoke<AppSettings>('settings_set', { patch }),
    reset: () => invoke<AppSettings>('settings_reset')
  },
  queue: {
    load: () => invoke<QueueState>('queue_get'),
    save: async (state) => {
      await invoke<boolean>('queue_save', { queue: state })
    }
  },
  artwork: {
    fetch: async () => null,
    fetchMissing: async () => 0,
    artistImage: async () => null,
    clearCache: async () => 0
  },
  pins: {
    set: (pinned) => invoke('pins_set', { pinned })
  },
  playlists: {
    get: () => invoke('playlists_get'),
    set: (playlists) => invoke('playlists_set', { playlists }),
    setCover: async () => null,
    coverUrl: async () => ''
  },
  artists: {
    getBio: (name) => invoke('artist_bio_get', { name }),
    setBio: (name, text) => invoke('artist_bio_set', { name, text }),
    getBios: () => invoke('artist_bios_all')
  },
  app: {
    dataFolder: () => invoke<string>('app_data_folder'),
    openDataFolder: () => invoke<string>('app_open_data_folder')
  },
  update: {
    get: async (): Promise<UpdateStatus> => ({ phase: 'idle' }),
    install: async () => undefined,
    onStatus: () => () => undefined
  },
  metadata: {
    update: (trackIds, patch) => invoke('metadata_update', { trackIds, patch }),
    setCover: async () => null,
    clear: (trackIds) => invoke('metadata_clear', { trackIds }),
    fetchCover: async () => ({ ok: false, tracks: [] }),
    setLyricsOffset: (trackIds, ms) =>
      invoke('metadata_set_lyrics_offset', { trackIds, ms }),
    discover: async (): Promise<MetadataDiscoveryResult[]> => [],
    discoverMissing: async () => 0
  },
  window: {
    zoom: async () => 0,
    resetZoom: async () => 0,
    toggleFullscreen: () => invoke<boolean>('window_toggle_fullscreen'),
    onFullscreenChange: (cb) => subscribe<boolean>('window:fullscreen-changed', cb)
  },
  events: {
    onProgress: () => () => undefined,
    onBatch: () => () => undefined,
    onDone: () => () => undefined,
    onRefresh: () => () => undefined,
    onArtworkProgress: () => () => undefined,
    onMetadataProgress: () => () => undefined,
    onOpenFiles: () => () => undefined
  }
}

const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window

/** Unified renderer API: Electron preload when present, Tauri commands otherwise. */
export const api: LaguApi = isTauri ? tauriApi : window.lagu

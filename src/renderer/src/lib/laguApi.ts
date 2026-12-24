import type { LaguApi, LibraryBatch, LibraryDone } from '@shared/ipc'
import type {
  AppSettings,
  LibraryFolder,
  Lyrics,
  MetadataDiscoveryResult,
  QueueState,
  ScanProgress,
  Track,
  UpdateStatus
} from '@shared/types'
import { convertFileSrc, invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'

type LocalListener = (payload?: unknown) => void

const localListeners = new Map<string, Set<LocalListener>>()

/** Emit an internal renderer refresh event after a Tauri mutation. */
function emitLocal(event: string, payload?: unknown): void {
  for (const listener of localListeners.get(event) ?? []) listener(payload)
}

function subscribeLocal<T>(event: string, cb: (payload: T) => void): () => void {
  let listeners = localListeners.get(event)
  if (!listeners) {
    listeners = new Set()
    localListeners.set(event, listeners)
  }
  const listener = cb as LocalListener
  listeners.add(listener)
  return () => {
    listeners?.delete(listener)
  }
}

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
    pickFolder: () => invoke<string | null>('library_pick_folder'),
    addFolder: (folderPath) =>
      invoke<LibraryFolder | null>('library_add_folder', { path: folderPath }),
    removeFolder: (id) => invoke<LibraryFolder[]>('library_remove_folder', { id }),
    rescan: async (folderId) => {
      await invoke('library_rescan', { folderId: folderId ?? null })
    },
    remove: async (trackIds) => {
      await invoke('library_hide', { trackIds })
      emitLocal('refresh')
    },
    trash: (trackIds) => invoke<number>('library_trash', { trackIds }),
    restoreHidden: async () => {
      await invoke('library_restore_hidden')
      emitLocal('refresh')
    },
    openFile: (paths) => invoke<Track[]>('library_open_file', { paths }),
    clearLyricsCache: () => invoke('cache_clear_lyrics')
  },
  track: {
    artworkUrl: async (trackId) => {
      const path = await invoke<string | null>('track_artwork_url', { trackId })
      return path ? convertFileSrc(path, 'asset') : null
    },
    lyrics: (trackId) => invoke('track_lyrics', { trackId }),
    importLyrics: (trackId) => invoke<Lyrics | null>('lyrics_import', { trackId }),
    clearLyrics: (trackId) => invoke('track_clear_lyrics', { trackId }),
    autoFetchLyrics: async (trackId, force) => {
      await invoke('track_auto_fetch_lyrics', { trackId, force: Boolean(force) })
    }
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
    fetch: (trackId) => invoke<Track | null>('artwork_fetch', { trackId }),
    fetchMissing: () => invoke<number>('artwork_fetch_missing'),
    artistImage: async (name) => {
      const path = await invoke<string | null>('artwork_artist_image', { name })
      return path ? convertFileSrc(path, 'asset') : null
    },
    clearCache: () => invoke('cache_clear_artwork')
  },
  pins: {
    set: (pinned) => invoke('pins_set', { pinned })
  },
  playlists: {
    get: () => invoke('playlists_get'),
    set: (playlists) => invoke('playlists_set', { playlists }),
    setCover: (id) => invoke('playlist_set_cover', { id }),
    coverUrl: async (file) => {
      const path = await invoke<string | null>('playlist_cover_url', { file })
      return path ? convertFileSrc(path, 'asset') : ''
    }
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
    get: () => invoke<UpdateStatus>('update_status'),
    install: async () => {
      await invoke('update_install')
    },
    onStatus: (cb) => subscribe<UpdateStatus>('update:changed', cb)
  },
  metadata: {
    update: async (trackIds, patch) => {
      const tracks = await invoke<Track[]>('metadata_update', { trackIds, patch })
      emitLocal('refresh')
      return tracks
    },
    setCover: async (trackIds) => {
      const tracks = await invoke<Track[] | null>('metadata_set_cover', { trackIds })
      emitLocal('refresh')
      return tracks
    },
    clear: async (trackIds) => {
      const tracks = await invoke<Track[]>('metadata_clear', { trackIds })
      emitLocal('refresh')
      return tracks
    },
    fetchCover: (trackIds) =>
      invoke<{ ok: boolean; tracks: Track[] }>('metadata_fetch_cover', { trackIds }),
    setLyricsOffset: async (trackIds, ms) => {
      const tracks = await invoke<Track[]>('metadata_set_lyrics_offset', { trackIds, ms })
      emitLocal('refresh')
      return tracks
    },
    discover: (trackIds, overwrite) =>
      invoke<MetadataDiscoveryResult[]>('metadata_discover', {
        trackIds,
        overwrite: Boolean(overwrite)
      }),
    discoverMissing: () => invoke<number>('metadata_discover_missing')
  },
  window: {
    zoom: (delta) => invoke('window_zoom', { delta }),
    resetZoom: () => invoke('window_reset_zoom'),
    toggleFullscreen: () => invoke<boolean>('window_toggle_fullscreen'),
    onFullscreenChange: (cb) => subscribe<boolean>('window:fullscreen-changed', cb)
  },
  events: {
    onProgress: (cb) => subscribe<ScanProgress>('library:progress', cb),
    onBatch: (cb) => subscribe<LibraryBatch>('library:batch', cb),
    onDone: (cb) => subscribe<LibraryDone>('library:done', cb),
    onRefresh: (cb) => {
      const offLocal = subscribeLocal<null>('refresh', cb)
      const offBackend = subscribe<null>('library:refresh', cb)
      return () => {
        offLocal()
        offBackend()
      }
    },
    onArtworkProgress: (cb) =>
      subscribe<{ done: number; total: number }>('artwork:progress', cb),
    onMetadataProgress: (cb) =>
      subscribe<{ done: number; total: number }>('metadata:discovery-progress', cb),
    onOpenFiles: (cb) => {
      let disposed = false
      let unlisten: UnlistenFn | null = null
      void listen<string[]>('library:open-files', (entry) => cb(entry.payload))
        .then((off) => {
          if (disposed) off()
          else unlisten = off
          return invoke<string[]>('app_take_open_files')
        })
        .then((paths) => {
          if (!disposed && paths.length > 0) cb(paths)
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
  }
}

const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window

/** Unified renderer API: Electron preload when present, Tauri commands otherwise. */
export const api: LaguApi = isTauri ? tauriApi : window.lagu

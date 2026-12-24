# Architecture

Lagu is currently an Electron application written in TypeScript, split into a
Node-side **main process**, a **preload** bridge and a React **renderer**, sharing
a typed contract in `src/shared`. A **Rust/WebAssembly core** handles pure data
logic used by both the renderer and the main process. A **Tauri 2 shell** in
`src-tauri/` is being migrated incrementally alongside Electron.

```
src/
  main/          Node: filesystem, network transport, scanning, persistence
    index.ts        app lifecycle, window, single-instance, open-with
    ipc.ts          typed IPC handlers
    library.ts      library service: folders, scans, overrides, artwork, discovery, catalog, pins, playlists
    scanner.ts      async directory walk + bounded-concurrency pool
    metadata.ts     tags + folder artwork discovery (music-metadata); name helpers in Rust
    discovery.ts    online metadata discovery: iTunes/Deezer transport
    core.ts         main-process loader/wrappers for the shared Rust/WASM core
    lyrics.ts       lyrics resolution and HTTP transport (LRC parsing/scoring in Rust)
    coverart.ts     iTunes/Deezer cover and artist-image transport (selection in Rust)
    protocol.ts     lagu:// media scheme with HTTP range support (MIME + Range math in Rust)
    store.ts        crash-safe persistence in ~/Lagu
    updater.ts      electron-updater checks and install
  preload/       contextBridge -> window.lagu (typed)
  renderer/src/
    App.tsx         composition, theming, shortcuts, fullscreen, dialogs
    components/     TopBar, NowPlaying, BottomBar, LibraryView, GlobalSearch,
                    Browse, SettingsView, QueuePanel, PlaylistSidebar, ...
    icons/          icon set and branding assets
    lib/            album grouping wrapper, formatting, navigation, keybinds, laguApi adapter
    player/         audio engine (crossfade + 8D), queue wrapper
    state/          React hooks (library, player, settings, artwork, ...)
    theme/          palette wrapper + DOM applyTheme
    wasm/           laguCore.ts bridge + compiled lagu_core.wasm
    styles/         global.css + redesign.css
rust/
  lagu-core/      zero-dependency Rust crate compiled to WebAssembly (renderer + main)
src-tauri/      Tauri 2 shell: Rust commands, store slice, capabilities and config
shared/         types, IPC channel names, keybinds, media helpers
```

## Process model

- **Main** owns the filesystem. It scans folders, reads metadata, discovers and
  caches artwork, resolves lyrics, persists state, checks for updates, and
  streams local audio through a custom `lagu://` protocol with real range
  responses so seeking works. Access is gated by `LibraryService.canServe()`
  (library folders, cached artwork, or files opened from the OS). For online
  metadata discovery, main performs the iTunes/Deezer HTTP requests and calls
  the shared Rust/WASM functions for planning, scoring, lyric matching, cover
  selection, filename/folder-art helpers and catalog building.
- **Preload** exposes a single typed object, `window.lagu`, over
  `contextBridge`. `contextIsolation` is on, `nodeIntegration` is off and the
  renderer is sandboxed.
- **Renderer** is React 19. It talks to the main process only through
  `window.lagu` and renders the interface. The production bundle enforces a
  Content Security Policy including `'wasm-unsafe-eval'` for the WASM core.

## Tauri migration (in progress)

- **Electron stays the default shell** until the Tauri backend reaches parity.
  The renderer talks through `src/renderer/src/lib/laguApi.ts`, which picks the
  Electron preload bridge when available and Tauri commands when running under
  Tauri.
- **Ported so far:** shared default settings in
  `rust/lagu-core/src/settings.rs`; Tauri commands and store in `src-tauri/` for
  settings get/set/reset, queue get/save, library state reading (effective
  tracks from `library.json` + `metadata.json` overrides, hidden filtering,
  folders, pins, artwork base), metadata update/clear and lyrics-offset writes,
  pins set, playlists get/set and playlist cover pickers/URLs, artist bios
  get/set/all, cached track artwork and artist image paths served through
  Tauri's asset protocol, library media playback through the same range-capable
  asset protocol, local lyrics resolution (imported, sidecar, online cache),
  .lrc import via the native dialog and lyrics cache clear, artwork cache clear
  that keeps user covers, hidden track removal and restore, data folder opener,
  window zoom with startup restore and window fullscreen. The Tauri store writes
  the same `~/Lagu/settings.json` root as Electron, preserving unported keys
  and using atomic writes plus `.bak` fallback.
- **Library scanning has landed:** `src-tauri/src/library.rs` walks folders
  with the same supported/unsupported extension lists, reads tags through
  `lofty`, caches embedded pictures and folder covers into `~/Lagu/artwork`,
  infers filename fields and cover preference through the shared Rust core,
  applies incremental reuse, streams `library:progress`/`library:batch` and
  `library:done` events, and writes the shared `library.json` index. Folder
  picking, add, remove and rescan are wired to the renderer. Tauri rescans reuse
  unchanged tracks so cached artwork and existing metadata stay intact while
  changed files are still re-read.
- **Online lookups are ported:** `src-tauri/src/online.rs` uses `ureq` as
  the HTTP transport and calls the shared Rust core for cover planning and
  picking, iTunes/Deezer metadata discovery (including Deezer detail
  enrichment), LRCLIB lyric scoring and defaults. It caches downloaded covers
  and artist images in `~/Lagu/artwork`, applies online metadata as normal
  `metadata.json` overrides, clears auto-fetched covers when a manual cover
  lookup fails, caches LRCLIB lyrics in `~/Lagu/lyrics`, and runs background
  artwork/metadata queues after scans when the corresponding settings are on.
  Progress events, refresh events and explicit fetch/missing/cover/lyrics
  commands are wired through the renderer adapter.
- **Desktop integration is ported:** `src-tauri/src/watcher.rs` watches library
  folders recursively through `notify`, debounces file changes and updates
  `library.json` with the same tag/artwork reader as scans (triggering online
  lookups for new files). The single-instance plugin forwards files opened from
  the OS or a second launch to the focused window; `library_open_file`
  registers loose files and allows their asset-protocol paths, and indexed
  files are re-allowed at startup. Trash uses the OS trash through the
  `trash` crate, removing successful files from the index and hiding them.
  Embedded lyrics tags are parsed through the shared Rust LRC parser between
  sidecar files and the online cache.
- **Updater and packaging are ported:** `src-tauri/src/updater.rs` wraps
  `tauri-plugin-updater`, using the public key and `/downloads/latest.json`
  endpoint in `src-tauri/tauri.conf.json`. Packaged builds check on launch,
  auto-download with progress events, expose status through the shared update
  screen and install/restart on request. `LAGU_UPDATE_URL` overrides the feed
  and enables checks in development. `bundle.createUpdaterArtifacts` emits
  signed updater packages, file associations and bundle metadata live in
  `tauri.conf.json`, and `dist:tauri*` scripts plus the CI `tauri` job cover
  native packaging.
- **Remaining:** final Electron-to-Tauri cutover after packaged release and
  update verification. Electron stays the default shell until then.

## Rust/WASM core

The pure data logic lives in `rust/lagu-core` and is compiled to
`wasm32-unknown-unknown` (currently a ~315 KB module):

- **Album module** - album keys, folder/CD-disc grouping, guest-artist merging,
  album/artist/folder construction and album sorting.
- **Queue module** - current/next/previous indices, shuffle (xorshift seeded from
  JS), unshuffle and item reordering.
- **Palette module** - colour-space math, accessible accent palette building, the
  48x48 artwork pixel-histogram palette extractor and visualizer gradient
  sampling.
- **Metadata discovery module** (`discovery.rs`, with a small `json_parse.rs`
  reader) - builds search queries from a track's tags and duration, parses raw
  iTunes/Deezer payloads, scores candidates with artist/title/album/duration
  gates, clusters the same recording across providers, applies the title-only
  popularity rule, and assembles a fill-only metadata patch (plus case fixes).
  The module performs no network or UI work, so it can be reused unchanged by a
  future Tauri command or native Rust service; `src/main/discovery.ts` is only
  the HTTP transport adapter.
- **Lyrics module** (`lyrics.rs`) - parses LRC and Enhanced LRC (word timings,
  metadata tags, multi-stamp lines, mixed/plain fallback), normalises embedded
  lyrics tags, and picks the best LRCLIB exact/search result using artist,
  title, duration, synced and Enhanced-LRC scoring.
- **Cover art module** (`coverart.rs`) - plans the iTunes/Deezer cover query
  (including placeholder handling), tokenises with stopword/feature stripping,
  scores cover candidates with confidence gates, and picks artist images.
- **Metadata helpers** (`metadata.rs`) - filename pattern inference
  (`01 - Artist - Title`, `Artist - Title`, `01. Title`) and folder-art
  preference selection (`cover.*`, `folder-*`, stem match, first image).
- **Queue state module** (`queue.rs`) - `queue_apply` handles play-context
  shuffle, play/pause insertion, add, remove index adjustment, move and
  shuffle on/off restoration. `usePlayer` only stores the returned state.
- **Catalog builder** - produces the human-readable album/artist catalog JSON
  written to `~/Lagu/catalog/`.
- **Vinyl record module** (`vinyl.rs`) - returns the original Lagu
  `cover3d` record spec: exact repeating radial groove gradient, 4 second
  spin, 1200px perspective, -16 degree tilt, 3:2 stage, two-third sleeve and
  same-height groove disc with a 42% artwork centre label. `VinylDisc.tsx`
  applies the returned values as CSS variables; the square sleeve sits over the
  record, the disc spins on album-tile hover and spins continuously on the album
  detail page.
- **Protocol helpers** (`protocol.rs`) - maps media/image file extensions to
  MIME types and parses HTTP Range headers (start-end, suffix, open-ended,
  clamping and 416 responses) for the `lagu://` handler in the main process.

A tiny hand-written JSON/percent-encoded boundary avoids pulling in serde or
proc-macros. The renderer wrappers in `lib/album.ts`, `player/queue.ts` and
`theme/palette.ts` keep a small typed API over the core, and `src/main/core.ts`
exposes the same Rust parsing, matching, queue, protocol and catalog functions
to the main process. `theme/palette.ts` exposes `visualizerColors()` so the canvas
visualizer precomputes its bar colours from the artwork palette in Rust
instead of rebuilding colour strings on every animation frame.

`wasm/laguCore.ts` inlines the `.wasm` as a base64 data URL (through a small
Vite plugin) and instantiates it with top-level await, so dependent modules only
evaluate when the core is ready and the app works from `file://` as well as
HTTP. The main process inlines the same module through `src/main/core.ts` and
instantiates it synchronously for discovery, lyrics, cover art, filename
helpers, catalog generation, vinyl spec and protocol helpers. `npm run build:wasm` rebuilds the
module for both sides.

## Playback engine

`player/engine.ts` wraps two `HTMLAudioElement`s plus a Web Audio graph:

- Each element feeds a gain node into a mix bus, then to master/destination and
  an `AnalyserNode` (visualizer). The mix can route through an HRTF `PannerNode`
  for 8D audio, driven by audio-rate oscillators so rotation is smooth.
- Two elements allow a sample-accurate crossfade near the end of a track.
- The engine is a module singleton because `createMediaElementSource` may only
  be called once per element.
- Playback time is exposed through `usePlaybackTime` (`useSyncExternalStore`);
  while playing it polls the audio element each animation frame for a smooth
  timeline and lyric highlighting.

Queue logic is kept separate from the audio engine.

## Library indexing

`library.ts` keeps two maps: **base tracks** (raw scanned tags plus derived
assets) and **effective tracks** (base merged with user overrides). The UI only
sees effective tracks, so reverting an edit is exact because the base is
untouched.

Scans stream results in batches with bounded concurrency, and support an
incremental mode that skips files whose mtime and size are unchanged. A
recursive filesystem watcher debounces changes and updates individual files.
The renderer buffers incoming batches before re-sorting.

## Theming

`theme/palette.ts` (Rust core for the math, DOM for the canvas) extracts a
restrained palette from the current artwork: a coarse colour histogram, scored
candidates, up to seven distinct hues ordered by hue, and a contrast-safe accent
set adapted to light or dark chrome. `applyTheme` writes CSS custom properties
and data attributes on the document root; the new shell and legacy views both
consume those tokens, so themes and artwork colours swap instantly.

## Persistence & IPC

`store.ts` writes plain JSON into `~/Lagu` (see
[Data & Storage](data-and-storage.md)) with atomic writes and backups. All IPC
channels are declared in `src/shared/ipc.ts`; the preload mirrors them one-to-one
so main, preload and renderer cannot drift.

## Dependencies

Deliberately small:

- **Electron 44**, **electron-vite 5**, **Vite 7**, **TypeScript 7**, **React 19**
- **music-metadata** for tags and embedded artwork
- **electron-updater** for update checks
- **material-symbols** (icon subset) and **@fontsource-variable/inter** (bundled
  Inter font), both local so the app works offline
- **electron-builder** for packaging
- **Rust** (optional at runtime) for the WASM core

Online features (lyrics via LRCLIB, cover/artist and metadata lookup via
iTunes/Deezer, update checks) are the only network usage; the player itself is
local-first and has no downloader, stream URL or Discord integration.

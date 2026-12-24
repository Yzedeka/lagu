# Architecture

Lagu is a **Tauri 2** desktop application. A Rust backend in `src-tauri/` owns
filesystem, media metadata, networking, persistence and native integration,
while a React 19 renderer in `src/renderer/src/` renders the interface. Shared
domain types and the typed API contract live in `src/shared/`, and a
zero-dependency Rust crate in `rust/lagu-core/` holds pure data logic that is
compiled to WebAssembly for the renderer and linked natively by the backend.

```
src/
  renderer/src/
    App.tsx         composition, theming, shortcuts, fullscreen, dialogs
    components/     NowPlaying, BottomBar, LibraryView, Browse, SettingsView, ...
    lib/laguApi.ts  typed Tauri command/event adapter
    player/         audio engine (crossfade + 8D), queue wrapper
    state/          React hooks (library, player, settings, artwork, updater, ...)
    theme/          palette wrapper + DOM applyTheme
    wasm/           laguCore.ts bridge + compiled lagu_core.wasm
    styles/         global.css + redesign.css
  shared/           domain types, LaguApi contract, media helpers, keybinds, sorting
rust/
  lagu-core/        zero-dependency Rust crate (native backend + WASM renderer)
src-tauri/src/
  lib.rs            app setup, Tauri commands, events, single-instance and open-with
  store.rs          shared ~/Lagu state, overrides, lyrics and cache helpers
  library.rs        folder scanning, tag/artwork parsing, loose-file registration
  watcher.rs        recursive filesystem watcher with debounced index updates
  online.rs         artwork/metadata/lyrics queues and network lookups
  updater.rs        signed updater checks, download progress and install
```

## Process model

- **Renderer** is the React 19 webview. It calls the Rust backend only through
  `src/renderer/src/lib/laguApi.ts`, which wraps Tauri `invoke`/event APIs in the
  typed `LaguApi` surface. It does not access Node or filesystem APIs directly.
- **Tauri backend** runs in Rust. Commands mutate the shared `~/Lagu` state and
  emit events; the renderer updates its local React state from those events and
  command responses.
- **Asset protocol** serves cached artwork, artist images, playlist covers and
  local media. Library folders and indexed files are allowed through the runtime
  asset scope, and Tauri serves file ranges so audio and video seeking work.
- **Rust core** provides pure logic without I/O. The renderer loads it as
  WebAssembly; the Tauri backend calls the same crate directly, so matching,
  parsing and filename/catalog rules are identical everywhere.

### Shared backend state

`AppState` in `src-tauri/src/lib.rs` holds:

- `Mutex<Store>` for `~/Lagu/settings.json`, `library.json` and overrides
- `Mutex<()>` scan lock and an atomic scanning flag
- `Mutex<online::OnlineQueues>` for artwork and metadata background queues
- `Mutex<watcher::Watchers>` for active folder watchers and debounced paths
- pending OS-opened files and a renderer-ready flag
- `Mutex<updater::UpdaterState>` for update status, pending update and package

Commands take the store lock only for short read/write sections; network and
filesystem parsing happen outside the lock. Scan and online work run on
background threads or `spawn_blocking` tasks.

## Backend modules

- **`store.rs`** persists the same user-visible `~/Lagu` folder used by earlier
  Lagu releases. It writes JSON atomically (temp file, sync, rename, `.bak`
  fallback), merges `metadata.json` overrides over base tracks, preserves
  unported root keys, and reads settings defaults from `lagu-core`.
- **`library.rs`** walks library folders with the same supported/unsupported
  extension lists, reads tags, duration, embedded pictures and embedded lyrics
  through `lofty`, caches embedded and folder artwork, fills gaps through the
  shared filename-inference and folder-art helpers, and writes `library.json`.
  Rescans reuse unchanged tracks; changed files are re-read. Loose files opened
  from the OS are registered into the index and added to the asset scope.
- **`watcher.rs`** uses `notify` to watch every library folder recursively.
  Events are debounced, filtered to supported media extensions and applied to
  `library.json` as add/update/remove operations, followed by `library:refresh`
  and online lookup queueing for new files. Removed folders drop their watcher.
- **`online.rs`** uses `ureq` as the HTTP transport and calls `lagu-core` for
  cover planning/picking, iTunes/Deezer discovery scoring, LRCLIB lyric
  selection and defaults. It downloads and caches covers/artist images,
  applies discovered metadata as ordinary `metadata.json` overrides, caches
  lyrics in `~/Lagu/lyrics`, and runs gentle background queues after scans and
  new files. Manual commands cover single/missing artwork, artist images, cover
  lookup, metadata discovery and online lyrics.
- **`updater.rs`** wraps `tauri-plugin-updater`. Packaged launches check the
  configured `latest.json` endpoint with the committed public key, auto-download
  a newer signed artifact, emit `update:changed` progress and install on request
  from the update screen. `LAGU_UPDATE_URL` overrides the feed and enables
  checks in development. `bundle.createUpdaterArtifacts` produces signed update
  artifacts at build time.
- **`lib.rs`** wires plugins for dialogs, opening paths, single instance and
  the updater, starts watchers and startup scans, handles OS open-with files
  (argv, second instance, macOS opened URLs), manages window zoom/fullscreen,
  and exposes the Tauri command surface.

Lyrics resolution order is imported `.lrc`, sidecar `.lrc`, embedded tags, then
cached online lyrics. Hiding a track removes it from the base index and adds it
to the hidden list; restore clears the hidden list and rescans. Trashing moves
files to the OS trash and removes successfully trashed tracks from the index.

## Renderer

- **Playback engine** (`player/engine.ts`) wraps two `HTMLAudioElement`s plus a
  Web Audio graph. Each element feeds a gain node into a mix bus, then master
  and an `AnalyserNode` for the visualizer. The mix can route through an HRTF
  `PannerNode` for 8D audio. Two elements allow a sample-accurate crossfade near
  the end of a track. Playback time is exposed through `usePlaybackTime`; queue
  logic lives in `player/queue.ts`.
- **Library state** (`state/useLibrary.ts`) fetches `library:state` and
  subscribes to scan, watchdog and online progress events. Online and watcher
  changes emit `library:refresh`; scan batches are coalesced before sorting.
- **Theming** (`theme/palette.ts` and components) extracts a restrained palette
  from the current artwork using the Rust core, writes CSS custom properties and
  data attributes on the document root, and adapts accents to light or dark
  chrome.
- **Events** use stable names: `library:progress`, `library:batch`,
  `library:done`, `library:refresh`, `artwork:progress`,
  `metadata:discovery-progress`, `window:fullscreen-changed`, `update:changed`
  and `library:open-files`.

## Rust/WASM core

`rust/lagu-core` is a zero-dependency crate compiled to
`wasm32-unknown-unknown` (about 315 KB) for the renderer and linked natively by
the Tauri backend:

- **Album module** - album keys, folder/CD-disc grouping, guest-artist merging,
  album/artist/folder construction and album sorting.
- **Queue module** - play-context shuffle, play/pause insertion, add, remove,
  move and shuffle on/off restoration.
- **Palette module** - colour-space math, accessible accent palettes, artwork
  histogram extraction and visualizer gradient sampling.
- **Metadata discovery** (`discovery.rs` with `json_parse.rs`) - search query
  planning, iTunes/Deezer payload parsing, candidate scoring with artist, title,
  album and duration gates, cross-provider clustering, title-only popularity and
  fill-only patch assembly. The Tauri backend passes raw HTTP responses in and
  applies the returned patch.
- **Lyrics** (`lyrics.rs`) - LRC and Enhanced LRC parsing, embedded lyric tag
  normalization and LRCLIB exact/search candidate scoring.
- **Cover art** (`coverart.rs`) - iTunes/Deezer cover and artist-image query
  plans, tokenization, confidence gates and best-candidate selection.
- **Metadata helpers** (`metadata.rs`) - filename inference and conventional
  folder-art preference order.
- **Catalog builder** - human-readable album/artist catalog JSON for
  `~/Lagu/catalog/`.
- **Vinyl record** (`vinyl.rs`) - the original `cover3d` record spec used by
  `VinylDisc.tsx`: groove gradient, 4 second spin, 1200px perspective, -16
  degree tilt, 3:2 stage, two-thirds sleeve and same-height disc with a 42%
  artwork label.
- **Settings defaults** (`settings.rs`) - shared default settings JSON read by
  both the Tauri store and the renderer.
- **Protocol helpers** (`protocol.rs`) - MIME table and HTTP Range parsing
  shared by tests and helpers; Tauri's asset protocol handles actual media
  serving.

The renderer inlines the compiled `.wasm` as a base64 data URL through a small
Vite plugin and instantiates it with top-level await. `npm run build:wasm`
rebuilds the module into `src/renderer/src/wasm/`.

## Persistence & dependencies

Persistent data lives in `~/Lagu`: `settings.json`, `library.json`,
`metadata.json`, `lyrics/`, `artwork/` and `catalog/`. Writes are atomic and keep
a `.bak` fallback. See [Data & Storage](data-and-storage.md).

Deliberately small dependency set:

- **Tauri 2**, **Rust**, **Vite 7**, **TypeScript 7**, **React 19**
- Rust crates: `lofty` (tags/artwork/embedded lyrics), `ureq` (HTTP),
  `notify` (filesystem watcher), `trash` (OS trash), `tauri-plugin-dialog`,
  `tauri-plugin-opener`, `tauri-plugin-single-instance`, `tauri-plugin-updater`
- Renderer: `@tauri-apps/api`, `@fontsource-variable/inter`, `material-symbols`
  icon subset
- Packaging: Tauri CLI with NSIS/AppImage/deb/rpm/dmg bundle targets

Online features (LRCLIB lyrics, iTunes/Deezer cover/artist/metadata lookup and
update checks) are the only network usage; playback itself is local-first with
no downloader or remote stream URL support.

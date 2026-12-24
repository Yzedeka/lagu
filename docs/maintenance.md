# Maintenance Notes

Notes from the r1.0 hardening pass: what moved into the Rust/WebAssembly core,
what was removed, and how the changes were verified.

## Migrated to Rust/WASM

- **Visualizer gradient sampling.** `components/Visualizer.tsx` no longer parses
  hex colours or interpolates gradient stops on every animation frame. The new
  `visualizer_colors` export in `rust/lagu-core/src/palette.rs` samples the
  artwork palette into CSS `rgb(...)` strings, and `theme/palette.ts` exposes
  `visualizerColors(colors, count)` for the canvas. The 52 bar colours are
  computed once per palette change instead of rebuilding 52 strings per frame.
- **Shared boundary helper.** `paletteFromColorCore` in `wasm/laguCore.ts` now
  uses the existing `withInput` buffer helper, so it has one allocation path
  instead of duplicating the copy/dealloc dance.
- **Smaller track payloads.** The album/artist/folder builders no longer send
  the unused track `id` field across the WASM boundary. `locator` already
  identifies the track, so each encoded track line is shorter.
- **Warning-free output buffer.** The module output buffer uses a single
  `UnsafeCell<Vec<u8>>` wrapper instead of a `static mut Vec`, removing the
  Rust 2024 mutable-static warnings while keeping the same `out_ptr`/`out_len`
  contract.
- **Online metadata discovery.** `rust/lagu-core/src/discovery.rs` (with the
  zero-dependency `json_parse.rs` reader) is now the single implementation of
  search planning, iTunes/Deezer payload parsing, artist/title/album/duration
  scoring, cross-provider recording clustering, the title-only popularity rule
  and fill-only patch assembly. It is exported as `discovery_plan` and
  `discovery_evaluate`. `src/main/core.ts` loads the same compiled WASM in the
  main process, `src/main/discovery.ts` is only the HTTP transport to iTunes
  Search, Deezer search and Deezer track detail, and `LibraryService` applies
  returned patches as ordinary `metadata.json` overrides. No JavaScript
  matching or normalization logic was added, and no dependencies were added.
  The UI additions are the Settings -> Metadata tab (toggle plus background
  queue button/progress) and **Find metadata online** in track/album context
  menus; `npm test` now exercises the discovery exports with synthetic
  provider fixtures.
- **Lyrics parsing and LRCLIB matching.** `rust/lagu-core/src/lyrics.rs` now
  owns LRC and Enhanced LRC parsing (line/word timestamps, metadata tags,
  multi-stamp lines, sorting, plain and mixed fallback), embedded lyrics tag
  normalisation and LRCLIB exact/search candidate scoring. New exports:
  `lyrics_parse_lrc`, `lyrics_parse_embedded`, `lyrics_pick_search` and
  `lyrics_pick_exact`. `src/main/lyrics.ts` is reduced to file resolution,
  URL building and HTTP transport.
- **Cover-art and artist-image matching.** `rust/lagu-core/src/coverart.rs`
  builds the iTunes/Deezer query plan, tokenises names with the original
  stopword and feature-bracket rules, scores cover candidates with the same
  confidence gates, and picks artist images. `src/main/coverart.ts` keeps only
  the fetch/download transport.
- **Queue state transitions.** `rust/lagu-core/src/queue.rs` (exported as
  `queue_apply`) handles play-context shuffle, play-track append/select,
  play-next insertion, add, remove index adjustment, move and shuffle on/off
  restoration. The `usePlayer` callbacks now only store the returned state and
  update player refs.
- **Filename and folder-art helpers.** `rust/lagu-core/src/metadata.rs`
  infers artist/title/track number from filename patterns and chooses folder
  cover art using the conventional basename order.
- **Catalog builder.** The album/artist catalog JSON written to
  `~/Lagu/catalog/` is produced by the Rust core (`build_catalog`) from encoded
  tracks, using the same album/artist grouping keys and ordering.
- **Vinyl album records.** `rust/lagu-core/src/vinyl.rs` (`vinyl_spec`)
  returns the original Lagu `cover3d` record spec: the exact repeating radial
  groove background, 4 second spin, 1200px perspective, -16 degree tilt, 3:2
  stage, two-third square sleeve and same-height groove disc with a 42% artwork
  centre label. `VinylDisc.tsx` applies the spec as CSS variables, matching the
  old `cover3d` markup and CSS one-to-one; the disc spins on album-tile hover
  and continuously on the album detail page. The **Vinyl Albums** setting lives
  under Settings -> Customization and defaults to on.
- **Media protocol helpers.** `rust/lagu-core/src/protocol.rs` (`mime_for`
  and `parse_range`) owns the extension-to-MIME table and HTTP Range parsing
  used by `src/main/protocol.ts` for the `lagu://` scheme, including suffix,
  open-ended, clamped and unsatisfiable range handling.

Across the migration passes the zero-dependency Rust core grew to about 5,000
lines of tested logic (plus small typed wrappers in `src/main/core.ts` and
`src/renderer/src/wasm/laguCore.ts`). No JavaScript matching/parsing
implementations were left behind, and no new dependencies were added.

## Branding refresh

- Adopted the updated assets from `Branding/`: the gradient app icon
  (`lagu-icon.png`), colour note mark (`note-color.png`), mesh-gradient
  backdrop (`mesh-gradient.png`), frame/social card (`lagu-frame.png/.svg`) and
  the existing wordmark.
- Replaced the old app icon in `src/renderer/src/icons/app_icon.png`,
  `build/icon.png` and regenerated the multi-size `build/icon.ico`. The app top
  bar keeps the old monochrome simple mark, while the separate website
  repository uses the colour note mark in its header/footer and the gradient
  icon as its favicon; its hero uses an optimised `mesh-gradient.webp` backdrop
  and `og-image.png` is generated from the new frame. The old monochrome copy
  was removed from the website assets (the renderer keeps
  `simple-lagu-icon.png` for the top bar, and the source kit remains in
  `Branding/`).

## Removed and simplified

- Deleted the unused `state/useLyricsAvailable.ts` hook.
- Removed 13 unused icon exports from `icons/index.tsx` and rebuilt the subset
  font: 44 glyphs, about 7.6 KiB (down from about 8.5 KiB).
- Trimmed about 1,750 lines of dead CSS from `styles/global.css` (roughly 32 KB
  smaller): old sidebar, queue, bottom bar, searchbox/search dropdown, download
  dialog, pinned sidebar, 3D cover and legacy now-playing styles.
- Removed the obsolete 3D cover wrapper markup from `AlbumGrid` and `AlbumView`;
  artwork now renders directly in its existing containers.
- Removed unused IPC surface: the `pins.get` call and `pins:get` channel (pins
  already arrive with `library.state()`) and `window.setFullscreen` (the window
  only ever toggles fullscreen).
- Removed dead shared types (`LibraryState`, `LibraryEvents`, `AppStateSnapshot`),
  unused exported interfaces and helpers in hooks and main modules, and the
  unused `codec`, `bitrate`, `sampleRate`, `channels` and `lossless` fields from
  stored `Track` records. Those values were written during scans but never read.
- `Store.load()` now copies only known `AppSettings` keys, so obsolete settings
  left in old `settings.json` files are dropped instead of being carried
  forward.

## Tauri migration started

- Added a Tauri 2 shell in `src-tauri/` while keeping Electron as the default
  shell. The renderer now imports one typed adapter
  (`src/renderer/src/lib/laguApi.ts`) that selects Electron preload or Tauri
  commands.
- Ported slices so far: shared default settings in
  `rust/lagu-core/src/settings.rs`; Tauri commands and store in
  `src-tauri/src/` for settings get/set/reset, queue load/save, read-only
  library state from the existing `library.json`/`metadata.json`, metadata
  edits/clears and lyrics offsets, hidden tracks and restore, track/playlist
  cover pickers with native dialogs, pins, playlists, artist bios, cached
  artwork and artist image serving via the asset protocol, local lyrics
  resolution (imported, sidecar, online cache), .lrc import and lyrics cache
  clearing, artwork cache clearing that keeps user covers, native folder
  picking, folder add/remove/rescan, library scanning and `library.json`
  writing, tag reading with `lofty` plus embedded/folder artwork caching,
  filename/cover helpers through the shared Rust core, scan progress/batch/done
  events, online artwork and artist-image lookup via iTunes/Deezer, online
  metadata discovery with fill-only/default and overwrite rules, online lyrics
  lookup via LRCLIB, background artwork/metadata queues with progress and
  refresh events, recursive filesystem watching with debounced index updates
  and online enrichment, single-instance OS open-with plus loose-file
  registration and asset scope, OS trash with index cleanup, embedded lyrics
  extraction through the shared parser, signed Tauri updater checks/downloads
  through `tauri-plugin-updater` with status events and the shared update
  screen, Tauri bundle metadata, file associations, updater artifacts and
  `dist:tauri*` packaging scripts, plus a CI `tauri` job; playback of library
  media through the range-capable asset protocol, data folder opener, zoom with
  startup restore and fullscreen; a standalone `vite.tauri.config.ts` renderer
  build on port 5174. Verified the Tauri dev window against the real library:
  startup incremental scan preserved existing tracks and artwork while
  discovering a newly placed untagged file, automatic online metadata/artwork
  filled its tags and cover, manual cover/artist image/online lyrics worked,
  watcher add / modify / remove updated a temporary folder, a second launch
  with a WAV file forwarded through single-instance open-with and played it,
  embedded USLT LRC tags resolved as synced lyrics, trash moved a temp file to
  the OS recycle bin and removed it from the library, a signed local update
  manifest drove checking -> available -> downloading -> ready in the update
  screen, and playback advanced through the asset protocol after MSVC Build
  Tools 2022 were installed.
- Verified with `npm run typecheck`, `npm test`, `npm run build`,
  `npm run build:tauri`, `cargo test --manifest-path rust/lagu-core/Cargo.toml`
  (29 Rust core tests), `cargo test --manifest-path src-tauri/Cargo.toml --lib`
  (16 Tauri tests covering store, override, lyrics/embedded lyrics, cover
  cache, scanner fallback, online helpers, CLI filter and index mutation),
  `rustfmt --check`, a live `npm run tauri dev` session with startup scan,
  automatic online metadata/artwork, covers, artist image, online/embedded
  lyrics, folder add/remove, watcher updates, open-with, trash and playback,
  a signed local updater manifest driving the update screen to `ready`, and a
  Windows release build producing `Lagu Music Player_1.0.0_x64-setup.exe`
  plus its updater `.sig` (MSVC Build Tools 2022 + Windows SDK installed;
  WebView2 present).

## Dependencies

All dependencies in the root `package.json` and the separate website
repository's `package.json` were checked against their actual imports and
build scripts. Every package is still used:

- `material-symbols` is the source font for `scripts/subset-icons.py`.
- `music-metadata` is bundled into the main process by `electron.vite.config.ts`.
- `electron-updater` powers packaged update checks.
- Website `@types/node` is required by its TypeScript config and Vite config.

No packages were removed in this pass because none were unused.

## Verification

- `npm run build:wasm` (Rust 1.100.1, `wasm32-unknown-unknown`, release,
  warning free).
- `cargo check --tests --release --target wasm32-unknown-unknown` confirms the
  Rust unit tests compile. Running the host `cargo test` binary needs the MSVC
  linker, which is not installed in this environment.
- Node smoke tests (`npm test`) against the built WASM cover `visualizer_colors`,
  album grouping and duration, artist/folder builders, album keys, queue
  shuffle and unshuffle, palette generation, and online metadata discovery
  (title-only popularity, capitalization, duration steering and rejection,
  wrong-artist rejection, distinct title parentheses, fill-only versus
  overwrite, collaboration clustering, and graceful no-source handling), plus
  the second-pass exports: Enhanced/plain/mixed/multi-stamp LRC parsing,
  embedded lyrics tags, LRCLIB exact and search scoring, iTunes/Deezer cover
  and artist-image confidence gates, filename inference, folder-art
  preference, catalog generation, every queue state transition, the cover3d
  vinyl spec, and media protocol MIME/Range helpers.
- `npm run typecheck` and `npm run build` for the desktop app, including the
  main-process copy of the inlined WASM core.
- Runtime checks in the running app covered Now Playing with the visualizer,
  Library, an album detail view and Settings, plus automatic background
  metadata discovery after a scan, the Settings -> Metadata toggle and queue
  button, the track context-menu action, and the manual discovery API on live
  iTunes/Deezer responses. After the second pass: cached/online lyrics parsed
  through Rust, a live artist-image lookup through Rust, playback queue
  shuffle/restore via the UI, the regenerated `~/Lagu/catalog` files, the
  cover3d vinyl album grid/detail views (hover spin and continuous detail
  spin), and the bottom-bar play glyph directly over the cover artwork.
- Website `npm run typecheck` and `npm run build` after adding this page, the
  updated docs and the new branding; the home page was checked in a headless
  browser for the new colour mark and mesh-gradient backdrop.

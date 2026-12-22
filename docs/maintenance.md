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

## Dependencies

All dependencies in the root and website `package.json` files were checked
against their actual imports and build scripts. Every package is still used:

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
  overwrite, collaboration clustering, and graceful no-source handling).
- `npm run typecheck` and `npm run build` for the desktop app, including the
  main-process copy of the inlined WASM core.
- Runtime checks in the running app covered Now Playing with the visualizer,
  Library, an album detail view and Settings, plus automatic background
  metadata discovery after a scan, the Settings -> Metadata toggle and queue
  button, the track context-menu action, and the manual discovery API on live
  iTunes/Deezer responses.
- Website `npm run typecheck` and `npm run build` after adding this page.

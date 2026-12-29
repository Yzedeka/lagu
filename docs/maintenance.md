# Maintenance Notes

Notes from the r1.0 hardening and Tauri migration work: what lives in Rust, what
was removed, and how the app was verified.

## Rust core

The zero-dependency crate in `rust/lagu-core/` now holds about 5,000 lines of
tested pure data logic. It is compiled to `wasm32-unknown-unknown` for the
renderer and linked natively by the Tauri backend:

- **Album, artist and folder builders** group tracks by album key, CD folder,
  lead artist and guest-artist merging, with the Rust core handling sorting and
  catalog JSON.
- **Queue state** (`queue.rs`) handles play-context shuffle, play/pause
  insertion, add, remove, move and shuffle on/off restoration.
- **Palette** computes artwork colour histograms, accessible accents and
  visualizer gradient stops.
- **Metadata discovery** (`discovery.rs`, zero-dependency JSON parser) plans
  iTunes/Deezer searches, scores candidates against title/artist/album/duration,
  clusters recordings across providers, applies title-only popularity and builds
  fill-only patches. `src-tauri/src/online.rs` is only the HTTP transport and
  applies returned patches as `metadata.json` overrides.
- **Lyrics** (`lyrics.rs`) parses LRC and Enhanced LRC, normalizes embedded
  lyric tags and selects LRCLIB exact/search candidates. `online.rs` and
  `store.rs` call it directly.
- **Cover art** (`coverart.rs`) plans cover/artist queries, tokenizes names,
  scores candidates with confidence gates and picks artist images; `online.rs`
  downloads and caches the selected result.
- **Filename and folder-art helpers** (`metadata.rs`) infer artist/title/track
  number from filenames and pick conventional folder covers; `library.rs` uses
  them during scans and watcher updates.
- **Settings defaults** (`settings.rs`) are the single source of defaults for
  the Tauri store and the renderer.
- **Vinyl cover3d spec** (`vinyl.rs`) returns the original record spec used by
  `VinylDisc.tsx`: repeating radial grooves, 4 second spin,
  1200px perspective, -16 degree tilt, 3:2 stage, two-thirds sleeve and
  same-height disc with a 42% artwork label.
- **Protocol helpers** (`protocol.rs`) map extensions to MIME types and parse
  HTTP Range headers for shared tests/helpers; Tauri's asset protocol serves
  local media with range support.

## Branding refresh

- Branding assets live in `Branding/`: gradient app icon (`lagu-icon.png`),
  colour note mark (`note-color.png`), mesh-gradient backdrop, frame/social
  card and wordmark.
- `src/renderer/src/icons/app_icon.png`, `build/icon.png` and the multi-size
  `build/icon.ico` are the packaging icons. The top bar keeps
  `simple-lagu-icon.png`.
- The separate website repository uses the colour note mark in its header and
  footer and the gradient icon as its favicon.

## Cleanup and Electron removal

- Removed the Electron shell (`src/main`, `src/preload`), `electron-vite`,
  `electron-builder.yml`, the old TypeScript IPC map, legacy packaging scripts
  and Electron-only docs sections.
- Removed npm dependencies `electron`, `electron-builder`, `electron-vite`,
  `electron-updater` and `music-metadata`; `npm install` pruned them and the
  lockfile. The renderer now talks only to Tauri through one typed adapter in
  `src/renderer/src/lib/laguApi.ts` and `src/shared/media.ts` uses Tauri's
  asset protocol.
- Removed unused icons, CSS, shared types and IPC stubs during earlier passes.
- The Tauri store normalizes saved settings against the Rust core defaults, so
  obsolete keys are dropped.
- Project scripts are Tauri-native now: `npm run dev` is `tauri dev`,
  `npm run build` builds the Tauri renderer, and `npm run dist*` calls the Tauri
  CLI.

## Tauri backend migration completed

- **Store and API:** shared `~/Lagu` JSON store, settings get/set/reset, queue
  persistence, metadata edits/clears, lyrics offsets, pins, playlists, artist
  bios, cover pickers, data folder, zoom and fullscreen.
- **Library:** folder picker/add/remove/rescan, recursive media scan, `lofty`
  tags/duration/embedded art, folder covers through the shared helpers,
  `library.json` writes, loose-file open, and hidden/trash handling.
- **Watcher:** recursive `notify` watching, debounced add/update/remove index
  changes, live refresh events and online enrichment for new files.
- **Online:** artwork/artist images, metadata discovery with Deezer detail
  enrichment, LRCLIB lyrics, background progress queues and cached results.
- **Lyrics:** imported `.lrc`, sidecar files, embedded tags and online cache.
- **Desktop integration:** single-instance plugin, OS open-with/argv/macOS
  opened URLs, OS trash, native dialogs/opener and runtime asset scope.
- **Updater and packaging:** `tauri-plugin-updater` with signed manifests and
  progress events, bundle metadata, file associations, signed updater
  artifacts, Windows NSIS / Linux / macOS scripts and CI coverage.
- **Cutover:** package defaults switched to Tauri, Electron source and
  dependencies removed, docs and tooling rewritten.

## Bug fixes in the cutover builds

- Lyrics auto-scroll pauses while the pointer is over the lyric column and
  cancels any in-flight smooth scroll, so clicking a line no longer lands on a
  different line sliding under the cursor. Manual wheel/touch scrolling pauses
  auto-scroll for four seconds. Verified in the Tauri dev window with real
  mouse input dispatched during an active smooth scroll: the column froze at
  the hover point while playback advanced, and clicking a visible line jumped
  to that line's timestamp (2:35) with the matching line highlighted.
- Manual seeks, including lyric line clicks, settle an in-flight crossfade so
  the outgoing track does not keep fading underneath the new position.
- Importing or clearing lyrics in the Lyrics dialog now awaits the native dialog
  and refreshes its status instead of relying on a fixed timeout.
- Clicking the already-current track in search or a pinned list now resumes a
  paused track, restarts an ended track, or reloads it if it is not loaded yet.
- Replaying a context that starts on the current track reloads it and starts
  playback even when paused.
- The installer and uninstaller executable icon was explicitly set to
  `build/icon.ico`; the built NSIS setup icon was extracted and matched the app
  icon at 32px.
- Added the first-run quick tour (five steps: welcome, add music, player bar,
  search, settings) stored in local webview storage.

## Dependencies

Root `package.json` dependencies are all used:

- `@tauri-apps/api` - Tauri command/event bridge
- `@fontsource-variable/inter` - bundled UI typeface
- `@tauri-apps/cli` - dev, build and packaging CLI
- `@types/node`, `@types/react`, `@types/react-dom`, `@vitejs/plugin-react`,
  `material-symbols`, `react`, `react-dom`, `typescript`, `vite` - UI and
  build tooling

Rust backend crates in `src-tauri/Cargo.toml`:

- `tauri`, `tauri-plugin-dialog`, `tauri-plugin-opener`,
  `tauri-plugin-single-instance`, `tauri-plugin-updater`
- `serde_json`, `sha1`, `lofty`, `uuid`, `ureq`, `notify`, `trash`
- local `lagu-core`

Rust/WASM core in `rust/lagu-core/Cargo.toml` remains zero-dependency.

## Verification

- `npm run typecheck`, `npm test`, `npm run build`
- `cargo test --manifest-path rust/lagu-core/Cargo.toml` - 29 core tests
- `cargo check --manifest-path src-tauri/Cargo.toml`
- `cargo test --manifest-path src-tauri/Cargo.toml --lib` - 16 Tauri tests
  covering store, overrides, lyrics/embedded lyrics, cover cache, scanner
  fallback, online helpers, CLI filtering and index mutation
- `rustfmt --check` on `src-tauri/src`
- Live `npm run dev` (Tauri) checks against the real library: startup scan,
  online metadata/artwork, watcher add/modify/remove, single-instance OS
  open-with and loose WAV playback, OS trash, embedded USLT lyrics, manual
  cover/artist image/online lyrics, zoom/fullscreen and playback
- Signed local updater smoke test: a local signed manifest for version 9.9.9
  drove `checking -> available -> downloading -> ready` and the update screen
  showed `Update ready / Version 9.9.9 is ready to install.`
- Windows release packaging: `npm run dist:win` produced
  `Lagu Music Player_1.0.0_x64-setup.exe` (about 4.89 MiB) and
  `Lagu Music Player_1.0.0_x64-setup.exe.sig`; `npm run release:manifest`
  staged `release/latest.json`, and the installer, signature and manifest were
  published under the website repository's `public/downloads/` together with a
  working Windows download page.
- Automated update pipeline verified end to end (2026-12-24): pushing app commit
  `1d6c2d5` to `main` triggered the `Release` workflow, which committed the
  `v1.0.1` version bump (`868ca42 [skip ci]`), built and signed the NSIS
  installer on `windows-latest`, published `Lagu Music Player_1.0.1_x64-setup.exe`,
  its `.sig` and `latest.json` to `JetArndt/lagusite` (`24b35b6`), and updated
  the site's download constants. The raw manifest URL served version `1.0.1`
  immediately after the run.
- Live client auto-update verified with a release build reporting version
  `1.0.0` and the new raw endpoint: it fetched the published `1.0.1` manifest,
  downloaded the real installer, showed `Update ready` with the 20-second
  automatic restart countdown, then installed and restarted by itself. The
  installed `%LOCALAPPDATA%\Lagu Music Player\lagu.exe` reported version
  `1.0.1`; the restarted app reported updater status `none`.
- Periodic updater check verified in dev with a local signed manifest and
  `LAGU_UPDATE_INTERVAL_SECS=3`: while the feed matched the running version it
  rechecked every three seconds with no blocking screen, and switching the feed
  to `9.9.9` produced `ready`, the countdown and an automatic install attempt
  (the intentionally invalid test binary surfaced `invalid updater binary
  format` on the update screen).
- Legacy 1.0.0 installers created before commit `1d6c2d5` only know the
  `lagu.yzedeka.com` endpoint, which currently does not resolve, so those
  clients need one manual install of 1.0.1. Every build from 1.0.1 onward uses
  the live raw GitHub manifest first and auto-installs new releases.

## Release 1.0.0 packages

- The multi-platform Release workflow (run `52576729259`) built:
  `Lagu Music Player_1.0.0_x64-setup.exe` (NSIS, signed updater artifact),
  `Lagu Music Player_1.0.0_x64-portable.exe` (portable release binary),
  `Lagu Music Player_1.0.0_amd64.deb` (signed Linux package) and
  `Lagu Music Player_1.0.0_x86_64.flatpak` (GNOME 51 runtime bundle).
- The staged `latest.json` lists `windows-x86_64` and `linux-x86_64` with
  signatures. Flatpak builds set `LAGU_NO_UPDATER=1` and update through Flatpak.
- The packages were published to `JetArndt/lagusite` (`b695339`), the download
  page was updated with Windows installer, portable exe, Linux `.deb` and
  Flatpak cards, and the built site was deployed to Cloudflare Pages project
  `lagu` (deployment `4b08b143`), replacing `lagu-8rt.pages.dev` and
  `lagu.zeax.org`. The workflow's publish job needed a corrected
  `update-site-release.mjs` after the deb filename changed to
  `Lagu Music Player_<version>_amd64.deb`; the repository copy was fixed for
  later runs.

## Memory test (Windows installed release)

Measured the installed release app (`%LOCALAPPDATA%\Lagu Music Player\lagu.exe`)
launched normally by the user, without remote debugging, dev tooling or
additional WebView2 flags. The process tree is `lagu.exe` plus 7 WebView2
browser/renderer/GPU/utility child processes.

| Metric | Total | `lagu.exe` backend | WebView2 children |
| --- | ---: | ---: | ---: |
| Task Manager Memory (private working set) | 273.2 MB | 5.0 MB | 268.2 MB |
| Private bytes (commit) | 453.1 MB | 7.9 MB | 445.2 MB |
| Working set, shared pages summed per process | 705.5 MB | 35.9 MB | 669.6 MB |

Task Manager's Memory column is the private working set, so the user-facing
figure is about **273 MB** in normal use. The 705.5 MB working set total counts
shared WebView2 pages once per process and is not representative of actual RAM
use. The Rust backend process itself stays around 5 to 8 MB.

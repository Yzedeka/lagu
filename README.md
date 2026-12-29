<p align="center">
  <img src="Branding/lagu-icon.png" alt="Lagu app icon" width="96" />
</p>

<h1 align="center">Lagu Music Player</h1>

<p align="center">
  A lightweight, local-first desktop music player for the music you already own.
</p>

<p align="center">
  <strong>r1.0 in development</strong> · Windows · macOS · Linux
</p>

![Lagu Now Playing screen](https://raw.githubusercontent.com/JetArndt/lagusite/main/public/screenshots/now-playing.png)

Lagu is a desktop player for your own music library. Add folders from your disk and Lagu turns them into a clean, fast player with a focused Now Playing screen, artwork-driven colours, a real queue, playlists and synced lyrics. No streaming, no accounts, no cloud.

## Status

- **r1.0 is available.** Download the Windows installer or portable exe and the Linux `.deb` or Flatpak bundle from the website; macOS builds are still on the way.
- Local files only. There is no downloader, no YouTube/yt-dlp, no remote stream URLs and no Discord integration.
- Works fully offline. Optional online lookups for missing cover art, missing metadata and lyrics can be turned off in Settings.

## Features

- **Local library**: add folders from your disk and browse by Songs, Albums, Artists, Playlists and Folders. Your files are never moved, renamed or rewritten.
- **Now Playing**: a rounded album cover or an optional spinning vinyl disc, artwork-derived accent colours, a spectrum visualizer and a gradient timeline.
- **Live search**: the search button grows into a search field with live results for songs, albums, artists and playlists.
- **Playback**: play/pause, previous/next, seek, volume, shuffle, repeat, crossfade, 8D audio and an editable queue.
- **Music videos**: MP4, MOV and M4V files are scanned and receive metadata like songs. A video button appears next to Queue when the current track is a video; the video plays in place of the cover on Now Playing, lyrics can be shown underneath it at the same time, and fullscreen fills the screen with the video.
- **Playlists and pins**: custom covers or a 2x2 mosaic from the first four tracks, plus an optional left sidebar (V) for playlists and pinned songs, albums and artists with drag-to-reorder.
- **Lyrics**: synced LRC and word-by-word Enhanced LRC, sidecar and embedded lyrics, `.lrc` import, per-track offsets and optional LRCLIB lookup.
- **Themes and layout**: Black, Dark, Grey and Light themes, artwork or fixed accent colour, adjustable corner radius, density, font, zoom and performance mode.
- **Metadata discovery**: a Rust module fills missing artist, album, year, genre and track details from iTunes/Deezer, using song length to reject wrong versions and picking the most popular song when a file only has a title. Fill-only by default, saved as overrides.
- **Keybinds**: every app action can be rebound in Settings -> Keybinds.
- **Quick tour**: a five-step guided tour appears on the first launch after install and highlights adding music, the player bar, search and settings.
- **Rust core**: album grouping, queue state transitions, artwork palette extraction, the vinyl record cover3d spec, online metadata matching, LRC/Enhanced LRC parsing, LRCLIB and cover-art scoring, filename/folder-art inference, catalog building and media protocol helpers run in a zero-dependency Rust crate compiled to WebAssembly for the renderer and linked natively by the Tauri backend.

## Keyboard shortcuts

Press `?` inside the app to see your current bindings. Rebinding is available in Settings -> Keybinds.

| Action | Default |
| --- | --- |
| Play / pause | `Space` |
| Next track | `N` |
| Previous track | `P` |
| Mute / unmute | `M` |
| Toggle shuffle | `S` |
| Cycle repeat mode | `R` |
| Show / hide lyrics | `L` |
| Show / hide queue | `Q` |
| Toggle library view | `B` |
| Toggle pins and playlists sidebar | `V` |
| Fullscreen | `F` |
| Go to Now Playing | `0` |
| Library (Songs) | `1` |
| Albums | `2` |
| Artists | `3` |
| Folders | `4` |
| Show / hide shortcut help | `?` |

Fixed controls:

| Action | Keys |
| --- | --- |
| Seek back / forward 5 seconds | `←` / `→` |
| Volume up / down | `↑` / `↓` |
| Previous / next track | `Ctrl + ←` / `Ctrl + →` |
| Open Settings | `Ctrl + ,` |
| Zoom in / out | `Ctrl + =` / `Ctrl + -` |
| Reset zoom | `Ctrl + 0` |
| Close overlay / exit fullscreen | `Esc` |

## Tech stack

- **Desktop shell**: Tauri 2 with a Rust backend in `src-tauri/` and a React renderer. Settings, queue persistence, library folder management, scanning and filesystem watching (tags, embedded/folder artwork), online artwork/metadata/lyrics lookup, metadata edits, hidden tracks, cover pickers, pins, playlists, artist bios, cached artwork and media serving, local and embedded lyrics, playback, single-instance OS open-with, trash, zoom, data folder opener, window fullscreen, signed auto-updates and native packaging are all implemented in Tauri.
- **UI**: React 19 and TypeScript, with Material Symbols icons and the Inter typeface.
- **Rust core**: zero-dependency crate in `rust/lagu-core`, compiled to `wasm32-unknown-unknown` for the renderer and linked natively by the Tauri backend. Discovery, lyrics, cover-art matching, queue state, filename inference, catalog building, vinyl spec and protocol helpers keep their logic in Rust.
- **Audio**: HTMLAudioElement playback through a Web Audio graph for crossfade, 8D audio and the visualizer. Local files stream through Tauri's range-capable asset protocol.
- **Metadata**: `lofty` in the Rust backend reads tags, embedded artwork, embedded lyrics and duration; folder covers are discovered through the shared Rust helpers.
- **Website**: Vite and React in a separate repository, [JetArndt/lagusite](https://github.com/JetArndt/lagusite).

## Getting started

Requirements: Node.js 22+, npm and Rust 1.90+ with the Tauri platform prerequisites (MSVC Build Tools and Windows SDK on Windows plus WebView2, or WebKitGTK and related packages on Linux).

```bash
npm install
npm run dev          # start the Tauri app from source
npm run build        # build the renderer bundle into out/tauri-renderer
npm run typecheck    # TypeScript checks
npm test             # WASM smoke tests
npm run build:wasm   # rebuild the Rust/WASM core (requires wasm32-unknown-unknown)
npm run dist         # build native bundles and signed updater artifacts for this platform
npm run dist:win     # Windows NSIS installer plus .sig
npm run dist:deb     # Linux .deb package
npm run dist:flatpak # Linux Flatpak bundle (after a Linux release build)
npm run dist:linux   # Linux AppImage, deb and rpm
npm run dist:mac     # macOS app and dmg
npm run version:set -- 1.0.1  # update every version manifest
```

Tauri packaging needs the updater signing key in `TAURI_SIGNING_PRIVATE_KEY` (path or key contents). Pushing app changes to `main` automatically bumps the patch version, builds the signed Windows installer and portable exe, the Linux `.deb` and Flatpak bundle, and publishes `latest.json` and all packages to the website repository through `.github/workflows/release.yml`. Running clients check for updates at launch and every 30 minutes, download a newer signed build, and restart automatically once it is ready; Flatpak builds update through Flatpak. See [Building & Packaging](docs/building-and-packaging.md) for prerequisites, bundle outputs, secrets and the update manifest format.

## Project structure

```
src/
  renderer/src/  React UI, player engine, hooks, theme, Tauri API adapter and WASM bridge
  shared/        shared types, typed API contract, media helpers and keybind definitions
rust/lagu-core/  zero-dependency Rust crate compiled to WebAssembly and linked by the backend
src-tauri/src/   Tauri 2 Rust backend: store, library scan, watcher, online lookups, updater and commands
src-tauri/       Tauri config, capabilities, bundle metadata and updater signing public key
docs/            Markdown documentation (the website repository renders a copy of these)
Branding/        gradient app icon, colour note mark, wordmark, frame and mesh-gradient assets
scripts/         WASM, icon subset and smoke-test scripts
```

## Data and privacy

- Everything is stored in your own `~/Lagu` folder: `settings.json`, `library.json`, `metadata.json`, `lyrics/` and `artwork/`. The Data folder row in Settings opens it directly.
- Metadata edits and discovered metadata, covers and lyric offsets are stored as overrides. Your audio files are never modified.
- No accounts, no telemetry and no cloud sync.
- Network access is limited to optional cover/artist image and metadata lookups (iTunes Search / Deezer), optional lyrics lookups (LRCLIB) and signed update checks in packaged builds.

## Website

The marketing site and docs reader live in a separate repository: [JetArndt/lagusite](https://github.com/JetArndt/lagusite). It uses real 2560 x 1440 captures from the app and keeps its own copy of the docs.

## Documentation

| Guide | Contents |
| --- | --- |
| [Overview](docs/index.md) | What Lagu is and how the docs are laid out |
| [Getting Started](docs/getting-started.md) | Install, run and build from source |
| [Features](docs/features.md) | Everything the player can do |
| [Library & Metadata](docs/library-and-metadata.md) | Scanning, tags, artwork and editing |
| [Playback](docs/playback.md) | Now Playing, the bottom bar, queue, crossfade and 8D audio |
| [Lyrics](docs/lyrics.md) | LRC, Enhanced LRC, offsets and online lookup |
| [Customization](docs/customization.md) | Themes, settings and appearance |
| [Keyboard Shortcuts](docs/shortcuts.md) | Every shortcut in one table |
| [Data & Storage](docs/data-and-storage.md) | The `~/Lagu` folder and its files |
| [Architecture](docs/architecture.md) | How the app and Rust/WASM core fit together |
| [Building & Packaging](docs/building-and-packaging.md) | Tauri builds, installers and updates |
| [Platform Support Plan](docs/platform-support-plan.md) | macOS, Linux deb and AUR plan |
| [Limitations](docs/limitations.md) | Formats, platform notes and scope |

## Links

- Repository: https://github.com/JetArndt/lagu
- Website: https://lagu.yzedeka.com
- Sponsor: https://github.com/sponsors/JetArndt
- License: [Zeax Source-Available License v1 (ZSAL v1)](LICENSE)

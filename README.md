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

- **r1.0 is in development.** Installers are not published yet, so the download buttons on the website are placeholders for now.
- Local files only. There is no downloader, no YouTube/yt-dlp, no remote stream URLs and no Discord integration.
- Works fully offline. Optional online lookups for missing cover art, missing metadata and lyrics can be turned off in Settings.

## Features

- **Local library**: add folders from your disk and browse by Songs, Albums, Artists, Playlists and Folders. Your files are never moved, renamed or rewritten.
- **Now Playing**: a rounded album cover or an optional spinning vinyl disc, artwork-derived accent colours, a spectrum visualizer and a gradient timeline.
- **Live search**: the search button grows into a search field with live results for songs, albums, artists and playlists.
- **Playback**: play/pause, previous/next, seek, volume, shuffle, repeat, crossfade, 8D audio and an editable queue.
- **Music videos**: MP4, MOV and M4V files are scanned and receive metadata like songs. A video button appears next to Queue when the current track is a video; the video plays in place of the cover on Now Playing, lyrics can be shown underneath it at the same time, and fullscreen fills the screen with the video.
- **Playlists**: custom covers or a 2x2 mosaic from the first four tracks, plus an optional playlists sidebar.
- **Lyrics**: synced LRC and word-by-word Enhanced LRC, sidecar and embedded lyrics, `.lrc` import, per-track offsets and optional LRCLIB lookup.
- **Themes and layout**: Black, Dark, Grey and Light themes, artwork or fixed accent colour, adjustable corner radius, density, font, zoom and performance mode.
- **Metadata discovery**: a Rust module fills missing artist, album, year, genre and track details from iTunes/Deezer, using song length to reject wrong versions and picking the most popular song when a file only has a title. Fill-only by default, saved as overrides.
- **Keybinds**: every app action can be rebound in Settings -> Keybinds.
- **Rust/WASM core**: album grouping, queue state transitions, artwork palette extraction, the vinyl record cover3d spec, online metadata matching, LRC/Enhanced LRC parsing, LRCLIB and cover-art scoring, filename/folder-art inference, catalog building and media protocol MIME/Range helpers run in a zero-dependency Rust core compiled to WebAssembly and shared by the renderer and main process.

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
| Toggle playlists sidebar | `V` |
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

- **Desktop shell**: Electron with electron-vite and electron-builder remains the default. A Tauri 2 shell is being ported incrementally in `src-tauri/`; settings, queue persistence, library folder management, scanning and filesystem watching (tags, embedded/folder artwork), online artwork/metadata/lyrics lookup, metadata edits, hidden tracks, cover pickers, pins, playlists, artist bios, cached artwork and media serving, local and embedded lyrics, playback, single-instance OS open-with, trash, zoom, data folder opener, window fullscreen, signed auto-updates and native packaging are already wired through a renderer API adapter and the shared store/core.
- **UI**: React 19 and TypeScript, with Material Symbols icons and the Inter typeface.
- **Rust core**: zero-dependency crate in `rust/lagu-core`, compiled to `wasm32-unknown-unknown` and inlined into both the renderer and the main process. Discovery, lyrics, cover-art matching, queue state, filename inference, catalog building, vinyl spec and protocol helpers keep their logic in Rust; the Node side only performs file/network I/O and renders the UI.
- **Audio**: HTMLAudioElement playback through a Web Audio graph for crossfade, 8D audio and the visualizer. Local files are served through the `lagu://` protocol with HTTP range support, with MIME and Range parsing in the Rust core.
- **Metadata**: `music-metadata` for tags, folder artwork and embedded covers.
- **Website**: Vite and React in a separate repository, [JetArndt/lagusite](https://github.com/JetArndt/lagusite).

## Getting started

Requirements: Node.js 22+ and npm. Rust is only needed if you want to rebuild the WebAssembly core; a prebuilt `lagu_core.wasm` is included.

```bash
npm install
npm run dev          # start the app from source
npm run build        # bundle main, preload and renderer into out/
npm run typecheck    # TypeScript checks for node and web
npm test             # WASM smoke tests
npm start            # preview the built bundle
npm run build:wasm   # rebuild the Rust/WASM core (requires wasm32-unknown-unknown)
npm run build:tauri  # build only the renderer bundle for the Tauri shell
npm run tauri dev    # run the Tauri shell from source (needs MSVC Build Tools + WebView2)
npm run dist:tauri   # build Tauri bundles and signed updater artifacts for this platform
```

Electron packaging commands (`npm run dist:win`, `dist:mac`, `dist:linux`, `dist:flatpak`, `dist:all`) write artifacts to `build/`; Tauri commands such as `dist:tauri:win`, `dist:tauri:linux` and `dist:tauri:mac` write native Tauri bundles. See [Building & Packaging](docs/building-and-packaging.md) for details.

## Project structure

```
src/
  main/          Electron main process: windows, IPC, library scan, metadata, discovery, artwork, lyrics, store, protocol
  preload/       contextBridge that exposes the typed window.lagu API
  renderer/src/  React UI, player engine, hooks, theme and WASM bridge
  shared/        shared types, IPC channels and keybind definitions
rust/lagu-core/  zero-dependency Rust crate compiled to WebAssembly
src-tauri/       Tauri 2 shell with native backend parity and packaging (Electron remains default until final cutover)
docs/            Markdown documentation (the website repository renders a copy of these)
Branding/        gradient app icon, colour note mark, wordmark, frame and mesh-gradient assets
scripts/         WASM, Flatpak, Arch and APK helper scripts
```

## Data and privacy

- Everything is stored in your own `~/Lagu` folder: `settings.json`, `library.json`, `metadata.json`, `lyrics/` and `artwork/`. The Data folder row in Settings opens it directly.
- Metadata edits and discovered metadata, covers and lyric offsets are stored as overrides. Your audio files are never modified.
- No accounts, no telemetry and no cloud sync.
- Network access is limited to optional cover/artist image and metadata lookups (iTunes Search / Deezer), optional lyrics lookups (LRCLIB) and update checks in packaged builds.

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
| [Building & Packaging](docs/building-and-packaging.md) | Desktop builds and Flatpak |
| [Limitations](docs/limitations.md) | Formats, platform notes and scope |

## Links

- Repository: https://github.com/JetArndt/lagu
- Website: https://lagu.yzedeka.com
- Sponsor: https://github.com/sponsors/JetArndt
- License: PolyForm Noncommercial 1.0.0

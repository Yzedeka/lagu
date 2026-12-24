# Getting Started

## Requirements

- **Node.js 22+** (developed against Node 26)
- **npm** (or pnpm/bun)
- Linux, macOS or Windows
- **Rust** (optional) - only needed to rebuild the renderer's WebAssembly core
  or to compile the in-progress Tauri shell. A prebuilt `lagu_core.wasm` is
  included in the repository.
- **Tauri shell (in progress)**: WebView2 and MSVC Build Tools with the Windows
  SDK on Windows, or the platform webview/compiler packages on Linux/macOS.

## Run from source

```bash
npm install
npm run dev
```

`npm run dev` starts electron-vite, bundles the main and preload processes and
opens the app window.

## Build from source

```bash
npm run build       # bundle main, preload and renderer into out/
npm run typecheck   # main + preload + renderer TypeScript checks
npm start           # preview the built bundle
```

## Tauri shell (in progress)

Electron remains the default shell. The Tauri 2 migration has settings, queue
persistence, library state reading (from the existing `library.json` and
`metadata.json` overrides), metadata edits, pins, playlists, artist bios,
cached artwork serving through the asset protocol, local lyrics resolution
(imported, sidecar and online cache), data folder and window fullscreen wired
through Rust commands, Tauri's asset protocol (artwork and range-capable media) and the shared `lagu-core` defaults:

```bash
npm run build:tauri  # build the renderer bundle for Tauri into out/tauri-renderer
npm run tauri dev    # run the Tauri shell on port 5174 (requires Tauri prerequisites)
```

The Tauri window can read the existing library metadata, edit track metadata
and lyrics offsets, show cached artwork, resolve local lyrics, play existing
library media through the asset protocol, and manage pins, playlists and artist
bios; library scanning, online lookups, dialogs/updater and the rest of the
backend are still Electron-only or stubbed.

## Rebuilding the Rust core (optional)

The pure renderer logic (album/artist/folder grouping, queue operations and
artwork palette extraction) lives in `rust/lagu-core` and is compiled to
WebAssembly. If you change it:

```bash
rustup target add wasm32-unknown-unknown
npm run build:wasm
```

This builds the crate in release mode and copies the resulting `.wasm` into
`src/renderer/src/wasm/lagu_core.wasm`. The renderer inlines the module at build
time, so the app also works when loaded from `file://`.

## Website and docs

The marketing site and docs reader live in a separate repository:
[JetArndt/lagusite](https://github.com/JetArndt/lagusite). It is a Vite + React
site and keeps its own copy of these Markdown files under `docs/`.

## Packaging

```bash
npm run dist:linux    # AppImage + tar.gz + deb + rpm
npm run dist:win      # NSIS installer (.exe)
npm run dist:mac      # .app + .zip
npm run dist:flatpak  # Flatpak bundle
npm run dist:all
```

Artifacts land in `build/`. See
[Building & Packaging](building-and-packaging.md) for details.

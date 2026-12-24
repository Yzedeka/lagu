# Getting Started

## Requirements

- **Node.js 22+** (developed against Node 26)
- **npm**
- **Rust 1.90+** for the Tauri backend
- **Tauri prerequisites** for your platform:
  - **Windows**: MSVC Build Tools 2022, Windows SDK and WebView2
  - **macOS**: Xcode Command Line Tools
  - **Linux**: WebKitGTK 4.1, GTK 3, librsvg, libayatana-appindicator and
    `patchelf`
- A prebuilt `lagu_core.wasm` is included in the repository, so rebuilding the
  WebAssembly core is optional.

## Run from source

```bash
npm install
npm run dev
```

`npm run dev` starts the Tauri dev server on port 5174 and opens the desktop
window. `npm run dev:web` runs only the Vite renderer server when you need to
work on frontend assets without the Rust backend.

## Build from source

```bash
npm run build       # build the renderer bundle into out/tauri-renderer
npm run typecheck   # TypeScript checks
npm test            # Rust/WASM smoke tests
npm run dist        # build native bundles and signed updater artifacts
```

`npm run dist` uses the Tauri CLI in release mode. Release builds also need the
updater signing key:

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = "$env:USERPROFILE\.tauri\lagu-updater.key"
npm run dist:win
```

See [Building & Packaging](building-and-packaging.md) for platform targets,
updater artifacts and manifest publishing.

## Rebuilding the Rust core (optional)

The pure data logic (album/artist/folder grouping, queue operations, artwork
palette extraction, online matching helpers and protocol helpers) lives in
`rust/lagu-core`. The renderer uses a WebAssembly build and the Tauri backend
links the same crate natively. If you change `rust/lagu-core`:

```bash
rustup target add wasm32-unknown-unknown
npm run build:wasm
```

This builds the crate in release mode and copies the resulting `.wasm` into
`src/renderer/src/wasm/lagu_core.wasm`. The renderer inlines the module at build
time so it works from the Tauri asset protocol without extra fetches.

## Website and docs

The marketing site and docs reader live in a separate repository:
[JetArndt/lagusite](https://github.com/JetArndt/lagusite). It is a Vite + React
site and keeps its own copy of these Markdown files under `docs/`.

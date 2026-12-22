# Getting Started

## Requirements

- **Node.js 22+** (developed against Node 26)
- **npm** (or pnpm/bun)
- Linux, macOS or Windows
- **Rust** (optional) - only needed to rebuild the renderer's WebAssembly core.
  A prebuilt `lagu_core.wasm` is included in the repository.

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

The website in `website/` is a Vite + React site. It renders the Markdown files
in `docs/` directly.

```bash
cd website
npm install
npm run dev      # local preview
npm run build    # static site in website/dist
```

See [website/README.md](../website/README.md) for Cloudflare Pages details.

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

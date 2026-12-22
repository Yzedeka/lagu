# Building & Packaging

Lagu is bundled with **electron-vite** and packaged with **electron-builder**;
Flatpak uses `flatpak-builder`. Configuration lives in `electron-builder.yml`
and `flatpak/`; artifacts are written to `build/`.

## Scripts

```bash
npm run dev          # run the app from source (electron-vite dev)
npm run build        # bundle main + preload + renderer into out/
npm run start        # preview the built bundle
npm run typecheck    # node + web TypeScript checks
npm run build:wasm   # rebuild the Rust/WASM core (optional; requires Rust)

npm run dist         # current platform
npm run dist:linux   # AppImage + tar.gz + deb + rpm
npm run dist:win     # NSIS installer (.exe)
npm run dist:mac     # .app + .zip (x64 + arm64, unsigned)
npm run dist:all     # all desktop platforms
npm run dist:flatpak # Flatpak bundle
npm run build:apk    # placeholder script for a future Android shell
```

`npm run dist*` runs `electron-vite build` and then `electron-builder`.

## Rust/WASM core

A compiled `src/renderer/src/wasm/lagu_core.wasm` is checked into the repo, so
building the Electron app does not require Rust. To rebuild it after changing
`rust/lagu-core`:

```bash
rustup target add wasm32-unknown-unknown
npm run build:wasm
```

`scripts/build-wasm.mjs` runs `cargo build --release --target
wasm32-unknown-unknown --manifest-path rust/lagu-core/Cargo.toml` and copies the
result into `src/renderer/src/wasm/`. The Vite renderer config inlines that file
as a base64 data URL so production builds work from `file://`.

## Desktop targets

- **Linux** - AppImage, `.deb`, `.rpm` and a portable `.tar.gz` (x64), category
  AudioVideo. deb/rpm dependency lists are set in `electron-builder.yml`.
- **Windows** - NSIS installer (x64), non-one-click with a selectable install
  directory.
- **macOS** - `.zip` for x64 and arm64, unsigned (`identity: null`).
- **Flatpak** - manifest, desktop entry and launcher live in `flatpak/`; build
  with `npm run dist:flatpak` or `bash scripts/build-flatpak.sh`.

The packaged app ships `src/renderer/src/icons/app_icon.png` (the updated
gradient icon from `Branding/lagu-icon.png`) as an extra resource so the main
process can set the window icon. `build/icon.png` and the multi-size
`build/icon.ico` are generated from the same source icon.

## Auto-updates

`electron-updater` uses the generic provider configured in
`electron-builder.yml`:

```yaml
publish:
  provider: generic
  url: https://lagu.yzedeka.com/downloads
```

`latest.yml` / `latest-linux.yml` / `latest-mac.yml` and the installers must be
uploaded to each release. Set `LAGU_UPDATE_URL` to override the feed at runtime.
Updates are disabled in development builds.

## File associations

`electron-builder.yml` registers Lagu for common audio types (MP3, M4A, AAC,
FLAC, OGG, Opus, WAV, WMA, M4B). On Linux the launcher sets `StartupWMClass` so
a pinned app binds to the desktop entry.

## Flatpak & Arch helpers

- `flatpak/` - manifest, `.desktop` entry and launcher script.
- `scripts/build-flatpak.sh` - builds the Flatpak bundle.
- `scripts/build-arch.sh` - helper for Arch packaging.

## Android status

`scripts/build-apk.mjs` is a placeholder that prints next steps. Android is not
currently wired up; the renderer communicates with the OS only through the
`window.lagu` contract in `src/shared/ipc.ts`.

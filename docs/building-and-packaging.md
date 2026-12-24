# Building & Packaging

Lagu is a **Tauri 2** desktop application. The React renderer is built with
**Vite 7** into `out/tauri-renderer`; the Rust backend, bundling, updater
artifacts and installers are driven by the **Tauri CLI** using
`src-tauri/tauri.conf.json`.

## Scripts

```bash
npm run dev            # run the app from source (tauri dev)
npm run dev:web        # run only the Vite renderer dev server
npm run build          # build the renderer into out/tauri-renderer
npm run typecheck      # TypeScript checks
npm test               # WASM smoke tests
npm run build:wasm     # rebuild the Rust/WASM core (optional)

npm run dist           # package for the current platform
npm run dist:win       # Windows NSIS installer + updater signature
npm run dist:linux     # Linux AppImage, deb and rpm
npm run dist:mac       # macOS app and dmg
```

`npm run dist*` runs the Tauri production build (`cargo build --release` plus
the `beforeBuildCommand`) and writes bundles under Cargo's release target
directory: `src-tauri/target/release/bundle` by default, or
`$CARGO_TARGET_DIR/release/bundle` when a custom target directory is set.

## Prerequisites

- **Rust 1.90+**
- **Node.js 22+** and npm
- **Windows** - MSVC Build Tools 2022, Windows SDK and WebView2
- **macOS** - Xcode Command Line Tools
- **Linux** - WebKitGTK 4.1, GTK 3, librsvg, libayatana-appindicator and
  `patchelf` (the CI Ubuntu job installs these)

The first Windows bundle build downloads NSIS into Tauri's tool cache.

## Rust/WASM core

A compiled `src/renderer/src/wasm/lagu_core.wasm` is checked into the repo, so
building the app does not require rebuilding the WebAssembly module. The Tauri
backend links `rust/lagu-core` natively. To rebuild the WASM artifact after
changing the core:

```bash
rustup target add wasm32-unknown-unknown
npm run build:wasm
```

`scripts/build-wasm.mjs` runs `cargo build --release --target
wasm32-unknown-unknown --manifest-path rust/lagu-core/Cargo.toml` and copies the
result into `src/renderer/src/wasm/`. The Vite config inlines that file as a
base64 data URL so the renderer has no extra WASM fetch.

## Desktop targets

- **Windows** - NSIS installer (x64, current-user install mode). A local
  release build produced `Lagu Music Player_1.0.0_x64-setup.exe` and its
  updater signature `Lagu Music Player_1.0.0_x64-setup.exe.sig`. The installer
  and uninstaller icons are set explicitly to `build/icon.ico` (the Lagu app
  logo) in the NSIS config.
- **Linux** - AppImage, `.deb` and `.rpm` targets are configured; see the
  [platform support plan](platform-support-plan.md) for verification and AUR
  packaging.
- **macOS** - `.app` and `.dmg` targets are configured; signing, notarization
  and CI steps are covered in the
  [platform support plan](platform-support-plan.md).
- **File associations** - MP3, M4A/M4B, AAC, FLAC, OGG/Opus, WAV and WMA are
  registered in `src-tauri/tauri.conf.json`.
- **Updater artifacts** - `bundle.createUpdaterArtifacts` is enabled, so release
  builds emit updater signatures next to the update bundles. On Windows the
  signed artifact is the NSIS setup executable itself.

Bundle metadata (publisher, homepage, copyright, category, descriptions,
license and NSIS settings) lives in `src-tauri/tauri.conf.json`.

## Updater signing key

The updater public key is committed in `src-tauri/tauri.conf.json` under
`plugins.updater.pubkey`. The matching private key must stay outside the
repository. The local development key was generated at
`~/.tauri/lagu-updater.key`; pass its path or contents to release builds with
`TAURI_SIGNING_PRIVATE_KEY` and, if one is set, its password in
`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.

```powershell
# PowerShell example for a Windows release build
$env:TAURI_SIGNING_PRIVATE_KEY = "$env:USERPROFILE\.tauri\lagu-updater.key"
npm run dist:win
```

## Auto-updates

The Tauri updater plugin reads its endpoint and signature public key from
`src-tauri/tauri.conf.json`:

```json
"plugins": {
  "updater": {
    "pubkey": "...",
    "endpoints": ["https://lagu.yzedeka.com/downloads/latest.json"]
  }
}
```

Packaged builds check that endpoint on launch, auto-download a newer signed
version, show progress in the existing update screen and wait for the user to
choose **Restart and update**. `LAGU_UPDATE_URL` overrides the endpoint at
runtime and also enables checks in development for testing.

Publish a Tauri static manifest at `/downloads/latest.json` next to the release
artifacts. On Windows the signed artifact is the NSIS setup executable itself
(the build writes `Lagu Music Player_<version>_x64-setup.exe.sig` next to it);
other platforms emit their own updater bundle plus `.sig`. Its platform keys
are `windows-x86_64`, `linux-x86_64` and `darwin-x86_64` (or the architecture
matching the build):

```json
{
  "version": "1.0.1",
  "notes": "What changed",
  "pub_date": "2026-01-01T00:00:00Z",
  "platforms": {
    "windows-x86_64": {
      "signature": "<contents of the Windows .exe.sig file>",
      "url": "https://lagu.yzedeka.com/downloads/Lagu%20Music%20Player_1.0.1_x64-setup.exe"
    },
    "linux-x86_64": {
      "signature": "<contents of the Linux updater .sig file>",
      "url": "https://lagu.yzedeka.com/downloads/<linux updater artifact>"
    },
    "darwin-x86_64": {
      "signature": "<contents of the macOS updater .sig file>",
      "url": "https://lagu.yzedeka.com/downloads/<macOS updater artifact>"
    }
  }
}
```

The private key must never be committed. Keep it in CI secrets as
`TAURI_SIGNING_PRIVATE_KEY` (and optionally
`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`). Stage the built artifact and signature with
`npm run release:manifest -- --version 1.0.1 --notes "..." --windows-x86_64 <installer>`;
it copies the signed files and writes `release/latest.json`. For hosting, copy
that manifest and the signed artifact into the website repository's
`public/downloads/` directory; the first Windows release (1.0.0) is published
there, and `release/` itself is ignored by git.

## Continuous integration

`.github/workflows/ci.yml` runs two jobs:

- **web** - Node typecheck, WASM smoke tests and the renderer build.
- **tauri** - Linux WebKitGTK prerequisites, Rust cache, core Rust tests,
  `cargo check` for `src-tauri` and the Tauri backend test suite.

## Mobile and other targets

Android, iOS and Flatpak are not currently supported. The renderer
communicates with the operating system only through the typed Tauri API
adapter in `src/renderer/src/lib/laguApi.ts`.

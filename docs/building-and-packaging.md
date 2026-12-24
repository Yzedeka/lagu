# Building & Packaging

Lagu currently ships with two desktop packaging paths during the Tauri
migration. Electron remains the default shell and is bundled with
**electron-vite** and packaged with **electron-builder**. The Tauri 2 shell is
bundled with the **Tauri CLI** using `src-tauri/tauri.conf.json` and produces
native installers plus signed updater artifacts. Flatpak uses
`flatpak-builder`.

## Scripts

```bash
npm run dev            # run the Electron app from source (electron-vite dev)
npm run tauri dev      # run the Tauri app from source on port 5174
npm run build          # bundle Electron main + preload + renderer into out/
npm run build:tauri    # build only the Tauri renderer into out/tauri-renderer
npm run start          # preview the Electron bundle
npm run typecheck      # node + web TypeScript checks
npm test               # WASM smoke tests
npm run build:wasm     # rebuild the Rust/WASM core (optional; requires Rust)

# Electron packaging (legacy while the cutover is finalized)
npm run dist           # current platform
npm run dist:linux     # AppImage + tar.gz + deb + rpm
npm run dist:win       # NSIS installer (.exe)
npm run dist:mac       # .app + .zip (x64 + arm64, unsigned)
npm run dist:all       # all desktop platforms
npm run dist:flatpak   # Flatpak bundle
npm run build:apk      # placeholder script for a future Android shell

# Tauri packaging
npm run dist:tauri       # current platform bundles + updater artifacts
npm run dist:tauri:win   # Windows NSIS installer + updater artifacts
npm run dist:tauri:linux # Linux AppImage + deb + rpm + updater artifacts
npm run dist:tauri:mac   # macOS app + dmg + updater artifacts
```

`npm run dist*` (Electron) runs `electron-vite build` and then
`electron-builder`; artifacts land in `build/`. `npm run dist:tauri*` runs the
Tauri production build, compiles the Rust backend in release mode, and writes
bundles under Cargo's release target directory (`src-tauri/target/release/bundle`
by default).

## Tauri prerequisites

The Tauri shell needs Rust 1.90+ and the platform webview/toolchain:

- **Windows** - MSVC Build Tools 2022, Windows SDK and WebView2.
- **macOS** - Xcode Command Line Tools and the system webview.
- **Linux** - WebKitGTK 4.1, GTK 3, librsvg, libayatana-appindicator and
  `patchelf` (the CI Ubuntu job installs these).

## Rust/WASM core

A compiled `src/renderer/src/wasm/lagu_core.wasm` is checked into the repo, so
building the app does not require Rust unless you rebuild the WASM core or
compile the Tauri shell. To rebuild the core after changing `rust/lagu-core`:

```bash
rustup target add wasm32-unknown-unknown
npm run build:wasm
```

`scripts/build-wasm.mjs` runs `cargo build --release --target
wasm32-unknown-unknown --manifest-path rust/lagu-core/Cargo.toml` and copies the
result into `src/renderer/src/wasm/`. The Vite renderer config inlines that file
as a base64 data URL so production builds work from `file://`.

## Desktop targets

### Electron (default while final cutover is verified)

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

### Tauri

- **Windows** - NSIS installer (x64, current-user install mode) with a signed
  updater artifact. A local release build produced
  `Lagu Music Player_1.0.0_x64-setup.exe` and its `.sig` file.
- **Linux** - AppImage, `.deb` and `.rpm` with updater artifacts for the
  supported package formats.
- **macOS** - `.app` and `.dmg` bundles (unsigned locally).
- **File associations** - MP3, M4A/M4B, AAC, FLAC, OGG/Opus, WAV and WMA are
  registered in `src-tauri/tauri.conf.json`.
- **Updater artifacts** - `bundle.createUpdaterArtifacts` is enabled, so release
  builds also emit `.sig` signature files next to the update bundles.

Tauri packaging requires a signing key for updater artifacts. The public key is
committed in `src-tauri/tauri.conf.json`; keep the matching private key outside
the repository (the local development key was generated at
`~/.tauri/lagu-updater.key`) and pass it to release builds with
`TAURI_SIGNING_PRIVATE_KEY` (path or key contents) and, when set,
`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.

```powershell
# PowerShell example for a Windows release build
$env:TAURI_SIGNING_PRIVATE_KEY = "$env:USERPROFILE\.tauri\lagu-updater.key"
npm run dist:tauri:win
```

## Auto-updates

### Tauri updater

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

Release builds check that endpoint, auto-download a newer signed version, show
progress in the existing update screen and wait for the user to choose
**Restart and update**. `LAGU_UPDATE_URL` overrides the endpoint at runtime and
also enables checks in development for testing.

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
      "url": "https://lagu.yzedeka.com/downloads/Lagu-Music-Player_1.0.1_x64-setup.exe"
    }
  }
}
```

The private key must never be committed. Keep it in CI secrets as
`TAURI_SIGNING_PRIVATE_KEY` (and optionally
`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`).

### Electron updater (legacy)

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
a pinned app binds to the desktop entry. The Tauri config registers the same
audio types for Windows, Linux and macOS bundles.

## Continuous integration

`.github/workflows/ci.yml` runs two jobs:

- **app** - Node typecheck and the Electron bundle build.
- **tauri** - Rust/WebKitGTK prerequisites, Node typecheck/tests, the Tauri
  renderer build, core Rust tests, `cargo check` for `src-tauri` and the Tauri
  store/scanner/online test suite.

## Flatpak & Arch helpers

- `flatpak/` - manifest, `.desktop` entry and launcher script.
- `scripts/build-flatpak.sh` - builds the Flatpak bundle.
- `scripts/build-arch.sh` - helper for Arch packaging.

## Android status

`scripts/build-apk.mjs` is a placeholder that prints next steps. Android is not
currently wired up; the renderer communicates with the OS only through the
`window.lagu` contract in `src/shared/ipc.ts`.

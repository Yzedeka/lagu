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
npm run dist:deb       # Linux .deb package + updater signature
npm run dist:flatpak   # Linux Flatpak bundle (after a Linux release build)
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

- **Windows** - NSIS installer (x64, current-user install mode) and a single
  portable `lagu.exe`. Release 1.0.0 publishes `Lagu Music Player_1.0.0_x64-setup.exe`
  plus its updater signature and `Lagu Music Player_1.0.0_x64-portable.exe`. The
  installer and uninstaller icons are set explicitly to `build/icon.ico` (the
  Lagu app logo) in the NSIS config.
- **Linux** - Release 1.0.0 publishes the Tauri `.deb`
  (`Lagu Music Player_1.0.0_amd64.deb`, signed for the updater) and a single-file
  Flatpak bundle (`Lagu Music Player_1.0.0_x86_64.flatpak`, built from
  `packaging/flatpak/com.lagu.musicplayer.yml` against the GNOME runtime).
  AppImage and RPM remain configured Tauri targets.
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

The Tauri updater plugin reads its endpoints and signature public key from
`src-tauri/tauri.conf.json`:

```json
"plugins": {
  "updater": {
    "pubkey": "...",
    "endpoints": [
      "https://raw.githubusercontent.com/JetArndt/lagusite/main/public/downloads/latest.json",
      "https://lagu.yzedeka.com/downloads/latest.json"
    ]
  }
}
```

The public `JetArndt/lagusite` repository is the update feed. Tauri tries the
endpoints in order and uses the first valid manifest, so the GitHub raw URL is
primary and `lagu.yzedeka.com` remains a fallback for when its DNS is
configured. The raw file is updated as soon as the site repository push lands;
GitHub may cache it for about five minutes.

Packaged builds check on launch and every 30 minutes while running. A newer
signed version is downloaded automatically and the update screen shows the
progress; once ready it counts down 20 seconds and then installs and restarts
Lagu without waiting for input. **Restart and update** installs immediately.
`LAGU_UPDATE_URL` overrides the endpoint at runtime and also enables checks in
development; `LAGU_UPDATE_INTERVAL_SECS` shortens the recheck interval for
testing.

The feed is a Tauri static manifest next to the release artifacts:

```json
{
  "version": "1.0.1",
  "notes": "What changed",
  "pub_date": "2026-12-31T00:00:00Z",
  "platforms": {
    "windows-x86_64": {
      "signature": "<contents of the Windows .exe.sig file>",
      "url": "https://raw.githubusercontent.com/JetArndt/lagusite/main/public/downloads/Lagu%20Music%20Player_1.0.1_x64-setup.exe"
    }
  }
}
```

On Windows the signed artifact is the NSIS setup executable itself (the build
writes `Lagu Music Player_<version>_x64-setup.exe.sig` next to it); other
platforms emit their own updater bundle and `.sig`. Platform keys are
`windows-x86_64`, `linux-x86_64` and `darwin-x86_64` (or the architecture
matching the build).

### Automated release pipeline

`.github/workflows/release.yml` runs on pushes to `main` that touch app
files (renderer, Rust, packaging scripts or manifests), and can also be run
manually with an optional version. It uses separate `windows`, `linux` and
`flatpak` build jobs feeding one `publish` job. It:

1. Reads the source version from `src-tauri/tauri.conf.json` and compares it
   with the published `latest.json` (fetched with a cache-busting query). If the
   source version is newer it publishes that; otherwise it bumps the published
   patch version and updates `package.json`, `package-lock.json`,
   `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock` and
   `src-tauri/tauri.conf.json` with `scripts/set-version.mjs`, committing the
   bump back to `main` with `[skip ci]`. Every app change pushed therefore
   becomes the next patch update automatically. Manual dispatch can request a
   specific version instead.
2. Builds on three runners: Windows NSIS installer plus the portable
   `lagu.exe` (`windows-latest`), the signed Linux `.deb` on Ubuntu 22.04, and
   the Flatpak bundle on Ubuntu 24.04 using the GNOME 51 runtime and
   `scripts/build-flatpak.sh`.
3. Runs `scripts/tauri-update-manifest.mjs` with the raw GitHub URL base to
   stage the Windows installer, signed Linux `.deb`, both signatures and
   `latest.json` in `release/`, alongside the portable exe and Flatpak bundle.
4. Clones `JetArndt/lagusite`, replaces its `public/downloads/` contents with
   the release packages, updates the site's `src/releases.ts` constants with
   `scripts/update-site-release.mjs`, commits and pushes. Raw GitHub serves the
   new manifest and packages immediately.

The workflow needs two repository secrets:

| Secret | Value |
| --- | --- |
| `TAURI_SIGNING_PRIVATE_KEY` | Contents of the updater private key (`~/.tauri/lagu-updater.key`) |
| `SITE_PUSH_TOKEN` | GitHub token that can push to `JetArndt/lagusite` |

If the signing key has a password, add `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`
and pass it to the build step. The private key must never be committed.

macOS, AppImage, RPM and AUR packaging stay in the
[platform support plan](platform-support-plan.md).

### Manual fallback

To publish from a local build, set `TAURI_SIGNING_PRIVATE_KEY` to the key path
or contents and run the same steps the workflow runs:

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = "$env:USERPROFILE\.tauri\lagu-updater.key"
npm run dist:win
npm run release:manifest -- --version 1.0.0 --notes "What changed" `
  --windows-x86_64 "$env:CARGO_TARGET_DIR\release\bundle\nsis\Lagu Music Player_1.0.0_x64-setup.exe"
```

Then copy the installer, portable exe, Linux packages, signatures and
`latest.json` from `release/` into the website repository's
`public/downloads/` and update its `src/releases.ts`. `release/` itself is
ignored by git. `npm run version:set -- 1.0.0` updates all version manifests
locally.

## Continuous integration

`.github/workflows/ci.yml` runs two jobs:

- **web** - Node typecheck, WASM smoke tests and the renderer build.
- **tauri** - Linux WebKitGTK prerequisites, Rust cache, core Rust tests,
  `cargo check` for `src-tauri` and the Tauri backend test suite.

`.github/workflows/release.yml` adds the Windows, Linux, Flatpak and publish
pipeline described above.

## Mobile and other targets

Android, iOS and macOS are not currently supported. Linux Flatpak builds disable
the built-in updater and are updated through `flatpak`. The renderer
communicates with the operating system only through the typed Tauri API
adapter in `src/renderer/src/lib/laguApi.ts`.

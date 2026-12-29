# Limitations

Lagu is honest about what it cannot do. These are the real constraints, not
hand-waving.

## Audio and video formats

Playback uses the OS webview's built-in decoders. These extensions play
natively:

`mp3`, `m4a`, `m4b`, `aac`, `flac`, `ogg`, `oga`, `opus`, `wav`, `weba`, `mp4`,
`m4v`, `mov`, `webm`, `3gp`, `3g2`. MP4, MOV and M4V files with a video track
also expose the music-video button next to Queue in the bottom bar; OGG files
play as audio.

Other audio formats - `wma`, `ape`, `aiff`/`aif`, `dsf`/`dff`, `mpc`, `wv`,
`tta`, `mka`, `caf`, `ra`/`ram`, `mid`/`midi` - are reported in the UI as
unsupported instead of being silently dropped. They are not converted or played.

## Desktop platform

- Lagu is a Tauri 2 app with a Rust backend in `src-tauri/`.
- Building it needs Rust 1.90+ and the platform toolchain: MSVC Build Tools and
  Windows SDK on Windows plus WebView2 at runtime, Xcode Command Line Tools on
  macOS, or WebKitGTK 4.1 and related packages on Linux.
- Rescans reuse unchanged tracks so cached artwork and online-enriched metadata
  stay intact while modified files are re-read. Filesystem watcher events update
  the index live, and online lookup queues run after scans and new files when
  the corresponding settings are on.

## Local files only

- There is **no downloader**, no YouTube/yt-dlp search and no remote stream URL
  support. Lagu only plays audio from library folders or files opened from the
  OS.
- There is no Discord Rich Presence or other integrations.

## Online features

The player is fully usable offline. Network access is limited to:

- **Lyrics lookup** via LRCLIB (optional auto-scan plus the manual Find lyrics
  online action).
- **Cover, artist image and metadata lookup** via iTunes Search / Deezer, only
  when online artwork or metadata discovery is enabled (both are on by default
  and can be disabled in Settings -> Artwork and Settings -> Metadata).
- **Update checks** in packaged builds.

Online lyric matching depends on what LRCLIB returns; wrong or missing matches
can happen, so importing an `.lrc` or fixing the timing offset is always
available.

Online metadata matching is deliberately conservative: it rejects candidates
whose title, artist, album identity or duration disagree, and only fills fields
that are missing (plus case-only capitalization fixes) by default. Provider
data can still be incomplete or ambiguous (for example radio edits versus album
versions, or many songs sharing a title), so an unmatched track is left as it
was and every discovered field is stored as an editable override.

## Metadata edits do not touch files

Edits, discovered metadata, covers and lyrics offsets are stored as overrides
in `~/Lagu`. Other players reading your audio files will not see them, and
removing the app data folder reverts every edit. Lagu never rewrites your music
files.

## Album grouping is heuristic

Files without proper album-artist tags are grouped using folder name, album
title and lead-artist matching (handling `feat.`, `&`, `x`, `with`, etc.).
Unusual compilations or inconsistent folder layouts may split or merge albums
differently than expected. Files with no usable tags fall back to filename and
folder names.

## Fullscreen & packaging notes

- The auto-hiding bottom bar, moving visualizer and queue extension apply to
  the Now Playing screen in fullscreen. Other views keep their bar visible.
- The app is unsigned by default; macOS may require allowing it in Security
  settings, and Windows may show a SmartScreen prompt. Updater artifacts are
  signed with the Tauri updater key, which is separate from OS code signing.
- r1.0.0 ships Windows (NSIS x64 installer and portable exe) and Linux
  (`.deb` and Flatpak bundle). macOS (app/dmg), AppImage, RPM and AUR packaging
  are planned; see the
  [platform support plan](platform-support-plan.md). Android and iOS are not
  supported. Flatpak builds update through Flatpak rather than the built-in
  updater.

## Performance

- The library index is a JSON file loaded into memory; very large libraries
  (tens of thousands of tracks) increase startup time and memory use.
- The queue is virtualized, but the song/album/artist grids render all tiles in
  the grid.
- Rust is used for pure data logic in `lagu-core` (album grouping, queue state,
  palette math, metadata discovery, LRC parsing, LRCLIB and cover-art matching,
  filename/folder-art helpers, catalog generation, the vinyl cover3d spec and
  protocol MIME/Range helpers). The Tauri backend handles filesystem, network,
  metadata parsing and persistence work in Rust; the webview renders the React
  UI and handles media element playback.

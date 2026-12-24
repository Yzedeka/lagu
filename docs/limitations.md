# Limitations

Lagu is honest about what it cannot do. These are the real constraints, not
hand-waving.

## Audio and video formats

Playback uses Chromium's built-in decoders. These extensions play natively:

`mp3`, `m4a`, `m4b`, `aac`, `flac`, `ogg`, `oga`, `opus`, `wav`, `weba`, `mp4`,
`m4v`, `mov`, `webm`, `3gp`, `3g2`. MP4, MOV and M4V files with a video track
also expose the music-video button next to Queue in the bottom bar; OGG files
play as audio.

Other audio formats - `wma`, `ape`, `aiff`/`aif`, `dsf`/`dff`, `mpc`, `wv`,
`tta`, `mka`, `caf`, `ra`/`ram`, `mid`/`midi` - are reported in the UI as
unsupported instead of being silently dropped. They are not converted or played.

## Tauri migration

- Electron remains the default desktop shell. The Tauri 2 shell under
  `src-tauri/` is an in-progress migration: settings, queue persistence, folder
  picking, adding, removal and rescanning, tag and folder-art scanning into
  `library.json`, library state reading, metadata edits, hidden tracks, cover
  pickers, pins, playlists, artist bios, cached artwork and artist image
  serving, filesystem watching, single-instance OS open-with and loose-file
  registration, trash, online artwork/artist-image lookup, online metadata
  discovery, online lyrics lookup, local/embedded lyrics resolution, library
  playback through Tauri's asset protocol, artwork/lyrics cache clearing, zoom,
  data folder opener, window fullscreen, signed updater checks/downloads and
  native packaging are ported. Electron remains the default shell until the
  final cutover. Tauri rescans reuse unchanged tracks, watcher changes update
  the index live, and online lookup queues run after scans and new files when
  the corresponding settings are on.
- Building the Tauri shell needs the platform toolchain (MSVC Build Tools and
  Windows SDK on Windows, plus WebView2 at runtime).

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
can happen, so uploading an `.lrc` or fixing the timing offset is always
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

## Fullscreen & platform notes

- The auto-hiding bottom bar, moving visualizer and queue extension apply to
  the Now Playing screen in fullscreen. Other views keep their bar visible.
- The app is unsigned by default; macOS may require allowing it in Security
  settings, and Windows may show a SmartScreen prompt.
- Packaging targets are Linux (Electron: AppImage, deb, rpm, tar.gz, Flatpak;
  Tauri: AppImage, deb, rpm), Windows (NSIS x64) and macOS (Electron: zip
  x64/arm64; Tauri: app/dmg), unsigned by default. Android is only a placeholder.

## Performance

- The library index is a JSON file loaded into memory; very large libraries
  (tens of thousands of tracks) increase startup time and memory use.
- The queue is virtualized, but the song/album/artist grids render all tiles in
  the grid.
- Rust/WASM is used for pure data logic (album grouping, queue state,
  palette math, metadata discovery, LRC parsing, LRCLIB and cover-art
  matching, filename/folder-art helpers, catalog generation, the vinyl
  cover3d spec and media protocol MIME/Range helpers), not for audio decoding
  or file IO; the main process still owns filesystem, network and persistence
  work.

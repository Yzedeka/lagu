# Lagu Music Player

**Lagu** is a lightweight, local-first desktop music player for your own
library. It is designed to feel like a proper piece of desktop software: a
minimal black interface, a focused Now Playing screen, artwork-driven colours,
a real queue, playlists and synchronized lyrics.

It is not a streaming client and not a web dashboard. It is a small, practical
tool for people who keep their music on disk.

> Built with Tauri 2, Rust, React and TypeScript, with a zero-dependency Rust
> core compiled to WebAssembly for the renderer and linked natively by the
> desktop backend.

## What it does

- **Local library** - add folders, scan them, and browse by Songs, Albums,
  Artists, Playlists and Folders. Your files are never moved, renamed or
  rewritten.
- **Now Playing** - shows the album cover (or an optional spinning vinyl disc)
  with artwork-derived accent colours, a large title, a slim animated
  visualizer and a gradient timeline.
- **Live search** - the top-right search button grows into a search bar; results
  appear beneath it as you type. Click a song to play it, or open an album,
  artist or playlist directly.
- **Playback** - play/pause, previous/next, seek, volume, shuffle, repeat,
  crossfade, 8D audio and an editable queue.
- **Playlists and pins** - build collections, set a custom cover from the
  playlist page (or let Lagu build a 2x2 mosaic from the first four tracks), and
  pin songs, albums and artists to the left sidebar for quick access.
- **Lyrics** - synchronized LRC and word-by-word Enhanced LRC, with sidecar and
  embedded lyrics, `.lrc` upload, optional online lookup and timing offsets.
- **Themes** - four themes (Black, Dark, Grey, Light), artwork or fixed accent
  colour, adjustable radius, density, font, zoom and optional performance mode.
- **Metadata discovery** - optional online lookup fills missing artist, album,
  year, genre and track details using song length to avoid wrong versions;
  title-only files get the most popular song with that name. Fill-only by
  default, saved as overrides so your files stay untouched.
- **No online extras** - there are no downloads, YouTube/yt-dlp integration,
  remote URL streams or Discord integration. Lagu is a local music player.

## Documentation

| Guide | What's inside |
| --- | --- |
| [Getting Started](getting-started.md) | Install, run and build from source |
| [Features](features.md) | Everything the player can do |
| [Library & Metadata](library-and-metadata.md) | Scanning, tags, artwork and editing |
| [Playback](playback.md) | Now Playing, the bottom bar, queue, crossfade and 8D audio |
| [Lyrics](lyrics.md) | LRC, Enhanced LRC, offsets and online lookup |
| [Customization](customization.md) | Themes, settings and appearance |
| [Keyboard Shortcuts](shortcuts.md) | Every shortcut in one table |
| [Data & Storage](data-and-storage.md) | The `~/Lagu` folder and its files |
| [Architecture](architecture.md) | How the app and Rust/WASM core fit together |
| [Maintenance Notes](maintenance.md) | Rust migrations, cleanup and verification notes |
| [Building & Packaging](building-and-packaging.md) | Tauri builds, installers and updates |
| [Platform Support Plan](platform-support-plan.md) | macOS, Linux deb and AUR plan |
| [Limitations](limitations.md) | Formats, platform notes and scope |

## Design philosophy

- Minimalist, clean and practical.
- Album artwork stays the centrepiece; its colours tint the whole interface.
- Local-first: the player works fully offline. Online lookup for lyrics,
  missing covers and missing metadata is optional.
- Small dependencies, fast startup and a small memory footprint.
- Icons instead of emoji, restrained motion and clear typography.

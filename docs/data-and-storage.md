# Data & Storage

Lagu keeps everything in a user-visible folder on your computer, not hidden in
an opaque app cache:

```
~/Lagu/
  settings.json     settings, library folders, queue, hidden items, pins, bios, playlists
  metadata.json     your metadata edits (overrides), keyed by track id
  library.json      the scanned track index (tags, durations, artwork references)
  lyrics/           imported .lrc files and cached online lyrics
  artwork/          cached covers, artist images and playlist covers
  catalog/
    albums.json     human-readable album catalog with track lists and file paths
    artists.json    human-readable artist catalog
```

The **Data folder** row in Settings opens this folder directly. The Tauri
backend owns reads and writes to these files; the renderer talks to it through
the typed Tauri API and events.

## Files

### `settings.json`

Holds the persisted state minus the track index:

- `folders` - the library folders you added (path + id + added time).
- `settings` - every option from the Settings page, plus keybindings, merged
  over defaults from `rust/lagu-core/src/settings.rs`.
- `queue` - the queue order, current index and pre-shuffle order.
- `hidden` - track ids removed from the library view without deleting files.
- `pinned` - pinned tracks, albums, artists and playlists.
- `artistBio` - user-written artist bios keyed by artist name.
- `playlists` - playlist ids, names, track ids and optional custom cover files.

### `library.json`

The cached track index (`{ "tracks": [...] }`). It includes scanned tags,
durations, artwork references, embedded-cover and folder-cover cache names, and
file mtime/size values used for incremental rescans. Scans, watcher updates,
loose-file registration and online artwork updates write it atomically through
the Rust store.

### `metadata.json`

User metadata overrides keyed by track id: title, artist, album, album artist,
year, track number, genre, cover file/mime/source and per-track lyrics offset.
Manual edits and online metadata discovery write the same format here;
discovery only adds missing fields (and case-only capitalization fixes) unless
overwrite mode is requested. Overrides are merged over the scanned tags at
runtime; audio files are never modified.

### `lyrics/`

- `<hash>.lrc` - a `.lrc` file you imported for a track.
- `online-<hash>.lrc` - lyrics fetched from LRCLIB and cached.

Online cache files are kept separate so they never overwrite your imports.
Clearing the lyrics cache removes cached files; imported lyrics can be removed
per track or imported again.

### `artwork/`

Cached cover images and artist images named by a hash of their source, plus
user-picked playlist and track covers. Clearing the cover cache keeps files
still referenced by metadata overrides or playlists.

## Crash safety

JSON files are written atomically by `src-tauri/src/store.rs`: data goes to a
temporary file, is synced and renamed over the target; the previous version is
kept as `<file>.bak`. When reading, a corrupt file is moved aside as
`<file>.corrupt-<timestamp>` and Lagu falls back to `.bak` rather than silently
overwriting recoverable data.

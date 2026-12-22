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

The **Data folder** row in Settings opens this folder directly.

## Files

### `settings.json`

Holds the persisted `PersistedState` minus the track index:

- `folders` - the library folders you added (path + id).
- `settings` - every option from the Settings page, plus keybindings.
- `queue` - the queue order, current index and pre-shuffle order.
- `hidden` - track ids removed from the library view without deleting files.
- `pinned` - pinned tracks, albums, artists and playlists.
- `artistBio` - user-written artist bios keyed by artist name.
- `playlists` - playlist ids, names, track ids and optional custom cover files.

### `library.json`

The cached track index (`{ "tracks": [...] }`). It is written with a short
debounce while scans and artwork lookups finish so bursts are coalesced. The
renderer never parses this file directly; the main process loads it.

### `metadata.json`

User metadata overrides keyed by track id: title, artist, album, album artist,
year, track number, genre, cover file/mime/source and per-track lyrics offset.
Manual edits and online metadata discovery write the same format here;
discovery only adds missing fields (and case-only capitalization fixes) unless
overwrite mode is requested. Overrides are merged over the scanned tags at
runtime; audio files are never modified.

### `lyrics/`

- `<hash>.lrc` - a `.lrc` file you uploaded for a track.
- `online-<hash>.lrc` - lyrics fetched from LRCLIB and cached.

Online cache files are kept separate so they never overwrite your uploads.

### `artwork/`

Cached cover images and artist images named by a hash of their source, plus
user-picked playlist covers. Clearing the cover cache keeps files still
referenced by metadata overrides or playlists.

## Crash safety

JSON files are written atomically: data goes to a temporary file, is fsynced
and renamed over the target; the previous version is kept as `<file>.bak`.
Writes to the same file are serialised. When reading, a corrupt file is moved
aside as `<file>.corrupt-<timestamp>` and Lagu falls back to `.bak` rather than
silently overwriting recoverable data.

Pending writes are flushed on quit before the app exits.

## Legacy migration

If Lagu finds old data files from an earlier layout in Electron's `userData`
folder (`lagu-state.json`, `lagu-index.json`, `metadata-overrides.json`,
`artwork-cache`, `lyrics-cache`), they are copied once into `~/Lagu/` when the
new target files do not exist yet.

# Library & Metadata

## Adding folders

Click the folder button in the top-left (or open Settings / the empty library)
and choose **Add folder**. The **Folders** tab inside the library lists every
folder, with buttons to rescan or remove it. Click the chevron on a folder row
to open a dropdown of the songs in that folder, or click the folder itself to
open its full track page. Adding several folders is fine; each is scanned
independently and remembered between sessions.

Removing a folder from Lagu **never deletes your files** - it only stops
indexing them.

## Scanning

- The scanner walks each folder recursively, skipping hidden entries and
  symlinked directories (to avoid link loops).
- Supported files are read with bounded concurrency so the interface stays
  responsive, and results stream into the library in batches.
- **Incremental startup scan** - with *Scan on startup* enabled, files whose
  modification time and size have not changed keep their cached metadata and
  artwork. Manual rescans re-read everything.
- **Live watching** - each library folder is watched; adding, editing or
  removing a file updates the library after a short debounce.
- Files with unsupported extensions are counted and reported instead of being
  silently dropped.

## Audio formats

Playback uses Chromium's native decoders:

`mp3`, `m4a`, `m4b`, `aac`, `flac`, `ogg`, `oga`, `opus`, `wav`, `weba`, `mp4`,
`m4v`, `mov`, `webm`, `3gp`, `3g2`.

`.ogg` audio and `.mp4` / `.mov` music videos are scanned and playable too;
video files show their video in Now Playing when the bottom-bar video button is
used. Metadata discovery searches videos like songs: it searches by the cleaned
title, strips video markers such as `M/V` and `(Official Video)`, tolerates
music-video runtimes that differ from the album track, and replaces upload
channel names with the matched recording artist. Known audio formats Chromium cannot decode (`wma`, `ape`, `aiff`, `dsf`,
`mpc`, `midi` and similar) are listed in the unsupported-files notice. See
[Limitations](limitations.md).

## Tags and artwork

Tags are read with `music-metadata`. When tags are missing, Lagu falls back to
common filename patterns (`01 - Artist - Title`, `Artist - Title`, `01. Title`)
and folder names so the file is still usable. Filename inference and the
folder-art preference order are handled by the Rust core (`metadata.rs`).

Artwork is found in this order:

1. Embedded cover image in the file.
2. A cover image in the same folder - conventional names such as `cover`,
   `folder`, `front`, `album`, `artwork`, `thumb`, `poster` (with any common
   image extension), then an image named after the folder, then the first image
   in the folder.
3. Walking up parent folders (up to four levels).
4. Optional online lookup (`Settings -> Artwork -> Look up covers online`),
   using the iTunes Search API with Deezer as fallback and confidence scoring
   in Rust (`coverart.rs`) so a wrong cover is rejected rather than guessed.

Covers are cached as compressed hash-named files in `~/Lagu/artwork/`.

## Editing metadata

Right-click a track or album and choose **Edit**. You can change title, artist,
album, album artist, year, track number and genre, **Set cover...** from a local
image, or **Find cover online** when online artwork is enabled.

Edits are stored as **overrides** in `~/Lagu/metadata.json`, keyed by track id.
The original scanned tags stay untouched, so reverting an edit (or removing an
override) is exact. Audio files are never written to.

## Online metadata discovery

Missing tags can be filled automatically from online music databases. The
matching logic is a Rust module (`rust/lagu-core/src/discovery.rs`) shared by
the renderer and the main process through WebAssembly; the main process only
performs the HTTP requests and hands raw responses back to Rust. Discovery is
independent of the UI and has no Electron-specific types, so the same module
can back a future Tauri backend.

What it does:

- **Reads what the file already has** - title, artist, album, album artist,
  year, track number, genre and duration. Placeholder values such as
  `Unknown Artist` and `Unknown Album` count as missing.
- **Builds the search** - artist plus title when an artist is known, title plus
  album when only an album is known, or just the title when the track has no
  artist or album at all. Version suffixes such as `(2004 Remaster)`,
  `(Live ...)` or `(feat. ...)` are stripped for matching, while real title
  parts such as `Dreams (Will Come Alive)` are kept.
- **Searches iTunes Search and Deezer** - both keyless public endpoints already
  used for cover art. Deezer results are requested in ranking order so
  popularity is available. Deezer track details are fetched afterwards when
  release year or track position is still missing.
- **Matches carefully** - title, artist, album and duration are compared with
  accent- and punctuation-insensitive token scoring. Candidates whose length
  differs by more than 12 seconds (8 seconds when only the title is known,
  tighter for very short tracks) are rejected, and a mismatch in artist or
  album identity is rejected rather than guessed. Duplicate entries from both
  providers are clustered into one recording so fields missing from one
  database (for example genre or release date) are filled from the other.
  Original studio albums are preferred over compilations, singles and deluxe
  reissues.
- **Title-only files pick the most popular song with that name** - for a file
  whose only usable tag is its title (for example lowercase `dreams`), the
  highest-ranked matching song wins: `Dreams` resolves to Fleetwood Mac, not
  The Cranberries. Song length breaks the tie when the file's duration is
  known, so a 273-275 second `Dreams` resolves to The Cranberries instead.
- **Fill only by default** - missing artist, album, album artist, year, track
  number and genre are filled, and lowercase tags get the matched
  capitalization (`dreams` becomes `Dreams`, `fleetwood mac` becomes
  `Fleetwood Mac`). Existing values are never overwritten by default. The API
  accepts an explicit `overwrite` flag for callers that want replacement.

Discovered fields are saved as the same kind of **overrides** as manual edits
in `~/Lagu/metadata.json`. Your audio files stay untouched and the original
scanned tags remain available if you clear the edits.

Where to use it:

- **Automatic** - enabled by default under **Settings -> Metadata -> Look up
  missing metadata online**. After a scan or when a new file appears, tracks
  with missing fields (or lowercase tags) are looked up gently in the
  background while you keep using the player. Complete tracks are skipped.
- **Manual** - **Settings -> Metadata -> Fill missing metadata** queues every
  track that still has gaps, and **Find metadata online** in the right-click
  menu of a track or album looks up that selection immediately.

Tracks with no confident match are left unchanged. Turning the Metadata setting
off stops background lookups and disables the Settings queue button and the
context-menu action.

## Sorting and grouping

- Tracks are ordered by artist, album, disc number, track number, title, then
  path.
- Albums are grouped by folder + album name, then by tagged artist. Guest
  artists such as `Artist feat. Guest` are merged into the same album where
  they belong together, and multi-disc `CD1` / `Disc 2` subfolders are treated
  as their parent album. Tracks with no album tag (or `Unknown Album`) are left
  out of the Albums tab and its counts, but still appear under Songs and on
  their artist's Tracks tab.
- Album sorting is configurable in **Settings -> Library** and from the Sort
  button on the Albums tab.
- Artist and folder groups are derived from the same library data.

## Playlists and pins

- Add tracks to a playlist from any track context menu.
- Hover the playlist cover to reveal a plain pencil in its centre; click it to
  change the cover. You can also rename or delete the playlist from the page.
- Without a custom cover, a playlist displays a 2x2 mosaic of its first four
  track covers.
- Pinned items appear as chips at the top of the library browser.

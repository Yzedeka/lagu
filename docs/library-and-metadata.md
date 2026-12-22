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

Known audio formats Chromium cannot decode (`wma`, `ape`, `aiff`, `dsf`, `mpc`,
`midi` and similar) are listed in the unsupported-files notice. See
[Limitations](limitations.md).

## Tags and artwork

Tags are read with `music-metadata`. When tags are missing, Lagu falls back to
common filename patterns (`01 - Artist - Title`, `Artist - Title`, `01. Title`)
and folder names so the file is still usable.

Artwork is found in this order:

1. Embedded cover image in the file.
2. A cover image in the same folder - conventional names such as `cover`,
   `folder`, `front`, `album`, `artwork`, `thumb`, `poster` (with any common
   image extension), then an image named after the folder, then the first image
   in the folder.
3. Walking up parent folders (up to four levels).
4. Optional online lookup (`Settings -> Artwork -> Look up covers online`),
   using the iTunes Search API with Deezer as fallback and confidence scoring
   so a wrong cover is rejected rather than guessed.

Covers are cached as compressed hash-named files in `~/Lagu/artwork/`.

## Editing metadata

Right-click a track or album and choose **Edit**. You can change title, artist,
album, album artist, year, track number and genre, **Set cover...** from a local
image, or **Find cover online** when online artwork is enabled.

Edits are stored as **overrides** in `~/Lagu/metadata.json`, keyed by track id.
The original scanned tags stay untouched, so reverting an edit (or removing an
override) is exact. Audio files are never written to.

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
- On a playlist page use the pencil button on the cover to choose an image,
  or rename/delete the playlist.
- Without a custom cover, a playlist displays a 2x2 mosaic of its first four
  track covers.
- Pinned items appear as chips at the top of the library browser.

# Lyrics

Lagu shows synchronized lyrics in place of the artwork on the Now Playing
screen. Press the lyrics button at the bottom right of the bottom bar (or `L`)
to toggle lyrics mode. When a music video is showing, lyrics mode keeps the
video in place and displays the scrolling lyrics directly underneath it.

## Where lyrics come from

In order of preference:

1. **Uploaded `.lrc`** - use the pencil button in lyrics mode and choose
   **Upload .lrc**. The file is copied into Lagu's data folder, never into your
   music folders.
2. **Sidecar `.lrc`** next to the audio file (same base name, `.lrc` or `.LRC`).
3. **Embedded lyrics** in the audio tags, including synchronized
   `syncText` entries where present.
4. **Online lyrics** fetched from LRCLIB and cached in `~/Lagu/lyrics/`.

If none exist, the lyrics view says so and the action buttons remain available.

## The lyrics action button

While lyrics mode is on, the actions are collapsed into one small circular
**pencil** button at the bottom of the lyrics area.

- Hovering (or keyboard-focusing) the pencil fans out three buttons:
  - **Find lyrics online** - asks LRCLIB for lyrics even if auto-scan is off.
  - **Upload .lrc** - pick a local `.lrc` file to import for the current track.
  - **Timing & options** - opens the modern lyrics dialog: a status pill, a
    timing-offset card with a large numeric field and -0.1 / +0.1 buttons, and
    lyric-file actions to import a `.lrc` or remove imported lyrics.
- Moving the pointer away collapses the buttons back into the pencil.

## Online lookup (LRCLIB)

Enable **Settings -> Lyrics -> Auto-scan lyrics online** (on by default) to look
up lyrics automatically when a track with no local lyrics starts playing.

- The lookup first calls LRCLIB's exact endpoint with artist, title and album,
  then falls back to its search endpoint.
- Results are scored by artist/title token overlap and duration proximity.
- Synchronized or word-by-word (Enhanced LRC) results are preferred over plain
  lyrics, and plain lyrics are used as a fallback.
- Online results are cached to disk and never overwrite an uploaded `.lrc`.
- LRC/Enhanced LRC parsing, embedded-lyrics normalisation and LRCLIB candidate
  matching run in the Rust core (`rust/lagu-core/src/lyrics.rs`).

## Enhanced LRC (word-by-word)

Both line timestamps `[mm:ss.xx]` and Enhanced LRC word timestamps
`<mm:ss.xx>` are supported. On a synced line with word timings, words are
highlighted progressively as playback reaches each word's timestamp.

Only fully timestamped files are shown as synchronized; mixed or untagged files
are displayed as plain lyrics instead of guessing.

## Clicking a lyric line

In lyrics mode, synchronized lyric lines are clickable. Clicking a line seeks
the current track straight to the moment that line is sung (its timestamp plus
the active timing offset). The clicked line becomes the active highlighted
line, and the lyric column scrolls to keep it centred.

Auto-scroll pauses while the pointer is over the lyric column, and any in-flight
smooth scroll stops immediately, so lines stay still and clicks always land on
the line you aimed at. Scrolling manually with the wheel or touch also pauses
auto-scroll for four seconds before it resumes following playback. Clicking a
line while a crossfade is fading out the previous track settles that fade first,
so only the track you jumped in continues playing.

## Timing and text

- **Auto-scroll** - Settings -> Lyrics -> Auto-scroll lyrics keeps the active
  line centred; turn it off to read without the view moving.
- **Global offset** - Settings -> Lyrics -> Timing offset (seconds). Positive
  values delay lyrics.
- **Per-track offset** - Timing & options on the lyrics pencil; overrides the
  global value for the current track only. It can be nudged with the -0.1 /
  +0.1 buttons, typed directly, saved, or reset with **Use default**.
- **Text size** - Settings -> Lyrics -> Text size (11-30 px).
- **Alignment** - Settings -> Lyrics -> Alignment (center or left).
- Imported and online lyrics can be cleared in Settings -> Data -> Clear lyrics
  cache (imported files are kept) or with the Timing & options dialog.

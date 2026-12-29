# Features

## Quick tour

- A short five-step tour opens on the first launch after install. It highlights
  **Add folder** (or **Library** when the library already has music), the
  **player bar**, **Search** and **Settings**.
- Use **Next** / **Back**, arrow keys, or **Skip** / **Escape** to dismiss it.
- It is remembered locally and does not return after finishing or skipping.

## Top bar

- **Settings** (gear) opens the Settings view.
- **Library** (folder) opens the library browser with the tabs Songs, Albums,
  Artists, Playlists and Folders.
- The centred **brand mark** returns to Now Playing from anywhere.
- **Search** - the circular search button grows into a full search bar. Results
  appear live underneath for Songs, Albums, Artists and Playlists as you type.
  Clicking a song plays it immediately; clicking an album, artist or playlist
  opens it. Press Enter to play the top song, or Escape to close.

## Now Playing

- Large centred artwork: a slightly rounded album cover by default (or a
  circle under **Settings -> Customization -> Album cover shape**), or an
  optional spinning vinyl disc (**Settings -> Customization -> Now Playing
  artwork**).
- Click the cover/disc to play or pause.
- Track title and `Artist - Album` subtitle.
- **Colours from the cover** - the artwork palette drives the accent colour,
  visualizer bar colours, timeline gradient and volume gradient.
- **Audio visualizer** - a wide spectrum that reacts to the playing audio and
  settles into a calm silhouette when paused. Mirror is the default; Wave, Bars,
  Round and Dots are available in Settings -> Customization, along with 28, 52
  or 80 bars.
- **Lyrics mode** - the lyrics button at the bottom right replaces the artwork
  with scrolling lyrics. If a music video is also on, the video stays visible
  and the lyrics appear directly below it.
- **Music videos** - when the playing file is an MP4, MOV or M4V music video, a
  video button appears next to Queue in the bottom bar. Clicking it switches to
  Now Playing and shows the video where the cover normally sits; the bottom bar
  controls and visualizer keep working. Turning on lyrics at the same time
  places the lyrics under the video instead of hiding it. Fullscreen fills the app window with
  the video using the bottom bar as the only volume control (no native video
  controls or second audio stream), and metadata lookup works the same as for
  songs (wide duration tolerance, video-title cleanup and channel-name artist
  replacement).
- **Fullscreen** - the button at the bottom right (above the lyrics button)
  toggles fullscreen. In fullscreen Now Playing the bottom bar tucks away and
  slides back up when you move the pointer near the bottom edge; the visualizer
  and fullscreen button move down into the freed space. Hovering the exit
  fullscreen button keeps the bar out of the way.

## Bottom bar

- Play/pause glyph sitting directly over the album cover thumbnail with no
  circular background, followed by the title and artist, then **shuffle,
  previous, next and repeat** to the right of the text.
- Centred gradient progress bar with elapsed/total time. The track is about 25%
  taller by default, and **Progress bar thickness** under Settings ->
  Customization switches between Thin, Normal and Thick.
- Volume control with a gradient slider.
- Music video (only for video files), queue and lyrics buttons on the right.

## Library

- **Songs** - searchable grid or list of every track, with a grid/list toggle.
- **Albums** - artwork grid with sorting by artist, name, year, date added or
  track count, ascending or descending. Tracks without an album tag are not
  listed as albums. With **Vinyl Albums** enabled (on by default under
  Settings -> Customization), a square album cover sits over a same-height
  vinyl record of the same height with the artwork as its centre label; the
  disc spins while you hover a tile and spins continuously on the album detail
  page. The original Lagu cover3d perspective and groove pattern are kept.
- **Artists** - circular artist portraits with the bio directly under the
  name; open one for the album/track/duration line, albums, tracks, an editable
  bio and album art.
- **Playlists** - build collections from any track context menu. Playlist
  covers use a custom image when set, otherwise a 2x2 mosaic of the first four
  track covers. Hover the cover on the playlist page to reveal a plain pencil
  in the centre; click it to change the cover.
- **Folders** - add, rescan and remove library folders. The chevron on each
  folder row opens a dropdown listing the songs inside that folder. Removing a
  folder never deletes files.
- Optional **pins and playlists sidebar** on the left (off by default, toggle in
  Settings -> Panels or press `V`).
- **Pins** - right-click a song, album, artist or playlist and choose Pin; pinned
  items appear in the sidebar alongside your playlists. Drag pinned rows to
  reorder them; the order is saved with the rest of the library state.

## Queue

- A slide-over panel styled like the bottom bar, with a rounded top-left corner.
- Reorder by dragging rows, remove with the close button, click any row to jump
  to it.
- The current track is highlighted; queue style (Normal/Compact) and width are
  configurable in Settings -> Panels.
- The queue and your position in it are restored between sessions.

## Playback

- Real queue with shuffle and repeat (off, all, one).
- **Crossfade** - blend the end of a track into the next (0-20 seconds).
- **8D audio** - rotate the sound around your head using an HRTF panner
  (local files, Web Audio).
- **Persistent state** - volume, queue, shuffle, repeat and playback settings
  survive restarts.

## Lyrics

- Synced LRC and Enhanced LRC (word-by-word) support.
- Sources: uploaded `.lrc`, sidecar `.lrc` next to the file, embedded tags, then
  optional online lookup via LRCLIB.
- Per-track and global timing offsets, adjustable text size and alignment.
- In lyrics mode, a single circular pencil button expands on hover to reveal
  **Find lyrics online**, **Upload .lrc** and **Timing & options**. The timing
  dialog uses a modern card layout with a synced status pill, a large offset
  field with -0.1 / +0.1 buttons, and import/remove lyric-file actions.

## Metadata editing

- Right-click a track or album and choose Edit to fix titles, artists, album,
  album artist, year or track number. Changes are stored as overrides in Lagu's
  data folder - your audio files are never modified.
- Set a local cover image or look one up online (iTunes / Deezer) when online
  artwork is enabled.
- **Online metadata discovery** fills missing artist, album, year, genre and
  track details automatically in the background (Settings -> Metadata), or on
  demand with **Find metadata online** in the track or album context menu. It
  only fills missing values by default, fixes lowercase capitalization, uses
  song length to reject wrong versions, and picks the most popular song when a
  file only has a title. See [Library & Metadata](library-and-metadata.md).

## Not included

- No downloads, YouTube/yt-dlp search, remote stream URLs or Discord Rich
  Presence. Lagu plays files already on your computer.

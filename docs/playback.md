# Playback

## Now Playing

The Now Playing screen is the home view: press the brand mark in the top bar or
use the keybind for Now Playing.

- **Artwork** - by default the current track's album cover is shown as a
  slightly rounded square (or a circle under **Settings -> Customization ->
  Album cover shape**). Use **Settings -> Customization -> Now Playing artwork**
  to show it as a spinning vinyl record with subtle shading and fine groove
  rings instead (no outer shadow or glow). The disc pauses when playback pauses.
- **Music video** - when the playing file is a music video (`.mp4`, `.mov` or
  `.m4v`), a video button appears next to Queue in the bottom bar. Clicking it
  shows the video in place of the cover in Now Playing; playback, seeking,
  volume and the visualizer stay on the same engine. The button is hidden for
  audio-only tracks. Video and lyrics can be active at the same time: the
  video sits in the upper part of the stage with the scrolling lyrics directly
  underneath it. When the video is on screen, the fullscreen button (or
  the fullscreen keybind) fills the fullscreen app window with the video; the
  bottom bar stays the only volume and playback control, and the video element
  stays muted so audio never doubles. Press Esc or click the button again to
  leave video fullscreen. In fullscreen with both video and lyrics on, the
  video fills the upper area and the lyrics remain beneath it.
- Click the cover, disc or video to toggle play/pause.
- The track title, `Artist - Album` subtitle and the artwork palette are shown
  below, with the audio visualizer at the bottom.
- **Colours from the cover** - the palette extractor picks up to seven distinct
  hues from the artwork. They colour the visualizer bars, the timeline fill, the
  volume fill and the interface accent.
- **Visualizer** - five shapes mapped logarithmically across the audible
  spectrum: **Mirror** (default, bars centred vertically), **Wave** (a smooth
  filled curve), **Bars**, **Round** pill caps and **Dots** (columns of dots).
  Choose 28, 52 or 80 bars for a sparser or denser spectrum. It eases smoothly
  between frames while playing and rests in a quiet varied silhouette when
  paused. Turn it off or change its style under Settings -> Customization.

## Bottom bar

- **Play/pause** sits directly over the album cover thumbnail in the bottom
  bar, tinted with the artwork accent colour (no circle button). The track
  title and artist follow beside it, with **shuffle, previous, next and repeat**
  directly to the right of the title and artist. The full title is shown
  whenever there is enough room; it is only ellipsized when space is tight.
- **Timeline** - elapsed time, the thick progress bar and total time are centred
  in the middle of the bottom bar. The fill uses the artwork gradient, or a
  solid accent colour when **Settings -> Customization -> Progress bar** is set
  to Solid. The progress bar updates every animation frame while playing so it
  moves smoothly, is capped at a sensible width on large windows, and is about
  25% taller by default. **Settings -> Customization -> Progress bar thickness**
  switches between Thin, Normal and Thick.
- **Volume** - mute button and gradient volume slider on the right.
- **Music video** (only for video tracks), **Queue** and **Lyrics** buttons are
  at the far right.

## Queue

The queue is a real, editable list shown as a slide-over panel on the right:

- Its header simply reads **Queue**.
- It uses the same background colour as the bottom bar with a rounded top-left
  corner.
- Click a row to jump to that track.
- Reorder rows by dragging them; drop indicators show where a row will land.
- Remove a row with its close button (shown on hover).
- The current track is highlighted with an accent-tinted pill.
- The queue and the current position are restored between sessions.
- **Settings -> Panels** controls whether the queue opens, its style (Normal or
  Compact) and its width (210-560 px, drag its left edge to resize).
- The queue button in the bottom bar and the `Q` key toggle the panel; there is
  no close button in the panel header.

## Shuffle and repeat

- Shuffle rearranges the queue around the current track while keeping the
  original order; turning it off restores the original order without bringing
  back removed tracks.
- Repeat cycles through **off**, **all** and **one**. Repeat-one restarts the
  current track when it ends.
- Previous restarts the current track if it has played for more than three
  seconds; otherwise it goes to the previous queue entry.

## Crossfade

Set **Settings -> Playback -> Crossfade** to 0-20 seconds. Local tracks are
decoded through two audio elements feeding a Web Audio graph, allowing the
outgoing track to fade out while the next track fades in sample-accurately
near the end of the current track. Tracks shorter than the crossfade window
are never faded out early.

## 8D audio

Enable **Settings -> Playback -> 8D audio** to route local playback through an
HRTF panner whose position rotates smoothly around the listener (one full
revolution every 12 seconds), driven at audio rate to avoid clicks.

## Fullscreen

The fullscreen button sits at the bottom right of the main area, above the
lyrics button.

- In fullscreen on the Now Playing screen, the bottom bar slides down out of
  view.
- Moving the pointer near the bottom edge slides the bar back up. Moving away
  tucks it down again.
- The visualizer and fullscreen button move down into the space the bar frees.
- The exit-fullscreen button area is excluded from the reveal trigger so the bar
  does not pop up and cover the button while you try to exit fullscreen.
- Press `F` or `Esc` to leave fullscreen.

## Open files from the OS

Lagu registers as a handler for common audio formats. Opening a file with the
OS (or dragging/opening through the shell) adds the file to the library and
plays it. A second launch focuses the existing window.

# Customization

Open **Settings** with the gear button in the top-left (or `Ctrl + ,`).
Settings is laid out like the rest of the app: centred category tabs, a centred
title and search bar, and a single readable settings column with no divider
lines between rows. Everything is saved between sessions.

The search box filters settings across every category as you type.

Tabs are ordered logically: **Appearance**, **Customization**, **Playback**,
**Panels**, **Lyrics**, **Library**, **Artwork**, **Metadata**, **Keybinds**,
**Data** and **Help**.

## Appearance

| Setting | Options |
| --- | --- |
| **Theme** | Dark, Light, Grey, Black |
| **Accent colour** | **Artwork** - follow the playing cover - or **Fixed** with presets and a colour picker |
| **Corner radius** | 0-8 px; changes the rounding of tiles, covers, queue/playlist rows, menus and modals |
| **Density** | Comfortable or Compact - tightens grids, headers, toolbars, folder rows and settings spacing |
| **Font** | Inter (bundled default), System UI, Serif, Monospace or Rounded |
| **Interface zoom** | Zoom out/in or reset (also Ctrl +, Ctrl -, Ctrl 0) |

## Customization

| Setting | Options |
| --- | --- |
| **Now Playing artwork** | **Cover** (slightly rounded album cover) or **Vinyl disc** (spinning record) |
| **Album cover shape** | **Rounded** or **Circle** |
| **Vinyl Albums** | On by default. Album covers in the Albums tab (and artist Albums tabs) are square and have a vinyl record of the same height peeking out on the right, with the album artwork as the circular centre label. The sleeve uses square corners and sits over the same-height record like the original Lagu cover3d layout. Hover a tile to spin the disc; the album detail page shows the same vinyl and spins it continuously. The exact groove pattern, spin speed, tilt and stage geometry come from the Rust core. |
| **Audio visualizer** | Show or hide the spectrum visualizer in Now Playing |
| **Visualizer style** | **Mirror** (default, bars centred vertically), **Wave** (smooth filled curve), **Bars**, **Round** or **Dots** |
| **Visualizer bars** | Sparse (28), Normal (52) or Dense (80) |
| **Track list artwork** | Show or hide artwork thumbnails in song and playlist track lists |
| **Show track numbers** | Show or hide the number column in track lists |
| **Progress bar** | **Gradient** (artwork colours stretched across the track) or **Solid** (accent colour) |
| **Progress bar thickness** | **Thin** (8px), **Normal** (default, 12.5px) or **Thick** (17px) for the bottom-bar progress track |
| **Animations** | Turn transitions and animations on/off |
| **Performance mode** | Strips animations, transitions, visualizer and spinning extras |
| **Fullscreen button** | Show or hide the fullscreen button at the bottom right |
| **Auto-hide player bar in fullscreen** | Tuck the player bar away in fullscreen Now Playing until the pointer nears the bottom |

## Playback

| Setting | What it does |
| --- | --- |
| **8D audio** | Rotating spatial audio effect for local files |
| **Crossfade** | Blend the end of a track into the next (0-20 s) |
| **Seek step** | How far the left/right arrow keys jump (5, 10, 15 or 30 s) |
| **Volume step** | How much the up/down arrow keys change volume (2%, 5% or 10%) |
| **Scan on startup** | Incrementally rescan library folders on launch |

## Panels

| Setting | What it does |
| --- | --- |
| **Show queue** | Opens/closes the Queue slide-over panel (`Q`) |
| **Show pins and playlists on the left** | Shows pinned songs, albums and artists plus playlists in the left sidebar; off by default (`V`) |
| **Queue style** | Normal or Compact rows |
| **Queue width** | 210-560 px slider |

## Lyrics

- **Auto-scan lyrics online** - automatically look up missing lyrics via LRCLIB.
- **Auto-scroll lyrics** - keep the active lyric line centred as the track plays.
- **Timing offset** - global shift in seconds.
- **Text size** - 11-30 px.
- **Alignment** - center or left.

## Library

- **Default album sort** - Artist, Album name, Year, Recently added or Track count.
- **Sort direction** - Ascending or Descending.
- **Tracks** count and **Hidden items** with Restore.

## Artwork

- **Look up covers online** - allow iTunes/Deezer lookups for missing artwork.
- **Fetch missing covers** - start a gentle background lookup for every track
  without artwork.

## Metadata

| Setting | What it does |
| --- | --- |
| **Look up missing metadata online** | Search iTunes and Deezer in the background to fill missing album, artist, year, genre and track details. Existing tags are never overwritten; lowercase tags get matched capitalization. On by default. |
| **Fill missing metadata** | Queue a lookup for every track that still has missing details or lowercase tags, with progress shown in the row. Results are saved as Lagu overrides in `metadata.json`; your files stay untouched. |

Right-clicking a track or album also offers **Find metadata online** for an
immediate lookup of that selection. Discovery does nothing when the Metadata
setting is off. See [Library & Metadata](library-and-metadata.md) for matching
rules and the title-only popularity rule.

## Keybinds

Every action can be rebound: click a binding, press the key you want, or press
`Esc` to cancel. **Reset keybinds** restores the defaults. The `?` overlay always
shows your current keys.

## Data

- **Data folder** - open `~/Lagu`.
- **Clear cover cache** - removes cached covers except user-picked playlist/album
  covers.
- **Clear lyrics cache** - removes downloaded lyrics; uploaded `.lrc` files are kept.
- **Reset all settings** - restores every option to its default.

## Help

- Open the keyboard shortcuts overlay.
- About / project information.

## Icons and assets

- The interface uses a bundled Material Symbols Rounded subset and the Inter
  variable font, so the app works fully offline.
- The updated branding assets live in `Branding/`: the gradient app icon
  (`lagu-icon.png`), the tight colour note mark (`note-color.png`), the white
  wordmark (`lagu-wordmark.png`), the mesh-gradient backdrop and frame
  (`mesh-gradient.png`, `lagu-frame.png/.svg`) and the monochrome kit icon.
- The window/app icon and packaging icons come from `Branding/lagu-icon.png`
  (`src/renderer/src/icons/app_icon.png`, `build/icon.png` and
  `build/icon.ico`). The separate website repository uses the same gradient
  icon as its favicon. The app top bar keeps the monochrome simple mark
  (inverted on light/grey themes), while the website header/footer use the
  colour note mark; the website hero backdrop and social card use the new mesh
  gradient and frame. The README header uses the gradient app icon.

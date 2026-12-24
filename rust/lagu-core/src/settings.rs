//! Shared default settings for every shell (Electron today, Tauri alongside).
//!
//! The JSON shape mirrors `AppSettings` in `src/shared/types.ts` and the
//! Electron main-process defaults in `src/main/store.ts`. Keeping the defaults
//! in the Rust core means the Tauri backend and the WASM core cannot drift.

/// Current default application settings as compact JSON.
pub fn default_settings_json() -> String {
    r##"{
  "volume": 0.8,
  "muted": false,
  "shuffle": false,
  "repeat": "off",
  "visualizer": true,
  "visualizerStyle": "mirror",
  "visualizerBars": 52,
  "showQueue": false,
  "showLyrics": false,
  "theme": "black",
  "accentMode": "artwork",
  "accentColor": "#7d97b8",
  "radius": 5,
  "fontFamily": "",
  "density": "comfortable",
  "animations": true,
  "crossfade": 4,
  "eightD": false,
  "autoLyrics": true,
  "lyricsOffset": 0,
  "lyricsAutoScroll": true,
  "queueWidth": 300,
  "fetchArtworkOnline": true,
  "discoverMetadataOnline": true,
  "albumSort": "artist",
  "albumSortDesc": false,
  "zoom": 1,
  "lyricsFontSize": 20,
  "lyricsAlign": "center",
  "showTrackNumbers": true,
  "showTrackArtwork": true,
  "scanOnStartup": true,
  "keybindings": {
    "playPause": " ",
    "nextTrack": "n",
    "prevTrack": "p",
    "mute": "m",
    "shuffle": "s",
    "repeat": "r",
    "lyrics": "l",
    "queue": "q",
    "toggleSidebar": "b",
    "togglePlaylists": "v",
    "fullscreen": "f",
    "goNowPlaying": "0",
    "goLibrary": "1",
    "goAlbums": "2",
    "goArtists": "3",
    "goFolders": "4",
    "shortcuts": "?"
  },
  "performanceMode": false,
  "nowPlayingDisc": false,
  "coverShape": "rounded",
  "vinylAlbums": true,
  "progressStyle": "gradient",
  "progressThickness": "normal",
  "showPlaylistsSidebar": false,
  "queueMode": "normal",
  "showFullscreenButton": true,
  "fullscreenAutoHide": true,
  "seekStep": 5,
  "volumeStep": 5
}"##
    .lines()
    .map(str::trim)
    .collect::<Vec<_>>()
    .join("")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_current_ui_settings() {
        let value = default_settings_json();
        assert!(value.contains("\"visualizerStyle\": \"mirror\""));
        assert!(value.contains("\"progressThickness\": \"normal\""));
        assert!(value.contains("\"vinylAlbums\": true"));
        assert!(value.contains("\"keybindings\": {"));
    }
}

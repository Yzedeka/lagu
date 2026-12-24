use serde_json::{json, Map, Value};
use sha1::{Digest, Sha1};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Shared ~/Lagu persistence for the first Tauri slice (settings and queue).
///
/// The on-disk layout is the same settings.json root the Electron Store uses,
/// so both shells can run against the same data folder while the migration is
/// in progress. Unported state keys are preserved untouched on every write.
pub struct Store {
    pub dir: PathBuf,
}

impl Store {
    pub fn new() -> Result<Self, String> {
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .ok_or_else(|| "Could not find the home directory".to_string())?;
        let dir = PathBuf::from(home).join("Lagu");
        fs::create_dir_all(&dir)
            .map_err(|err| format!("Could not create {}: {err}", dir.display()))?;
        for child in ["artwork", "lyrics", "catalog"] {
            let path = dir.join(child);
            fs::create_dir_all(&path)
                .map_err(|err| format!("Could not create {}: {err}", path.display()))?;
        }
        Ok(Self { dir })
    }

    pub fn data_folder(&self) -> String {
        self.dir.to_string_lossy().into_owned()
    }

    /// Library folder records from the shared state root.
    pub fn folders(&self) -> Vec<Value> {
        self.load_root()
            .get("folders")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    }

    /// Append a folder record unless the same id or path is already stored.
    pub fn add_folder(&self, folder: &Value) -> Result<Vec<Value>, String> {
        let mut root = self.load_root();
        let Some(obj) = root.as_object_mut() else {
            return Err("Stored state is invalid".to_string());
        };
        let entry = obj
            .entry("folders".to_string())
            .or_insert_with(|| json!([]));
        if !entry.is_array() {
            *entry = json!([]);
        }
        let Some(folders) = entry.as_array_mut() else {
            return Err("Folder storage is invalid".to_string());
        };
        let id = folder.get("id").and_then(Value::as_str).unwrap_or("");
        let path = folder.get("path").and_then(Value::as_str).unwrap_or("");
        let already_there = folders.iter().any(|item| {
            item.get("id").and_then(Value::as_str) == Some(id)
                || item.get("path").and_then(Value::as_str) == Some(path)
        });
        if !already_there {
            folders.push(folder.clone());
        }
        let result = folders.clone();
        self.write_root(&root)?;
        Ok(result)
    }

    /// Remove a folder record and return the remaining folders plus its path.
    pub fn remove_folder(&self, id: &str) -> Result<(Vec<Value>, Option<String>), String> {
        let mut root = self.load_root();
        let Some(obj) = root.as_object_mut() else {
            return Err("Stored state is invalid".to_string());
        };
        let entry = obj
            .entry("folders".to_string())
            .or_insert_with(|| json!([]));
        if !entry.is_array() {
            *entry = json!([]);
        }
        let Some(folders) = entry.as_array_mut() else {
            return Err("Folder storage is invalid".to_string());
        };
        let removed_path = folders
            .iter()
            .find(|item| item.get("id").and_then(Value::as_str) == Some(id))
            .and_then(|item| item.get("path").and_then(Value::as_str))
            .map(ToOwned::to_owned);
        folders.retain(|item| item.get("id").and_then(Value::as_str) != Some(id));
        let remaining = folders.clone();
        self.write_root(&root)?;
        Ok((remaining, removed_path))
    }

    pub fn save_index_tracks(&self, tracks: &[Value]) -> Result<(), String> {
        let index = json!({ "tracks": tracks });
        let text = serde_json::to_string(&index).map_err(|err| err.to_string())?;
        write_atomic(&self.index_path(), &text)
    }

    /// Remove records from the base library index, leaving overrides and
    /// cached files intact (used when tracks are hidden or trashed).
    pub fn remove_index_tracks(&self, track_ids: &[String]) -> Result<bool, String> {
        let mut bases = self.base_tracks();
        let mut changed = false;
        for id in track_ids {
            if bases.remove(id).is_some() {
                changed = true;
            }
        }
        if changed {
            let mut tracks: Vec<Value> = bases.into_values().collect();
            crate::library::sort_tracks(&mut tracks);
            self.save_index_tracks(&tracks)?;
        }
        Ok(changed)
    }

    /// Insert or replace tracks in the base library index and persist it.
    pub fn upsert_index_tracks(&self, tracks: &[Value]) -> Result<(), String> {
        let mut bases = self.base_tracks();
        for track in tracks {
            let Some(id) = track.get("id").and_then(Value::as_str) else {
                continue;
            };
            bases.insert(id.to_string(), track.clone());
        }
        let mut sorted: Vec<Value> = bases.into_values().collect();
        crate::library::sort_tracks(&mut sorted);
        self.save_index_tracks(&sorted)
    }

    /// Library folder paths from the shared state root.
    pub fn library_folders(&self) -> Vec<String> {
        self.load_root()
            .get("folders")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.get("path").and_then(Value::as_str))
                    .map(ToOwned::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    }

    fn state_path(&self) -> PathBuf {
        self.dir.join("settings.json")
    }

    fn index_path(&self) -> PathBuf {
        self.dir.join("library.json")
    }

    fn overrides_path(&self) -> PathBuf {
        self.dir.join("metadata.json")
    }

    fn overrides_map(&self) -> Map<String, Value> {
        match read_json_safe(&self.overrides_path()) {
            Some(Value::Object(map)) => map,
            _ => Map::new(),
        }
    }

    fn set_root_field(&self, key: &str, value: Value) -> Result<(), String> {
        let mut root = self.load_root();
        if let Some(obj) = root.as_object_mut() {
            obj.insert(key.to_string(), value);
        }
        self.write_root(&root)
    }

    /// Effective library state read from the same files Electron writes.
    ///
    /// This is the read-only slice of the library: tracks come from library.json
    /// with metadata.json overrides applied, hidden ids are filtered out, and
    /// folders/pins come from the shared state root. Scanning and media
    /// serving are still handled by Electron.
    pub fn library_state(&self) -> Value {
        let root = self.load_root();
        let folders = root.get("folders").cloned().unwrap_or_else(|| json!([]));
        let pinned = root.get("pinned").cloned().unwrap_or_else(|| json!([]));
        let hidden: HashSet<String> = root
            .get("hidden")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(ToOwned::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        let overrides = self.overrides_map();
        let mut tracks: Vec<Value> = Vec::new();

        if let Some(index) = read_json_safe(&self.index_path()) {
            if let Some(items) = index.get("tracks").and_then(Value::as_array) {
                for base in items {
                    let Some(base_map) = base.as_object() else {
                        continue;
                    };
                    let Some(id) = base_map.get("id").and_then(Value::as_str) else {
                        continue;
                    };
                    if hidden.contains(id) {
                        continue;
                    }
                    tracks.push(apply_track_override(base_map, overrides.get(id)));
                }
            }
        }

        json!({
            "folders": folders,
            "tracks": tracks,
            "scanning": false,
            "hiddenCount": hidden.len(),
            "pinned": pinned,
            "artworkBaseUrl": ""
        })
    }

    fn write_overrides(&self, overrides: &Map<String, Value>) -> Result<(), String> {
        let text = serde_json::to_string_pretty(&Value::Object(overrides.clone()))
            .map_err(|err| err.to_string())?;
        write_atomic(&self.overrides_path(), &text)
    }

    fn lyrics_dir(&self) -> PathBuf {
        self.dir.join("lyrics")
    }

    fn lyrics_hash(&self, track_id: &str) -> String {
        sha1_hex(track_id)
    }

    pub fn artwork_dir(&self) -> PathBuf {
        self.dir.join("artwork")
    }

    fn write_artwork_file(&self, file_name: &str, bytes: &[u8]) -> Result<(), String> {
        fs::create_dir_all(self.artwork_dir())
            .map_err(|err| format!("Could not create artwork directory: {err}"))?;
        let path = self.artwork_dir().join(file_name);
        fs::write(&path, bytes).map_err(|err| format!("Could not write {}: {err}", path.display()))
    }

    pub fn save_playlist_cover(
        &self,
        playlist_id: &str,
        bytes: &[u8],
        ext: &str,
    ) -> Result<String, String> {
        let file_name = format!(
            "playlist-{}.{}",
            sha1_hex(&format!("playlist:{playlist_id}")),
            ext
        );
        self.write_artwork_file(&file_name, bytes)?;
        Ok(file_name)
    }

    pub fn playlist_cover_path(&self, file_name: &str) -> Option<String> {
        let path = Path::new(file_name);
        if path.file_name().and_then(|name| name.to_str()) != Some(file_name) {
            return None;
        }
        let full = self.artwork_dir().join(file_name);
        full.is_file().then(|| full.to_string_lossy().into_owned())
    }

    pub fn save_track_cover(
        &self,
        track_ids: &[String],
        source_path: &str,
        bytes: &[u8],
        ext: &str,
    ) -> Result<Value, String> {
        let file_name = format!("{}.{}", sha1_hex(&format!("user-cover:{source_path}")), ext);
        self.write_artwork_file(&file_name, bytes)?;
        let mime = if ext == "jpg" || ext == "jpeg" {
            "image/jpeg"
        } else if ext == "png" || ext == "webp" || ext == "bmp" || ext == "gif" {
            // Keep the same MIME convention the Electron path uses.
            if ext == "png" {
                "image/png"
            } else if ext == "webp" {
                "image/webp"
            } else if ext == "bmp" {
                "image/bmp"
            } else {
                "image/gif"
            }
        } else {
            "image/jpeg"
        };
        let bases = self.base_tracks();
        let mut overrides = self.overrides_map();
        for id in track_ids {
            if !bases.contains_key(id) {
                continue;
            }
            let mut current = overrides
                .get(id)
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            current.insert("coverFile".to_string(), Value::String(file_name.clone()));
            current.insert("coverMime".to_string(), Value::String(mime.to_string()));
            current.insert("coverSource".to_string(), Value::String("user".to_string()));
            overrides.insert(id.clone(), Value::Object(current));
        }
        self.write_overrides(&overrides)?;
        Ok(self.effective_tracks(track_ids, &bases, &overrides))
    }

    /// Hide tracks from the library view without touching their files.
    pub fn hide_tracks(&self, track_ids: &[String]) -> Result<bool, String> {
        let mut root = self.load_root();
        let Some(obj) = root.as_object_mut() else {
            return Err("Stored state is invalid".to_string());
        };
        let entry = obj.entry("hidden".to_string()).or_insert_with(|| json!([]));
        if !entry.is_array() {
            *entry = json!([]);
        }
        let Some(hidden) = entry.as_array_mut() else {
            return Err("Hidden track storage is invalid".to_string());
        };
        let mut existing: HashSet<String> = hidden
            .iter()
            .filter_map(Value::as_str)
            .map(ToOwned::to_owned)
            .collect();
        for id in track_ids {
            if existing.insert(id.clone()) {
                hidden.push(Value::String(id.clone()));
            }
        }
        self.write_root(&root)?;
        Ok(true)
    }

    pub fn restore_hidden(&self) -> Result<bool, String> {
        self.set_root_field("hidden", json!([]))?;
        Ok(true)
    }

    fn imported_lyrics_path(&self, track_id: &str) -> PathBuf {
        self.lyrics_dir()
            .join(format!("{}.lrc", self.lyrics_hash(track_id)))
    }

    fn parse_lyrics_file(&self, content: &str, source: &str, imported: bool) -> Option<Value> {
        let mut value: Value =
            serde_json::from_str(&lagu_core::lyrics::parse_lrc_json(content)).ok()?;
        let has_lines = value
            .get("lines")
            .and_then(Value::as_array)
            .map(|lines| !lines.is_empty())
            .unwrap_or(false);
        let has_plain = value
            .get("plain")
            .and_then(Value::as_str)
            .map(|plain| !plain.trim().is_empty())
            .unwrap_or(false);
        if !has_lines && !has_plain {
            return None;
        }
        if let Some(obj) = value.as_object_mut() {
            obj.insert("source".to_string(), Value::String(source.to_string()));
            if imported {
                obj.insert("imported".to_string(), Value::Bool(true));
            }
        }
        Some(value)
    }

    /// Resolve local lyrics from the same caches Electron uses:
    /// imported .lrc, sidecar .lrc next to the media file, then online cache.
    pub fn lyrics(&self, track_id: &str) -> Value {
        let empty = json!({ "synced": false, "source": "none", "lines": [] });
        let imported_path = self.imported_lyrics_path(track_id);
        if let Ok(content) = fs::read_to_string(&imported_path) {
            if let Some(parsed) = self.parse_lyrics_file(&content, "lrc-file", true) {
                return parsed;
            }
        }

        let bases = self.base_tracks();
        let Some(locator) = bases
            .get(track_id)
            .and_then(|track| track.get("locator"))
            .and_then(Value::as_str)
        else {
            return empty;
        };
        let media_path = Path::new(locator);
        if let (Some(parent), Some(stem)) = (
            media_path.parent(),
            media_path.file_stem().and_then(|value| value.to_str()),
        ) {
            for name in [format!("{stem}.lrc"), format!("{stem}.LRC")] {
                let sidecar = parent.join(name);
                if let Ok(content) = fs::read_to_string(&sidecar) {
                    if let Some(parsed) = self.parse_lyrics_file(&content, "lrc-file", false) {
                        return parsed;
                    }
                }
            }
        }

        if let Some(embedded) = embedded_lyrics_from_file(media_path) {
            return embedded;
        }

        let online_path = self
            .lyrics_dir()
            .join(format!("online-{}.lrc", self.lyrics_hash(track_id)));
        if let Ok(content) = fs::read_to_string(online_path) {
            if let Some(parsed) = self.parse_lyrics_file(&content, "online", false) {
                return parsed;
            }
        }
        empty
    }

    pub fn clear_lyrics(&self, track_id: &str) -> Value {
        let _ = fs::remove_file(self.imported_lyrics_path(track_id));
        self.lyrics(track_id)
    }

    pub fn write_online_lyrics(&self, track_id: &str, content: &str) -> Result<(), String> {
        fs::create_dir_all(self.lyrics_dir())
            .map_err(|err| format!("Could not create lyrics directory: {err}"))?;
        let path = self
            .lyrics_dir()
            .join(format!("online-{}.lrc", self.lyrics_hash(track_id)));
        fs::write(&path, content)
            .map_err(|err| format!("Could not write {}: {err}", path.display()))
    }

    /// Store a user-imported .lrc for a known track and return the resolved lyrics.
    pub fn import_lyrics(&self, track_id: &str, content: &str) -> Option<Value> {
        if !self.base_tracks().contains_key(track_id) {
            return None;
        }
        fs::write(self.imported_lyrics_path(track_id), content).ok()?;
        Some(self.lyrics(track_id))
    }

    pub fn clear_lyrics_cache(&self) -> usize {
        self.clear_dir(&self.lyrics_dir(), &HashSet::new())
    }

    fn clear_dir(&self, dir: &Path, keep: &HashSet<String>) -> usize {
        let mut removed = 0usize;
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                if keep.contains(&entry.file_name().to_string_lossy().into_owned()) {
                    continue;
                }
                let path = entry.path();
                let result = if path.is_dir() {
                    fs::remove_dir_all(&path)
                } else {
                    fs::remove_file(&path)
                };
                if result.is_ok() {
                    removed += 1;
                }
            }
        }
        removed
    }

    /// Artwork cache files still referenced by user covers or playlists.
    pub fn referenced_artwork_files(&self) -> HashSet<String> {
        let mut files = HashSet::new();
        for value in self.overrides_map().values() {
            if let Some(file) = value
                .get("coverFile")
                .and_then(Value::as_str)
                .filter(|file| !file.is_empty())
            {
                files.insert(file.to_string());
            }
        }
        if let Some(playlists) = self.playlists().as_array() {
            for playlist in playlists {
                if let Some(file) = playlist
                    .get("cover")
                    .and_then(Value::as_str)
                    .filter(|file| !file.is_empty())
                {
                    files.insert(file.to_string());
                }
            }
        }
        files
    }

    /// Remove cached artwork while keeping user-picked track and playlist covers.
    pub fn clear_artwork_cache(&self) -> usize {
        self.clear_dir(&self.artwork_dir(), &self.referenced_artwork_files())
    }

    pub fn base_tracks(&self) -> HashMap<String, Value> {
        let mut out = HashMap::new();
        if let Some(index) = read_json_safe(&self.index_path()) {
            if let Some(items) = index.get("tracks").and_then(Value::as_array) {
                for item in items {
                    let Some(id) = item.get("id").and_then(Value::as_str) else {
                        continue;
                    };
                    out.insert(id.to_string(), item.clone());
                }
            }
        }
        out
    }

    fn effective_tracks(
        &self,
        track_ids: &[String],
        bases: &HashMap<String, Value>,
        overrides: &Map<String, Value>,
    ) -> Value {
        let mut tracks = Vec::new();
        for id in track_ids {
            if let Some(base) = bases.get(id).and_then(Value::as_object) {
                tracks.push(apply_track_override(base, overrides.get(id)));
            }
        }
        Value::Array(tracks)
    }

    /// Apply metadata edits to metadata.json overrides, matching Electron's
    /// fill/clear rules and returning the effective tracks for the ids.
    pub fn update_metadata(&self, track_ids: &[String], patch: &Value) -> Result<Value, String> {
        let patch_map = patch
            .as_object()
            .ok_or_else(|| "Metadata patch must be a JSON object".to_string())?;
        let bases = self.base_tracks();
        let mut overrides = self.overrides_map();
        let mut changed = false;

        for id in track_ids {
            let Some(base) = bases.get(id).and_then(Value::as_object) else {
                continue;
            };
            let previous = overrides.get(id).cloned();
            let previous_map = previous.as_ref().and_then(Value::as_object);
            let mut current = previous_map.cloned().unwrap_or_default();

            set_text_field(&mut current, patch_map, "title");
            set_text_field(&mut current, patch_map, "artist");
            set_text_field(&mut current, patch_map, "album");
            set_text_field(&mut current, patch_map, "albumArtist");

            if patch_map.contains_key("artist") && !patch_map.contains_key("albumArtist") {
                let prev_artist = previous_map
                    .and_then(|map| map.get("artist"))
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .unwrap_or_else(|| {
                        base.get("artist")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string()
                    });
                let prev_album_artist = previous_map
                    .and_then(|map| map.get("albumArtist"))
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .unwrap_or_else(|| {
                        base.get("albumArtist")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string()
                    });
                if prev_album_artist.is_empty() || prev_album_artist == prev_artist {
                    if let Some(value) = patch_map.get("artist").and_then(Value::as_str) {
                        let trimmed = value.trim();
                        if trimmed.is_empty() {
                            current.remove("albumArtist");
                        } else {
                            current.insert(
                                "albumArtist".to_string(),
                                Value::String(trimmed.to_string()),
                            );
                        }
                    }
                }
            }

            for key in ["year", "trackNo"] {
                if let Some(value) = patch_map.get(key) {
                    if value.is_null() {
                        current.remove(key);
                    } else if value.is_number() {
                        current.insert(key.to_string(), value.clone());
                    }
                }
            }
            if let Some(value) = patch_map.get("genre") {
                if let Some(items) = value.as_array() {
                    if items.is_empty() {
                        current.remove("genre");
                    } else {
                        current.insert("genre".to_string(), value.clone());
                    }
                }
            }

            if current.is_empty() {
                overrides.remove(id);
            } else {
                overrides.insert(id.clone(), Value::Object(current));
            }
            changed = true;
        }

        if changed {
            self.write_overrides(&overrides)?;
        }
        Ok(self.effective_tracks(track_ids, &bases, &overrides))
    }

    /// Effective track with metadata overrides applied, without loading the
    /// whole library state.
    pub fn effective_track(&self, track_id: &str) -> Option<Value> {
        let bases = self.base_tracks();
        let base = bases.get(track_id)?;
        Some(apply_track_override(
            base.as_object()?,
            self.overrides_map().get(track_id),
        ))
    }

    /// Apply an online-fetched cover override to the given tracks.
    pub fn save_online_covers(
        &self,
        track_ids: &[String],
        file_name: &str,
        mime: &str,
    ) -> Result<bool, String> {
        let bases = self.base_tracks();
        let mut overrides = self.overrides_map();
        let mut changed = false;
        for id in track_ids {
            if !bases.contains_key(id) {
                continue;
            }
            let mut current = overrides
                .get(id)
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            current.insert(
                "coverFile".to_string(),
                Value::String(file_name.to_string()),
            );
            current.insert("coverMime".to_string(), Value::String(mime.to_string()));
            current.insert(
                "coverSource".to_string(),
                Value::String("online".to_string()),
            );
            overrides.insert(id.clone(), Value::Object(current));
            changed = true;
        }
        if changed {
            self.write_overrides(&overrides)?;
        }
        Ok(changed)
    }

    /// Remove only auto-fetched online covers, leaving user-picked ones intact.
    pub fn clear_online_covers(&self, track_ids: &[String]) -> Result<bool, String> {
        let mut overrides = self.overrides_map();
        let mut changed = false;
        for id in track_ids {
            let Some(current) = overrides.get(id).and_then(Value::as_object) else {
                continue;
            };
            if current.get("coverSource").and_then(Value::as_str) != Some("online") {
                continue;
            }
            let mut rest = current.clone();
            rest.remove("coverFile");
            rest.remove("coverMime");
            rest.remove("coverSource");
            if rest.is_empty() {
                overrides.remove(id);
            } else {
                overrides.insert(id.clone(), Value::Object(rest));
            }
            changed = true;
        }
        if changed {
            self.write_overrides(&overrides)?;
        }
        Ok(changed)
    }

    /// Record online artwork on the base library track and persist library.json.
    pub fn set_base_track_artwork(
        &self,
        track_id: &str,
        file_name: &str,
        mime: &str,
    ) -> Result<bool, String> {
        let mut bases = self.base_tracks();
        let Some(base) = bases.get_mut(track_id).and_then(Value::as_object_mut) else {
            return Ok(false);
        };
        base.insert(
            "artworkFile".to_string(),
            Value::String(file_name.to_string()),
        );
        base.insert("artworkMime".to_string(), Value::String(mime.to_string()));
        base.insert("hasArtwork".to_string(), Value::Bool(true));
        let mut tracks: Vec<Value> = bases.into_values().collect();
        crate::library::sort_tracks(&mut tracks);
        self.save_index_tracks(&tracks)?;
        Ok(true)
    }

    pub fn clear_metadata(&self, track_ids: &[String]) -> Result<Value, String> {
        let bases = self.base_tracks();
        let mut overrides = self.overrides_map();
        let mut changed = false;
        for id in track_ids {
            if bases.contains_key(id) && overrides.remove(id).is_some() {
                changed = true;
            }
        }
        if changed {
            self.write_overrides(&overrides)?;
        }
        Ok(self.effective_tracks(track_ids, &bases, &overrides))
    }

    pub fn set_lyrics_offset(
        &self,
        track_ids: &[String],
        ms: Option<i64>,
    ) -> Result<Value, String> {
        let bases = self.base_tracks();
        let mut overrides = self.overrides_map();
        let mut changed = false;
        for id in track_ids {
            if !bases.contains_key(id) {
                continue;
            }
            let mut current = overrides
                .get(id)
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            match ms {
                Some(value) => {
                    current.insert("lyricsOffset".to_string(), json!(value));
                }
                None => {
                    current.remove("lyricsOffset");
                }
            }
            if current.is_empty() {
                overrides.remove(id);
            } else {
                overrides.insert(id.clone(), Value::Object(current));
            }
            changed = true;
        }
        if changed {
            self.write_overrides(&overrides)?;
        }
        Ok(self.effective_tracks(track_ids, &bases, &overrides))
    }

    /// Absolute path of a track's cached artwork file, if it exists.
    pub fn track_artwork_path(&self, track_id: &str) -> Option<String> {
        let overrides = self.overrides_map();
        let override_cover = overrides
            .get(track_id)
            .and_then(|value| value.get("coverFile"))
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty());
        if let Some(file) = override_cover {
            let path = self.dir.join("artwork").join(file);
            if path.is_file() {
                return Some(path.to_string_lossy().into_owned());
            }
        }
        let bases = self.base_tracks();
        let file = bases
            .get(track_id)
            .and_then(|value| value.get("artworkFile"))
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())?;
        let path = self.dir.join("artwork").join(file);
        path.is_file().then(|| path.to_string_lossy().into_owned())
    }

    /// Cached artist profile image path if one exists in the shared cache.
    pub fn artist_image_path(&self, name: &str) -> Option<String> {
        let key = name.trim().to_lowercase();
        if key.is_empty() {
            return None;
        }
        let base = sha1_hex(&format!("artist:{key}"));
        for ext in ["jpg", "jpeg", "png", "webp"] {
            let path = self.artwork_dir().join(format!("{base}.{ext}"));
            if path.is_file() {
                return Some(path.to_string_lossy().into_owned());
            }
        }
        None
    }

    pub fn set_pinned(&self, pinned: &Value) -> Result<Value, String> {
        if !pinned.is_array() {
            return Err("Pinned items must be a JSON array".to_string());
        }
        self.set_root_field("pinned", pinned.clone())?;
        Ok(pinned.clone())
    }

    pub fn playlists(&self) -> Value {
        self.load_root()
            .get("playlists")
            .cloned()
            .unwrap_or_else(|| json!([]))
    }

    pub fn set_playlists(&self, playlists: &Value) -> Result<Value, String> {
        if !playlists.is_array() {
            return Err("Playlists must be a JSON array".to_string());
        }
        self.set_root_field("playlists", playlists.clone())?;
        Ok(playlists.clone())
    }

    pub fn artist_bios(&self) -> Value {
        self.load_root()
            .get("artistBio")
            .cloned()
            .unwrap_or_else(|| json!({}))
    }

    pub fn artist_bio(&self, name: &str) -> String {
        self.load_root()
            .get("artistBio")
            .and_then(|bios| bios.get(name))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    }

    pub fn set_artist_bio(&self, name: &str, text: &str) -> Result<String, String> {
        let mut root = self.load_root();
        let Some(obj) = root.as_object_mut() else {
            return Err("Stored state is invalid".to_string());
        };
        let entry = obj
            .entry("artistBio".to_string())
            .or_insert_with(|| json!({}));
        if !entry.is_object() {
            *entry = json!({});
        }
        let Some(bios) = entry.as_object_mut() else {
            return Err("Artist bio storage is invalid".to_string());
        };
        let trimmed = text.trim();
        let saved = if trimmed.is_empty() {
            bios.remove(name);
            String::new()
        } else {
            bios.insert(name.to_string(), Value::String(trimmed.to_string()));
            trimmed.to_string()
        };
        self.write_root(&root)?;
        Ok(saved)
    }

    fn default_settings() -> Value {
        serde_json::from_str(&lagu_core::settings::default_settings_json())
            .unwrap_or_else(|_| Value::Object(Map::new()))
    }

    fn default_root() -> Value {
        json!({
            "folders": [],
            "settings": Self::default_settings(),
            "queue": { "order": [], "index": -1 },
            "hidden": [],
            "pinned": [],
            "artistBio": {},
            "playlists": []
        })
    }

    fn normalize_settings(raw: &Value) -> Value {
        let defaults = Self::default_settings();
        let Some(default_map) = defaults.as_object() else {
            return defaults;
        };
        let mut out = default_map.clone();
        let Some(raw_map) = raw.as_object() else {
            return Value::Object(out);
        };

        for (key, value) in raw_map {
            if key == "keybindings" {
                continue;
            }
            if let Some(default_value) = default_map.get(key) {
                if same_kind(default_value, value) {
                    out.insert(key.clone(), value.clone());
                }
            }
        }

        let mut keys = out
            .get("keybindings")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        if let Some(saved_keys) = raw_map.get("keybindings").and_then(Value::as_object) {
            for (id, key) in saved_keys {
                if key.is_string() {
                    keys.insert(id.clone(), key.clone());
                }
            }
        }
        out.insert("keybindings".to_string(), Value::Object(keys));
        Value::Object(out)
    }

    fn load_root(&self) -> Value {
        let path = self.state_path();
        let mut root = match read_json_safe(&path) {
            Some(Value::Object(map)) => Value::Object(map),
            _ => Self::default_root(),
        };
        let Some(obj) = root.as_object_mut() else {
            return Self::default_root();
        };

        let settings = Self::normalize_settings(obj.get("settings").unwrap_or(&Value::Null));
        obj.insert("settings".to_string(), settings);
        if !obj.get("queue").map(Value::is_object).unwrap_or(false) {
            obj.insert("queue".to_string(), json!({ "order": [], "index": -1 }));
        }
        for (key, fallback) in [
            ("folders", json!([])),
            ("hidden", json!([])),
            ("pinned", json!([])),
            ("artistBio", json!({})),
            ("playlists", json!([])),
        ] {
            obj.entry(key.to_string()).or_insert(fallback);
        }
        root
    }

    pub fn settings(&self) -> Value {
        self.load_root()
            .get("settings")
            .cloned()
            .unwrap_or_else(Self::default_settings)
    }

    pub fn update_settings(&self, patch: &Value) -> Result<Value, String> {
        let patch_map = patch
            .as_object()
            .ok_or_else(|| "Settings patch must be a JSON object".to_string())?;
        let mut root = self.load_root();
        let mut next = root
            .get("settings")
            .cloned()
            .unwrap_or_else(Self::default_settings);
        let defaults = Self::default_settings();
        let Some(default_map) = defaults.as_object() else {
            return Err("Default settings are unavailable".to_string());
        };
        let Some(next_map) = next.as_object_mut() else {
            return Err("Stored settings are invalid".to_string());
        };

        for (key, value) in patch_map {
            if key == "keybindings" {
                if let Some(incoming) = value.as_object() {
                    let mut keys = next_map
                        .get("keybindings")
                        .and_then(Value::as_object)
                        .cloned()
                        .unwrap_or_default();
                    for (id, key_value) in incoming {
                        if key_value.is_string() {
                            keys.insert(id.clone(), key_value.clone());
                        }
                    }
                    next_map.insert("keybindings".to_string(), Value::Object(keys));
                }
                continue;
            }
            if let Some(default_value) = default_map.get(key) {
                if same_kind(default_value, value) {
                    next_map.insert(key.clone(), value.clone());
                }
            }
        }

        if let Some(obj) = root.as_object_mut() {
            obj.insert("settings".to_string(), next.clone());
        }
        self.write_root(&root)?;
        Ok(next)
    }

    pub fn reset_settings(&self) -> Result<Value, String> {
        let mut root = self.load_root();
        let defaults = Self::default_settings();
        if let Some(obj) = root.as_object_mut() {
            obj.insert("settings".to_string(), defaults.clone());
        }
        self.write_root(&root)?;
        Ok(defaults)
    }

    pub fn queue(&self) -> Value {
        self.load_root()
            .get("queue")
            .cloned()
            .unwrap_or_else(|| json!({ "order": [], "index": -1 }))
    }

    pub fn save_queue(&self, queue: &Value) -> Result<(), String> {
        if !queue.is_object() {
            return Err("Queue state must be a JSON object".to_string());
        }
        let mut root = self.load_root();
        if let Some(obj) = root.as_object_mut() {
            obj.insert("queue".to_string(), queue.clone());
        }
        self.write_root(&root)
    }

    fn write_root(&self, root: &Value) -> Result<(), String> {
        let text = serde_json::to_string_pretty(root).map_err(|err| err.to_string())?;
        write_atomic(&self.state_path(), &text)
    }
}

pub(crate) fn sha1_hex(text: &str) -> String {
    let digest = Sha1::digest(text.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn parse_embedded_text(text: &str) -> Option<Value> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut value: Value =
        serde_json::from_str(&lagu_core::lyrics::parse_lrc_json(trimmed)).ok()?;
    let has_lines = value
        .get("lines")
        .and_then(Value::as_array)
        .map(|lines| !lines.is_empty())
        .unwrap_or(false);
    let has_plain = value
        .get("plain")
        .and_then(Value::as_str)
        .map(|plain| !plain.trim().is_empty())
        .unwrap_or(false);
    if !has_lines && !has_plain {
        return None;
    }
    if let Some(obj) = value.as_object_mut() {
        obj.insert("source".to_string(), Value::String("embedded".to_string()));
    }
    Some(value)
}

fn embedded_lyrics_from_file(path: &Path) -> Option<Value> {
    use lofty::file::TaggedFileExt;
    use lofty::tag::ItemKey;
    let tagged = lofty::read_from_path(path).ok()?;
    let mut texts: Vec<String> = Vec::new();
    for tag in tagged.tags() {
        for key in [ItemKey::Lyrics, ItemKey::UnsyncLyrics] {
            if let Some(text) = tag.get_string(key) {
                texts.push(text.to_string());
            }
            for text in tag.get_strings(key) {
                texts.push(text.to_string());
            }
        }
    }
    texts
        .into_iter()
        .find_map(|text| parse_embedded_text(&text))
}

fn set_text_field(current: &mut Map<String, Value>, patch: &Map<String, Value>, key: &str) {
    if let Some(value) = patch.get(key).and_then(Value::as_str) {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            current.remove(key);
        } else {
            current.insert(key.to_string(), Value::String(trimmed.to_string()));
        }
    }
}

fn apply_track_override(base: &Map<String, Value>, override_value: Option<&Value>) -> Value {
    let mut track = base.clone();
    if let Some(Value::Object(override_map)) = override_value {
        for key in [
            "title",
            "artist",
            "album",
            "albumArtist",
            "year",
            "trackNo",
            "genre",
            "lyricsOffset",
        ] {
            if let Some(value) = override_map.get(key) {
                track.insert(key.to_string(), value.clone());
            }
        }
        if let Some(cover) = override_map
            .get("coverFile")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
        {
            track.insert("artworkFile".to_string(), Value::String(cover.to_string()));
            if let Some(mime) = override_map.get("coverMime") {
                track.insert("artworkMime".to_string(), mime.clone());
            }
            track.insert("hasArtwork".to_string(), Value::Bool(true));
        }
    }
    Value::Object(track)
}

fn same_kind(a: &Value, b: &Value) -> bool {
    std::mem::discriminant(a) == std::mem::discriminant(b)
}

fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0)
}

fn read_json_safe(path: &Path) -> Option<Value> {
    let parse = |target: &Path| {
        fs::read_to_string(target)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
    };
    if let Some(value) = parse(path) {
        return Some(value);
    }
    if path.exists() {
        if let Ok(text) = fs::read_to_string(path) {
            if serde_json::from_str::<Value>(&text).is_err() {
                let aside = PathBuf::from(format!("{}.corrupt-{}", path.display(), now_millis()));
                let _ = fs::rename(path, aside);
            }
        }
    }
    parse(&PathBuf::from(format!("{}.bak", path.display())))
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let tmp = PathBuf::from(format!("{}.tmp", path.display()));
    fs::write(&tmp, text).map_err(|err| format!("Could not write {}: {err}", tmp.display()))?;
    if let Ok(file) = fs::OpenOptions::new().write(true).open(&tmp) {
        let _ = file.sync_all();
    }
    if path.exists() {
        let bak = PathBuf::from(format!("{}.bak", path.display()));
        let _ = fs::remove_file(&bak);
        let _ = fs::rename(path, &bak);
    }
    fs::rename(&tmp, path).map_err(|err| format!("Could not replace {}: {err}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_TEST_DIR: AtomicUsize = AtomicUsize::new(0);

    fn temp_store() -> (Store, PathBuf) {
        let id = NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("lagu-store-test-{}-{id}", now_millis()));
        fs::create_dir_all(dir.join("artwork")).unwrap();
        fs::create_dir_all(dir.join("lyrics")).unwrap();
        (Store { dir: dir.clone() }, dir)
    }

    fn write_index(store: &Store, locator: &str) {
        let index = json!({
            "tracks": [
                { "id": locator, "locator": locator, "title": "Base", "artist": "Artist", "album": "Album", "albumArtist": "Artist" },
                { "id": "hidden-track", "locator": "C:/hidden.mp3", "title": "Hidden", "artist": "B", "album": "X" }
            ]
        });
        fs::write(store.index_path(), serde_json::to_string(&index).unwrap()).unwrap();
    }

    #[test]
    fn library_state_merges_overrides_and_filters_hidden() {
        let (store, dir) = temp_store();
        write_index(&store, "C:/track.mp3");
        fs::write(
            store.overrides_path(),
            serde_json::to_string(&json!({
                "C:/track.mp3": { "title": "Edited", "year": 2001, "coverFile": "cover.jpg", "coverMime": "image/jpeg" }
            }))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            store.state_path(),
            serde_json::to_string(&json!({ "hidden": ["hidden-track"] })).unwrap(),
        )
        .unwrap();

        let state = store.library_state();
        let tracks = state["tracks"].as_array().unwrap();
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0]["title"], "Edited");
        assert_eq!(tracks[0]["year"], 2001);
        assert_eq!(tracks[0]["hasArtwork"], true);
        assert_eq!(state["hiddenCount"], 1);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn metadata_and_lyrics_round_trip() {
        let (store, dir) = temp_store();
        let locator = dir.join("song.mp3").to_string_lossy().into_owned();
        write_index(&store, &locator);
        let ids = vec![locator.clone()];

        let updated = store
            .update_metadata(
                &ids,
                &json!({ "title": " New ", "year": 1999, "trackNo": null, "genre": ["Rock"] }),
            )
            .unwrap();
        assert_eq!(updated[0]["title"], "New");
        assert_eq!(updated[0]["year"], 1999);
        assert_eq!(updated[0]["genre"][0], "Rock");

        let artist = store
            .update_metadata(&ids, &json!({ "artist": "Renamed" }))
            .unwrap();
        assert_eq!(artist[0]["artist"], "Renamed");
        assert_eq!(artist[0]["albumArtist"], "Renamed");

        let cleared = store.clear_metadata(&ids).unwrap();
        assert_eq!(cleared[0]["title"], "Base");
        let offset = store.set_lyrics_offset(&ids, Some(250)).unwrap();
        assert_eq!(offset[0]["lyricsOffset"], 250);

        let imported = store.imported_lyrics_path(&locator);
        fs::write(&imported, "[00:01.00]Hello\n").unwrap();
        let lyrics = store.lyrics(&locator);
        assert_eq!(lyrics["synced"], true);
        assert_eq!(lyrics["source"], "lrc-file");
        assert_eq!(lyrics["imported"], true);
        let cleared_lyrics = store.clear_lyrics(&locator);
        assert_eq!(cleared_lyrics["source"], "none");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn imported_lyrics_hidden_tracks_and_artist_cache_round_trip() {
        let (store, dir) = temp_store();
        let locator = dir.join("song.mp3").to_string_lossy().into_owned();
        write_index(&store, &locator);

        assert!(store.import_lyrics("missing", "[00:01.00]Nope").is_none());
        let imported = store
            .import_lyrics(&locator, "[00:02.00]Imported\n")
            .unwrap();
        assert_eq!(imported["synced"], true);
        assert_eq!(imported["source"], "lrc-file");
        assert_eq!(imported["imported"], true);
        let lyrics_cleared = store.clear_lyrics(&locator);
        assert_eq!(lyrics_cleared["source"], "none");

        let ids = vec![locator.clone(), "hidden-track".to_string()];
        assert_eq!(store.hide_tracks(&ids).unwrap(), true);
        let hidden_state = store.library_state();
        assert_eq!(hidden_state["tracks"].as_array().unwrap().len(), 0);
        assert_eq!(hidden_state["hiddenCount"], 2);
        assert_eq!(store.restore_hidden().unwrap(), true);
        assert_eq!(store.library_state()["tracks"].as_array().unwrap().len(), 2);

        let base = sha1_hex("artist:artist name");
        let artist_file = dir.join("artwork").join(format!("{base}.png"));
        fs::write(&artist_file, b"png").unwrap();
        assert_eq!(
            store.artist_image_path("  Artist Name "),
            Some(artist_file.to_string_lossy().into_owned())
        );
        assert_eq!(store.artist_image_path(""), None);
        assert_eq!(store.artist_image_path("Other"), None);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn removes_and_upserts_base_index_tracks() {
        let (store, dir) = temp_store();
        let locator = dir.join("song.mp3").to_string_lossy().into_owned();
        write_index(&store, &locator);
        let track = store.base_tracks().get(&locator).cloned().unwrap();
        assert!(store
            .remove_index_tracks(&[locator.clone(), "hidden-track".to_string()])
            .unwrap());
        assert!(store.effective_track(&locator).is_none());
        store.upsert_index_tracks(&[track]).unwrap();
        assert_eq!(store.effective_track(&locator).unwrap()["title"], "Base");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn parses_embedded_lrc_and_plain_lyrics() {
        let synced = parse_embedded_text("[00:01.00]Hello\n[00:03.50]World\n").unwrap();
        assert_eq!(synced["synced"], true);
        assert_eq!(synced["source"], "embedded");
        assert_eq!(synced["lines"].as_array().unwrap().len(), 2);
        let plain = parse_embedded_text("Line one\nLine two").unwrap();
        assert_eq!(plain["synced"], false);
        assert_eq!(plain["source"], "embedded");
        assert_eq!(plain["plain"], "Line one\nLine two");
        assert!(parse_embedded_text("  ").is_none());
    }

    #[test]
    fn online_artwork_covers_and_lyrics_helpers_round_trip() {
        let (store, dir) = temp_store();
        let locator = dir.join("song.mp3").to_string_lossy().into_owned();
        write_index(&store, &locator);
        let ids = vec![locator.clone()];

        assert_eq!(store.effective_track(&locator).unwrap()["title"], "Base");
        store
            .set_base_track_artwork(&locator, "online-base.jpg", "image/jpeg")
            .unwrap();
        let base = store.effective_track(&locator).unwrap();
        assert_eq!(base["hasArtwork"], true);
        assert_eq!(base["artworkFile"], "online-base.jpg");

        store
            .save_online_covers(&ids, "online-cover.png", "image/png")
            .unwrap();
        let covered = store.effective_track(&locator).unwrap();
        assert_eq!(covered["artworkFile"], "online-cover.png");
        assert_eq!(covered["artworkMime"], "image/png");
        store.clear_online_covers(&ids).unwrap();
        let cleared = store.effective_track(&locator).unwrap();
        assert_eq!(cleared["artworkFile"], "online-base.jpg");

        let user_cover = store
            .save_track_cover(&ids, "C:/picked.jpg", b"user-cover", "jpg")
            .unwrap();
        let user_file = user_cover[0]["artworkFile"].as_str().unwrap().to_string();
        store.clear_online_covers(&ids).unwrap();
        assert_eq!(
            store.effective_track(&locator).unwrap()["artworkFile"],
            user_file.as_str()
        );

        store
            .write_online_lyrics(&locator, "[00:01.00]Online line\n")
            .unwrap();
        let lyrics = store.lyrics(&locator);
        assert_eq!(lyrics["source"], "online");
        assert_eq!(lyrics["synced"], true);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn artwork_cache_clear_keeps_track_and_playlist_covers() {
        let (store, dir) = temp_store();
        let locator = dir.join("song.mp3").to_string_lossy().into_owned();
        write_index(&store, &locator);
        let ids = vec![locator.clone()];

        let cover = store
            .save_track_cover(&ids, "C:/picked.jpg", b"cover", "jpg")
            .unwrap();
        let track_cover = cover[0]["artworkFile"].as_str().unwrap().to_string();
        assert_eq!(cover[0]["hasArtwork"], true);
        assert_eq!(
            store.track_artwork_path(&locator).is_some(),
            true,
            "saved track cover should resolve"
        );

        let playlist_cover = store
            .save_playlist_cover("playlist-1", b"playlist", "png")
            .unwrap();
        assert_eq!(playlist_cover.ends_with(".png"), true);
        store
            .set_playlists(&json!([{ "id": "playlist-1", "name": "Mix", "trackIds": [], "createdAt": 1, "cover": playlist_cover }]))
            .unwrap();
        assert!(store.playlist_cover_path(&playlist_cover).is_some());
        assert!(store.playlist_cover_path("../outside.png").is_none());

        let old_cache = dir.join("artwork").join("old-cache.jpg");
        fs::write(&old_cache, b"old").unwrap();
        let referenced = store.referenced_artwork_files();
        assert!(referenced.contains(&track_cover));
        assert!(referenced.contains(&playlist_cover));

        assert_eq!(store.clear_artwork_cache(), 1);
        assert!(dir.join("artwork").join(&track_cover).is_file());
        assert!(dir.join("artwork").join(&playlist_cover).is_file());
        assert!(!old_cache.exists());
        let _ = fs::remove_dir_all(dir);
    }
}

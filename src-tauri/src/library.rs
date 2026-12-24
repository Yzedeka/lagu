use crate::store::sha1_hex;
use crate::AppState;
use lofty::file::TaggedFileExt;
use lofty::prelude::{Accessor, AudioFile};
use lofty::tag::ItemKey;
use serde_json::{json, Map, Value};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering as AtomicOrdering;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};

pub(crate) const SUPPORTED_EXTENSIONS: &[&str] = &[
    "mp3", "m4a", "m4b", "aac", "flac", "ogg", "oga", "opus", "wav", "weba", "mp4", "m4v", "mov",
    "webm", "3gp", "3g2",
];

const KNOWN_UNSUPPORTED_EXTENSIONS: &[&str] = &[
    "wma", "ape", "aiff", "aif", "dsf", "dff", "mpc", "wv", "tta", "mka", "caf", "ra", "ram",
    "mid", "midi",
];

const BATCH_SIZE: usize = 25;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(120);

struct ScanFlag<'a>(&'a std::sync::atomic::AtomicBool);

impl Drop for ScanFlag<'_> {
    fn drop(&mut self) {
        self.0.store(false, AtomicOrdering::SeqCst);
    }
}

/// Start a library scan on a background thread. Concurrent requests wait on
/// the scan lock so only one scan walks the filesystem at a time.
pub fn start_scan(app: AppHandle, folder_id: Option<String>, incremental: bool) {
    std::thread::spawn(move || {
        run_scan(app, folder_id, incremental);
    });
}

fn run_scan(app: AppHandle, folder_id: Option<String>, incremental: bool) {
    let state = app.state::<AppState>();
    let _scan_guard = state
        .scan_lock
        .lock()
        .unwrap_or_else(|err| err.into_inner());

    let (folders, mut base_map, artwork_dir) = {
        let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
        (store.folders(), store.base_tracks(), store.artwork_dir())
    };

    let targets: Vec<(String, String)> = folders
        .iter()
        .filter_map(|folder| {
            let id = folder.get("id").and_then(Value::as_str)?.to_string();
            let path = folder.get("path").and_then(Value::as_str)?.to_string();
            match folder_id.as_deref() {
                Some(wanted) if wanted != id => None,
                _ => Some((id, path)),
            }
        })
        .collect();
    if targets.is_empty() {
        return;
    }

    state.scanning.store(true, AtomicOrdering::SeqCst);
    let _flag_guard = ScanFlag(&state.scanning);

    let mut unsupported: Vec<Value> = Vec::new();
    let mut errors: Vec<Value> = Vec::new();
    let mut scanned = 0usize;
    let mut discovered = 0usize;
    let mut buffer: Vec<Value> = Vec::new();
    let mut last_emit = Instant::now();
    let mut dir_art_cache: HashMap<PathBuf, Option<PathBuf>> = HashMap::new();

    emit_progress(
        &app,
        true,
        scanned,
        discovered,
        Some(&targets[0].1),
        Some(&targets[0].0),
    );

    for (target_id, folder_path) in &targets {
        let root = PathBuf::from(folder_path);
        if let Err(err) = fs::read_dir(&root) {
            errors.push(json!({
                "path": folder_path,
                "message": format!("Folder is not available: {err}")
            }));
            continue;
        }

        let previous: HashMap<String, Value> = base_map
            .iter()
            .filter(|(_, track)| track.get("folder").and_then(Value::as_str) == Some(folder_path))
            .map(|(id, track)| (id.clone(), track.clone()))
            .collect();

        let mut files: Vec<PathBuf> = Vec::new();
        let mut found: HashSet<PathBuf> = HashSet::new();
        let mut folder_discovered = 0usize;
        let mut stack = vec![root.clone()];

        while let Some(dir) = stack.pop() {
            let entries = match fs::read_dir(&dir) {
                Ok(entries) => entries,
                Err(err) => {
                    errors.push(json!({
                        "path": dir.to_string_lossy(),
                        "message": err.to_string()
                    }));
                    continue;
                }
            };
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if name.starts_with('.') {
                    continue;
                }
                let full = entry.path();
                let file_type = match entry.file_type() {
                    Ok(file_type) => file_type,
                    Err(_) => continue,
                };
                if file_type.is_dir() {
                    stack.push(full);
                    continue;
                }
                if file_type.is_symlink() {
                    // Follow file symlinks but never recurse through directory links.
                    match fs::metadata(&full) {
                        Ok(meta) if meta.is_file() => {}
                        _ => continue,
                    }
                } else if !file_type.is_file() {
                    continue;
                }

                folder_discovered += 1;
                discovered = folder_discovered;
                emit_progress_throttled(
                    &app,
                    &mut last_emit,
                    true,
                    scanned,
                    discovered,
                    Some(&full.to_string_lossy()),
                    Some(target_id),
                );

                let ext = extension_of(&full);
                if SUPPORTED_EXTENSIONS.contains(&ext.as_str()) {
                    found.insert(full.clone());
                    files.push(full);
                } else if KNOWN_UNSUPPORTED_EXTENSIONS.contains(&ext.as_str()) {
                    unsupported.push(json!({
                        "path": full.to_string_lossy(),
                        "extension": ext
                    }));
                }
            }
        }

        let mut new_tracks: HashMap<String, Value> = HashMap::new();
        for file in &files {
            let file_key = file.to_string_lossy().into_owned();
            let reused = if incremental {
                previous
                    .get(&file_key)
                    .filter(|track| is_unchanged(track, file, &artwork_dir))
                    .cloned()
            } else {
                None
            };
            let track = match reused {
                Some(track) => Ok(track),
                None => read_track(
                    file,
                    Path::new(folder_path),
                    &artwork_dir,
                    &mut dir_art_cache,
                ),
            };
            match track {
                Ok(track) => {
                    let id = track
                        .get("id")
                        .and_then(Value::as_str)
                        .unwrap_or(&file_key)
                        .to_string();
                    new_tracks.insert(id, track.clone());
                    buffer.push(track);
                    if buffer.len() >= BATCH_SIZE {
                        emit_batch(&app, &mut buffer);
                    }
                }
                Err(message) => {
                    errors.push(json!({ "path": file_key, "message": message }));
                }
            }
            scanned += 1;
            emit_progress_throttled(
                &app,
                &mut last_emit,
                true,
                scanned,
                discovered,
                Some(&file_key),
                Some(target_id),
            );
        }

        // Keep previously indexed tracks whose files still exist but were not
        // reachable during this walk (for example an unreadable subfolder).
        for (id, track) in previous {
            let Some(locator) = track.get("locator").and_then(Value::as_str) else {
                continue;
            };
            let locator_path = PathBuf::from(locator);
            if !found.contains(&locator_path) && locator_path.exists() {
                new_tracks.entry(id).or_insert(track);
            }
        }

        let still_exists = {
            let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
            store
                .folders()
                .iter()
                .any(|folder| folder.get("id").and_then(Value::as_str) == Some(target_id.as_str()))
        };
        if still_exists {
            base_map.retain(|_, track| {
                track.get("folder").and_then(Value::as_str) != Some(folder_path.as_str())
            });
            base_map.extend(new_tracks);
        }
    }

    emit_batch(&app, &mut buffer);

    let mut tracks: Vec<Value> = base_map.into_values().collect();
    tracks.sort_by(compare_tracks);

    let total = {
        let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
        if let Err(err) = store.save_index_tracks(&tracks) {
            errors.push(json!({ "path": store.data_folder(), "message": err }));
        }
        store
            .library_state()
            .get("tracks")
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or(0)
    };

    state.scanning.store(false, AtomicOrdering::SeqCst);
    emit_progress_no_current(&app, false, scanned, discovered, None);
    let _ = app.emit(
        "library:done",
        json!({
            "total": total,
            "unsupported": unsupported,
            "errors": errors
        }),
    );
    crate::online::enqueue_after_scan(&app);
}

fn emit_progress(
    app: &AppHandle,
    scanning: bool,
    scanned: usize,
    total: usize,
    current: Option<&str>,
    folder_id: Option<&str>,
) {
    let mut payload = Map::new();
    payload.insert("scanning".to_string(), Value::Bool(scanning));
    payload.insert("scanned".to_string(), json!(scanned));
    payload.insert("total".to_string(), json!(total));
    if let Some(current) = current {
        payload.insert("current".to_string(), Value::String(current.to_string()));
    }
    if let Some(folder_id) = folder_id {
        payload.insert("folderId".to_string(), Value::String(folder_id.to_string()));
    }
    let _ = app.emit("library:progress", Value::Object(payload));
}

fn emit_progress_throttled(
    app: &AppHandle,
    last_emit: &mut Instant,
    scanning: bool,
    scanned: usize,
    total: usize,
    current: Option<&str>,
    folder_id: Option<&str>,
) {
    if last_emit.elapsed() < PROGRESS_INTERVAL {
        return;
    }
    *last_emit = Instant::now();
    emit_progress(app, scanning, scanned, total, current, folder_id);
}

fn emit_progress_no_current(
    app: &AppHandle,
    scanning: bool,
    scanned: usize,
    total: usize,
    folder_id: Option<&str>,
) {
    emit_progress(app, scanning, scanned, total, None, folder_id);
}

fn emit_batch(app: &AppHandle, buffer: &mut Vec<Value>) {
    if buffer.is_empty() {
        return;
    }
    let tracks = std::mem::take(buffer);
    let _ = app.emit(
        "library:batch",
        json!({ "tracks": tracks, "unsupported": [] }),
    );
}

pub(crate) fn extension_of(path: &Path) -> String {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
        .unwrap_or_default()
}

fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0)
}

fn system_time_millis(time: Result<SystemTime, std::io::Error>) -> Option<u128> {
    time.ok()
        .and_then(|value| value.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis())
}

fn clean(value: &str) -> String {
    value.replace('\0', "").trim().to_string()
}

fn mime_to_ext(mime: &str) -> &'static str {
    let lower = mime.to_ascii_lowercase();
    if lower.contains("png") {
        "png"
    } else if lower.contains("gif") {
        "gif"
    } else if lower.contains("webp") {
        "webp"
    } else if lower.contains("bmp") {
        "bmp"
    } else {
        "jpg"
    }
}

fn cache_artwork_file(
    artwork_dir: &Path,
    source_key: &str,
    data: &[u8],
    ext: &str,
) -> Option<String> {
    let file_name = format!("{}.{}", sha1_hex(source_key), ext);
    let dest = artwork_dir.join(&file_name);
    if dest.is_file() {
        return Some(file_name);
    }
    fs::create_dir_all(artwork_dir).ok()?;
    fs::write(&dest, data).ok()?;
    Some(file_name)
}

fn is_unchanged(track: &Value, file_path: &Path, artwork_dir: &Path) -> bool {
    let (Some(mtime), Some(size)) = (
        track.get("fileMtime").and_then(Value::as_f64),
        track.get("fileSize").and_then(Value::as_u64),
    ) else {
        return false;
    };
    let Ok(meta) = fs::metadata(file_path) else {
        return false;
    };
    let current_mtime = system_time_millis(meta.modified()).unwrap_or(0) as f64;
    // Electron stores fractional milliseconds while std reports whole
    // milliseconds, so compare within one millisecond.
    if (current_mtime - mtime).abs() > 1.0 || meta.len() != size {
        return false;
    }
    match track.get("artworkFile").and_then(Value::as_str) {
        Some(file) if !file.is_empty() => artwork_dir.join(file).is_file(),
        _ => true,
    }
}

pub(crate) fn read_track(
    file_path: &Path,
    folder: &Path,
    artwork_dir: &Path,
    dir_art_cache: &mut HashMap<PathBuf, Option<PathBuf>>,
) -> Result<Value, String> {
    let meta = fs::metadata(file_path).map_err(|err| err.to_string())?;
    let locator = file_path.to_string_lossy().into_owned();
    let stem = file_path
        .file_stem()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|| locator.clone());
    let dir = file_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| folder.to_path_buf());

    let mut track = Map::new();
    track.insert("id".to_string(), Value::String(locator.clone()));
    track.insert("locator".to_string(), Value::String(locator.clone()));
    track.insert("title".to_string(), Value::String(stem.clone()));
    track.insert(
        "artist".to_string(),
        Value::String("Unknown Artist".to_string()),
    );
    track.insert(
        "album".to_string(),
        Value::String("Unknown Album".to_string()),
    );
    track.insert("albumArtist".to_string(), Value::String(String::new()));
    track.insert("genre".to_string(), json!([]));
    track.insert("hasArtwork".to_string(), Value::Bool(false));
    track.insert(
        "folder".to_string(),
        Value::String(folder.to_string_lossy().into_owned()),
    );
    let mtime = system_time_millis(meta.modified()).unwrap_or_else(now_millis);
    let added_at = system_time_millis(meta.created()).unwrap_or(mtime);
    track.insert("addedAt".to_string(), json!(added_at));
    track.insert("fileMtime".to_string(), json!(mtime));
    track.insert("fileSize".to_string(), json!(meta.len()));

    if let Ok(tagged) = lofty::read_from_path(file_path) {
        if let Some(tag) = tagged.primary_tag().or_else(|| tagged.first_tag()) {
            let title = tag.title().map(|value| clean(&value)).unwrap_or_default();
            if !title.is_empty() {
                track.insert("title".to_string(), Value::String(title));
            }

            let album_artist = tag
                .get_string(ItemKey::AlbumArtist)
                .map(clean)
                .unwrap_or_default();
            let artist = tag
                .artist()
                .map(|value| clean(&value))
                .filter(|value| !value.is_empty())
                .or_else(|| (!album_artist.is_empty()).then(|| album_artist.clone()))
                .unwrap_or_else(|| "Unknown Artist".to_string());
            track.insert("artist".to_string(), Value::String(artist));
            if !album_artist.is_empty() {
                track.insert("albumArtist".to_string(), Value::String(album_artist));
            }

            let album = tag.album().map(|value| clean(&value)).unwrap_or_default();
            if !album.is_empty() {
                track.insert("album".to_string(), Value::String(album));
            }
            if let Some(track_no) = tag.track() {
                track.insert("trackNo".to_string(), json!(track_no));
            }
            if let Some(disc_no) = tag.disk() {
                track.insert("discNo".to_string(), json!(disc_no));
            }
            let year = tag
                .date()
                .map(|date| date.year as i64)
                .filter(|year| *year > 0)
                .or_else(|| {
                    tag.get_string(ItemKey::Year)
                        .and_then(|value| value.get(..4))
                        .and_then(|value| value.parse::<i64>().ok())
                        .filter(|year| *year > 0)
                });
            if let Some(year) = year {
                track.insert("year".to_string(), json!(year));
            }

            let mut genre: Vec<String> = tag
                .get_strings(ItemKey::Genre)
                .map(clean)
                .filter(|value| !value.is_empty())
                .collect();
            if genre.is_empty() {
                if let Some(value) = tag.genre() {
                    let value = clean(&value);
                    if !value.is_empty() {
                        genre.push(value);
                    }
                }
            }
            if !genre.is_empty() {
                track.insert("genre".to_string(), json!(genre));
            }

            if let Some(picture) = tag.pictures().iter().find(|pic| !pic.data().is_empty()) {
                let mime = picture
                    .mime_type()
                    .map(|mime| mime.as_str().to_string())
                    .unwrap_or_else(|| "image/jpeg".to_string());
                let ext = mime_to_ext(&mime);
                if let Some(file_name) =
                    cache_artwork_file(artwork_dir, &locator, picture.data(), ext)
                {
                    track.insert("artworkFile".to_string(), Value::String(file_name));
                    track.insert("artworkMime".to_string(), Value::String(mime));
                    track.insert("hasArtwork".to_string(), Value::Bool(true));
                }
            }
        }

        let duration = tagged.properties().duration();
        if !duration.is_zero() {
            track.insert("duration".to_string(), json!(duration.as_secs_f64()));
        }
    }

    let inferred: Value = serde_json::from_str(&lagu_core::metadata::filename_infer_json(&stem))
        .unwrap_or(Value::Null);
    let inferred_title = inferred.get("title").and_then(Value::as_str);
    if track.get("title").and_then(Value::as_str) == Some(stem.as_str()) {
        if let Some(title) = inferred_title.filter(|title| *title != stem) {
            track.insert("title".to_string(), Value::String(title.to_string()));
        }
    }
    if track.get("artist").and_then(Value::as_str) == Some("Unknown Artist") {
        if let Some(artist) = inferred
            .get("artist")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
        {
            track.insert("artist".to_string(), Value::String(artist.to_string()));
        }
    }
    if !track.contains_key("trackNo") {
        if let Some(track_no) = inferred.get("trackNo").and_then(Value::as_i64) {
            track.insert("trackNo".to_string(), json!(track_no));
        }
    }

    let album_artist = track
        .get("albumArtist")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let artist = track
        .get("artist")
        .and_then(Value::as_str)
        .unwrap_or("Unknown Artist")
        .to_string();
    if album_artist.is_empty() {
        track.insert("albumArtist".to_string(), Value::String(artist));
    }

    if track.get("album").and_then(Value::as_str) == Some("Unknown Album") {
        if dir != folder {
            if let Some(name) = dir
                .file_name()
                .map(|value| value.to_string_lossy().into_owned())
            {
                if !name.is_empty() {
                    track.insert("album".to_string(), Value::String(name));
                }
            }
        }
    }

    if !track
        .get("hasArtwork")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        if let Some(art_path) = find_cover_image(&dir, folder, dir_art_cache) {
            if let Ok(data) = fs::read(&art_path) {
                let ext = extension_of(&art_path);
                let ext = if ext.is_empty() {
                    "jpg".to_string()
                } else {
                    ext
                };
                let art_key = art_path.to_string_lossy().into_owned();
                if let Some(file_name) = cache_artwork_file(artwork_dir, &art_key, &data, &ext) {
                    let mime =
                        format!("image/{}", if ext == "jpg" { "jpeg" } else { ext.as_str() });
                    track.insert("artworkFile".to_string(), Value::String(file_name));
                    track.insert("artworkMime".to_string(), Value::String(mime));
                    track.insert("hasArtwork".to_string(), Value::Bool(true));
                }
            }
        }
    }

    Ok(Value::Object(track))
}

fn find_cover_image(
    start_dir: &Path,
    stop_dir: &Path,
    cache: &mut HashMap<PathBuf, Option<PathBuf>>,
) -> Option<PathBuf> {
    let mut current = start_dir.to_path_buf();
    for _ in 0..4 {
        let hit = cover_in_dir(&current, cache);
        if hit.is_some() {
            return hit;
        }
        if current == stop_dir {
            break;
        }
        let parent = current.parent()?.to_path_buf();
        if parent == current {
            break;
        }
        current = parent;
    }
    None
}

fn cover_in_dir(dir: &Path, cache: &mut HashMap<PathBuf, Option<PathBuf>>) -> Option<PathBuf> {
    if let Some(cached) = cache.get(dir) {
        return cached.clone();
    }
    let mut names: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            if entry
                .file_type()
                .map(|kind| kind.is_file())
                .unwrap_or(false)
            {
                names.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
    }
    let preferred = dir
        .file_name()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_default();
    let input = json!({ "names": names, "preferredStem": preferred }).to_string();
    let picked = serde_json::from_str::<Value>(&lagu_core::metadata::pick_folder_art_json(&input))
        .ok()
        .and_then(|value| value.as_str().map(ToOwned::to_owned));
    let result = picked.map(|name| dir.join(name));
    cache.insert(dir.to_path_buf(), result.clone());
    result
}

pub(crate) fn sort_tracks(tracks: &mut [Value]) {
    tracks.sort_by(compare_tracks);
}

fn compare_tracks(a: &Value, b: &Value) -> Ordering {
    let text = |track: &Value, key: &str| {
        track
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_lowercase()
    };
    let number = |track: &Value, key: &str| track.get(key).and_then(Value::as_i64).unwrap_or(0);
    text(a, "artist")
        .cmp(&text(b, "artist"))
        .then_with(|| text(a, "album").cmp(&text(b, "album")))
        .then_with(|| number(a, "discNo").cmp(&number(b, "discNo")))
        .then_with(|| number(a, "trackNo").cmp(&number(b, "trackNo")))
        .then_with(|| text(a, "title").cmp(&text(b, "title")))
        .then_with(|| text(a, "locator").cmp(&text(b, "locator")))
}

/// Register loose files (for example opened from the OS) and return their
/// effective track records.
pub(crate) fn open_files(app: &AppHandle, paths: Vec<String>) -> Vec<Value> {
    let mut opened: Vec<String> = Vec::new();
    for raw in paths {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let raw_path = PathBuf::from(trimmed);
        if !SUPPORTED_EXTENSIONS.contains(&extension_of(&raw_path).as_str()) {
            continue;
        }
        let absolute = std::path::absolute(&raw_path).unwrap_or(raw_path);
        let Some(parent) = absolute.parent().map(Path::to_path_buf) else {
            continue;
        };
        let exists = fs::metadata(&absolute)
            .map(|meta| meta.is_file())
            .unwrap_or(false);
        if !exists {
            continue;
        }
        let artwork_dir = {
            let state = app.state::<AppState>();
            let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
            store.artwork_dir()
        };
        let mut cache = HashMap::new();
        let track = match read_track(&absolute, &parent, &artwork_dir, &mut cache) {
            Ok(track) => track,
            Err(_) => continue,
        };
        let locator = absolute.to_string_lossy().into_owned();
        let saved = {
            let state = app.state::<AppState>();
            let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
            store.upsert_index_tracks(&[track])
        };
        if saved.is_ok() {
            let _ = app.asset_protocol_scope().allow_file(&absolute);
            crate::online::enqueue_after_change(app, &locator);
            opened.push(locator);
        }
    }
    if !opened.is_empty() {
        let _ = app.emit("library:refresh", Value::Null);
    }
    let state = app.state::<AppState>();
    let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
    opened
        .iter()
        .filter_map(|id| store.effective_track(id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filename_inference_and_folder_art_helpers_are_reused() {
        let inferred: Value = serde_json::from_str(&lagu_core::metadata::filename_infer_json(
            "01 - Artist - Title",
        ))
        .unwrap();
        assert_eq!(inferred["artist"], "Artist");
        assert_eq!(inferred["title"], "Title");
        assert_eq!(inferred["trackNo"], 1);
    }

    #[test]
    fn extension_matching_is_case_insensitive() {
        assert_eq!(extension_of(Path::new("Song.FLAC")), "flac");
        assert!(SUPPORTED_EXTENSIONS.contains(&extension_of(Path::new("x.MP3")).as_str()));
        assert!(KNOWN_UNSUPPORTED_EXTENSIONS.contains(&"wma"));
    }

    #[test]
    fn read_track_falls_back_to_filename_and_folder_art() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "lagu-scan-test-{}-{}",
            now_millis(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let album_dir = root.join("Album");
        let artwork_dir = root.join("artwork");
        fs::create_dir_all(&album_dir).unwrap();
        fs::create_dir_all(&artwork_dir).unwrap();
        let file = album_dir.join("01 - Artist - Song.mp3");
        fs::write(&file, b"not really audio").unwrap();
        fs::write(album_dir.join("cover.jpg"), b"image-bytes").unwrap();

        let mut cache = HashMap::new();
        let track = read_track(&file, &root, &artwork_dir, &mut cache).unwrap();
        assert_eq!(track["title"], "Song");
        assert_eq!(track["artist"], "Artist");
        assert_eq!(track["albumArtist"], "Artist");
        assert_eq!(track["trackNo"], 1);
        assert_eq!(track["album"], "Album");
        assert_eq!(track["hasArtwork"], true);
        assert_eq!(track["artworkMime"], "image/jpeg");
        let artwork_file = track["artworkFile"].as_str().unwrap();
        assert!(artwork_dir.join(artwork_file).is_file());
        assert_eq!(track["fileSize"], fs::metadata(&file).unwrap().len());
        assert!(track["fileMtime"].is_number());
        assert!(track["addedAt"].is_number());
        assert_eq!(track["folder"], root.to_string_lossy().as_ref());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn track_sort_matches_canonical_order() {
        let a = json!({ "artist": "B", "album": "A", "title": "One", "locator": "2" });
        let b = json!({ "artist": "a", "album": "Z", "title": "Two", "locator": "1" });
        assert_eq!(compare_tracks(&b, &a), Ordering::Less);
    }
}

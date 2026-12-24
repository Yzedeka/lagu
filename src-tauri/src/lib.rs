mod library;
mod online;
mod store;
mod updater;
mod watcher;

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use store::Store;
use tauri::{Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

pub(crate) struct AppState {
    pub(crate) store: Mutex<Store>,
    pub(crate) scan_lock: Mutex<()>,
    pub(crate) scanning: AtomicBool,
    pub(crate) online: Mutex<online::OnlineQueues>,
    pub(crate) watchers: Mutex<watcher::Watchers>,
    pub(crate) pending_open_files: Mutex<Vec<String>>,
    pub(crate) open_files_ready: AtomicBool,
    pub(crate) updater: Mutex<updater::UpdaterState>,
}

fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0)
}

/// Audio paths from command line arguments (skipping the executable itself).
fn audio_args_from(args: &[String], cwd: Option<&Path>) -> Vec<String> {
    args.iter()
        .skip(1)
        .filter(|arg| !arg.starts_with('-'))
        .filter_map(|arg| {
            let candidate = PathBuf::from(arg);
            let ext = library::extension_of(&candidate);
            if !library::SUPPORTED_EXTENSIONS.contains(&ext.as_str()) {
                return None;
            }
            let resolved = if candidate.is_absolute() {
                candidate
            } else if let Some(cwd) = cwd {
                cwd.join(candidate)
            } else {
                candidate
            };
            Some(resolved.to_string_lossy().into_owned())
        })
        .collect()
}

/// Hand audio files from the OS or a second instance to the main window.
fn submit_open_files(app: &tauri::AppHandle, paths: Vec<String>) {
    if paths.is_empty() {
        return;
    }
    let state = app.state::<AppState>();
    if state.open_files_ready.load(Ordering::Relaxed) {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
        }
        let _ = app.emit("library:open-files", paths);
    } else {
        let mut pending = state
            .pending_open_files
            .lock()
            .unwrap_or_else(|err| err.into_inner());
        for path in paths {
            if !pending.contains(&path) {
                pending.push(path);
            }
        }
    }
}

#[tauri::command]
fn update_status(app: tauri::AppHandle) -> Value {
    updater::current_status(&app)
}

#[tauri::command]
async fn update_install(app: tauri::AppHandle) -> Result<(), String> {
    updater::install(&app).await
}

#[tauri::command]
fn app_take_open_files(app: tauri::AppHandle) -> Vec<String> {
    let state = app.state::<AppState>();
    state.open_files_ready.store(true, Ordering::Relaxed);
    let mut pending = state
        .pending_open_files
        .lock()
        .unwrap_or_else(|err| err.into_inner());
    std::mem::take(&mut *pending)
}

#[tauri::command]
fn settings_get(state: State<'_, AppState>) -> Result<Value, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    Ok(store.settings())
}

#[tauri::command]
fn settings_set(state: State<'_, AppState>, patch: Value) -> Result<Value, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    store.update_settings(&patch)
}

#[tauri::command]
fn settings_reset(state: State<'_, AppState>) -> Result<Value, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    store.reset_settings()
}

#[tauri::command]
fn queue_get(state: State<'_, AppState>) -> Result<Value, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    Ok(store.queue())
}

#[tauri::command]
fn queue_save(state: State<'_, AppState>, queue: Value) -> Result<bool, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    store.save_queue(&queue)?;
    Ok(true)
}

#[tauri::command]
fn library_state(state: State<'_, AppState>) -> Result<Value, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    let mut library = store.library_state();
    if let Some(obj) = library.as_object_mut() {
        obj.insert(
            "scanning".to_string(),
            Value::Bool(state.scanning.load(Ordering::Relaxed)),
        );
    }
    Ok(library)
}

#[tauri::command]
async fn library_pick_folder(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let picked = app.dialog().file().blocking_pick_folder();
    let Some(file_path) = picked else {
        return Ok(None);
    };
    let path: PathBuf = file_path
        .simplified()
        .into_path()
        .map_err(|err| err.to_string())?;
    Ok(Some(path.to_string_lossy().into_owned()))
}

#[tauri::command]
async fn library_add_folder(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<Option<Value>, String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let absolute = std::path::absolute(trimmed).map_err(|err| err.to_string())?;
    match std::fs::metadata(&absolute) {
        Ok(meta) if meta.is_dir() => {}
        _ => return Ok(None),
    }
    let path_string = absolute.to_string_lossy().into_owned();
    let (folder, is_new) =
        {
            let store = state
                .store
                .lock()
                .map_err(|_| "Settings store lock failed".to_string())?;
            if let Some(existing) = store.folders().into_iter().find(|folder| {
                folder.get("path").and_then(Value::as_str) == Some(path_string.as_str())
            }) {
                (existing, false)
            } else {
                let folder = json!({
                    "id": uuid::Uuid::new_v4().to_string(),
                    "path": path_string.clone(),
                    "addedAt": now_millis() as f64
                });
                store.add_folder(&folder)?;
                (folder, true)
            }
        };
    if is_new {
        let _ = app.asset_protocol_scope().allow_directory(&absolute, true);
        if let Some(id) = folder.get("id").and_then(Value::as_str) {
            watcher::watch_folder(&app, id, &path_string);
            library::start_scan(app.clone(), Some(id.to_string()), false);
        }
    }
    Ok(Some(folder))
}

#[tauri::command]
fn library_remove_folder(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<Value>, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    let (remaining, removed_path) = store.remove_folder(&id)?;
    if let Some(folder_path) = &removed_path {
        let mut tracks: Vec<Value> = store
            .base_tracks()
            .into_values()
            .filter(|track| {
                track.get("folder").and_then(Value::as_str) != Some(folder_path.as_str())
            })
            .collect();
        library::sort_tracks(&mut tracks);
        store.save_index_tracks(&tracks)?;
    }
    drop(store);
    watcher::unwatch_folder(&app, &id);
    if let Some(folder_path) = removed_path {
        let _ = app
            .asset_protocol_scope()
            .forbid_directory(folder_path, true);
    }
    Ok(remaining)
}

#[tauri::command]
fn library_rescan(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    folder_id: Option<String>,
) -> Result<bool, String> {
    let targets: Vec<(String, String)> = {
        let store = state
            .store
            .lock()
            .map_err(|_| "Settings store lock failed".to_string())?;
        store
            .folders()
            .into_iter()
            .filter_map(|folder| {
                let id = folder.get("id").and_then(Value::as_str)?.to_string();
                let path = folder.get("path").and_then(Value::as_str)?.to_string();
                match &folder_id {
                    Some(wanted) if wanted != &id => None,
                    _ => Some((id, path)),
                }
            })
            .collect()
    };
    if targets.is_empty() {
        return Ok(true);
    }
    for (id, path) in &targets {
        watcher::watch_folder(&app, id, path);
    }
    // Reuse unchanged tracks on rescans so cached artwork and existing
    // metadata stay intact while changed files are still re-read.
    library::start_scan(app, folder_id, true);
    Ok(true)
}

#[tauri::command]
fn pins_set(state: State<'_, AppState>, pinned: Value) -> Result<Value, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    store.set_pinned(&pinned)
}

#[tauri::command]
fn playlists_get(state: State<'_, AppState>) -> Result<Value, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    Ok(store.playlists())
}

#[tauri::command]
fn playlists_set(state: State<'_, AppState>, playlists: Value) -> Result<Value, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    store.set_playlists(&playlists)
}

#[tauri::command]
fn artist_bio_get(state: State<'_, AppState>, name: String) -> Result<String, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    Ok(store.artist_bio(&name))
}

#[tauri::command]
fn artist_bio_set(
    state: State<'_, AppState>,
    name: String,
    text: String,
) -> Result<String, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    store.set_artist_bio(&name, &text)
}

#[tauri::command]
fn artist_bios_all(state: State<'_, AppState>) -> Result<Value, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    Ok(store.artist_bios())
}

#[tauri::command]
fn track_lyrics(state: State<'_, AppState>, track_id: String) -> Result<Value, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    Ok(store.lyrics(&track_id))
}

#[tauri::command]
async fn track_auto_fetch_lyrics(
    app: tauri::AppHandle,
    track_id: String,
    force: bool,
) -> Result<(), String> {
    let handle = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        online::auto_fetch_lyrics(&handle, &track_id, force)
    })
    .await
    .map_err(|err| err.to_string())?;
    result
}

#[tauri::command]
async fn artwork_fetch(app: tauri::AppHandle, track_id: String) -> Result<Option<Value>, String> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        Ok::<Option<Value>, String>(online::fetch_artwork(&handle, &track_id))
    })
    .await
    .map_err(|err| err.to_string())?
}

#[tauri::command]
fn artwork_fetch_missing(app: tauri::AppHandle) -> usize {
    online::artwork_fetch_missing(&app)
}

#[tauri::command]
async fn artwork_artist_image(
    app: tauri::AppHandle,
    name: String,
) -> Result<Option<String>, String> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || online::artist_image(&handle, &name))
        .await
        .map_err(|err| err.to_string())
}

#[tauri::command]
async fn metadata_fetch_cover(
    app: tauri::AppHandle,
    track_ids: Vec<String>,
) -> Result<Value, String> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || online::fetch_cover_for(&handle, &track_ids))
        .await
        .map_err(|err| err.to_string())
}

#[tauri::command]
async fn metadata_discover(
    app: tauri::AppHandle,
    track_ids: Vec<String>,
    overwrite: bool,
) -> Result<Vec<Value>, String> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        online::discover_metadata(&handle, &track_ids, overwrite)
    })
    .await
    .map_err(|err| err.to_string())
}

#[tauri::command]
fn metadata_discover_missing(app: tauri::AppHandle) -> usize {
    online::metadata_discover_missing(&app)
}

#[tauri::command]
fn track_clear_lyrics(state: State<'_, AppState>, track_id: String) -> Result<Value, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    Ok(store.clear_lyrics(&track_id))
}

#[tauri::command]
async fn lyrics_import(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    track_id: String,
) -> Result<Option<Value>, String> {
    let picked = app
        .dialog()
        .file()
        .add_filter("Lyrics", &["lrc", "txt"])
        .add_filter("All files", &["*"])
        .blocking_pick_file();
    let Some(file_path) = picked else {
        return Ok(None);
    };
    let path: PathBuf = file_path.into_path().map_err(|err| err.to_string())?;
    let content = std::fs::read_to_string(&path).map_err(|err| err.to_string())?;
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    Ok(store.import_lyrics(&track_id, &content))
}

#[tauri::command]
fn cache_clear_lyrics(state: State<'_, AppState>) -> Result<usize, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    Ok(store.clear_lyrics_cache())
}

#[tauri::command]
fn cache_clear_artwork(state: State<'_, AppState>) -> Result<usize, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    Ok(store.clear_artwork_cache())
}

#[tauri::command]
fn track_artwork_url(
    state: State<'_, AppState>,
    track_id: String,
) -> Result<Option<String>, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    Ok(store.track_artwork_path(&track_id))
}

#[tauri::command]
fn metadata_update(
    state: State<'_, AppState>,
    track_ids: Vec<String>,
    patch: Value,
) -> Result<Value, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    store.update_metadata(&track_ids, &patch)
}

#[tauri::command]
fn metadata_clear(state: State<'_, AppState>, track_ids: Vec<String>) -> Result<Value, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    store.clear_metadata(&track_ids)
}

#[tauri::command]
fn metadata_set_lyrics_offset(
    state: State<'_, AppState>,
    track_ids: Vec<String>,
    ms: Option<i64>,
) -> Result<Value, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    store.set_lyrics_offset(&track_ids, ms)
}

#[tauri::command]
async fn playlist_set_cover(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<Option<String>, String> {
    let picked = app
        .dialog()
        .file()
        .add_filter("Images", &["jpg", "jpeg", "png", "webp", "gif"])
        .blocking_pick_file();
    let Some(file_path) = picked else {
        return Ok(None);
    };
    let path: PathBuf = file_path.into_path().map_err(|err| err.to_string())?;
    let bytes = std::fs::read(&path).map_err(|err| err.to_string())?;
    let ext = path
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "jpg".to_string());
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    store.save_playlist_cover(&id, &bytes, &ext).map(Some)
}

#[tauri::command]
fn playlist_cover_url(state: State<'_, AppState>, file: String) -> Result<Option<String>, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    Ok(store.playlist_cover_path(&file))
}

#[tauri::command]
async fn metadata_set_cover(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    track_ids: Vec<String>,
) -> Result<Option<Value>, String> {
    let picked = app
        .dialog()
        .file()
        .add_filter("Images", &["jpg", "jpeg", "png", "webp", "bmp", "gif"])
        .blocking_pick_file();
    let Some(file_path) = picked else {
        return Ok(None);
    };
    let path: PathBuf = file_path.into_path().map_err(|err| err.to_string())?;
    let bytes = std::fs::read(&path).map_err(|err| err.to_string())?;
    let ext = path
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "jpg".to_string());
    let source = path.to_string_lossy().into_owned();
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    store
        .save_track_cover(&track_ids, &source, &bytes, &ext)
        .map(Some)
}

#[tauri::command]
fn library_hide(state: State<'_, AppState>, track_ids: Vec<String>) -> Result<bool, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    store.hide_tracks(&track_ids)?;
    store.remove_index_tracks(&track_ids)?;
    Ok(true)
}

#[tauri::command]
async fn library_trash(app: tauri::AppHandle, track_ids: Vec<String>) -> Result<usize, String> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<usize, String> {
        let state = handle.state::<AppState>();
        let targets: Vec<(String, Option<String>)> = {
            let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
            let bases = store.base_tracks();
            track_ids
                .iter()
                .map(|id| {
                    let locator = bases
                        .get(id)
                        .and_then(|track| track.get("locator"))
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned);
                    (id.clone(), locator)
                })
                .collect()
        };
        let mut moved = 0usize;
        let mut removed: Vec<String> = Vec::new();
        for (id, locator) in targets {
            let Some(locator) = locator else {
                removed.push(id);
                continue;
            };
            match trash::delete(Path::new(&locator)) {
                Ok(()) => {
                    moved += 1;
                    removed.push(id);
                }
                Err(err) => {
                    eprintln!("[lagu] could not trash {locator}: {err}");
                }
            }
        }
        if !removed.is_empty() {
            let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
            let _ = store.hide_tracks(&removed);
            let _ = store.remove_index_tracks(&removed);
        }
        let _ = handle.emit("library:refresh", Value::Null);
        Ok(moved)
    })
    .await
    .map_err(|err| err.to_string())?
}

#[tauri::command]
async fn library_open_file(
    app: tauri::AppHandle,
    paths: Vec<String>,
) -> Result<Vec<Value>, String> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || library::open_files(&handle, paths))
        .await
        .map_err(|err| err.to_string())
}

#[tauri::command]
fn library_restore_hidden(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    {
        let store = state
            .store
            .lock()
            .map_err(|_| "Settings store lock failed".to_string())?;
        store.restore_hidden()?;
    }
    library::start_scan(app, None, true);
    Ok(true)
}

#[tauri::command]
fn window_zoom(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    delta: i64,
) -> Result<i64, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    let current = store
        .settings()
        .get("zoom")
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0);
    let next = (current + delta as f64).clamp(-3.0, 3.0);
    window
        .set_zoom(1.2_f64.powf(next))
        .map_err(|err| err.to_string())?;
    store.update_settings(&serde_json::json!({ "zoom": next }))?;
    Ok(next.round() as i64)
}

#[tauri::command]
fn window_reset_zoom(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
) -> Result<i64, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    window.set_zoom(1.0).map_err(|err| err.to_string())?;
    store.update_settings(&serde_json::json!({ "zoom": 0 }))?;
    Ok(0)
}

#[tauri::command]
fn app_data_folder(state: State<'_, AppState>) -> Result<String, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    Ok(store.data_folder())
}

#[tauri::command]
fn app_open_data_folder(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let folder = {
        let store = state
            .store
            .lock()
            .map_err(|_| "Settings store lock failed".to_string())?;
        store.data_folder()
    };
    app.opener()
        .open_path(folder.clone(), None::<&str>)
        .map_err(|err| err.to_string())?;
    Ok(folder)
}

#[tauri::command]
fn window_toggle_fullscreen(window: tauri::WebviewWindow) -> Result<bool, String> {
    let next = !window.is_fullscreen().map_err(|err| err.to_string())?;
    window.set_fullscreen(next).map_err(|err| err.to_string())?;
    let _ = window.emit("window:fullscreen-changed", next);
    Ok(next)
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
            let paths = audio_args_from(&args, Some(Path::new(&cwd)));
            submit_open_files(app, paths);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let store =
                Store::new().map_err(|err| std::io::Error::new(std::io::ErrorKind::Other, err))?;
            // The asset protocol also streams library media (with range seeking).
            for folder in store.library_folders() {
                let _ = app.asset_protocol_scope().allow_directory(folder, true);
            }
            for track in store.base_tracks().values() {
                if let Some(locator) = track.get("locator").and_then(Value::as_str) {
                    let path = PathBuf::from(locator);
                    if path.is_file() {
                        let _ = app.asset_protocol_scope().allow_file(&path);
                    }
                }
            }
            if let Some(window) = app.get_webview_window("main") {
                let zoom = store
                    .settings()
                    .get("zoom")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0)
                    .clamp(-3.0, 3.0);
                let _ = window.set_zoom(1.2_f64.powf(zoom));
            }
            app.manage(AppState {
                store: Mutex::new(store),
                scan_lock: Mutex::new(()),
                scanning: AtomicBool::new(false),
                online: Mutex::new(online::OnlineQueues::new()),
                watchers: Mutex::new(watcher::Watchers::new()),
                pending_open_files: Mutex::new(Vec::new()),
                open_files_ready: AtomicBool::new(false),
                updater: Mutex::new(updater::UpdaterState::new()),
            });
            let initial_args: Vec<String> = std::env::args().collect();
            let cwd = std::env::current_dir().ok();
            let initial_files = audio_args_from(&initial_args, cwd.as_deref());
            submit_open_files(app.handle(), initial_files);
            let should_scan = {
                let state = app.state::<AppState>();
                let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
                store
                    .settings()
                    .get("scanOnStartup")
                    .and_then(Value::as_bool)
                    .unwrap_or(true)
                    && !store.folders().is_empty()
            };
            if should_scan {
                library::start_scan(app.handle().clone(), None, true);
            }
            watcher::watch_all(app.handle());
            updater::init(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            settings_get,
            settings_set,
            settings_reset,
            queue_get,
            queue_save,
            library_state,
            library_pick_folder,
            library_add_folder,
            library_remove_folder,
            library_rescan,
            library_trash,
            library_open_file,
            app_take_open_files,
            update_status,
            update_install,
            pins_set,
            playlists_get,
            playlists_set,
            artist_bio_get,
            artist_bio_set,
            artist_bios_all,
            playlist_set_cover,
            playlist_cover_url,
            metadata_set_cover,
            library_hide,
            library_restore_hidden,
            window_zoom,
            window_reset_zoom,
            track_artwork_url,
            track_lyrics,
            track_auto_fetch_lyrics,
            lyrics_import,
            track_clear_lyrics,
            cache_clear_lyrics,
            cache_clear_artwork,
            artwork_fetch,
            artwork_fetch_missing,
            artwork_artist_image,
            metadata_update,
            metadata_clear,
            metadata_set_lyrics_offset,
            metadata_fetch_cover,
            metadata_discover,
            metadata_discover_missing,
            app_data_folder,
            app_open_data_folder,
            window_toggle_fullscreen
        ])
        .build(tauri::generate_context!())
        .expect("error while building Lagu")
        .run(|app, event| {
            #[cfg(any(target_os = "macos", target_os = "ios"))]
            if let tauri::RunEvent::Opened { urls } = event {
                let paths: Vec<String> = urls
                    .into_iter()
                    .filter_map(|url| url.to_file_path().ok())
                    .map(|path| path.to_string_lossy().into_owned())
                    .collect();
                submit_open_files(app, paths);
            }
            #[cfg(not(any(target_os = "macos", target_os = "ios")))]
            let _ = (app, event);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_audio_command_line_arguments() {
        let args: Vec<String> = [
            "C:/Apps/lagu.exe",
            "--flag",
            "C:/Music/song.MP3",
            "C:/Music/readme.txt",
            "C:/Music/video.mp4",
        ]
        .into_iter()
        .map(ToOwned::to_owned)
        .collect();
        assert_eq!(
            audio_args_from(&args, None),
            vec!["C:/Music/song.MP3", "C:/Music/video.mp4"]
        );
    }
}

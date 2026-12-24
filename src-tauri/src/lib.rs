mod store;

use serde_json::Value;
use std::path::PathBuf;
use std::sync::Mutex;
use store::Store;
use tauri::{Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

struct AppState {
    store: Mutex<Store>,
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
    Ok(store.library_state())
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
fn track_clear_lyrics(state: State<'_, AppState>, track_id: String) -> Result<Value, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    Ok(store.clear_lyrics(&track_id))
}

#[tauri::command]
fn lyrics_import(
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
fn artist_image_url(state: State<'_, AppState>, name: String) -> Result<Option<String>, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    Ok(store.artist_image_path(&name))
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
fn playlist_set_cover(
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
fn metadata_set_cover(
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
    store.hide_tracks(&track_ids)
}

#[tauri::command]
fn library_restore_hidden(state: State<'_, AppState>) -> Result<bool, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    store.restore_hidden()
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
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let store =
                Store::new().map_err(|err| std::io::Error::new(std::io::ErrorKind::Other, err))?;
            // The asset protocol also streams library media (with range seeking).
            for folder in store.library_folders() {
                let _ = app.asset_protocol_scope().allow_directory(folder, true);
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
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            settings_get,
            settings_set,
            settings_reset,
            queue_get,
            queue_save,
            library_state,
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
            lyrics_import,
            track_clear_lyrics,
            cache_clear_lyrics,
            cache_clear_artwork,
            artist_image_url,
            metadata_update,
            metadata_clear,
            metadata_set_lyrics_offset,
            app_data_folder,
            app_open_data_folder,
            window_toggle_fullscreen
        ])
        .run(tauri::generate_context!())
        .expect("error while running Lagu");
}

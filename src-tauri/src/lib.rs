mod store;

use serde_json::Value;
use std::sync::Mutex;
use store::Store;
use tauri::{Emitter, Manager, State};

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
fn cache_clear_lyrics(state: State<'_, AppState>) -> Result<usize, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    Ok(store.clear_lyrics_cache())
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
fn app_data_folder(state: State<'_, AppState>) -> Result<String, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    Ok(store.data_folder())
}

#[tauri::command]
fn app_open_data_folder(state: State<'_, AppState>) -> Result<String, String> {
    let store = state
        .store
        .lock()
        .map_err(|_| "Settings store lock failed".to_string())?;
    // The folder opener is added with the desktop integration slice.
    Ok(store.data_folder())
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
        .setup(|app| {
            let store =
                Store::new().map_err(|err| std::io::Error::new(std::io::ErrorKind::Other, err))?;
            // The asset protocol also streams library media (with range seeking).
            for folder in store.library_folders() {
                let _ = app.asset_protocol_scope().allow_directory(folder, true);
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
            track_artwork_url,
            track_lyrics,
            track_clear_lyrics,
            cache_clear_lyrics,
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

use crate::library::{extension_of, read_track, sort_tracks, SUPPORTED_EXTENSIONS};
use crate::AppState;
use notify::event::EventKind;
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

const DEBOUNCE: Duration = Duration::from_millis(300);

pub struct Watchers {
    inner: HashMap<String, RecommendedWatcher>,
    pending: HashSet<PathBuf>,
}

impl Watchers {
    pub fn new() -> Self {
        Self {
            inner: HashMap::new(),
            pending: HashSet::new(),
        }
    }
}

/// Start watching one library folder recursively. Existing watchers are kept.
pub(crate) fn watch_folder(app: &AppHandle, folder_id: &str, folder_path: &str) {
    let root = PathBuf::from(folder_path);
    {
        let state = app.state::<AppState>();
        let watchers = state.watchers.lock().unwrap_or_else(|err| err.into_inner());
        if watchers.inner.contains_key(folder_id) {
            return;
        }
    }

    let handle = app.clone();
    let watched_id = folder_id.to_string();
    let mut watcher = match notify::recommended_watcher(move |result: notify::Result<Event>| {
        if let Ok(event) = result {
            let relevant = matches!(
                event.kind,
                EventKind::Create(_)
                    | EventKind::Modify(_)
                    | EventKind::Remove(_)
                    | EventKind::Any
                    | EventKind::Other
            );
            if !relevant {
                return;
            }
            for path in event.paths {
                queue_path(&handle, &watched_id, path);
            }
        }
    }) {
        Ok(watcher) => watcher,
        Err(err) => {
            eprintln!("[lagu] could not create watcher for {folder_path}: {err}");
            return;
        }
    };
    if let Err(err) = watcher.watch(&root, RecursiveMode::Recursive) {
        eprintln!("[lagu] could not watch {folder_path}: {err}");
        return;
    }

    let state = app.state::<AppState>();
    let mut watchers = state.watchers.lock().unwrap_or_else(|err| err.into_inner());
    watchers.inner.insert(folder_id.to_string(), watcher);
}

/// Stop and drop the watcher for a removed folder.
pub(crate) fn unwatch_folder(app: &AppHandle, folder_id: &str) {
    let state = app.state::<AppState>();
    let mut watchers = state.watchers.lock().unwrap_or_else(|err| err.into_inner());
    watchers.inner.remove(folder_id);
}

/// Start watchers for every folder already stored in the shared state root.
pub(crate) fn watch_all(app: &AppHandle) {
    let folders = {
        let state = app.state::<AppState>();
        let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
        store.folders()
    };
    for folder in folders {
        let Some(id) = folder.get("id").and_then(Value::as_str) else {
            continue;
        };
        let Some(path) = folder.get("path").and_then(Value::as_str) else {
            continue;
        };
        watch_folder(app, id, path);
    }
}

fn queue_path(app: &AppHandle, folder_id: &str, path: PathBuf) {
    let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
        return;
    };
    if name.starts_with('.') {
        return;
    }
    let ext = extension_of(&path);
    if !SUPPORTED_EXTENSIONS.contains(&ext.as_str()) {
        return;
    }

    let inserted = {
        let state = app.state::<AppState>();
        let mut watchers = state.watchers.lock().unwrap_or_else(|err| err.into_inner());
        watchers.pending.insert(path.clone())
    };
    if !inserted {
        return;
    }

    let handle = app.clone();
    let folder = folder_id.to_string();
    std::thread::spawn(move || {
        std::thread::sleep(DEBOUNCE);
        {
            let state = handle.state::<AppState>();
            let mut watchers = state.watchers.lock().unwrap_or_else(|err| err.into_inner());
            watchers.pending.remove(&path);
        }
        process_change(&handle, &folder, &path);
    });
}

fn process_change(app: &AppHandle, folder_id: &str, path: &Path) {
    let state = app.state::<AppState>();
    if state.scanning.load(Ordering::Relaxed) {
        return;
    }
    let folder_path = {
        let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
        store.folders().into_iter().find_map(|folder| {
            (folder.get("id").and_then(Value::as_str) == Some(folder_id))
                .then(|| {
                    folder
                        .get("path")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                })
                .flatten()
        })
    };
    let Some(folder_path) = folder_path else {
        return;
    };
    let locator = path.to_string_lossy().into_owned();
    let exists = fs::metadata(path)
        .map(|meta| meta.is_file())
        .unwrap_or(false);
    if exists {
        let artwork_dir = {
            let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
            store.artwork_dir()
        };
        let mut cache = HashMap::new();
        let track = match read_track(path, Path::new(&folder_path), &artwork_dir, &mut cache) {
            Ok(track) => track,
            Err(_) => return,
        };
        let changed = {
            let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
            let mut base = store.base_tracks();
            base.insert(locator.clone(), track);
            let mut tracks: Vec<Value> = base.into_values().collect();
            sort_tracks(&mut tracks);
            store.save_index_tracks(&tracks).is_ok()
        };
        if changed {
            let _ = app.emit("library:refresh", Value::Null);
            crate::online::enqueue_after_change(app, &locator);
        }
    } else {
        let changed = {
            let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
            let mut base = store.base_tracks();
            if base.remove(&locator).is_some() {
                let mut tracks: Vec<Value> = base.into_values().collect();
                sort_tracks(&mut tracks);
                store.save_index_tracks(&tracks).is_ok()
            } else {
                false
            }
        };
        if changed {
            let _ = app.emit("library:refresh", Value::Null);
        }
    }
}

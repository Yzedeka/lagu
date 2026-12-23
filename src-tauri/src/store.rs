use serde_json::{json, Map, Value};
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

    fn state_path(&self) -> PathBuf {
        self.dir.join("settings.json")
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

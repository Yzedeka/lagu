use crate::AppState;
use serde_json::{json, Value};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

pub struct UpdaterState {
    status: Value,
    pending: Option<Update>,
    package: Option<Vec<u8>>,
}

impl UpdaterState {
    pub fn new() -> Self {
        Self {
            status: json!({ "phase": "idle" }),
            pending: None,
            package: None,
        }
    }
}

fn emit_status(app: &AppHandle, next: Value) {
    {
        let state = app.state::<AppState>();
        let mut updater = state.updater.lock().unwrap_or_else(|err| err.into_inner());
        updater.status = next.clone();
    }
    let _ = app.emit("update:changed", next);
}

pub(crate) fn current_status(app: &AppHandle) -> Value {
    let state = app.state::<AppState>();
    let updater = state.updater.lock().unwrap_or_else(|err| err.into_inner());
    updater.status.clone()
}

/// How often a running packaged app checks for a new release after launch.
const CHECK_INTERVAL_SECS: u64 = 30 * 60;
const CHECK_TIMEOUT_SECS: u64 = 20;

fn check_interval() -> Duration {
    std::env::var("LAGU_UPDATE_INTERVAL_SECS")
        .ok()
        .and_then(|value| value.trim().parse::<u64>().ok())
        .filter(|seconds| *seconds > 0)
        .map(Duration::from_secs)
        .unwrap_or(Duration::from_secs(CHECK_INTERVAL_SECS))
}

fn override_url() -> Option<String> {
    std::env::var("LAGU_UPDATE_URL")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

/// Check for updates on launch and periodically afterwards in packaged builds.
/// `LAGU_UPDATE_URL` can override the configured endpoint and also enables
/// checks in development.
pub(crate) fn init(app: &AppHandle) {
    let override_url = override_url();
    if cfg!(debug_assertions) && override_url.is_none() {
        return;
    }
    // Flatpak builds are updated through the package manager, not the app.
    if std::env::var("LAGU_NO_UPDATER").ok().as_deref() == Some("1") {
        return;
    }
    if let Ok(exe) = std::env::current_exe() {
        if exe.starts_with("/app") {
            return;
        }
    }
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            // Stop the loop once an update is downloaded and ready to install;
            // the update screen takes over from here.
            if check_for_update(handle.clone(), override_url.clone()).await {
                break;
            }
            tokio::time::sleep(check_interval()).await;
        }
    });
}

async fn check_for_update(app: AppHandle, override_url: Option<String>) -> bool {
    emit_status(&app, json!({ "phase": "checking" }));

    let mut builder = app
        .updater_builder()
        .timeout(Duration::from_secs(CHECK_TIMEOUT_SECS));
    if let Some(url) = override_url {
        let parsed = match tauri::Url::parse(&url) {
            Ok(parsed) => parsed,
            Err(err) => {
                emit_status(&app, json!({ "phase": "error", "error": err.to_string() }));
                return false;
            }
        };
        builder = match builder.endpoints(vec![parsed]) {
            Ok(builder) => builder,
            Err(err) => {
                emit_status(&app, json!({ "phase": "error", "error": err.to_string() }));
                return false;
            }
        };
    }
    let updater = match builder.build() {
        Ok(updater) => updater,
        Err(err) => {
            emit_status(&app, json!({ "phase": "error", "error": err.to_string() }));
            return false;
        }
    };
    let update = match updater.check().await {
        Ok(Some(update)) => update,
        Ok(None) => {
            emit_status(&app, json!({ "phase": "none" }));
            return false;
        }
        Err(err) => {
            emit_status(&app, json!({ "phase": "error", "error": err.to_string() }));
            return false;
        }
    };

    let version = update.version.clone();
    {
        let state = app.state::<AppState>();
        let mut updater = state.updater.lock().unwrap_or_else(|err| err.into_inner());
        updater.pending = Some(update.clone());
        updater.package = None;
    }
    emit_status(&app, json!({ "phase": "available", "version": version }));

    let mut downloaded = 0u64;
    let mut total = 0u64;
    let progress_version = version.clone();
    let progress_app = app.clone();
    let result = update
        .download(
            move |chunk_length, content_length| {
                downloaded += chunk_length as u64;
                if let Some(length) = content_length {
                    total = length;
                }
                let percent = if total > 0 {
                    ((downloaded.saturating_mul(100) / total).min(100)) as i64
                } else {
                    0
                };
                emit_status(
                    &progress_app,
                    json!({
                        "phase": "downloading",
                        "version": progress_version,
                        "percent": percent
                    }),
                );
            },
            || {},
        )
        .await;

    match result {
        Ok(bytes) => {
            {
                let state = app.state::<AppState>();
                let mut updater = state.updater.lock().unwrap_or_else(|err| err.into_inner());
                updater.package = Some(bytes);
            }
            emit_status(&app, json!({ "phase": "ready", "version": version }));
            true
        }
        Err(err) => {
            emit_status(&app, json!({ "phase": "error", "error": err.to_string() }));
            false
        }
    }
}

pub(crate) async fn install(app: &AppHandle) -> Result<(), String> {
    let (update, package) = {
        let state = app.state::<AppState>();
        let updater = state.updater.lock().unwrap_or_else(|err| err.into_inner());
        (updater.pending.clone(), updater.package.clone())
    };
    let update = update.ok_or_else(|| "No update is ready to install".to_string())?;
    let package = package.ok_or_else(|| "The update download is not ready".to_string())?;

    #[cfg(windows)]
    {
        update
            .restart_after_install(true)
            .install(&package)
            .map_err(|err| err.to_string())?;
        Ok(())
    }

    #[cfg(not(windows))]
    {
        update.install(&package).map_err(|err| err.to_string())?;
        app.restart()
    }
}

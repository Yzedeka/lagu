use crate::store::sha1_hex;
use crate::AppState;
use serde_json::{json, Map, Value};
use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

const USER_AGENT: &str = "Lagu Music Player (local music player)";
const REQUEST_TIMEOUT_SECS: u64 = 9;
const ARTWORK_TIMEOUT_SECS: u64 = 12;
const MAX_TEXT_CHARS: usize = 2_000_000;
const MAX_IMAGE_BYTES: usize = 15_000_000;

#[derive(Default)]
pub struct OnlineQueues {
    art_queue: VecDeque<String>,
    art_active: Option<String>,
    art_running: bool,
    art_done: usize,
    art_total: usize,
    meta_queue: VecDeque<String>,
    meta_active: Option<String>,
    meta_running: bool,
    meta_done: usize,
    meta_total: usize,
}

impl OnlineQueues {
    pub fn new() -> Self {
        Self::default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CoverHit {
    url: String,
    provider: String,
    id: String,
    ext: String,
}

fn agent(timeout_secs: u64) -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(timeout_secs)))
        .build();
    config.into()
}

fn fetch_text(url: &str, timeout_secs: u64, max_chars: usize) -> Option<String> {
    let agent = agent(timeout_secs);
    let mut response = agent
        .get(url)
        .header("User-Agent", USER_AGENT)
        .header("Accept", "application/json")
        .call()
        .ok()?;
    let text = response.body_mut().read_to_string().ok()?;
    if text.is_empty() || text.chars().count() > max_chars {
        return None;
    }
    Some(text)
}

fn download_image(url: &str) -> Option<Vec<u8>> {
    let agent = agent(ARTWORK_TIMEOUT_SECS);
    let mut response = agent
        .get(url)
        .header("User-Agent", USER_AGENT)
        .call()
        .ok()?;
    let bytes = response
        .body_mut()
        .with_config()
        .limit(MAX_IMAGE_BYTES as u64)
        .read_to_vec()
        .ok()?;
    if bytes.is_empty() || bytes.len() > MAX_IMAGE_BYTES {
        return None;
    }
    Some(bytes)
}

fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char);
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn query_string(pairs: &[(&str, String)]) -> String {
    pairs
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(key, value)| format!("{}={}", key, encode(value)))
        .collect::<Vec<_>>()
        .join("&")
}

fn mime_for_ext(ext: &str) -> &'static str {
    match ext {
        "png" => "image/png",
        "webp" => "image/webp",
        other if other.eq_ignore_ascii_case("bmp") => "image/bmp",
        other if other.eq_ignore_ascii_case("gif") => "image/gif",
        _ => "image/jpeg",
    }
}

fn string_of<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn pick_art(mode: &str, provider: &str, query: &Value, payload: &str) -> Option<CoverHit> {
    let input = json!({
        "mode": mode,
        "provider": provider,
        "query": query,
        "payload": payload
    });
    let raw = lagu_core::coverart::pick_json_from_input(&input.to_string());
    let value: Value = serde_json::from_str(&raw).ok()?;
    if value.is_null() {
        return None;
    }
    Some(CoverHit {
        url: value.get("url")?.as_str()?.to_string(),
        provider: provider.to_string(),
        id: value.get("id")?.as_str()?.to_string(),
        ext: value.get("ext")?.as_str()?.to_string(),
    })
}

fn search_cover(artist: &str, album: &str, title: &str) -> Option<CoverHit> {
    let raw = json!({ "artist": artist, "album": album, "title": title });
    let plan: Value =
        serde_json::from_str(&lagu_core::coverart::plan_json(&raw.to_string())).ok()?;
    if !plan.get("valid").and_then(Value::as_bool).unwrap_or(false) {
        return None;
    }
    let term = plan.get("term").and_then(Value::as_str)?;
    let entity = plan.get("entity").and_then(Value::as_str)?;
    let pick_query = json!({ "artist": artist, "album": album, "title": title, "name": "" });

    let itunes = format!(
        "https://itunes.apple.com/search?term={}&entity={}&limit=8",
        encode(term),
        entity
    );
    if let Some(payload) = fetch_text(&itunes, REQUEST_TIMEOUT_SECS, MAX_TEXT_CHARS) {
        if let Some(hit) = pick_art("cover", "itunes", &pick_query, &payload) {
            return Some(hit);
        }
    }

    let deezer = format!("https://api.deezer.com/search?q={}&limit=8", encode(term));
    let payload = fetch_text(&deezer, REQUEST_TIMEOUT_SECS, MAX_TEXT_CHARS)?;
    pick_art("cover", "deezer", &pick_query, &payload)
}

fn search_artist_image(name: &str) -> Option<CoverHit> {
    if name.trim().is_empty() {
        return None;
    }
    let url = format!(
        "https://api.deezer.com/search/artist?q={}&limit=5",
        encode(name)
    );
    let payload = fetch_text(&url, REQUEST_TIMEOUT_SECS, MAX_TEXT_CHARS)?;
    let query = json!({ "artist": "", "album": "", "title": "", "name": name });
    pick_art("artist", "deezer", &query, &payload)
}

fn is_video_locator(locator: &str) -> bool {
    let clean = locator.split(['?', '#']).next().unwrap_or(locator);
    let Some(dot) = clean.rfind('.') else {
        return false;
    };
    matches!(
        clean[dot + 1..].to_ascii_lowercase().as_str(),
        "mp4" | "mov" | "m4v"
    )
}

fn build_track_payload(track: &Value) -> Value {
    let genre = track
        .get("genre")
        .filter(|value| value.is_array())
        .cloned()
        .unwrap_or_else(|| json!([]));
    let duration = track
        .get("duration")
        .and_then(Value::as_f64)
        .map(|value| json!(value))
        .unwrap_or(Value::Null);
    let year = track
        .get("year")
        .filter(|value| value.is_number())
        .cloned()
        .unwrap_or(Value::Null);
    let track_no = track
        .get("trackNo")
        .filter(|value| value.is_number())
        .cloned()
        .unwrap_or(Value::Null);
    json!({
        "title": string_of(track, "title"),
        "artist": string_of(track, "artist"),
        "album": string_of(track, "album"),
        "albumArtist": string_of(track, "albumArtist"),
        "year": year,
        "trackNo": track_no,
        "genre": genre,
        "duration": duration,
        "isVideo": is_video_locator(string_of(track, "locator"))
    })
}

fn plan_for_track(track: &Value) -> Value {
    let payload = build_track_payload(track);
    serde_json::from_str(&lagu_core::discovery::plan_json(&payload.to_string()))
        .unwrap_or_else(|_| json!({ "needsLookup": false, "query": "", "limit": 15 }))
}

fn clean_text(value: Option<&Value>) -> Option<String> {
    let text = value?.as_str()?;
    let trimmed = text.replace('\0', " ");
    let trimmed = trimmed.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

fn clean_integer(value: Option<&Value>, min: i64, max: i64) -> Option<i64> {
    let number = value?.as_f64()?;
    if !number.is_finite() {
        return None;
    }
    let integer = number.trunc() as i64;
    (min..=max).contains(&integer).then_some(integer)
}

fn sanitize_metadata(raw: &Value, include_duration: bool) -> Option<Value> {
    let object = raw.as_object()?;
    let mut out = Map::new();
    for key in ["title", "artist", "album", "albumArtist"] {
        if let Some(value) = clean_text(object.get(key)) {
            out.insert(key.to_string(), Value::String(value));
        }
    }
    if let Some(year) = clean_integer(object.get("year"), 1850, 2100) {
        out.insert("year".to_string(), json!(year));
    }
    if let Some(track_no) = clean_integer(object.get("trackNo"), 1, 999) {
        out.insert("trackNo".to_string(), json!(track_no));
    }
    if let Some(items) = object.get("genre").and_then(Value::as_array) {
        let genres: Vec<Value> = items
            .iter()
            .filter_map(|item| clean_text(Some(item)))
            .map(Value::String)
            .collect();
        if !genres.is_empty() {
            out.insert("genre".to_string(), Value::Array(genres));
        }
    }
    if include_duration {
        if let Some(duration) = object
            .get("duration")
            .and_then(Value::as_f64)
            .filter(|value| value.is_finite() && *value > 0.0)
        {
            out.insert("duration".to_string(), json!(duration));
        }
    }
    (!out.is_empty()).then_some(Value::Object(out))
}

fn evaluate(
    track_payload: &Value,
    overwrite: bool,
    itunes: Option<&str>,
    deezer: Option<&str>,
    deezer_detail: Option<&str>,
) -> Value {
    let mut sources = Map::new();
    if let Some(raw) = itunes {
        sources.insert("itunes".to_string(), Value::String(raw.to_string()));
    }
    if let Some(raw) = deezer {
        sources.insert("deezer".to_string(), Value::String(raw.to_string()));
    }
    if let Some(raw) = deezer_detail {
        sources.insert("deezerDetail".to_string(), Value::String(raw.to_string()));
    }
    let input = json!({
        "track": track_payload,
        "overwrite": overwrite,
        "sources": sources
    });
    serde_json::from_str(&lagu_core::discovery::evaluate_json(&input.to_string()))
        .unwrap_or(Value::Null)
}

fn not_found_result(track_id: &str, reason: &str) -> Value {
    json!({
        "trackId": track_id,
        "found": false,
        "confidence": 0.0,
        "reason": reason,
        "applied": false
    })
}

fn discovery_result(track_id: &str, outcome: &Value) -> Value {
    let found = outcome
        .get("found")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let confidence = outcome
        .get("confidence")
        .and_then(Value::as_f64)
        .filter(|value| value.is_finite())
        .unwrap_or(0.0);
    let reason = outcome
        .get("reason")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .unwrap_or(if found { "matched" } else { "no-match" });
    let mut result = Map::new();
    result.insert("trackId".to_string(), Value::String(track_id.to_string()));
    result.insert("found".to_string(), Value::Bool(found));
    result.insert("confidence".to_string(), json!(confidence));
    result.insert("reason".to_string(), Value::String(reason.to_string()));
    result.insert("applied".to_string(), Value::Bool(false));

    if found {
        if let Some(provider) = outcome
            .get("provider")
            .and_then(Value::as_str)
            .filter(|value| matches!(*value, "itunes" | "deezer" | "merged"))
        {
            result.insert("provider".to_string(), Value::String(provider.to_string()));
        }
        if let Some(raw) = outcome.get("match") {
            if let Some(metadata) = sanitize_metadata(raw, true) {
                result.insert("match".to_string(), metadata);
            }
        }
        if let Some(raw) = outcome.get("patch") {
            if let Some(patch) = sanitize_metadata(raw, false) {
                result.insert("patch".to_string(), patch);
            }
        }
    }
    Value::Object(result)
}

fn discover_track(track: &Value, overwrite: bool) -> Value {
    let track_id = string_of(track, "id");
    let payload = build_track_payload(track);
    let plan = plan_for_track(track);
    let query = plan.get("query").and_then(Value::as_str).unwrap_or("");
    if query.is_empty() {
        return not_found_result(track_id, "no-query");
    }
    let limit = plan
        .get("limit")
        .and_then(Value::as_u64)
        .unwrap_or(15)
        .clamp(1, 50);

    let itunes_url = format!(
        "https://itunes.apple.com/search?term={}&entity=song&limit={}",
        encode(query),
        limit
    );
    let deezer_url = format!(
        "https://api.deezer.com/search/track?q={}&order=RANKING&limit={}",
        encode(query),
        limit
    );
    let (itunes, deezer) = std::thread::scope(|scope| {
        let itunes = scope.spawn(|| fetch_text(&itunes_url, REQUEST_TIMEOUT_SECS, MAX_TEXT_CHARS));
        let deezer = scope.spawn(|| fetch_text(&deezer_url, REQUEST_TIMEOUT_SECS, MAX_TEXT_CHARS));
        (itunes.join().ok().flatten(), deezer.join().ok().flatten())
    });

    let mut outcome = evaluate(
        &payload,
        overwrite,
        itunes.as_deref(),
        deezer.as_deref(),
        None,
    );

    let detail_id = outcome
        .get("detail")
        .filter(|detail| detail.get("provider").and_then(Value::as_str) == Some("deezer"))
        .and_then(|detail| detail.get("id"))
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty() && id.chars().all(|ch| ch.is_ascii_digit()))
        .map(ToOwned::to_owned);
    if let Some(id) = detail_id {
        let url = format!("https://api.deezer.com/track/{id}");
        if let Some(detail) = fetch_text(&url, REQUEST_TIMEOUT_SECS, MAX_TEXT_CHARS) {
            outcome = evaluate(
                &payload,
                overwrite,
                itunes.as_deref(),
                deezer.as_deref(),
                Some(&detail),
            );
        }
    }

    discovery_result(track_id, &outcome)
}

fn pick_search_lyrics(artist: &str, title: &str, duration: Option<f64>, payload: &str) -> Value {
    let input = json!({
        "artist": artist,
        "title": title,
        "duration": duration.unwrap_or(0.0),
        "payload": payload
    });
    serde_json::from_str(&lagu_core::lyrics::pick_search_json(&input.to_string()))
        .unwrap_or_else(|_| json!({ "found": false, "empty": true, "lyrics": "", "score": 0.0 }))
}

fn fetch_online_lyrics(
    artist: &str,
    title: &str,
    album: &str,
    duration: Option<f64>,
) -> Option<String> {
    let artist = if artist.to_lowercase() == "unknown artist" {
        ""
    } else {
        artist
    };
    if title.is_empty() && artist.is_empty() {
        return None;
    }

    let exact_params = query_string(&[
        ("artist_name", artist.to_string()),
        ("track_name", title.to_string()),
        ("album_name", album.to_string()),
    ]);
    if !exact_params.is_empty() {
        let url = format!("https://lrclib.net/api/get?{exact_params}");
        if let Some(raw) = fetch_text(&url, 8, MAX_TEXT_CHARS * 2) {
            let picked = lagu_core::lyrics::pick_exact_text(&raw);
            if !picked.trim().is_empty() {
                return Some(picked);
            }
        }
    }

    let search_params = query_string(&[
        ("track_name", title.to_string()),
        ("artist_name", artist.to_string()),
    ]);
    let url = format!("https://lrclib.net/api/search?{search_params}");
    let payload = fetch_text(&url, 8, MAX_TEXT_CHARS * 2);
    let picked = pick_search_lyrics(artist, title, duration, payload.as_deref().unwrap_or(""));
    if picked
        .get("found")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        return picked
            .get("lyrics")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned);
    }
    if picked
        .get("empty")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        let query = format!("{} {}", artist, title);
        let fallback = query.trim();
        if !fallback.is_empty() {
            let url = format!("https://lrclib.net/api/search?q={}", encode(fallback));
            let payload = fetch_text(&url, 8, MAX_TEXT_CHARS * 2);
            let picked =
                pick_search_lyrics(artist, title, duration, payload.as_deref().unwrap_or(""));
            if picked
                .get("found")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                return picked
                    .get("lyrics")
                    .and_then(Value::as_str)
                    .filter(|value| !value.is_empty())
                    .map(ToOwned::to_owned);
            }
        }
    }
    None
}

fn emit_refresh(app: &AppHandle) {
    let _ = app.emit("library:refresh", Value::Null);
}

/// Fetch online artwork for one track and write it into the shared cache and
/// base library index. Returns true when the library changed.
pub(crate) fn lookup_artwork(app: &AppHandle, track_id: &str) -> bool {
    let (track, artwork_dir) = {
        let state = app.state::<AppState>();
        let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
        (store.effective_track(track_id), store.artwork_dir())
    };
    let Some(track) = track else {
        return false;
    };
    if track
        .get("hasArtwork")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        return false;
    }
    let hit = search_cover(
        string_of(&track, "artist"),
        string_of(&track, "album"),
        string_of(&track, "title"),
    );
    let Some(hit) = hit else {
        return false;
    };
    let Some(bytes) = download_image(&hit.url) else {
        return false;
    };
    let file_name = format!(
        "{}.{}",
        sha1_hex(&format!("online:{}:{}", hit.provider, hit.id)),
        hit.ext
    );
    let dest: PathBuf = artwork_dir.join(&file_name);
    if !dest.is_file() {
        if fs::create_dir_all(&artwork_dir).is_err() || fs::write(&dest, &bytes).is_err() {
            return false;
        }
    }
    let mime = mime_for_ext(&hit.ext);
    let state = app.state::<AppState>();
    let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
    match store.set_base_track_artwork(track_id, &file_name, mime) {
        Ok(changed) => changed,
        Err(_) => false,
    }
}

/// Fetch artwork for one track on demand and return its effective record.
pub(crate) fn fetch_artwork(app: &AppHandle, track_id: &str) -> Option<Value> {
    let before = {
        let state = app.state::<AppState>();
        let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
        store.effective_track(track_id)
    };
    let track = before?;
    let has_artwork = track
        .get("hasArtwork")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !has_artwork && lookup_artwork(app, track_id) {
        emit_refresh(app);
    }
    let state = app.state::<AppState>();
    let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
    store.effective_track(track_id)
}

fn enqueue_artwork(app: &AppHandle, track_ids: Vec<String>) -> usize {
    if track_ids.is_empty() {
        return 0;
    }
    let state = app.state::<AppState>();
    let mut added = 0usize;
    let mut spawn = false;
    {
        let mut queues = state.online.lock().unwrap_or_else(|err| err.into_inner());
        if queues.art_queue.is_empty() && !queues.art_running {
            queues.art_done = 0;
            queues.art_total = 0;
        }
        for id in track_ids {
            // Allow one queued retry for an item currently in flight: metadata
            // discovery can finish after an artwork lookup started with weaker
            // tags, and should trigger a fresh lookup with the better fields.
            if queues.art_queue.contains(&id) {
                continue;
            }
            queues.art_queue.push_back(id);
            queues.art_total += 1;
            added += 1;
        }
        if added > 0 && !queues.art_running {
            queues.art_running = true;
            spawn = true;
        }
    }
    if spawn {
        let handle = app.clone();
        std::thread::spawn(move || run_art_worker(handle));
    }
    added
}

fn run_art_worker(app: AppHandle) {
    loop {
        let next = {
            let state = app.state::<AppState>();
            let mut queues = state.online.lock().unwrap_or_else(|err| err.into_inner());
            match queues.art_queue.pop_front() {
                Some(id) => {
                    queues.art_active = Some(id.clone());
                    Some(id)
                }
                None => {
                    queues.art_running = false;
                    queues.art_active = None;
                    None
                }
            }
        };
        let Some(id) = next else {
            break;
        };
        let changed = lookup_artwork(&app, &id);
        let (done, total, has_more) = {
            let state = app.state::<AppState>();
            let mut queues = state.online.lock().unwrap_or_else(|err| err.into_inner());
            queues.art_active = None;
            queues.art_done += 1;
            (
                queues.art_done,
                queues.art_total,
                !queues.art_queue.is_empty(),
            )
        };
        let _ = app.emit("artwork:progress", json!({ "done": done, "total": total }));
        if changed {
            emit_refresh(&app);
        }
        if has_more {
            std::thread::sleep(Duration::from_millis(300));
        }
    }
}

fn enqueue_metadata(app: &AppHandle, track_ids: Vec<String>) -> usize {
    if track_ids.is_empty() {
        return 0;
    }
    let state = app.state::<AppState>();
    let mut added = 0usize;
    let mut spawn = false;
    {
        let mut queues = state.online.lock().unwrap_or_else(|err| err.into_inner());
        if queues.meta_queue.is_empty() && !queues.meta_running {
            queues.meta_done = 0;
            queues.meta_total = 0;
        }
        for id in track_ids {
            if queues.meta_queue.contains(&id) || queues.meta_active.as_deref() == Some(id.as_str())
            {
                continue;
            }
            queues.meta_queue.push_back(id);
            queues.meta_total += 1;
            added += 1;
        }
        if added > 0 && !queues.meta_running {
            queues.meta_running = true;
            spawn = true;
        }
    }
    if spawn {
        let handle = app.clone();
        std::thread::spawn(move || run_meta_worker(handle));
    }
    added
}

fn run_meta_worker(app: AppHandle) {
    loop {
        let next = {
            let state = app.state::<AppState>();
            let mut queues = state.online.lock().unwrap_or_else(|err| err.into_inner());
            match queues.meta_queue.pop_front() {
                Some(id) => {
                    queues.meta_active = Some(id.clone());
                    Some(id)
                }
                None => {
                    queues.meta_running = false;
                    queues.meta_active = None;
                    None
                }
            }
        };
        let Some(id) = next else {
            break;
        };
        let (_, changed) = discover_one_and_apply(&app, &id, false);
        let (done, total, has_more) = {
            let state = app.state::<AppState>();
            let mut queues = state.online.lock().unwrap_or_else(|err| err.into_inner());
            queues.meta_active = None;
            queues.meta_done += 1;
            (
                queues.meta_done,
                queues.meta_total,
                !queues.meta_queue.is_empty(),
            )
        };
        let _ = app.emit(
            "metadata:discovery-progress",
            json!({ "done": done, "total": total }),
        );
        if changed {
            emit_refresh(&app);
        }
        if has_more {
            std::thread::sleep(Duration::from_millis(250));
        }
    }
}

fn discover_one_and_apply(app: &AppHandle, track_id: &str, overwrite: bool) -> (Value, bool) {
    let track = {
        let state = app.state::<AppState>();
        let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
        store.effective_track(track_id)
    };
    let Some(track) = track else {
        return (not_found_result(track_id, "missing-track"), false);
    };
    let mut result = discover_track(&track, overwrite);
    let found = result
        .get("found")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let patch = result
        .get("patch")
        .filter(|value| {
            value
                .as_object()
                .map(|obj| !obj.is_empty())
                .unwrap_or(false)
        })
        .cloned();
    let mut changed = false;
    let mut needs_artwork = false;
    if found {
        if let Some(patch) = patch {
            let (applied, fetch_art) = {
                let state = app.state::<AppState>();
                let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
                if store.effective_track(track_id).is_none() {
                    (false, false)
                } else {
                    let applied = store
                        .update_metadata(&[track_id.to_string()], &patch)
                        .is_ok();
                    let fetch_art = applied
                        && store
                            .settings()
                            .get("fetchArtworkOnline")
                            .and_then(Value::as_bool)
                            .unwrap_or(false);
                    (applied, fetch_art)
                }
            };
            if applied {
                if let Some(obj) = result.as_object_mut() {
                    obj.insert("applied".to_string(), Value::Bool(true));
                }
                changed = true;
                if fetch_art {
                    let updated = {
                        let state = app.state::<AppState>();
                        let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
                        store.effective_track(track_id)
                    };
                    needs_artwork = updated
                        .as_ref()
                        .map(|track| {
                            !track
                                .get("hasArtwork")
                                .and_then(Value::as_bool)
                                .unwrap_or(false)
                        })
                        .unwrap_or(false);
                }
            }
        }
    }
    if needs_artwork {
        enqueue_artwork(app, vec![track_id.to_string()]);
    }
    (result, changed)
}

fn effective_tracks(app: &AppHandle, track_ids: &[String]) -> Vec<Value> {
    let state = app.state::<AppState>();
    let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
    track_ids
        .iter()
        .filter_map(|id| store.effective_track(id))
        .collect()
}

fn artist_image_path(app: &AppHandle, name: &str) -> Option<String> {
    let key = name.trim().to_lowercase();
    if key.is_empty() {
        return None;
    }
    let (cached, allowed, artwork_dir) = {
        let state = app.state::<AppState>();
        let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
        let allowed = store
            .settings()
            .get("fetchArtworkOnline")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        (store.artist_image_path(name), allowed, store.artwork_dir())
    };
    if cached.is_some() || !allowed {
        return cached;
    }
    let hit = search_artist_image(name)?;
    let bytes = download_image(&hit.url)?;
    let file_name = format!("{}.{}", sha1_hex(&format!("artist:{key}")), hit.ext);
    let path = artwork_dir.join(&file_name);
    if !path.is_file() {
        fs::create_dir_all(&artwork_dir).ok()?;
        fs::write(&path, bytes).ok()?;
    }
    Some(path.to_string_lossy().into_owned())
}

/// Queue missing artwork/metadata lookups for one changed or opened track.
pub(crate) fn enqueue_after_change(app: &AppHandle, track_id: &str) {
    let (fetch_art, discover_meta, track) = {
        let state = app.state::<AppState>();
        let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
        let settings = store.settings();
        let fetch_art = settings
            .get("fetchArtworkOnline")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let discover_meta = settings
            .get("discoverMetadataOnline")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        (fetch_art, discover_meta, store.effective_track(track_id))
    };
    let Some(track) = track else {
        return;
    };
    if fetch_art
        && !track
            .get("hasArtwork")
            .and_then(Value::as_bool)
            .unwrap_or(false)
    {
        enqueue_artwork(app, vec![track_id.to_string()]);
    }
    if discover_meta
        && plan_for_track(&track)
            .get("needsLookup")
            .and_then(Value::as_bool)
            .unwrap_or(false)
    {
        enqueue_metadata(app, vec![track_id.to_string()]);
    }
}

/// Queue online lookups for missing artwork and metadata after a scan when
/// the corresponding settings are enabled.
pub(crate) fn enqueue_after_scan(app: &AppHandle) {
    let (fetch_art, discover_meta, tracks) = {
        let state = app.state::<AppState>();
        let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
        let settings = store.settings();
        let fetch_art = settings
            .get("fetchArtworkOnline")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let discover_meta = settings
            .get("discoverMetadataOnline")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let tracks = store
            .library_state()
            .get("tracks")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        (fetch_art, discover_meta, tracks)
    };
    if !fetch_art && !discover_meta {
        return;
    }
    let mut art_ids = Vec::new();
    let mut meta_ids = Vec::new();
    for track in tracks {
        let Some(id) = track
            .get("id")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
        else {
            continue;
        };
        if fetch_art
            && !track
                .get("hasArtwork")
                .and_then(Value::as_bool)
                .unwrap_or(false)
        {
            art_ids.push(id.clone());
        }
        if discover_meta
            && plan_for_track(&track)
                .get("needsLookup")
                .and_then(Value::as_bool)
                .unwrap_or(false)
        {
            meta_ids.push(id);
        }
    }
    enqueue_artwork(app, art_ids);
    enqueue_metadata(app, meta_ids);
}

pub(crate) fn artwork_fetch_missing(app: &AppHandle) -> usize {
    let tracks = {
        let state = app.state::<AppState>();
        let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
        store
            .library_state()
            .get("tracks")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let ids: Vec<String> = tracks
        .into_iter()
        .filter(|track| {
            !track
                .get("hasArtwork")
                .and_then(Value::as_bool)
                .unwrap_or(false)
        })
        .filter_map(|track| {
            track
                .get("id")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
        .collect();
    let count = ids.len();
    enqueue_artwork(app, ids);
    count
}

pub(crate) fn metadata_discover_missing(app: &AppHandle) -> usize {
    let (allowed, tracks) = {
        let state = app.state::<AppState>();
        let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
        let allowed = store
            .settings()
            .get("discoverMetadataOnline")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let tracks = store
            .library_state()
            .get("tracks")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        (allowed, tracks)
    };
    if !allowed {
        return 0;
    }
    let ids: Vec<String> = tracks
        .into_iter()
        .filter(|track| {
            plan_for_track(track)
                .get("needsLookup")
                .and_then(Value::as_bool)
                .unwrap_or(false)
        })
        .filter_map(|track| {
            track
                .get("id")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
        .collect();
    enqueue_metadata(app, ids)
}

pub(crate) fn discover_metadata(
    app: &AppHandle,
    track_ids: &[String],
    overwrite: bool,
) -> Vec<Value> {
    let mut results = Vec::new();
    let mut changed = false;
    for id in track_ids {
        let (result, applied) = discover_one_and_apply(app, id, overwrite);
        changed = changed || applied;
        results.push(result);
    }
    if changed {
        emit_refresh(app);
    }
    results
}

pub(crate) fn fetch_cover_for(app: &AppHandle, track_ids: &[String]) -> Value {
    let first = {
        let state = app.state::<AppState>();
        let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
        track_ids.iter().find_map(|id| store.effective_track(id))
    };
    let Some(first) = first else {
        return json!({ "ok": false, "tracks": [] });
    };
    let hit = search_cover(
        string_of(&first, "artist"),
        string_of(&first, "album"),
        string_of(&first, "title"),
    );
    let downloaded = hit
        .as_ref()
        .and_then(|hit| download_image(&hit.url).map(|bytes| (hit.clone(), bytes)));
    let Some((hit, bytes)) = downloaded else {
        let changed = {
            let state = app.state::<AppState>();
            let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
            store.clear_online_covers(track_ids).unwrap_or(false)
        };
        if changed {
            emit_refresh(app);
        }
        return json!({ "ok": false, "tracks": effective_tracks(app, track_ids) });
    };

    let file_name = format!(
        "{}.{}",
        sha1_hex(&format!("online:{}:{}", hit.provider, hit.id)),
        hit.ext
    );
    let (write_ok, changed) = {
        let state = app.state::<AppState>();
        let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
        let artwork_dir = store.artwork_dir();
        let path = artwork_dir.join(&file_name);
        let write_ok = path.is_file()
            || (fs::create_dir_all(&artwork_dir).is_ok() && fs::write(&path, &bytes).is_ok());
        let changed = if write_ok {
            store
                .save_online_covers(track_ids, &file_name, mime_for_ext(&hit.ext))
                .unwrap_or(false)
        } else {
            false
        };
        (write_ok, changed)
    };
    if !write_ok {
        return json!({ "ok": false, "tracks": effective_tracks(app, track_ids) });
    }
    if changed {
        emit_refresh(app);
    }
    json!({ "ok": true, "tracks": effective_tracks(app, track_ids) })
}

pub(crate) fn artist_image(app: &AppHandle, name: &str) -> Option<String> {
    artist_image_path(app, name)
}

pub(crate) fn auto_fetch_lyrics(
    app: &AppHandle,
    track_id: &str,
    force: bool,
) -> Result<(), String> {
    let (settings, track, existing_source) = {
        let state = app.state::<AppState>();
        let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
        let settings = store.settings();
        let track = store.effective_track(track_id);
        let existing_source = store
            .lyrics(track_id)
            .get("source")
            .and_then(Value::as_str)
            .unwrap_or("none")
            .to_string();
        (settings, track, existing_source)
    };
    let auto_enabled = settings
        .get("autoLyrics")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !force && !auto_enabled {
        return Ok(());
    }
    let Some(track) = track else {
        return Ok(());
    };
    if existing_source != "none" {
        return Ok(());
    }
    let content = fetch_online_lyrics(
        string_of(&track, "artist"),
        string_of(&track, "title"),
        string_of(&track, "album"),
        track.get("duration").and_then(Value::as_f64),
    );
    if let Some(content) = content {
        let state = app.state::<AppState>();
        let store = state.store.lock().unwrap_or_else(|err| err.into_inner());
        store.write_online_lyrics(track_id, &content)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_query_values_like_encode_uri_component() {
        assert_eq!(encode("Gold Digger"), "Gold%20Digger");
        assert_eq!(encode("A&B/Ü"), "A%26B%2F%C3%9C");
        assert_eq!(
            query_string(&[
                ("artist_name", "Kanye West".to_string()),
                ("album_name", String::new())
            ]),
            "artist_name=Kanye%20West"
        );
    }

    #[test]
    fn detects_music_video_containers() {
        assert!(is_video_locator("C:/Music/song.MP4"));
        assert!(is_video_locator("C:/Music/song.mov?token=1"));
        assert!(!is_video_locator("C:/Music/song.mp3"));
        assert!(!is_video_locator("C:/Music/mp4"));
    }

    #[test]
    fn sanitizes_discovery_match_and_patch() {
        let raw = json!({
            "title": " Gold Digger ",
            "artist": "Kanye West",
            "album": "",
            "albumArtist": null,
            "year": 2005.9,
            "trackNo": 0,
            "genre": [" Hip-Hop/Rap ", ""],
            "duration": 207.5
        });
        let matched = sanitize_metadata(&raw, true).unwrap();
        assert_eq!(matched["title"], "Gold Digger");
        assert_eq!(matched["year"], 2005);
        assert_eq!(matched["genre"], json!(["Hip-Hop/Rap"]));
        assert_eq!(matched["duration"], 207.5);
        assert!(matched.get("trackNo").is_none());

        let patch = sanitize_metadata(&raw, false).unwrap();
        assert!(patch.get("duration").is_none());
        assert!(sanitize_metadata(&json!({ "title": " " }), false).is_none());
    }

    #[test]
    fn builds_track_payload_for_discovery() {
        let track = json!({
            "id": "track-id",
            "locator": "C:/Music/video.mp4",
            "title": "Song",
            "artist": "Artist",
            "album": "Album",
            "albumArtist": "Artist",
            "genre": ["Pop"],
            "duration": 123.4
        });
        let payload = build_track_payload(&track);
        assert_eq!(payload["isVideo"], true);
        assert_eq!(payload["duration"], 123.4);
        assert_eq!(payload["genre"][0], "Pop");
        let plan = plan_for_track(&track);
        assert!(plan.get("query").is_some());
    }
}

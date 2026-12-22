//! Online cover-art and artist-image selection.
//!
//! The main process fetches raw iTunes Search / Deezer responses; this module
//! normalises the query, tokenises results, scores candidates and returns the
//! best confident image URL. Keeping the matching rules in Rust keeps cover
//! lookup consistent across hosts and reusable from a future Tauri backend.

use crate::discovery::{clean_text, fold_text};
use crate::json::{json_f64, json_string};
use crate::json_parse::{self, Json};
use std::collections::HashSet;

const UNKNOWN_ARTIST: &str = "unknown artist";
const UNKNOWN_ALBUM: &str = "unknown album";

const STOPWORDS: &[&str] = &[
    "song", "songs", "track", "tracks", "audio", "video", "music", "unknown", "artist",
    "album", "the", "and", "feat", "ft", "test", "demo", "untitled", "new", "full", "remix",
    "version",
];

struct Pick {
    url: String,
    id: String,
    ext: String,
    score: f64,
}

fn pick_json(pick: Option<Pick>) -> String {
    match pick {
        Some(pick) => format!(
            "{{\"url\":{},\"id\":{},\"ext\":{},\"score\":{}}}",
            json_string(&pick.url),
            json_string(&pick.id),
            json_string(&pick.ext),
            json_f64(round3(pick.score))
        ),
        None => "null".to_string(),
    }
}

fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

/// Remove `(feat ...)`, `(ft ...)`, `(with ...)` and bracket equivalents,
/// matching the original cover scoring normalisation.
fn strip_feature_brackets(raw: &str) -> String {
    let chars: Vec<(usize, char)> = raw.char_indices().collect();
    let mut out = String::with_capacity(raw.len());
    let mut i = 0;
    while i < chars.len() {
        let (start, ch) = chars[i];
        if ch == '(' || ch == '[' {
            let close = if ch == '(' { ')' } else { ']' };
            if let Some(j) = (i + 1..chars.len()).find(|&k| chars[k].1 == close) {
                let content_start = start + ch.len_utf8();
                let content_end = chars[j].0;
                let lower = raw[content_start..content_end].to_ascii_lowercase();
                if lower.starts_with("feat") || lower.starts_with("ft") || lower.starts_with("with")
                {
                    i = j + 1;
                    continue;
                }
            }
        }
        out.push(ch);
        i += 1;
    }
    out
}

fn cover_tokens(value: &str) -> HashSet<String> {
    let stripped = strip_feature_brackets(value);
    let folded = fold_text(&stripped);
    let mut cleaned = String::with_capacity(folded.len());
    for ch in folded.chars() {
        if ch.is_ascii_alphanumeric() {
            cleaned.push(ch);
        } else {
            cleaned.push(' ');
        }
    }
    cleaned
        .split_whitespace()
        .filter(|token| token.len() > 1 && !STOPWORDS.contains(token))
        .map(|token| token.to_string())
        .collect()
}

fn token_overlap(a: &HashSet<String>, b: &HashSet<String>) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let shared = a.iter().filter(|token| b.contains(*token)).count();
    shared as f64 / a.len().min(b.len()) as f64
}

fn ext_from_url(url: &str) -> String {
    let base = url.split('?').next().unwrap_or(url);
    let tail = base.rsplit('/').next().unwrap_or(base);
    if let Some(dot) = tail.rfind('.') {
        let ext = tail[dot + 1..].to_ascii_lowercase();
        if !ext.is_empty() && ext.bytes().all(|b| b.is_ascii_alphanumeric()) {
            if ext == "jpeg" {
                return "jpg".to_string();
            }
            if matches!(ext.as_str(), "jpg" | "png" | "webp") {
                return ext;
            }
        }
    }
    "jpg".to_string()
}

/// Upscale an iTunes 100px thumbnail to a larger render.
fn itunes_hi_res(url: &str) -> String {
    let bytes = url.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'/' {
            let mut pos = i + 1;
            let first = pos;
            while pos < bytes.len() && bytes[pos].is_ascii_digit() {
                pos += 1;
            }
            if pos > first && matches!(bytes.get(pos), Some(b'x' | b'X')) {
                pos += 1;
                let second = pos;
                while pos < bytes.len() && bytes[pos].is_ascii_digit() {
                    pos += 1;
                }
                if pos > second && bytes.get(pos..pos + 3) == Some(b"bb.") {
                    let mut out = String::with_capacity(url.len() + 8);
                    out.push_str(&url[..i]);
                    out.push_str("/600x600bb.");
                    out.push_str(&url[pos + 3..]);
                    return out;
                }
            }
        }
        i += 1;
    }
    url.to_string()
}

fn pick_itunes(
    root: &Json,
    query_artist: &HashSet<String>,
    query_name: &HashSet<String>,
) -> Option<Pick> {
    if query_name.is_empty() {
        return None;
    }
    let results = root.get("results")?.as_arr()?;
    let mut best: Option<Pick> = None;
    for item in results {
        let Some(artwork) = item.str_of("artworkUrl100").filter(|value| !value.is_empty()) else {
            continue;
        };
        let item_artist = cover_tokens(item.str_of("artistName").unwrap_or(""));
        let collection = item.str_of("collectionName").unwrap_or("");
        let name_raw = if !collection.is_empty() {
            collection
        } else {
            item.str_of("trackName").unwrap_or("")
        };
        let item_name = cover_tokens(name_raw);

        let artist_score = if query_artist.is_empty() {
            1.0
        } else {
            token_overlap(query_artist, &item_artist)
        };
        let name_score = token_overlap(query_name, &item_name);
        let score = if !query_artist.is_empty() {
            if artist_score < 0.5 || name_score < 0.34 {
                continue;
            }
            artist_score * 0.55 + name_score * 0.45
        } else {
            if name_score < 0.6 {
                continue;
            }
            name_score
        };

        let better = match &best {
            None => true,
            Some(existing) => score > existing.score,
        };
        if better {
            let url = itunes_hi_res(artwork);
            let id = item
                .i64_of("collectionId")
                .map(|value| value.to_string())
                .or_else(|| item.i64_of("trackId").map(|value| value.to_string()))
                .unwrap_or_else(|| url.clone());
            let ext = ext_from_url(&url);
            best = Some(Pick {
                url,
                id,
                ext,
                score,
            });
        }
    }
    best.filter(|pick| pick.score >= 0.55)
}

fn pick_deezer(
    root: &Json,
    query_artist: &HashSet<String>,
    query_name: &HashSet<String>,
) -> Option<Pick> {
    if query_name.is_empty() {
        return None;
    }
    let data = root.get("data")?.as_arr()?;
    let mut best: Option<Pick> = None;
    for entry in data {
        let album = entry.get("album");
        let cover = album
            .and_then(|value| {
                value
                    .str_of("cover_xl")
                    .filter(|url| !url.is_empty())
                    .or_else(|| value.str_of("cover_big").filter(|url| !url.is_empty()))
            })
            .filter(|url| !url.is_empty());
        let Some(cover) = cover else {
            continue;
        };
        let artist_name = entry
            .get("artist")
            .and_then(|value| value.str_of("name"))
            .unwrap_or("");
        let name_raw = album
            .and_then(|value| value.str_of("title"))
            .or_else(|| entry.str_of("title"))
            .unwrap_or("");
        let item_artist = cover_tokens(artist_name);
        let item_name = cover_tokens(name_raw);

        let artist_score = if query_artist.is_empty() {
            1.0
        } else {
            token_overlap(query_artist, &item_artist)
        };
        let name_score = token_overlap(query_name, &item_name);
        let score = if !query_artist.is_empty() {
            if artist_score < 0.5 || name_score < 0.34 {
                continue;
            }
            artist_score * 0.55 + name_score * 0.45
        } else {
            if name_score < 0.6 {
                continue;
            }
            name_score
        };

        let better = match &best {
            None => true,
            Some(existing) => score > existing.score,
        };
        if better {
            let id = album
                .and_then(|value| value.i64_of("id"))
                .map(|value| value.to_string())
                .unwrap_or_else(|| cover.to_string());
            let ext = ext_from_url(cover);
            best = Some(Pick {
                url: cover.to_string(),
                id,
                ext,
                score,
            });
        }
    }
    best.filter(|pick| pick.score >= 0.55)
}

fn pick_artist(root: &Json, query_tokens: &HashSet<String>) -> Option<Pick> {
    if query_tokens.is_empty() {
        return None;
    }
    let data = root.get("data")?.as_arr()?;
    let mut best: Option<Pick> = None;
    for entry in data {
        let url = entry
            .str_of("picture_xl")
            .filter(|value| !value.is_empty())
            .or_else(|| entry.str_of("picture_big").filter(|value| !value.is_empty()))
            .or_else(|| {
                entry
                    .str_of("picture_medium")
                    .filter(|value| !value.is_empty())
            });
        let Some(url) = url else {
            continue;
        };
        let score = token_overlap(
            query_tokens,
            &cover_tokens(entry.str_of("name").unwrap_or("")),
        );
        if score <= 0.0 {
            continue;
        }
        let better = match &best {
            None => true,
            Some(existing) => score > existing.score,
        };
        if better {
            let ext = ext_from_url(url);
            best = Some(Pick {
                url: url.to_string(),
                id: String::new(),
                ext,
                score,
            });
        }
    }
    best.filter(|pick| pick.score >= 0.6)
}

fn query_str<'a>(query: Option<&'a Json>, key: &str) -> &'a str {
    query.and_then(|value| value.str_of(key)).unwrap_or("")
}

/// Build the search term and entity for a cover lookup.
/// Input: `{"artist":"...","album":"...","title":"..."}`.
pub fn plan_json(input: &str) -> String {
    let root = json_parse::parse(input).unwrap_or(Json::Null);
    let raw_artist = query_str(Some(&root), "artist");
    let raw_album = query_str(Some(&root), "album");
    let title = query_str(Some(&root), "title");

    let artist = if !raw_artist.is_empty()
        && raw_artist.to_lowercase() != UNKNOWN_ARTIST
    {
        raw_artist
    } else {
        ""
    };
    let album = if !raw_album.is_empty() && raw_album.to_lowercase() != UNKNOWN_ALBUM {
        raw_album
    } else {
        ""
    };
    if artist.is_empty() && album.is_empty() && title.is_empty() {
        return "{\"valid\":false,\"term\":\"\",\"entity\":\"song\"}".to_string();
    }
    let tail = if !album.is_empty() { album } else { title };
    let term = if artist.is_empty() {
        tail.to_string()
    } else if tail.is_empty() {
        artist.to_string()
    } else {
        format!("{} {}", artist, tail)
    };
    let term = clean_text(&term);
    if term.is_empty() {
        return "{\"valid\":false,\"term\":\"\",\"entity\":\"song\"}".to_string();
    }
    let entity = if album.is_empty() { "song" } else { "album" };
    format!(
        "{{\"valid\":true,\"term\":{},\"entity\":{}}}",
        json_string(&term),
        json_string(entity)
    )
}

/// Pick the best image from a raw provider response.
/// Input: `{"mode":"cover"|"artist","provider":"itunes"|"deezer","query":{...},"payload":"<raw>"}`.
/// Output: `null` or `{"url":"...","id":"...","ext":"jpg","score":0.82}`.
pub fn pick_json_from_input(input: &str) -> String {
    let Some(root) = json_parse::parse(input) else {
        return "null".to_string();
    };
    let mode = root.str_of("mode").unwrap_or("");
    let provider = root.str_of("provider").unwrap_or("");
    let query = root.get("query");
    let payload = root.str_of("payload").unwrap_or("");
    let Some(payload_root) = json_parse::parse(payload) else {
        return "null".to_string();
    };

    let pick = if mode == "artist" {
        if provider != "deezer" {
            return "null".to_string();
        }
        pick_artist(&payload_root, &cover_tokens(query_str(query, "name")))
    } else {
        let artist = query_str(query, "artist");
        let album = query_str(query, "album");
        let title = query_str(query, "title");
        let query_artist = cover_tokens(artist);
        let query_name = cover_tokens(if !album.is_empty() { album } else { title });
        if provider == "itunes" {
            pick_itunes(&payload_root, &query_artist, &query_name)
        } else if provider == "deezer" {
            pick_deezer(&payload_root, &query_artist, &query_name)
        } else {
            None
        }
    };
    pick_json(pick)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cover_plan_ignores_placeholders() {
        let plan = plan_json(r#"{"artist":"Unknown Artist","album":"Unknown Album","title":"Dreams"}"#);
        assert!(plan.contains("\"valid\":true"));
        assert!(plan.contains("\"term\":\"Dreams\""));
        assert!(plan.contains("\"entity\":\"song\""));
        let album = plan_json(r#"{"artist":"Fleetwood Mac","album":"Rumours","title":"Dreams"}"#);
        assert!(album.contains("\"term\":\"Fleetwood Mac Rumours\""));
        assert!(album.contains("\"entity\":\"album\""));
    }

    #[test]
    fn normalises_tokens_and_extensions() {
        assert_eq!(strip_feature_brackets("Song (feat. Guest) [Live]"), "Song  [Live]");
        assert_eq!(ext_from_url("https://img/x.jpg?size=1"), "jpg");
        assert_eq!(
            itunes_hi_res("https://img/100x100bb.jpg"),
            "https://img/600x600bb.jpg"
        );
    }

    #[test]
    fn picks_confident_itunes_cover() {
        let payload = r#"{"results":[
          {"artistName":"Other","collectionName":"Dreams","artworkUrl100":"https://img/100x100bb.jpg","collectionId":1},
          {"artistName":"Fleetwood Mac","collectionName":"Rumours","artworkUrl100":"https://img/100x100bb.jpg","collectionId":2}
        ]}"#;
        let input = format!(
            "{{\"mode\":\"cover\",\"provider\":\"itunes\",\"query\":{{\"artist\":\"Fleetwood Mac\",\"album\":\"Rumours\",\"title\":\"Dreams\"}},\"payload\":{}}}",
            json_string(payload)
        );
        let picked = pick_json_from_input(&input);
        assert!(picked.contains("600x600bb.jpg"));
        assert!(picked.contains("\"id\":\"2\""));
    }
}

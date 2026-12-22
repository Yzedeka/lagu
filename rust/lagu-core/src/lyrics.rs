//! Lyrics parsing and online lyric matching.
//!
//! LRC documents (including Enhanced LRC word timings), embedded tag payloads
//! and LRCLIB search responses are all handled here in Rust. The main process
//! only reads files and performs HTTP requests; the parsing, sorting and
//! candidate scoring rules are shared by any host (Electron today, Tauri
//! later).

use crate::discovery::fold_text;
use crate::json::{json_f64, json_string};
use crate::json_parse::{self, Json};
use std::collections::HashSet;

struct Word {
    time: i64,
    text: String,
}

struct Line {
    time: Option<i64>,
    text: String,
    words: Vec<Word>,
}

/// Parse `mm:ss`, `mm:ss.xx` or `mm:ss:xxx` starting at `open` and return the
/// index just past the closing delimiter plus the time in milliseconds.
fn parse_stamp_at(bytes: &[u8], start: usize, open: u8, close: u8) -> Option<(usize, i64)> {
    if bytes.get(start) != Some(&open) {
        return None;
    }
    let mut pos = start + 1;

    let mut minutes: i64 = 0;
    let mut digits = 0;
    while digits < 3 && matches!(bytes.get(pos), Some(b'0'..=b'9')) {
        minutes = minutes * 10 + (bytes[pos] - b'0') as i64;
        pos += 1;
        digits += 1;
    }
    if digits == 0 || bytes.get(pos) != Some(&b':') {
        return None;
    }
    pos += 1;

    let mut seconds: i64 = 0;
    let mut sec_digits = 0;
    while sec_digits < 2 && matches!(bytes.get(pos), Some(b'0'..=b'9')) {
        seconds = seconds * 10 + (bytes[pos] - b'0') as i64;
        pos += 1;
        sec_digits += 1;
    }
    if sec_digits == 0 {
        return None;
    }

    let mut millis: i64 = 0;
    if matches!(bytes.get(pos), Some(b'.' | b':')) {
        let sep = bytes[pos];
        pos += 1;
        let mut frac_digits = 0;
        let mut frac: i64 = 0;
        while frac_digits < 3 && matches!(bytes.get(pos), Some(b'0'..=b'9')) {
            frac = frac * 10 + (bytes[pos] - b'0') as i64;
            pos += 1;
            frac_digits += 1;
        }
        if frac_digits == 0 {
            return None;
        }
        let _ = sep;
        millis = frac * 10_i64.pow((3 - frac_digits) as u32);
    }

    if bytes.get(pos) != Some(&close) {
        return None;
    }
    pos += 1;
    Some((pos, minutes * 60_000 + seconds * 1_000 + millis))
}

fn scan_tags(line: &str, open: u8, close: u8) -> Vec<(usize, usize, i64)> {
    let bytes = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == open {
            if let Some((end, time)) = parse_stamp_at(bytes, i, open, close) {
                out.push((i, end, time));
                i = end;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn remove_spans(line: &str, spans: &[(usize, usize, i64)]) -> String {
    let mut out = String::with_capacity(line.len());
    let mut cursor = 0;
    for &(start, end, _) in spans {
        if start > cursor {
            out.push_str(&line[cursor..start]);
        }
        cursor = end;
    }
    if cursor < line.len() {
        out.push_str(&line[cursor..]);
    }
    out
}

fn is_meta_tag(line: &str) -> bool {
    let bytes = line.as_bytes();
    if bytes.len() < 5 || bytes[0] != b'[' || bytes[bytes.len() - 1] != b']' {
        return false;
    }
    let inner = &line[1..line.len() - 1];
    if inner.contains(']') {
        return false;
    }
    let Some(colon) = inner.find(':') else {
        return false;
    };
    let key = &inner[..colon];
    key.len() >= 2 && key.len() <= 10 && key.bytes().all(|b| b.is_ascii_alphabetic())
}

fn parse_words(content: &str, line_start: Option<i64>) -> Vec<Word> {
    let marks = scan_tags(content, b'<', b'>');
    if marks.is_empty() {
        return Vec::new();
    }
    let mut words = Vec::new();
    let first = marks[0].0;
    let leading = content[..first].trim();
    if !leading.is_empty() {
        words.push(Word {
            time: line_start.unwrap_or(marks[0].2),
            text: leading.to_string(),
        });
    }
    for (i, &(start, end, time)) in marks.iter().enumerate() {
        let next_start = if i + 1 < marks.len() {
            marks[i + 1].0
        } else {
            content.len()
        };
        let _ = start;
        let text = content[end..next_start].trim();
        if !text.is_empty() {
            words.push(Word {
                time,
                text: text.to_string(),
            });
        }
    }
    words
}

fn words_json(words: &[Word]) -> String {
    let mut out = String::from("[");
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"time\":{},\"text\":{}}}",
            word.time,
            json_string(&word.text)
        ));
    }
    out.push(']');
    out
}

fn line_json(line: &Line, with_words: bool) -> String {
    let time = match line.time {
        Some(value) => value.to_string(),
        None => "null".to_string(),
    };
    let mut out = format!(
        "{{\"time\":{},\"text\":{}",
        time,
        json_string(&line.text)
    );
    if with_words && !line.words.is_empty() {
        out.push_str(&format!(",\"words\":{}", words_json(&line.words)));
    }
    out.push('}');
    out
}

fn lines_json(lines: &[Line], with_words: bool) -> String {
    let mut out = String::from("[");
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&line_json(line, with_words));
    }
    out.push(']');
    out
}

/// Parse an LRC document into a `Lyrics`-shaped JSON object (without `source`).
pub fn parse_lrc_json(content: &str) -> String {
    let mut lines: Vec<Line> = Vec::new();
    let mut plain_parts: Vec<String> = Vec::new();
    let mut enhanced = false;

    for raw in content.split('\n') {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let stamps = scan_tags(line, b'[', b']');
        if stamps.is_empty() && is_meta_tag(line) {
            continue;
        }
        let body = remove_spans(line, &stamps);
        let stamp_times: Vec<i64> = stamps.iter().map(|&(_, _, time)| time).collect();
        let words = parse_words(&body, stamp_times.first().copied());
        if !words.is_empty() {
            enhanced = true;
        }
        let text = if words.is_empty() {
            body.trim().to_string()
        } else {
            words
                .iter()
                .map(|word| word.text.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        };
        let times: Vec<i64> = if !stamp_times.is_empty() {
            stamp_times
        } else if !words.is_empty() {
            vec![words[0].time]
        } else {
            Vec::new()
        };

        if times.is_empty() {
            if !text.is_empty() {
                lines.push(Line {
                    time: None,
                    text: text.clone(),
                    words: Vec::new(),
                });
                plain_parts.push(text);
            }
            continue;
        }
        for time in times {
            lines.push(Line {
                time: Some(time),
                text: text.clone(),
                words: if words.is_empty() {
                    Vec::new()
                } else {
                    words
                        .iter()
                        .map(|word| Word {
                            time: word.time,
                            text: word.text.clone(),
                        })
                        .collect()
                },
            });
        }
        if !text.is_empty() {
            plain_parts.push(text);
        }
    }

    let has_timed = lines.iter().any(|line| line.time.is_some());
    let all_timed = !lines.is_empty() && lines.iter().all(|line| line.time.is_some());

    if !has_timed {
        return format!(
            "{{\"synced\":false,\"lines\":[],\"plain\":{}}}",
            json_string(&plain_parts.join("\n"))
        );
    }

    lines.sort_by_key(|line| line.time.unwrap_or(0));

    if !all_timed {
        let plain = lines
            .iter()
            .map(|line| line.text.as_str())
            .filter(|text| !text.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        return format!(
            "{{\"synced\":false,\"lines\":[],\"plain\":{}}}",
            json_string(&plain)
        );
    }

    format!(
        "{{\"synced\":true,\"enhanced\":{},\"lines\":{}}}",
        if enhanced { "true" } else { "false" },
        lines_json(&lines, true)
    )
}

/// Normalise embedded `music-metadata` lyrics tags into a `Lyrics`-shaped
/// JSON object. Returns `{"found":false}` when no tag carries lyrics.
pub fn parse_embedded_json(tags_json: &str) -> String {
    let Some(root) = json_parse::parse(tags_json) else {
        return "{\"found\":false}".to_string();
    };
    let Some(tags) = root.as_arr() else {
        return "{\"found\":false}".to_string();
    };

    for tag in tags {
        let sync_text = tag
            .get("syncText")
            .and_then(|value| value.as_arr())
            .unwrap_or(&[]);
        if !sync_text.is_empty() {
            let mut lines: Vec<Line> = sync_text
                .iter()
                .map(|entry| {
                    let time = entry
                        .get("timestamp")
                        .and_then(|value| value.as_f64())
                        .map(|value| value as i64);
                    let text = entry
                        .str_of("text")
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    Line {
                        time,
                        text,
                        words: Vec::new(),
                    }
                })
                .filter(|line| !line.text.is_empty())
                .collect();
            if !lines.is_empty() && lines.iter().all(|line| line.time.is_some()) {
                lines.sort_by_key(|line| line.time.unwrap_or(0));
                return format!(
                    "{{\"found\":true,\"synced\":true,\"lines\":{}}}",
                    lines_json(&lines, false)
                );
            }
            if !lines.is_empty() {
                let plain = lines
                    .iter()
                    .map(|line| line.text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n");
                return format!(
                    "{{\"found\":true,\"synced\":false,\"lines\":[],\"plain\":{}}}",
                    json_string(&plain)
                );
            }
        }
        if let Some(text) = tag.str_of("text") {
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                return format!(
                    "{{\"found\":true,\"synced\":false,\"lines\":[],\"plain\":{}}}",
                    json_string(trimmed)
                );
            }
        }
    }

    "{\"found\":false}".to_string()
}

// --- online lyrics matching (LRCLIB) --------------------------------------

fn lyric_tokens(value: &str) -> HashSet<String> {
    let folded = fold_text(value);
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
        .filter(|token| token.len() > 1)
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

fn contains_word_tag(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            let mut pos = i + 1;
            let mut min_digits = 0;
            while min_digits < 3 && matches!(bytes.get(pos), Some(b'0'..=b'9')) {
                pos += 1;
                min_digits += 1;
            }
            if min_digits > 0 && bytes.get(pos) == Some(&b':') {
                pos += 1;
                let mut sec_digits = 0;
                while sec_digits < 2 && matches!(bytes.get(pos), Some(b'0'..=b'9')) {
                    pos += 1;
                    sec_digits += 1;
                }
                if sec_digits > 0 {
                    return true;
                }
            }
        }
        i += 1;
    }
    false
}

fn non_empty_str<'a>(item: &'a Json, key: &str) -> Option<&'a str> {
    item.str_of(key).filter(|value| !value.is_empty())
}

fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

/// Pick the best LRCLIB search result for a query. Input JSON:
/// `{"artist":"...","title":"...","duration":123.4,"payload":"<raw array>"}`.
/// Returns `{"found":bool,"empty":bool,"lyrics":"...","score":0.9,...}`.
pub fn pick_search_json(input: &str) -> String {
    let Some(root) = json_parse::parse(input) else {
        return "{\"found\":false,\"empty\":true,\"lyrics\":\"\",\"score\":0.0}".to_string();
    };
    let artist = root.str_of("artist").unwrap_or("");
    let title = root.str_of("title").unwrap_or("");
    let duration = root.f64_of("duration").filter(|value| *value != 0.0);
    let payload = root.str_of("payload").unwrap_or("");

    let Some(list_root) = json_parse::parse(payload) else {
        return "{\"found\":false,\"empty\":true,\"lyrics\":\"\",\"score\":0.0}".to_string();
    };
    let Some(list) = list_root.as_arr() else {
        return "{\"found\":false,\"empty\":true,\"lyrics\":\"\",\"score\":0.0}".to_string();
    };
    if list.is_empty() {
        return "{\"found\":false,\"empty\":true,\"lyrics\":\"\",\"score\":0.0}".to_string();
    }

    let artist_tokens = lyric_tokens(artist);
    let title_tokens = lyric_tokens(title);
    let mut best: Option<(f64, String, bool, bool)> = None;

    for item in list {
        if matches!(item.get("instrumental"), Some(Json::Bool(true))) {
            continue;
        }
        let synced = non_empty_str(item, "syncedLyrics");
        let plain = non_empty_str(item, "plainLyrics");
        if synced.is_none() && plain.is_none() {
            continue;
        }
        let item_artist = lyric_tokens(item.str_of("artistName").unwrap_or(""));
        let item_title = lyric_tokens(item.str_of("trackName").unwrap_or(""));
        let artist_score = token_overlap(&artist_tokens, &item_artist);
        let title_score = token_overlap(&title_tokens, &item_title);
        if !artist_tokens.is_empty() && artist_score < 0.5 {
            continue;
        }
        if !title_tokens.is_empty() && title_score < 0.5 {
            continue;
        }

        let mut score = artist_score * 0.5 + title_score * 0.5;
        let enhanced = synced.map(contains_word_tag).unwrap_or(false);
        if synced.is_some() {
            score += 0.12;
        }
        if enhanced {
            score += 0.2;
        }
        if let (Some(query_duration), Some(item_duration)) =
            (duration, item.f64_of("duration").filter(|value| *value != 0.0))
        {
            let diff = (item_duration - query_duration).abs();
            if diff <= 3.0 {
                score += 0.1;
            } else if diff > 8.0 {
                score -= 0.2;
            }
        }
        if score <= 0.0 {
            continue;
        }

        let chosen = synced
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .or_else(|| {
                plain
                    .map(|value| value.trim().to_string())
                    .filter(|value| !value.is_empty())
            });
        let Some(text) = chosen else {
            continue;
        };
        let pick = (score, text, synced.is_some(), enhanced);
        let better = match &best {
            None => true,
            Some((best_score, _, _, _)) => score > *best_score,
        };
        if better {
            best = Some(pick);
        }
    }

    match best {
        Some((score, lyrics, synced, enhanced)) if score >= 0.55 => format!(
            "{{\"found\":true,\"empty\":false,\"lyrics\":{},\"score\":{},\"synced\":{},\"enhanced\":{}}}",
            json_string(&lyrics),
            json_f64(round3(score)),
            if synced { "true" } else { "false" },
            if enhanced { "true" } else { "false" }
        ),
        Some((score, _, _, _)) => format!(
            "{{\"found\":false,\"empty\":false,\"lyrics\":\"\",\"score\":{}}}",
            json_f64(round3(score))
        ),
        None => {
            "{\"found\":false,\"empty\":false,\"lyrics\":\"\",\"score\":0.0}".to_string()
        }
    }
}

/// Pick lyrics from an LRCLIB exact-match response. Returns the lyrics text or
/// an empty string when the entry is missing, instrumental or lyric-less.
pub fn pick_exact_text(raw: &str) -> String {
    let Some(root) = json_parse::parse(raw) else {
        return String::new();
    };
    if matches!(root.get("instrumental"), Some(Json::Bool(true))) {
        return String::new();
    }
    let synced = non_empty_str(&root, "syncedLyrics").map(|value| value.trim());
    let plain = non_empty_str(&root, "plainLyrics").map(|value| value.trim());
    synced
        .filter(|value| !value.is_empty())
        .or_else(|| plain.filter(|value| !value.is_empty()))
        .unwrap_or("")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_basic_and_enhanced_lrc() {
        let lrc = "[ar:Artist]\n[00:01.50]Hello\n[00:03.00]<00:03.00>World <00:03.50>again\n";
        let parsed = parse_lrc_json(lrc);
        assert!(parsed.contains("\"synced\":true"));
        assert!(parsed.contains("\"enhanced\":true"));
        assert!(parsed.contains("\"time\":1500"));
        assert!(parsed.contains("\"words\""));
    }

    #[test]
    fn plain_lyrics_are_unsynced() {
        let parsed = parse_lrc_json("Line one\nLine two\n");
        assert!(parsed.contains("\"synced\":false"));
        assert!(parsed.contains("Line one\\nLine two"));
    }

    #[test]
    fn embedded_tags_select_first_usable_source() {
        let tags = r#"[{"syncText":[{"timestamp":2000,"text":"Later"},{"timestamp":1000,"text":"Earlier"}]}]"#;
        let parsed = parse_embedded_json(tags);
        assert!(parsed.contains("\"found\":true"));
        assert!(parsed.contains("\"synced\":true"));
        let first = parsed.find("Earlier").unwrap();
        let second = parsed.find("Later").unwrap();
        assert!(first < second);
    }

    #[test]
    fn lyric_matching_prefers_synced_enhanced_and_close_duration() {
        let payload = r#"[
          {"trackName":"Song","artistName":"Artist","duration":210,"plainLyrics":"plain"},
          {"trackName":"Song","artistName":"Artist","duration":211,"syncedLyrics":"<00:01.00>Hello <00:02.00>world"}
        ]"#;
        let input = format!(
            "{{\"artist\":\"Artist\",\"title\":\"Song\",\"duration\":210,\"payload\":{}}}",
            json_string(payload)
        );
        let picked = pick_search_json(&input);
        assert!(picked.contains("\"found\":true"));
        assert!(picked.contains("Hello"));
        assert!(picked.contains("\"enhanced\":true"));
    }
}

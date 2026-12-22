//! Pure metadata helpers: filename inference and folder-art selection.
//!
//! Filesystem reading stays in the host; these functions only inspect names
//! and return the inferred metadata or chosen cover file.

use crate::json::{json_opt_i64, json_string};
use crate::json_parse;

const FOLDER_ART_BASENAMES: &[&str] = &[
    "cover",
    "folder",
    "front",
    "album",
    "albumart",
    "albumartsmall",
    "artwork",
    "thumb",
    "coverart",
    "folderart",
    "poster",
];

const IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "bmp"];

fn split_title_parts(value: &str) -> Vec<String> {
    let chars: Vec<char> = value.chars().collect();
    let mut parts: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut i = 0;
    while i < chars.len() {
        let is_separator = chars[i] == '-'
            && i > 0
            && chars[i - 1].is_whitespace()
            && i + 1 < chars.len()
            && chars[i + 1].is_whitespace();
        if is_separator {
            let trimmed = current.trim_end();
            parts.push(trimmed.to_string());
            current.clear();
            i += 1;
            while i < chars.len() && chars[i].is_whitespace() {
                i += 1;
            }
            continue;
        }
        current.push(chars[i]);
        i += 1;
    }
    parts.push(current);
    parts
}

/// Infer artist/title/track number from patterns such as
/// `"01 - Artist - Title"`, `"Artist - Title"` or `"01. Title"`.
pub fn filename_infer_json(base: &str) -> String {
    let chars: Vec<char> = base.chars().collect();
    let mut rest = base;
    let mut track_no: Option<i64> = None;

    let mut digits = 0;
    while digits < 3 && digits < chars.len() && chars[digits].is_ascii_digit() {
        digits += 1;
    }
    let mut numbered = None;
    if digits > 0 && digits < chars.len() && !chars[digits].is_ascii_digit() {
        let number: i64 = chars[..digits]
            .iter()
            .collect::<String>()
            .parse()
            .unwrap_or(0);
        let mut pos = digits;
        while pos < chars.len() && chars[pos].is_whitespace() {
            pos += 1;
        }
        if pos < chars.len() && matches!(chars[pos], '.' | '-' | '_' | ')') {
            pos += 1;
            while pos < chars.len() && chars[pos].is_whitespace() {
                pos += 1;
            }
            if pos < chars.len() {
                let offset: usize = chars[..pos].iter().map(|ch| ch.len_utf8()).sum();
                numbered = Some((number, &base[offset..]));
            }
        }
    }
    if let Some((number, tail)) = numbered {
        track_no = Some(number);
        rest = tail.trim();
    }

    let parts = split_title_parts(rest);
    if parts.len() >= 2 {
        let artist = parts[0].trim();
        let title = parts[1..].join(" - ");
        let title = title.trim();
        if !artist.is_empty() && !title.is_empty() {
            return format!(
                "{{\"artist\":{},\"title\":{},\"trackNo\":{}}}",
                json_string(artist),
                json_string(title),
                json_opt_i64(track_no)
            );
        }
    }

    let trimmed = rest.trim();
    let title = if trimmed.is_empty() { base } else { trimmed };
    format!(
        "{{\"artist\":null,\"title\":{},\"trackNo\":{}}}",
        json_string(title),
        json_opt_i64(track_no)
    )
}

fn image_stem(name: &str) -> Option<String> {
    let dot = name.rfind('.')?;
    let ext = name[dot + 1..].to_ascii_lowercase();
    if !IMAGE_EXTENSIONS.contains(&ext.as_str()) {
        return None;
    }
    Some(name[..dot].to_lowercase())
}

/// Choose one image file name from a directory listing using the conventional
/// cover-art preference order. Input: `{"names":[...],"preferredStem":"..."}`.
/// Returns a JSON string with the chosen file name, or `null`.
pub fn pick_folder_art_json(input: &str) -> String {
    let Some(root) = json_parse::parse(input) else {
        return "null".to_string();
    };
    let names: Vec<&str> = root
        .get("names")
        .and_then(|value| value.as_arr())
        .map(|items| items.iter().filter_map(|item| item.as_str()).collect())
        .unwrap_or_default();
    let images: Vec<(&str, String)> = names
        .iter()
        .filter_map(|name| image_stem(name).map(|stem| (*name, stem)))
        .collect();

    for base in FOLDER_ART_BASENAMES {
        for (name, stem) in &images {
            if stem == base
                || stem.starts_with(&format!("{}-", base))
                || stem.starts_with(&format!("{}_", base))
            {
                return json_string(name);
            }
        }
    }

    if let Some(preferred) = root.str_of("preferredStem").filter(|value| !value.is_empty()) {
        let wanted = preferred.to_lowercase();
        if let Some((name, _)) = images.iter().find(|(_, stem)| *stem == wanted) {
            return json_string(name);
        }
    }

    if let Some((name, _)) = images.first() {
        return json_string(name);
    }
    "null".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infers_numbered_artist_title_patterns() {
        let parsed = filename_infer_json("01 - Artist - Title");
        assert!(parsed.contains("\"trackNo\":1"));
        assert!(parsed.contains("\"artist\":\"Artist\""));
        assert!(parsed.contains("\"title\":\"Title\""));
        let plain = filename_infer_json("Just A Name");
        assert!(plain.contains("\"title\":\"Just A Name\""));
        assert!(plain.contains("\"artist\":null"));
    }

    #[test]
    fn folder_art_prefers_conventional_names() {
        let input = r#"{"names":["random.jpg","folder-front.png","cover.jpg"],"preferredStem":"Album"}"#;
        assert_eq!(pick_folder_art_json(input), "\"cover.jpg\"");
        let stem = r#"{"names":["random.jpg","Album.png"],"preferredStem":"album"}"#;
        assert_eq!(pick_folder_art_json(stem), "\"Album.png\"");
        let empty = r#"{"names":["readme.txt"],"preferredStem":"album"}"#;
        assert_eq!(pick_folder_art_json(empty), "null");
    }
}

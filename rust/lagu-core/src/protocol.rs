//! Media protocol helpers: MIME types and HTTP Range parsing.
//!
//! Ported from the Node main process so the same logic can back a Tauri
//! asset/custom protocol handler later.

use crate::json_parse::{self, Json};

const MIME_TYPES: &[(&str, &str)] = &[
    ("mp3", "audio/mpeg"),
    ("m4a", "audio/mp4"),
    ("m4b", "audio/mp4"),
    ("mp4", "video/mp4"),
    ("m4v", "video/x-m4v"),
    ("mov", "video/quicktime"),
    ("3gp", "video/3gpp"),
    ("3g2", "video/3gpp2"),
    ("aac", "audio/aac"),
    ("flac", "audio/flac"),
    ("ogg", "audio/ogg"),
    ("oga", "audio/ogg"),
    ("opus", "audio/ogg"),
    ("wav", "audio/wav"),
    ("weba", "audio/webm"),
    ("webm", "audio/webm"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("png", "image/png"),
    ("webp", "image/webp"),
    ("gif", "image/gif"),
    ("bmp", "image/bmp"),
];

/// MIME type for a file path based on its extension.
pub fn mime_for(file_path: &str) -> &'static str {
    let base = file_path
        .rsplit(|ch| ch == '/' || ch == '\\')
        .next()
        .unwrap_or(file_path);
    let extension = match base.rfind('.') {
        Some(0) | None => "",
        Some(index) => &base[index + 1..],
    }
    .to_ascii_lowercase();
    MIME_TYPES
        .iter()
        .find(|(ext, _)| *ext == extension)
        .map(|(_, mime)| *mime)
        .unwrap_or("application/octet-stream")
}

/// Find the first `bytes=<start>-<end>` token in a Range header.
fn find_bytes_range(header: &str) -> Option<(Option<f64>, Option<f64>)> {
    let bytes = header.as_bytes();
    let mut search_from = 0;
    while let Some(relative) = header[search_from..].find("bytes=") {
        let token_start = search_from + relative + "bytes=".len();
        let mut pos = token_start;
        while pos < bytes.len() && bytes[pos].is_ascii_digit() {
            pos += 1;
        }
        let first = &header[token_start..pos];
        if bytes.get(pos) != Some(&b'-') {
            search_from = token_start;
            continue;
        }
        pos += 1;
        let second_start = pos;
        while pos < bytes.len() && bytes[pos].is_ascii_digit() {
            pos += 1;
        }
        let second = &header[second_start..pos];
        let parse_number = |text: &str| -> Option<f64> {
            if text.is_empty() {
                None
            } else {
                text.parse::<f64>().ok()
            }
        };
        return Some((parse_number(first), parse_number(second)));
    }
    None
}

/// Parse a Range header against a file size.
/// Input: `{"range":"bytes=0-99","size":1000}`.
/// Output: `{"status":206|416,"start":0,"end":99}`.
pub fn parse_range_json(input: &str) -> String {
    let root = json_parse::parse(input).unwrap_or(Json::Null);
    let header = root.str_of("range").unwrap_or("");
    let size = root.i64_of("size").unwrap_or(0);
    let size_f = size as f64;

    let mut start: f64 = 0.0;
    let mut end: f64 = size_f - 1.0;

    if let Some((first, second)) = find_bytes_range(header) {
        start = first.unwrap_or(0.0);
        end = second.unwrap_or(size_f - 1.0);
        // `bytes=-N` asks for the final N bytes.
        if first.is_none() && second.is_some() {
            start = (size_f - second.unwrap_or(0.0)).max(0.0);
            end = size_f - 1.0;
        }
    }

    if !start.is_finite() || start < 0.0 {
        start = 0.0;
    }
    if !end.is_finite() || end >= size_f {
        end = size_f - 1.0;
    }
    if start > end {
        return "{\"status\":416,\"start\":0,\"end\":0}".to_string();
    }
    format!(
        "{{\"status\":206,\"start\":{},\"end\":{}}}",
        start as i64, end as i64
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mime_types_cover_media_and_images() {
        assert_eq!(mime_for("/music/song.MP3"), "audio/mpeg");
        assert_eq!(mime_for("C:\\art\\cover.webp"), "image/webp");
        assert_eq!(mime_for("file.unknown"), "application/octet-stream");
    }

    #[test]
    fn parses_ranges_like_the_node_handler() {
        assert_eq!(
            parse_range_json(r#"{"range":"bytes=10-19","size":100}"#),
            "{\"status\":206,\"start\":10,\"end\":19}"
        );
        assert_eq!(
            parse_range_json(r#"{"range":"bytes=-20","size":100}"#),
            "{\"status\":206,\"start\":80,\"end\":99}"
        );
        assert_eq!(
            parse_range_json(r#"{"range":"bytes=50-","size":100}"#),
            "{\"status\":206,\"start\":50,\"end\":99}"
        );
        assert_eq!(
            parse_range_json(r#"{"range":"bytes=90-200","size":100}"#),
            "{\"status\":206,\"start\":90,\"end\":99}"
        );
        assert_eq!(
            parse_range_json(r#"{"range":"bytes=50-10","size":100}"#),
            "{\"status\":416,\"start\":0,\"end\":0}"
        );
    }
}

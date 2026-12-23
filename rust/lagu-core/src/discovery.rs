//! Online metadata discovery.
//!
//! Pure, host-independent logic: builds a search query from a track's tags and
//! duration, parses raw iTunes Search / Deezer payloads, scores candidates
//! against the existing metadata, clusters duplicates across providers and
//! returns a conservative "fill missing fields" patch.
//!
//! The module never performs network I/O itself. A host (Electron's main
//! process today, a Tauri command or Rust service later) executes the search
//! URLs derived from `plan()` and feeds the raw responses back into
//! `evaluate()`. Keeping the matching rules here means every host shares the
//! same behaviour and the rules can be unit tested without a browser.

use crate::json::{json_f64, json_opt_i64, json_string, json_string_array};
use crate::json_parse::{self, Json};
use std::cmp::Ordering;
use std::collections::HashMap;

const QUERY_LIMIT_DEFAULT: usize = 15;
const QUERY_LIMIT_TITLE_ONLY: usize = 25;
const MIN_YEAR: i64 = 1850;
const MAX_YEAR: i64 = 2100;

/// Title token F1 needed before a candidate is considered at all.
const TITLE_GATE: f64 = 0.72;
/// Artist token F1 needed when the track has a known artist.
const ARTIST_GATE: f64 = 0.60;
/// Album similarity needed when only an album (no artist) identifies the track.
const ALBUM_GATE: f64 = 0.50;
/// Final weighted score needed for a match to be accepted.
const SCORE_GATE: f64 = 0.45;

const UNKNOWN_VALUES: &[&str] = &[
    "",
    "unknown",
    "unknown artist",
    "unknown album",
    "unknown title",
    "no artist",
    "no album",
    "n/a",
    "na",
    "none",
    "<unknown>",
];

const TITLE_QUALIFIER_TOKENS: &[&str] = &[
    "remaster",
    "remastered",
    "remastering",
    "live",
    "acoustic",
    "demo",
    "version",
    "edit",
    "mix",
    "radio",
    "extended",
    "club",
    "instrumental",
    "karaoke",
    "explicit",
    "clean",
    "mono",
    "stereo",
    "deluxe",
    "edition",
    "bonus",
    "anniversary",
    "soundtrack",
    "feat",
    "ft",
    "featuring",
    "prod",
    "unplugged",
    "single",
    "video",
    "mv",
    "visualizer",
    "official",
    "hd",
    "hq",
    "4k",
    "8k",
    "lyric",
    "lyrics",
    "audio",
];

const ALBUM_EDITION_TOKENS: &[&str] = &[
    "deluxe",
    "edition",
    "remaster",
    "remastered",
    "expanded",
    "anniversary",
    "bonus",
    "legacy",
    "collector",
    "collectors",
    "special",
    "super",
    "complete",
    "explicit",
    "clean",
    "mono",
    "stereo",
    "reissue",
    "digitally",
];

// ---------------------------------------------------------------------------
// Text helpers
// ---------------------------------------------------------------------------

pub(crate) fn clean_text(value: &str) -> String {
    value
        .replace('\0', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn collapse_spaces(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(crate) fn is_unknown(value: &str) -> bool {
    let lower = clean_text(value).to_lowercase();
    UNKNOWN_VALUES.iter().any(|word| lower == *word)
}

pub(crate) fn fold_text(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.to_lowercase().chars() {
        let code = ch as u32;
        if (0x300..=0x36F).contains(&code) {
            continue; // combining marks left over from decomposed accents
        }
        match ch {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => out.push('a'),
            'æ' => out.push_str("ae"),
            'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => out.push('c'),
            'ď' | 'đ' => out.push('d'),
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => out.push('e'),
            'ğ' | 'ĝ' | 'ġ' | 'ģ' => out.push('g'),
            'ĥ' | 'ħ' => out.push('h'),
            'ì' | 'í' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => out.push('i'),
            'ĵ' => out.push('j'),
            'ķ' => out.push('k'),
            'ĺ' | 'ļ' | 'ľ' | 'ł' => out.push('l'),
            'ñ' | 'ń' | 'ņ' | 'ň' => out.push('n'),
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => out.push('o'),
            'œ' => out.push_str("oe"),
            'ŕ' | 'ŗ' | 'ř' => out.push('r'),
            'ś' | 'ŝ' | 'ş' | 'š' => out.push('s'),
            'ß' => out.push_str("ss"),
            'ţ' | 'ť' | 'ŧ' => out.push('t'),
            'ù' | 'ú' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => out.push('u'),
            'ŵ' => out.push('w'),
            'ý' | 'ÿ' | 'ŷ' => out.push('y'),
            'ź' | 'ż' | 'ž' => out.push('z'),
            other => out.push(other),
        }
    }
    out
}

fn normalize_for_tokens(value: &str) -> String {
    let folded = fold_text(value);
    let mut out = String::with_capacity(folded.len());
    let mut pending_space = false;
    for ch in folded.chars() {
        if ch == '&' {
            if !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
            }
            out.push_str("and ");
            pending_space = false;
        } else if ch == '\'' || ch == '\u{2019}' || ch == '`' {
            // Apostrophes are dropped so "don't" and "dont" tokenize alike.
        } else if ch.is_alphanumeric() {
            if pending_space && !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
            }
            out.push(ch);
            pending_space = false;
        } else {
            pending_space = true;
        }
    }
    out.trim().to_string()
}

fn tokens(value: &str) -> Vec<String> {
    normalize_for_tokens(value)
        .split_whitespace()
        .map(|token| token.to_string())
        .collect()
}

fn strip_leading_the(mut values: Vec<String>) -> Vec<String> {
    if values.len() > 1 && values[0] == "the" {
        values.remove(0);
    }
    values
}

fn token_f1(a: &[String], b: &[String]) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let mut counts: HashMap<&str, i32> = HashMap::new();
    for token in a {
        *counts.entry(token.as_str()).or_insert(0) += 1;
    }
    let mut shared = 0usize;
    for token in b {
        if let Some(count) = counts.get_mut(token.as_str()) {
            if *count > 0 {
                *count -= 1;
                shared += 1;
            }
        }
    }
    if shared == 0 {
        0.0
    } else {
        (2.0 * shared as f64) / (a.len() as f64 + b.len() as f64)
    }
}

fn looks_lowercase(value: &str) -> bool {
    let letters = value.chars().filter(|ch| ch.is_alphabetic()).count();
    letters >= 2 && value == value.to_lowercase() && value.chars().any(|ch| ch.is_lowercase())
}

fn case_only_diff(existing: &str, discovered: &str) -> bool {
    let a = clean_text(existing);
    let b = clean_text(discovered);
    a != b && a.to_lowercase() == b.to_lowercase()
}

// ---------------------------------------------------------------------------
// Edition / version qualifiers
// ---------------------------------------------------------------------------

fn strip_bracket_blocks<F: Fn(&str) -> bool>(raw: &str, should_remove: F) -> String {
    let mut text = raw.trim().to_string();
    loop {
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        let mut removed = false;
        for i in 0..chars.len() {
            let ch = chars[i].1;
            if ch != '(' && ch != '[' {
                continue;
            }
            let close = if ch == '(' { ')' } else { ']' };
            let Some(j) = (i + 1..chars.len()).find(|&k| chars[k].1 == close) else {
                continue;
            };
            let start = chars[i].0;
            let content_start = start + ch.len_utf8();
            let content_end = chars[j].0;
            let end = content_end + chars[j].1.len_utf8();
            if should_remove(&text[content_start..content_end]) {
                let mut next = String::new();
                next.push_str(&text[..start]);
                next.push(' ');
                next.push_str(&text[end..]);
                text = collapse_spaces(&next);
                removed = true;
                break;
            }
        }
        if !removed {
            break;
        }
    }
    text
}

fn is_title_qualifier(content: &str) -> bool {
    let toks = tokens(content);
    let Some(first) = toks.first() else {
        return false;
    };
    if matches!(first.as_str(), "feat" | "ft" | "featuring" | "with") {
        return true;
    }
    toks.iter()
        .any(|token| TITLE_QUALIFIER_TOKENS.contains(&token.as_str()))
}

/// Remove version/edition suffixes such as "(2004 Remaster)", "[Live]" or
/// "- Radio Edit" while keeping parentheticals that are part of the title
/// (for example "Dreams (Will Come Alive)").
fn strip_qualifiers(raw: &str) -> String {
    let mut text = strip_bracket_blocks(raw, is_title_qualifier);

    loop {
        let lower = text.to_ascii_lowercase();
        let mut cut = None;
        for suffix in [
            " m/v",
            " mv",
            " official music video",
            " official video",
            " music video",
            " lyric video",
            " visualizer",
            " audio",
            " hd",
            " hq",
            " 4k",
            " 8k",
        ] {
            if lower.ends_with(suffix) {
                cut = Some(text.len() - suffix.len());
                break;
            }
        }
        match cut {
            Some(len) if len > 0 => text = text[..len].trim().to_string(),
            _ => break,
        }
    }

    loop {
        let Some(pos) = text.rfind(" - ") else {
            break;
        };
        let tail = &text[pos + 3..];
        if is_title_qualifier(tail) {
            text = text[..pos].trim().to_string();
        } else {
            break;
        }
    }

    let lower = text.to_ascii_lowercase();
    for needle in [" feat. ", " feat ", " ft. ", " ft ", " featuring "] {
        if let Some(pos) = lower.find(needle) {
            if pos > 0 {
                text = text[..pos].trim().to_string();
                break;
            }
        }
    }

    collapse_spaces(&text)
}

fn is_album_edition(content: &str) -> bool {
    tokens(content)
        .iter()
        .any(|token| ALBUM_EDITION_TOKENS.contains(&token.as_str()))
}

fn strip_edition_qualifiers(raw: &str) -> String {
    let mut text = strip_bracket_blocks(raw, is_album_edition);
    let lower = text.trim().to_ascii_lowercase();
    for suffix in [" - single", " - ep"] {
        if lower.ends_with(suffix) {
            let keep = text.len().saturating_sub(suffix.len());
            text = text[..keep].trim().to_string();
            break;
        }
    }
    collapse_spaces(&text)
}

fn album_tokens(album: &str) -> Vec<String> {
    strip_leading_the(tokens(&strip_edition_qualifiers(album)))
}

/// Lower is better: original studio albums beat compilations, deluxe editions
/// and singles when choosing which album name to trust.
fn album_penalty(album: &str) -> i32 {
    let mut penalty = 0;
    for token in tokens(album) {
        penalty += match token.as_str() {
            "deluxe" | "expanded" | "remaster" | "remastered" | "anniversary" | "edition"
            | "bonus" | "legacy" | "collector" | "collectors" | "special" | "complete"
            | "greatest" | "hits" | "best" | "essential" | "essentials" | "anthology"
            | "collection" | "compilation" | "singles" | "live" | "single" | "ep"
            | "soundtrack" | "unplugged" | "anthems" | "anthem" | "classics" | "ultimate"
            | "definitive" | "playlist" | "decades" | "favorites" | "favourites"
            | "mixtape" | "sampler" | "sides" => 2,
            "super" | "reissue" | "digitally" | "gold" | "platinum" => 1,
            _ => 0,
        };
    }
    let lower = album.trim().to_ascii_lowercase();
    if lower.ends_with(" - single") || lower.ends_with(" - ep") {
        penalty += 2;
    }
    penalty
}

fn album_similarity(track_album: &str, candidate_album: &str) -> f64 {
    let a = album_tokens(track_album);
    let b = album_tokens(candidate_album);
    token_f1(&a, &b)
}

// ---------------------------------------------------------------------------
// Track input and search plan
// ---------------------------------------------------------------------------

struct TrackInput {
    title: String,
    /// Known artist (falls back to album artist when only that is tagged).
    artist: String,
    /// Known album, or empty when the tag is missing/placeholder.
    album: String,
    raw_album: String,
    raw_album_artist: String,
    year: Option<i64>,
    track_no: Option<i64>,
    genre: Vec<String>,
    duration: Option<f64>,
    is_video: bool,
}

impl TrackInput {
    fn artist_known(&self) -> bool {
        !self.artist.is_empty()
    }
    fn album_known(&self) -> bool {
        !self.album.is_empty()
    }
    fn title_only(&self) -> bool {
        !self.artist_known() && !self.album_known()
    }
}

fn valid_year(year: i64) -> bool {
    (MIN_YEAR..=MAX_YEAR).contains(&year)
}

fn parse_track(value: &Json) -> TrackInput {
    let raw_title = clean_text(value.str_of("title").unwrap_or(""));
    let raw_artist = clean_text(value.str_of("artist").unwrap_or(""));
    let raw_album = clean_text(value.str_of("album").unwrap_or(""));
    let raw_album_artist = clean_text(value.str_of("albumArtist").unwrap_or(""));

    let mut artist = if is_unknown(&raw_artist) {
        String::new()
    } else {
        raw_artist
    };
    if artist.is_empty() && !is_unknown(&raw_album_artist) {
        artist = raw_album_artist.clone();
    }

    let album = if is_unknown(&raw_album) {
        String::new()
    } else {
        raw_album.clone()
    };

    let year = value.i64_of("year").filter(|y| valid_year(*y));
    let track_no = value.i64_of("trackNo").filter(|n| *n > 0);
    let genre = value
        .get("genre")
        .and_then(|g| g.as_arr())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str())
                .map(clean_text)
                .filter(|item| !item.is_empty())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let duration = value.f64_of("duration").filter(|d| *d > 0.0);
    let is_video = matches!(value.get("isVideo"), Some(Json::Bool(true)));

    TrackInput {
        title: raw_title,
        artist,
        album,
        raw_album,
        raw_album_artist,
        year,
        track_no,
        genre,
        duration,
        is_video,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    ArtistTitle,
    TitleAlbum,
    TitleOnly,
}

impl Mode {
    fn as_str(self) -> &'static str {
        match self {
            Mode::ArtistTitle => "artist-title",
            Mode::TitleAlbum => "title-album",
            Mode::TitleOnly => "title-only",
        }
    }
    fn limit(self) -> usize {
        match self {
            Mode::TitleOnly => QUERY_LIMIT_TITLE_ONLY,
            _ => QUERY_LIMIT_DEFAULT,
        }
    }
}

struct Plan {
    mode: Mode,
    query: String,
    title: String,
    artist: String,
    album: String,
    duration: Option<f64>,
    missing: Vec<&'static str>,
    case_hints: Vec<&'static str>,
    needs_lookup: bool,
}

fn missing_fields(track: &TrackInput) -> Vec<&'static str> {
    let mut out = Vec::new();
    if !track.artist_known() {
        out.push("artist");
    }
    if !track.album_known() {
        out.push("album");
    }
    if is_unknown(&track.raw_album_artist) {
        out.push("albumArtist");
    }
    if track.year.is_none() {
        out.push("year");
    }
    if track.track_no.is_none() {
        out.push("trackNo");
    }
    if track.genre.is_empty() {
        out.push("genre");
    }
    out
}

fn case_hints(track: &TrackInput) -> Vec<&'static str> {
    let mut out = Vec::new();
    if !track.title.is_empty() && looks_lowercase(&track.title) {
        out.push("title");
    }
    if track.artist_known() && looks_lowercase(&track.artist) {
        out.push("artist");
    }
    if track.album_known() && looks_lowercase(&track.raw_album) {
        out.push("album");
    }
    if !is_unknown(&track.raw_album_artist) && looks_lowercase(&track.raw_album_artist) {
        out.push("albumArtist");
    }
    out
}

fn build_plan(track: &TrackInput) -> Plan {
    let stripped = strip_qualifiers(&track.title);
    let search_title = if stripped.is_empty() {
        track.title.clone()
    } else {
        stripped
    };

    let mode = if track.is_video {
        Mode::TitleOnly
    } else if track.artist_known() {
        Mode::ArtistTitle
    } else if track.album_known() {
        Mode::TitleAlbum
    } else {
        Mode::TitleOnly
    };

    let query = collapse_spaces(&match mode {
        Mode::ArtistTitle => format!("{} {}", track.artist, search_title),
        Mode::TitleAlbum => format!("{} {}", search_title, track.album),
        Mode::TitleOnly => search_title,
    });

    let missing = missing_fields(track);
    let hints = case_hints(track);
    let needs_lookup = !query.is_empty() && (!missing.is_empty() || !hints.is_empty());

    Plan {
        mode,
        query,
        title: track.title.clone(),
        artist: track.artist.clone(),
        album: track.album.clone(),
        duration: track.duration,
        missing,
        case_hints: hints,
        needs_lookup,
    }
}

fn static_array(values: &[&str]) -> String {
    let owned: Vec<String> = values.iter().map(|value| value.to_string()).collect();
    json_string_array(&owned)
}

pub fn plan_json(input: &str) -> String {
    let Some(value) = json_parse::parse(input) else {
        return format!(
            "{{\"mode\":\"title-only\",\"query\":\"\",\"needsLookup\":false,\"missing\":[],\"caseHints\":[],\"title\":\"\",\"artist\":\"\",\"album\":\"\",\"limit\":{}}}",
            QUERY_LIMIT_DEFAULT
        );
    };
    let track = parse_track(&value);
    let plan = build_plan(&track);
    let duration = match plan.duration {
        Some(value) => json_f64(value),
        None => "null".to_string(),
    };
    format!(
        "{{\"mode\":{},\"query\":{},\"needsLookup\":{},\"missing\":{},\"caseHints\":{},\"title\":{},\"artist\":{},\"album\":{},\"duration\":{},\"limit\":{}}}",
        json_string(plan.mode.as_str()),
        json_string(&plan.query),
        if plan.needs_lookup { "true" } else { "false" },
        static_array(&plan.missing),
        static_array(&plan.case_hints),
        json_string(&plan.title),
        json_string(&plan.artist),
        json_string(&plan.album),
        duration,
        plan.mode.limit()
    )
}

// ---------------------------------------------------------------------------
// Provider parsing
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct Candidate {
    provider: &'static str,
    id: String,
    title: String,
    base_title: String,
    artist: String,
    album: String,
    year: Option<i64>,
    genre: Option<String>,
    track_no: Option<i64>,
    disc_no: Option<i64>,
    duration: Option<f64>,
    popularity: f64,
    order: usize,
}

#[allow(clippy::too_many_arguments)]
fn make_candidate(
    provider: &'static str,
    id: String,
    title: &str,
    artist: &str,
    album: &str,
    year: Option<i64>,
    genre: Option<String>,
    track_no: Option<i64>,
    disc_no: Option<i64>,
    duration: Option<f64>,
    popularity: f64,
    order: usize,
) -> Candidate {
    let title = clean_text(title);
    let base = strip_qualifiers(&title);
    let base_title = if base.is_empty() {
        title.clone()
    } else {
        base
    };
    Candidate {
        provider,
        id,
        title,
        base_title,
        artist: clean_text(artist),
        album: clean_text(album),
        year: year.filter(|value| valid_year(*value)),
        genre: genre
            .map(|value| clean_text(&value))
            .filter(|value| !value.is_empty()),
        track_no: track_no.filter(|value| *value > 0),
        disc_no: disc_no.filter(|value| *value > 0),
        duration: duration.filter(|value| *value > 0.0),
        popularity: popularity.clamp(0.0, 1.0),
        order,
    }
}

fn parse_year_text(value: &str) -> Option<i64> {
    let trimmed = value.trim();
    let head = trimmed
        .split(|ch: char| !ch.is_ascii_digit())
        .find(|part| !part.is_empty())?;
    if head.len() < 4 {
        return None;
    }
    let year = head[..4].parse::<i64>().ok()?;
    if valid_year(year) {
        Some(year)
    } else {
        None
    }
}

fn extract_itunes(raw: &str) -> Vec<Candidate> {
    let Some(root) = json_parse::parse(raw) else {
        return Vec::new();
    };
    let Some(results) = root.get("results").and_then(|value| value.as_arr()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (index, item) in results.iter().enumerate() {
        if let Some(kind) = item.str_of("kind") {
            if kind != "song" {
                continue;
            }
        }
        if let Some(wrapper) = item.str_of("wrapperType") {
            if wrapper != "track" {
                continue;
            }
        }
        let title = clean_text(item.str_of("trackName").unwrap_or(""));
        let artist = clean_text(item.str_of("artistName").unwrap_or(""));
        if title.is_empty() || artist.is_empty() {
            continue;
        }
        let album = item.str_of("collectionName").unwrap_or("");
        let id = item
            .i64_of("trackId")
            .map(|value| value.to_string())
            .or_else(|| item.i64_of("collectionId").map(|value| value.to_string()))
            .unwrap_or_default();
        let year = item.str_of("releaseDate").and_then(parse_year_text);
        let genre = item.str_of("primaryGenreName").map(|value| value.to_string());
        let track_no = item.i64_of("trackNumber");
        let disc_no = item.i64_of("discNumber");
        let duration = item.f64_of("trackTimeMillis").map(|ms| ms / 1000.0);
        // iTunes exposes no popularity figure; relevance order is a mild proxy.
        let popularity = 0.45 / (1.0 + index as f64 * 0.18);
        out.push(make_candidate(
            "itunes",
            id,
            &title,
            &artist,
            album,
            year,
            genre,
            track_no,
            disc_no,
            duration,
            popularity,
            index,
        ));
    }
    out
}

fn extract_deezer(raw: &str) -> Vec<Candidate> {
    let Some(root) = json_parse::parse(raw) else {
        return Vec::new();
    };
    let Some(data) = root.get("data").and_then(|value| value.as_arr()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (index, item) in data.iter().enumerate() {
        let title = clean_text(
            item.str_of("title")
                .or_else(|| item.str_of("title_short"))
                .unwrap_or(""),
        );
        let artist = clean_text(
            item.get("artist")
                .and_then(|value| value.str_of("name"))
                .unwrap_or(""),
        );
        if title.is_empty() || artist.is_empty() {
            continue;
        }
        let album = item
            .get("album")
            .and_then(|value| value.str_of("title"))
            .unwrap_or("");
        let id = item
            .i64_of("id")
            .map(|value| value.to_string())
            .unwrap_or_default();
        let year = item.str_of("release_date").and_then(parse_year_text);
        let track_no = item.i64_of("track_position");
        let disc_no = item.i64_of("disk_number");
        let duration = item.f64_of("duration");
        let rank = item.f64_of("rank").unwrap_or(0.0) / 1_000_000.0;
        let popularity = if rank > 0.0 {
            rank
        } else {
            0.35 / (1.0 + index as f64 * 0.18)
        };
        out.push(make_candidate(
            "deezer",
            id,
            &title,
            &artist,
            album,
            year,
            None,
            track_no,
            disc_no,
            duration,
            popularity,
            index,
        ));
    }
    out
}

/// Fold a `/track/{id}` response into its search candidate (or add it when the
/// search result was filtered out). Deezer search lacks release date, track
/// position and genre, which this endpoint supplies.
fn apply_deezer_detail(candidates: &mut Vec<Candidate>, raw: &str) {
    let Some(root) = json_parse::parse(raw) else {
        return;
    };
    let Some(id) = root.i64_of("id").map(|value| value.to_string()) else {
        return;
    };
    let title = clean_text(root.str_of("title").unwrap_or(""));
    let artist = clean_text(
        root.get("artist")
            .and_then(|value| value.str_of("name"))
            .unwrap_or(""),
    );
    let album = clean_text(
        root.get("album")
            .and_then(|value| value.str_of("title"))
            .unwrap_or(""),
    );
    let year = root.str_of("release_date").and_then(parse_year_text);
    let track_no = root.i64_of("track_position");
    let disc_no = root.i64_of("disk_number");
    let duration = root.f64_of("duration");
    let rank = root.f64_of("rank").map(|value| value / 1_000_000.0);
    let genre = root
        .get("genre")
        .and_then(|value| value.str_of("name"))
        .map(|value| value.to_string());

    if let Some(existing) = candidates
        .iter_mut()
        .find(|candidate| candidate.provider == "deezer" && candidate.id == id)
    {
        if year.is_some() {
            existing.year = year.filter(|value| valid_year(*value));
        }
        if track_no.is_some() {
            existing.track_no = track_no.filter(|value| *value > 0);
        }
        if disc_no.is_some() {
            existing.disc_no = disc_no.filter(|value| *value > 0);
        }
        if duration.is_some() {
            existing.duration = duration.filter(|value| *value > 0.0);
        }
        if rank.is_some() {
            existing.popularity = rank.unwrap_or(existing.popularity).clamp(0.0, 1.0);
        }
        if !album.is_empty() {
            existing.album = album;
        }
        if !artist.is_empty() {
            existing.artist = artist;
        }
        if !title.is_empty() {
            let base = strip_qualifiers(&title);
            existing.base_title = if base.is_empty() {
                title.clone()
            } else {
                base
            };
            existing.title = title;
        }
        if genre.is_some() {
            existing.genre = genre.filter(|value| !value.is_empty());
        }
        return;
    }

    if title.is_empty() || artist.is_empty() {
        return;
    }
    let order = candidates
        .iter()
        .filter(|candidate| candidate.provider == "deezer")
        .count();
    candidates.push(make_candidate(
        "deezer",
        id,
        &title,
        &artist,
        &album,
        year,
        genre,
        track_no,
        disc_no,
        duration,
        rank.unwrap_or(0.35).clamp(0.0, 1.0),
        order,
    ));
}

// ---------------------------------------------------------------------------
// Matching and scoring
// ---------------------------------------------------------------------------

fn drop_featuring(mut values: Vec<String>) -> Vec<String> {
    if let Some(pos) = values.iter().position(|token| {
        matches!(
            token.as_str(),
            "feat" | "ft" | "featuring" | "with"
        )
    }) {
        if pos > 0 {
            values.truncate(pos);
        }
    }
    values
}

fn credit_extends(base: &[String], full: &[String]) -> bool {
    if base.is_empty() || full.len() <= base.len() || !full.starts_with(base) {
        return false;
    }
    matches!(
        full[base.len()].as_str(),
        "and" | "with" | "x" | "feat" | "ft" | "featuring"
    )
}

fn artist_similarity(track_artist: &str, candidate_artist: &str) -> f64 {
    let a = strip_leading_the(tokens(track_artist));
    let b = strip_leading_the(tokens(candidate_artist));
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    if a == b {
        return 1.0;
    }
    let a_main = drop_featuring(a.clone());
    let b_main = drop_featuring(b.clone());
    let mut best = token_f1(&a, &b).max(token_f1(&a_main, &b_main));
    if credit_extends(&a_main, &b_main) || credit_extends(&b_main, &a_main) {
        best = best.max(0.90);
    }

    // "A & B" tokenizes to [a, and, b]; a candidate for just one collaborator
    // should still count as a strong artist match.
    let mut segments: Vec<Vec<String>> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    for token in &a_main {
        if token == "and" {
            if !current.is_empty() {
                segments.push(current.clone());
                current.clear();
            }
        } else {
            current.push(token.clone());
        }
    }
    if !current.is_empty() {
        segments.push(current);
    }
    if segments.len() > 1 {
        for segment in &segments {
            if *segment == b_main || *segment == b {
                best = best.max(0.90);
            }
        }
    }
    // The track artist is contained in a longer candidate credit line
    // ("Fleetwood Mac" vs "Fleetwood Mac & Friends").
    if a_main.len() >= 2 && a_main.iter().all(|token| b_main.contains(token)) {
        best = best.max(0.78);
    }
    best
}

fn title_similarity(track_title: &str, candidate_base: &str) -> f64 {
    let stripped = strip_qualifiers(track_title);
    let query_tokens = if stripped.is_empty() {
        tokens(track_title)
    } else {
        tokens(&stripped)
    };
    let candidate_tokens = tokens(candidate_base);
    if query_tokens.is_empty() || candidate_tokens.is_empty() {
        return 0.0;
    }
    let raw_tokens = tokens(track_title);
    token_f1(&query_tokens, &candidate_tokens).max(token_f1(&raw_tokens, &candidate_tokens))
}

fn duration_tolerance(title_only: bool) -> f64 {
    if title_only {
        8.0
    } else {
        12.0
    }
}

/// `Ok(None)` means the comparison is not possible (missing/very short
/// durations). `Err(())` means the candidate is too far off in length.
fn duration_quality(
    track_duration: Option<f64>,
    candidate_duration: Option<f64>,
    title_only: bool,
) -> Result<Option<f64>, ()> {
    let (Some(track), Some(candidate)) = (track_duration, candidate_duration) else {
        return Ok(None);
    };
    if track < 10.0 || candidate < 5.0 {
        return Ok(None);
    }
    let mut tolerance = duration_tolerance(title_only);
    if track <= 25.0 {
        tolerance = tolerance.min(4.0).max(2.0);
    }
    let diff = (track - candidate).abs();
    if diff > tolerance {
        return Err(());
    }
    Ok(Some((1.0 - diff / tolerance).clamp(0.0, 1.0)))
}

/// Music videos often include an intro or outro, so duration is a soft signal
/// instead of a hard gate.
fn video_duration_quality(track_duration: Option<f64>, candidate_duration: Option<f64>) -> Option<f64> {
    let (Some(track), Some(candidate)) = (track_duration, candidate_duration) else {
        return None;
    };
    if track < 10.0 || candidate < 5.0 {
        return None;
    }
    let tolerance = 120.0;
    let diff = (track - candidate).abs();
    Some((1.0 - diff / tolerance).clamp(0.0, 1.0))
}

fn same_recording(a: &Candidate, b: &Candidate) -> bool {
    let title_sim = token_f1(&tokens(&a.base_title), &tokens(&b.base_title));
    if title_sim < 0.9 {
        return false;
    }
    if artist_similarity(&a.artist, &b.artist) < 0.85 {
        return false;
    }
    if let (Some(da), Some(db)) = (a.duration, b.duration) {
        if (da - db).abs() > 4.0 {
            return false;
        }
    }
    true
}

fn build_clusters(candidates: &[Candidate]) -> Vec<Vec<usize>> {
    let mut clusters: Vec<Vec<usize>> = Vec::new();
    for (index, candidate) in candidates.iter().enumerate() {
        let mut placed = false;
        for cluster in clusters.iter_mut() {
            if cluster
                .iter()
                .any(|&other| same_recording(&candidates[other], candidate))
            {
                cluster.push(index);
                placed = true;
                break;
            }
        }
        if !placed {
            clusters.push(vec![index]);
        }
    }
    clusters
}

struct Matched {
    base_title: String,
    artist: String,
    album: String,
    album_match: f64,
    album_penalty: i32,
    year: Option<i64>,
    track_no: Option<i64>,
    genre: Option<String>,
    duration: Option<f64>,
    provider: &'static str,
    provider_id: String,
    deezer_id: Option<String>,
    popularity: f64,
}

fn provider_rank(candidate: &Candidate) -> u8 {
    if candidate.provider == "deezer" {
        1
    } else {
        0
    }
}

fn summarize_cluster(cluster: &[usize], candidates: &[Candidate], track: &TrackInput) -> Matched {
    let primary_idx = *cluster
        .iter()
        .max_by(|&&a, &&b| {
            let ca = &candidates[a];
            let cb = &candidates[b];
            ca.popularity
                .partial_cmp(&cb.popularity)
                .unwrap_or(Ordering::Equal)
                .then_with(|| provider_rank(ca).cmp(&provider_rank(cb)))
                .then_with(|| cb.order.cmp(&ca.order))
        })
        .unwrap_or(&cluster[0]);
    let primary = &candidates[primary_idx];

    // Pick the album name to trust. Candidates are grouped by their cleaned
    // album name (edition suffixes removed) so all releases of the same album
    // from both providers reinforce each other. A group matching the track's
    // existing album wins; otherwise prefer clean studio albums over
    // compilations and singles, then the group with the strongest combined
    // popularity.
    struct AlbumGroup {
        key: String,
        display: String,
        penalty: i32,
        popularity: f64,
        tier: i32,
        best_idx: usize,
        best_pop: f64,
    }
    let mut album_groups: Vec<AlbumGroup> = Vec::new();
    for &index in cluster {
        let candidate = &candidates[index];
        if candidate.album.is_empty() || is_unknown(&candidate.album) {
            continue;
        }
        let cleaned = strip_edition_qualifiers(&candidate.album);
        if cleaned.is_empty() || is_unknown(&cleaned) {
            continue;
        }
        let tokens = album_tokens(&cleaned);
        if tokens.is_empty() {
            continue;
        }
        let key = tokens.join(" ");
        let tier = if track.album.is_empty() {
            0
        } else {
            let sim = album_similarity(&track.album, &cleaned);
            if sim >= 0.75 {
                2
            } else if sim >= 0.40 {
                1
            } else {
                0
            }
        };
        let penalty = album_penalty(&candidate.album);
        if let Some(group) = album_groups.iter_mut().find(|group| group.key == key) {
            group.penalty = group.penalty.min(penalty);
            group.popularity += candidate.popularity;
            if tier > group.tier {
                group.tier = tier;
            }
            if candidate.popularity > group.best_pop {
                group.best_pop = candidate.popularity;
                group.best_idx = index;
                group.display = cleaned;
            }
        } else {
            album_groups.push(AlbumGroup {
                key,
                display: cleaned,
                penalty,
                popularity: candidate.popularity,
                tier,
                best_idx: index,
                best_pop: candidate.popularity,
            });
        }
    }
    let best_group = album_groups.into_iter().max_by(|a, b| {
        let score = |group: &AlbumGroup| group.popularity - group.penalty as f64 * 0.25;
        a.tier
            .cmp(&b.tier)
            .then_with(|| score(a).partial_cmp(&score(b)).unwrap_or(Ordering::Equal))
            .then_with(|| {
                a.best_pop
                    .partial_cmp(&b.best_pop)
                    .unwrap_or(Ordering::Equal)
            })
    });
    let (album_candidate_idx, album, group_penalty) = match best_group {
        Some(group) => (Some(group.best_idx), group.display, Some(group.penalty)),
        None => {
            let cleaned = strip_edition_qualifiers(&primary.album);
            let album = if cleaned.is_empty() || is_unknown(&cleaned) {
                String::new()
            } else {
                cleaned
            };
            (None, album, None)
        }
    };
    let album_candidate = album_candidate_idx.map(|index| &candidates[index]);
    // Show the canonical album name without edition suffixes such as
    // "(Super Deluxe)" or "- Single"; the edition choice still guides year and
    // track number below.
    let chosen_album_tokens = if album.is_empty() {
        Vec::new()
    } else {
        album_tokens(&album)
    };
    let album_match = if track.album.is_empty() || album.is_empty() {
        0.0
    } else {
        album_similarity(&track.album, &album)
    };

    // Prefer the earliest release year among candidates for the chosen album:
    // deluxe and anniversary reissues often carry the reissue date while the
    // original release (or another provider) keeps the first release year.
    let mut year: Option<i64> = None;
    if !chosen_album_tokens.is_empty() {
        for &index in cluster {
            let candidate = &candidates[index];
            if candidate.album.is_empty() || is_unknown(&candidate.album) {
                continue;
            }
            if album_tokens(&candidate.album) == chosen_album_tokens {
                if let Some(value) = candidate.year {
                    year = Some(match year {
                        Some(current) => current.min(value),
                        None => value,
                    });
                }
            }
        }
    }
    if year.is_none() {
        year = album_candidate.and_then(|candidate| candidate.year);
    }
    if year.is_none() {
        year = primary.year;
    }
    if year.is_none() {
        year = cluster.iter().filter_map(|&i| candidates[i].year).min();
    }

    let mut track_no = album_candidate.and_then(|candidate| candidate.track_no);
    if track_no.is_none() {
        for &index in cluster {
            let candidate = &candidates[index];
            if candidate.track_no.is_some()
                && !candidate.album.is_empty()
                && !chosen_album_tokens.is_empty()
                && album_tokens(&candidate.album) == chosen_album_tokens
            {
                track_no = candidate.track_no;
                break;
            }
        }
    }
    if track_no.is_none() && album_candidate.is_none() {
        track_no = primary.track_no.or_else(|| {
            cluster
                .iter()
                .filter_map(|&i| candidates[i].track_no)
                .next()
        });
    }

    let genre = album_candidate
        .and_then(|candidate| candidate.genre.clone())
        .or_else(|| primary.genre.clone())
        .or_else(|| {
            cluster
                .iter()
                .filter_map(|&i| candidates[i].genre.clone())
                .next()
        });

    let mut base_title = primary.base_title.clone();
    if base_title.is_empty() {
        base_title = primary.title.clone();
    }
    if looks_lowercase(&base_title) {
        if let Some(proper) = cluster
            .iter()
            .map(|&i| &candidates[i].base_title)
            .find(|value| !value.is_empty() && !looks_lowercase(value))
        {
            base_title = proper.clone();
        }
    }

    let mut artist = primary.artist.clone();
    if looks_lowercase(&artist) {
        if let Some(proper) = cluster
            .iter()
            .map(|&i| &candidates[i].artist)
            .find(|value| !value.is_empty() && !looks_lowercase(value))
        {
            artist = proper.clone();
        }
    }

    let has_itunes = cluster
        .iter()
        .any(|&i| candidates[i].provider == "itunes");
    let has_deezer = cluster
        .iter()
        .any(|&i| candidates[i].provider == "deezer");
    let provider = if has_itunes && has_deezer {
        "merged"
    } else if has_deezer {
        "deezer"
    } else {
        "itunes"
    };
    let provider_id = if !primary.id.is_empty() {
        primary.id.clone()
    } else {
        cluster
            .iter()
            .map(|&i| &candidates[i].id)
            .find(|id| !id.is_empty())
            .cloned()
            .unwrap_or_default()
    };
    let deezer_id = album_candidate
        .filter(|candidate| candidate.provider == "deezer" && !candidate.id.is_empty())
        .map(|candidate| candidate.id.clone())
        .or_else(|| {
            cluster
                .iter()
                .filter(|&&i| {
                    candidates[i].provider == "deezer" && !candidates[i].id.is_empty()
                })
                .max_by(|&&a, &&b| {
                    candidates[a]
                        .popularity
                        .partial_cmp(&candidates[b].popularity)
                        .unwrap_or(Ordering::Equal)
                        .then_with(|| candidates[b].order.cmp(&candidates[a].order))
                })
                .map(|&i| candidates[i].id.clone())
        });

    let duration = album_candidate
        .and_then(|candidate| candidate.duration)
        .or(primary.duration)
        .or_else(|| {
            cluster
                .iter()
                .filter_map(|&i| candidates[i].duration)
                .next()
        });

    let popularity = cluster
        .iter()
        .map(|&i| candidates[i].popularity)
        .fold(0.0_f64, f64::max);

    let album_penalty_value = group_penalty
        .unwrap_or_else(|| if album.is_empty() { 0 } else { album_penalty(&album) });

    Matched {
        base_title,
        artist,
        album,
        album_match,
        album_penalty: album_penalty_value,
        year,
        track_no,
        genre,
        duration,
        provider,
        provider_id,
        deezer_id,
        popularity,
    }
}

struct Evaluation {
    score: f64,
}

fn evaluate_cluster(matched: &Matched, track: &TrackInput) -> Result<Evaluation, &'static str> {
    let title_sim = title_similarity(&track.title, &matched.base_title);
    if title_sim < TITLE_GATE {
        return Err("title");
    }

    let artist_known = track.artist_known();
    let artist_sim = if artist_known {
        let sim = artist_similarity(&track.artist, &matched.artist);
        // Video uploads often carry a channel name instead of the recording
        // artist (for example "officialpsy" instead of "Psy"). A strong title
        // match keeps the candidate alive while artist stays a soft signal.
        let gate_passed = sim >= ARTIST_GATE || (track.is_video && title_sim >= TITLE_GATE);
        if !gate_passed {
            return Err("artist");
        }
        sim
    } else {
        0.0
    };

    let album_known = track.album_known();
    if !artist_known && album_known && matched.album_match < ALBUM_GATE {
        return Err("album");
    }

    let title_only = track.title_only();
    let duration_q = if track.is_video {
        video_duration_quality(track.duration, matched.duration)
    } else {
        match duration_quality(track.duration, matched.duration, title_only) {
            Ok(value) => value,
            Err(()) => return Err("duration"),
        }
    };

    let popularity = matched.popularity.clamp(0.0, 1.0);
    let mut weighted = 0.0;
    let mut weights = 0.0;
    let mut add = |value: f64, weight: f64| {
        weighted += value.clamp(0.0, 1.0) * weight;
        weights += weight;
    };

    if track.is_video {
        add(title_sim, 0.55);
        if artist_known {
            add(artist_sim, 0.15);
        }
        if album_known {
            add(matched.album_match, 0.10);
        }
        add(popularity, 0.15);
        if let Some(quality) = duration_q {
            add(quality, 0.10);
        }
    } else if artist_known {
        add(title_sim, 0.50);
        add(artist_sim, 0.30);
        if album_known {
            add(matched.album_match, 0.10);
        }
        add(popularity, 0.15);
        if let Some(quality) = duration_q {
            add(quality, 0.25);
        }
    } else if album_known {
        add(title_sim, 0.50);
        add(matched.album_match, 0.30);
        add(popularity, 0.15);
        if let Some(quality) = duration_q {
            add(quality, 0.25);
        }
    } else {
        // Title-only: the most popular matching song wins, with song length
        // breaking ties when the file's duration is known.
        add(title_sim, 0.55);
        add(popularity, 0.35);
        if let Some(quality) = duration_q {
            add(quality, 0.40);
        }
    }

    let base_score = if weights > 0.0 {
        weighted / weights
    } else {
        0.0
    };
    // Prefer original studio albums slightly over compilations / deluxe reissues.
    let penalty = matched.album_penalty.min(6) as f64;
    let score = (base_score - penalty * 0.004).clamp(0.0, 1.0);
    Ok(Evaluation { score })
}

// ---------------------------------------------------------------------------
// Patch assembly
// ---------------------------------------------------------------------------

#[derive(Default)]
struct MediaPatch {
    title: Option<String>,
    artist: Option<String>,
    album: Option<String>,
    album_artist: Option<String>,
    year: Option<i64>,
    track_no: Option<i64>,
    genre: Option<Vec<String>>,
}

impl MediaPatch {
    fn filled_fields(&self) -> Vec<&'static str> {
        let mut fields = Vec::new();
        if self.title.is_some() {
            fields.push("title");
        }
        if self.artist.is_some() {
            fields.push("artist");
        }
        if self.album.is_some() {
            fields.push("album");
        }
        if self.album_artist.is_some() {
            fields.push("albumArtist");
        }
        if self.year.is_some() {
            fields.push("year");
        }
        if self.track_no.is_some() {
            fields.push("trackNo");
        }
        if self.genre.is_some() {
            fields.push("genre");
        }
        fields
    }

    fn json(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if let Some(value) = &self.title {
            parts.push(format!("\"title\":{}", json_string(value)));
        }
        if let Some(value) = &self.artist {
            parts.push(format!("\"artist\":{}", json_string(value)));
        }
        if let Some(value) = &self.album {
            parts.push(format!("\"album\":{}", json_string(value)));
        }
        if let Some(value) = &self.album_artist {
            parts.push(format!("\"albumArtist\":{}", json_string(value)));
        }
        if let Some(value) = self.year {
            parts.push(format!("\"year\":{}", value));
        }
        if let Some(value) = self.track_no {
            parts.push(format!("\"trackNo\":{}", value));
        }
        if let Some(value) = &self.genre {
            parts.push(format!("\"genre\":{}", json_string_array(value)));
        }
        format!("{{{}}}", parts.join(","))
    }
}

fn build_patch(track: &TrackInput, matched: &Matched, overwrite: bool) -> MediaPatch {
    let mut patch = MediaPatch::default();
    let album_compatible = !track.album_known() || matched.album_match >= ALBUM_GATE;

    // Title: only fix capitalization by default; replace outright on overwrite.
    if !matched.base_title.is_empty() {
        if track.title.is_empty() {
            if overwrite {
                patch.title = Some(matched.base_title.clone());
            }
        } else if overwrite {
            if matched.base_title != track.title {
                patch.title = Some(matched.base_title.clone());
            }
        } else if track.is_video {
            if matched.base_title != track.title {
                patch.title = Some(matched.base_title.clone());
            }
        } else if case_only_diff(&track.title, &matched.base_title) {
            patch.title = Some(matched.base_title.clone());
        }
    }

    // Artist.
    if !matched.artist.is_empty() {
        if !track.artist_known() {
            patch.artist = Some(matched.artist.clone());
        } else if overwrite {
            if matched.artist != track.artist {
                patch.artist = Some(matched.artist.clone());
            }
        } else if case_only_diff(&track.artist, &matched.artist) {
            patch.artist = Some(matched.artist.clone());
        } else if track.is_video
            && matched.artist != track.artist
            && artist_similarity(&track.artist, &matched.artist) < ARTIST_GATE
        {
            // Video tags often contain the upload channel name instead of the
            // recording artist; replace it when the song title matched.
            patch.artist = Some(matched.artist.clone());
        }
    }

    // Album.
    if !matched.album.is_empty() && !is_unknown(&matched.album) {
        if !track.album_known() {
            patch.album = Some(matched.album.clone());
        } else if overwrite {
            if matched.album != track.raw_album {
                patch.album = Some(matched.album.clone());
            }
        } else if case_only_diff(&track.raw_album, &matched.album) {
            patch.album = Some(matched.album.clone());
        }
    }

    // Album artist follows the matched artist when missing, lowercase or
    // overwriting.
    if !matched.artist.is_empty() {
        if is_unknown(&track.raw_album_artist) {
            patch.album_artist = Some(matched.artist.clone());
        } else if overwrite {
            if matched.artist != track.raw_album_artist {
                patch.album_artist = Some(matched.artist.clone());
            }
        } else if case_only_diff(&track.raw_album_artist, &matched.artist) {
            patch.album_artist = Some(matched.artist.clone());
        } else if track.is_video
            && matched.artist != track.raw_album_artist
            && artist_similarity(&track.raw_album_artist, &matched.artist) < ARTIST_GATE
        {
            patch.album_artist = Some(matched.artist.clone());
        }
    }

    // Year.
    if let Some(year) = matched.year {
        if track.year.is_none() {
            patch.year = Some(year);
        } else if overwrite && track.year != Some(year) {
            patch.year = Some(year);
        }
    }

    // Track number is album-specific: only fill it when the album is missing
    // or the candidate agrees with the album we already have.
    if let Some(track_no) = matched.track_no {
        if track.track_no.is_none() {
            if album_compatible {
                patch.track_no = Some(track_no);
            }
        } else if overwrite && album_compatible && track.track_no != Some(track_no) {
            patch.track_no = Some(track_no);
        }
    }

    // Genre.
    if let Some(genre) = &matched.genre {
        if !genre.is_empty() {
            let value = vec![genre.clone()];
            if track.genre.is_empty() {
                patch.genre = Some(value);
            } else if overwrite && track.genre != value {
                patch.genre = Some(value);
            }
        }
    }

    patch
}

fn detail_request(
    track: &TrackInput,
    matched: &Matched,
    patch: &MediaPatch,
    has_detail: bool,
) -> Option<String> {
    if has_detail {
        return None;
    }
    let id = matched.deezer_id.as_ref()?;
    let album_compatible = !track.album_known() || matched.album_match >= ALBUM_GATE;
    let need_year = track.year.is_none() && patch.year.is_none();
    let need_track_no = track.track_no.is_none() && album_compatible && patch.track_no.is_none();
    let need_album = !track.album_known() && patch.album.is_none();
    if need_year || need_track_no || need_album {
        Some(id.clone())
    } else {
        None
    }
}

fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

fn match_json(matched: &Matched) -> String {
    let genres: Vec<String> = matched.genre.iter().cloned().collect();
    let duration = match matched.duration {
        Some(value) => json_f64(value),
        None => "null".to_string(),
    };
    format!(
        "{{\"title\":{},\"artist\":{},\"album\":{},\"albumArtist\":{},\"year\":{},\"trackNo\":{},\"genre\":{},\"duration\":{}}}",
        json_string(&matched.base_title),
        json_string(&matched.artist),
        json_string(&matched.album),
        json_string(&matched.artist),
        json_opt_i64(matched.year),
        json_opt_i64(matched.track_no),
        json_string_array(&genres),
        duration
    )
}

fn not_found(reason: &str, confidence: f64) -> String {
    format!(
        "{{\"found\":false,\"reason\":{},\"confidence\":{},\"match\":null,\"patch\":{{}},\"filled\":[],\"detail\":null}}",
        json_string(reason),
        json_f64(round3(confidence))
    )
}

/// Evaluate provider responses for a track.
///
/// Input shape:
/// ```json
/// {
///   "track": { "title": "...", "artist": "...", "album": "...", "albumArtist": "...",
///              "year": 0, "trackNo": 0, "genre": [], "duration": 210.5 },
///   "overwrite": false,
///   "sources": { "itunes": "<raw>", "deezer": "<raw>", "deezerDetail": "<raw>" }
/// }
/// ```
pub fn evaluate_json(input: &str) -> String {
    let Some(root) = json_parse::parse(input) else {
        return not_found("invalid-input", 0.0);
    };
    let null = Json::Null;
    let track = parse_track(root.get("track").unwrap_or(&null));
    let overwrite = matches!(root.get("overwrite"), Some(Json::Bool(true)));

    let sources = root.get("sources");
    let itunes_raw = sources
        .and_then(|value| value.str_of("itunes"))
        .unwrap_or("");
    let deezer_raw = sources
        .and_then(|value| value.str_of("deezer"))
        .unwrap_or("");
    let detail_raw = sources
        .and_then(|value| value.str_of("deezerDetail"))
        .unwrap_or("");
    let has_detail = !detail_raw.is_empty();

    let mut candidates = extract_itunes(itunes_raw);
    let mut deezer_candidates = extract_deezer(deezer_raw);
    if has_detail {
        apply_deezer_detail(&mut deezer_candidates, detail_raw);
    }
    candidates.extend(deezer_candidates);

    if candidates.is_empty() {
        let reason = if itunes_raw.is_empty() && deezer_raw.is_empty() {
            "no-source"
        } else {
            "no-candidates"
        };
        return not_found(reason, 0.0);
    }

    let clusters = build_clusters(&candidates);
    let mut best: Option<(f64, Matched)> = None;
    let mut title_failures = 0usize;
    let mut artist_failures = 0usize;
    let mut album_failures = 0usize;
    let mut duration_failures = 0usize;
    let mut low_scores = 0usize;

    for cluster in &clusters {
        let matched = summarize_cluster(cluster, &candidates, &track);
        match evaluate_cluster(&matched, &track) {
            Ok(evaluation) => {
                if evaluation.score >= SCORE_GATE {
                    let better = match &best {
                        None => true,
                        Some((score, existing)) => {
                            evaluation.score > *score + 1e-9
                                || ((evaluation.score - *score).abs() <= 1e-9
                                    && matched.popularity > existing.popularity)
                        }
                    };
                    if better {
                        best = Some((evaluation.score, matched));
                    }
                } else {
                    low_scores += 1;
                }
            }
            Err("title") => title_failures += 1,
            Err("artist") => artist_failures += 1,
            Err("album") => album_failures += 1,
            Err("duration") => duration_failures += 1,
            Err(_) => {}
        }
    }

    let Some((score, matched)) = best else {
        let reason = if duration_failures > 0 {
            "duration-mismatch"
        } else if artist_failures > 0 && title_failures == 0 && album_failures == 0 {
            "artist-mismatch"
        } else if album_failures > 0 && title_failures == 0 && artist_failures == 0 {
            "album-mismatch"
        } else if low_scores > 0 && title_failures == 0 {
            "low-confidence"
        } else {
            "no-strong-match"
        };
        return not_found(reason, 0.0);
    };

    let patch = build_patch(&track, &matched, overwrite);
    let filled = patch.filled_fields();
    let detail = detail_request(&track, &matched, &patch, has_detail);
    let detail_json = match detail {
        Some(id) => format!(
            "{{\"provider\":\"deezer\",\"id\":{}}}",
            json_string(&id)
        ),
        None => "null".to_string(),
    };

    format!(
        "{{\"found\":true,\"reason\":\"matched\",\"confidence\":{},\"provider\":{},\"providerId\":{},\"match\":{},\"patch\":{},\"filled\":{},\"detail\":{}}}",
        json_f64(round3(score)),
        json_string(matched.provider),
        json_string(&matched.provider_id),
        match_json(&matched),
        patch.json(),
        static_array(&filled),
        detail_json
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_version_qualifiers_but_keeps_real_title_parts() {
        assert_eq!(strip_qualifiers("Dreams (2004 Remaster)"), "Dreams");
        assert_eq!(strip_qualifiers("Dreams (Remastered 2026)"), "Dreams");
        assert_eq!(strip_qualifiers("Dreams (Live at the Forum)"), "Dreams");
        assert_eq!(strip_qualifiers("Song - Radio Edit"), "Song");
        assert_eq!(strip_qualifiers("Song (feat. Guest)"), "Song");
        assert_eq!(
            strip_qualifiers("Dreams (Will Come Alive)"),
            "Dreams (Will Come Alive)"
        );
        assert_eq!(strip_qualifiers("Song (Official Video)"), "Song");
        assert_eq!(strip_qualifiers("Song - Official Music Video"), "Song");
        assert_eq!(strip_qualifiers("Song M/V"), "Song");
    }

    #[test]
    fn token_matching_handles_accents_and_ampersands() {
        assert_eq!(tokens("Beyoncé"), tokens("Beyonce"));
        assert_eq!(tokens("Simon & Garfunkel"), tokens("Simon and Garfunkel"));
        assert_eq!(tokens("Don't Stop"), vec!["dont", "stop"]);
        assert!((artist_similarity("Fleetwood Mac", "Fleetwood Mac") - 1.0).abs() < 1e-9);
        assert!(artist_similarity("Fleetwood Mac", "The Cranberries") < 0.2);
        assert!(artist_similarity("David Guetta & MORTEN", "David Guetta") > 0.8);
        assert!(artist_similarity("Kanye West", "Kanye West & Pusha T") > 0.85);
        assert!(artist_similarity("Fleetwood Mac", "Fleetwood Mac Tribute Band") < 0.85);
    }

    #[test]
    fn album_prefers_studio_release_over_compilation() {
        assert!(album_penalty("Rumours") < album_penalty("Greatest Hits"));
        assert!(album_penalty("Rumours") < album_penalty("Rumours (Super Deluxe)"));
        assert_eq!(album_similarity("Rumours", "Rumours (Deluxe Edition)"), 1.0);
    }

    #[test]
    fn plan_marks_titles_and_missing_fields() {
        let track = TrackInput {
            title: "dreams".to_string(),
            artist: String::new(),
            album: String::new(),
            raw_album: "Unknown Album".to_string(),
            raw_album_artist: "Unknown Artist".to_string(),
            year: None,
            track_no: None,
            genre: Vec::new(),
            duration: None,
            is_video: false,
        };
        let plan = build_plan(&track);
        assert!(plan.mode == Mode::TitleOnly);
        assert_eq!(plan.query, "dreams");
        assert!(plan.needs_lookup);
        assert!(plan.missing.contains(&"artist"));
        assert!(plan.case_hints.contains(&"title"));
    }

    #[test]
    fn video_plan_searches_by_song_title() {
        let track = TrackInput {
            title: "PSY - GANGNAM STYLE (Official Video)".to_string(),
            artist: "officialpsy".to_string(),
            album: String::new(),
            raw_album: "Unknown Album".to_string(),
            raw_album_artist: "officialpsy".to_string(),
            year: None,
            track_no: None,
            genre: Vec::new(),
            duration: Some(252.0),
            is_video: true,
        };
        let plan = build_plan(&track);
        assert!(plan.mode == Mode::TitleOnly);
        assert_eq!(plan.query, "PSY - GANGNAM STYLE");
        assert!(plan.needs_lookup);
    }
}

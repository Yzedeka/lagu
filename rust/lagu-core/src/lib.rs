pub mod coverart;
pub mod discovery;
mod json;
mod json_parse;
pub mod lyrics;
pub mod metadata;
mod palette;
pub mod protocol;
pub mod queue;
pub mod settings;
pub mod vinyl;

use json::{
    json_f64, json_opt_i64, json_string, json_string_array, json_usize_array, pct_decode,
    split_encoded_lines,
};
use std::cell::UnsafeCell;
use std::collections::{HashMap, HashSet};

/// Single-threaded WASM output buffer. `UnsafeCell` keeps reads/writes explicit
/// without mutable-static references.
struct Output(UnsafeCell<Vec<u8>>);
unsafe impl Sync for Output {}

static OUT: Output = Output(UnsafeCell::new(Vec::new()));

unsafe fn set_out(text: String) -> *const u8 {
    let out = &mut *OUT.0.get();
    *out = text.into_bytes();
    out.as_ptr()
}

/// Reserve `len` bytes inside the WASM heap for JS to write a value into.
#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut buf: Vec<u8> = Vec::with_capacity(len.max(1));
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// Release a buffer previously returned by `alloc`.
#[no_mangle]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    if !ptr.is_null() {
        drop(Vec::from_raw_parts(ptr, len, len.max(1)));
    }
}

#[no_mangle]
pub extern "C" fn out_len() -> usize {
    unsafe { (*OUT.0.get()).len() }
}

#[no_mangle]
pub extern "C" fn out_ptr() -> *const u8 {
    unsafe { (*OUT.0.get()).as_ptr() }
}

unsafe fn input<'a>(ptr: *const u8, len: usize) -> &'a [u8] {
    if ptr.is_null() || len == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(ptr, len)
    }
}

// ---------------------------------------------------------------------------
// Albums / artists / folders
// ---------------------------------------------------------------------------

struct CoreTrack {
    locator: String,
    title: String,
    album: String,
    album_artist: String,
    artist: String,
    track_no: Option<i64>,
    disc_no: Option<i64>,
    year: Option<i64>,
    duration: Option<f64>,
    added_at: f64,
    folder: String,
}

impl CoreTrack {
    fn artist_key(&self) -> &str {
        if self.album_artist.is_empty() {
            &self.artist
        } else {
            &self.album_artist
        }
    }
}

fn parse_opt_i64(value: &str) -> Option<i64> {
    if value.is_empty() {
        None
    } else {
        value.parse::<i64>().ok()
    }
}

fn parse_opt_f64(value: &str) -> Option<f64> {
    if value.is_empty() {
        None
    } else {
        value.parse::<f64>().ok()
    }
}

fn parse_track_line(line: &[u8]) -> Option<CoreTrack> {
    let parts: Vec<&[u8]> = line.split(|&b| b == b'\t').collect();
    if parts.len() < 11 {
        return None;
    }
    Some(CoreTrack {
        locator: pct_decode(parts[0]),
        title: pct_decode(parts[1]),
        album: pct_decode(parts[2]),
        album_artist: pct_decode(parts[3]),
        artist: pct_decode(parts[4]),
        track_no: parse_opt_i64(&pct_decode(parts[5])),
        disc_no: parse_opt_i64(&pct_decode(parts[6])),
        year: parse_opt_i64(&pct_decode(parts[7])),
        duration: parse_opt_f64(&pct_decode(parts[8])),
        added_at: pct_decode(parts[9]).parse::<f64>().unwrap_or(0.0),
        folder: pct_decode(parts[10]),
    })
}

fn parse_tracks(bytes: &[u8]) -> Vec<CoreTrack> {
    if bytes.is_empty() {
        return Vec::new();
    }
    bytes
        .split(|&b| b == b'\n')
        .filter(|line| !line.is_empty())
        .filter_map(parse_track_line)
        .collect()
}

struct AlbumOut {
    key: String,
    name: String,
    artist: String,
    year: Option<i64>,
    track_indices: Vec<usize>,
    duration: f64,
    added_at: f64,
}

fn album_json(album: &AlbumOut) -> String {
    format!(
        "{{\"key\":{},\"name\":{},\"artist\":{},\"year\":{},\"trackIndices\":{},\"duration\":{},\"addedAt\":{}}}",
        json_string(&album.key),
        json_string(&album.name),
        json_string(&album.artist),
        json_opt_i64(album.year),
        json_usize_array(&album.track_indices),
        json_f64(album.duration),
        json_f64(album.added_at)
    )
}

fn albums_json(albums: &[AlbumOut]) -> String {
    let mut out = String::from("[");
    for (i, album) in albums.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&album_json(album));
    }
    out.push(']');
    out
}

use std::cmp::Ordering;

const VARIOUS_ARTISTS: &str = "Various Artists";
const UNKNOWN_ALBUM: &str = "Unknown Album";

fn locale_cmp(a: &str, b: &str) -> Ordering {
    a.to_lowercase()
        .cmp(&b.to_lowercase())
        .then_with(|| a.cmp(b))
}

fn compare_tracks(tracks: &[CoreTrack], a: usize, b: usize) -> Ordering {
    let (ta, tb) = (&tracks[a], &tracks[b]);
    locale_cmp(&ta.artist, &tb.artist)
        .then_with(|| locale_cmp(&ta.album, &tb.album))
        .then_with(|| ta.disc_no.unwrap_or(0).cmp(&tb.disc_no.unwrap_or(0)))
        .then_with(|| ta.track_no.unwrap_or(0).cmp(&tb.track_no.unwrap_or(0)))
        .then_with(|| locale_cmp(&ta.title, &tb.title))
        .then_with(|| locale_cmp(&ta.locator, &tb.locator))
}

fn album_key_of_track(track: &CoreTrack) -> String {
    format!("{}\u{0}{}", track.artist_key(), track.album)
}

fn is_cd_folder(name: &str) -> bool {
    let lower = name.trim().to_lowercase();
    let rest = if let Some(r) = lower.strip_prefix("disc") {
        r
    } else if let Some(r) = lower.strip_prefix("disk") {
        r
    } else if let Some(r) = lower.strip_prefix("cd") {
        r
    } else {
        return false;
    };
    let digits = rest.trim_start();
    !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
}

/// Folder a file lives in, treating "CD1"/"Disc 2" subfolders as their parent.
fn album_folder(track: &CoreTrack) -> String {
    let mut parts: Vec<&str> = track.locator.split(['/', '\\']).collect();
    parts.pop();
    if parts.len() > 1 && is_cd_folder(parts[parts.len() - 1]) {
        parts.pop();
    }
    parts.join("/")
}

/// The lead artist of "A feat. B", "A & B", "A, B", "A x B" and the like.
fn lead_artist(name: &str) -> String {
    let mut cut = name.len();
    let mut prev_alnum = false;
    'outer: for (i, ch) in name.char_indices() {
        if matches!(ch, ',' | ';' | '&' | '/' | '+') {
            cut = i;
            break;
        }
        if ch.is_alphanumeric() && !prev_alnum {
            let rest = name[i..].to_lowercase();
            for kw in ["featuring", "feat", "ft", "with", "x"] {
                if let Some(after) = rest.strip_prefix(kw) {
                    let next = after.chars().next();
                    let boundary = next
                        .map(|c| !c.is_alphanumeric() && c != '.')
                        .unwrap_or(true);
                    let dotted = (kw == "feat" || kw == "ft")
                        && after.starts_with('.')
                        && after[1..]
                            .chars()
                            .next()
                            .map(|c| !c.is_alphanumeric())
                            .unwrap_or(true);
                    if boundary || dotted {
                        cut = i;
                        break 'outer;
                    }
                }
            }
        }
        prev_alnum = ch.is_alphanumeric();
    }
    let lead = name[..cut].trim();
    if lead.is_empty() {
        name.trim().to_lowercase()
    } else {
        lead.to_lowercase()
    }
}

fn belong_together(groups: &[Vec<usize>], tracks: &[CoreTrack]) -> bool {
    let leads: Vec<HashSet<String>> = groups
        .iter()
        .map(|g| {
            g.iter()
                .map(|&i| lead_artist(tracks[i].artist_key()))
                .collect()
        })
        .collect();
    if let Some(first) = leads.first() {
        if first
            .iter()
            .any(|lead| leads.iter().all(|set| set.contains(lead)))
        {
            return true;
        }
    }
    let mut seen: HashSet<String> = HashSet::new();
    for &i in groups.iter().flatten() {
        let track = &tracks[i];
        let Some(track_no) = track.track_no else {
            continue;
        };
        let slot = format!("{}:{}", track.disc_no.unwrap_or(1), track_no);
        if !seen.insert(slot) {
            return false;
        }
    }
    true
}

fn merged_artist(indices: &[usize], tracks: &[CoreTrack]) -> String {
    let mut leads: HashMap<String, String> = HashMap::new();
    for &i in indices {
        let name = tracks[i].artist_key();
        let lead = lead_artist(name);
        let bare = name.trim().to_lowercase() == lead;
        if !leads.contains_key(&lead) || bare {
            leads.insert(lead, name.to_string());
        }
    }
    if leads.len() == 1 {
        leads.values().next().cloned().unwrap_or_default()
    } else {
        VARIOUS_ARTISTS.to_string()
    }
}

fn compute_albums(tracks: &[CoreTrack]) -> Vec<AlbumOut> {
    // Bucket by folder + album name, then by tagged artist within each bucket.
    let mut buckets: Vec<(String, Vec<(String, Vec<usize>)>)> = Vec::new();
    for (i, track) in tracks.iter().enumerate() {
        let folder = album_folder(track);
        let tag_key = album_key_of_track(track);
        let bucket_key = if folder.is_empty() || track.album == UNKNOWN_ALBUM {
            format!("tag\u{0}{}", tag_key)
        } else {
            format!(
                "dir\u{0}{}\u{0}{}",
                folder,
                track.album.trim().to_lowercase()
            )
        };
        let bucket = if let Some(pos) = buckets.iter().position(|(k, _)| *k == bucket_key) {
            &mut buckets[pos].1
        } else {
            buckets.push((bucket_key, Vec::new()));
            &mut buckets.last_mut().unwrap().1
        };
        if let Some(group) = bucket.iter_mut().find(|(k, _)| *k == tag_key) {
            group.1.push(i);
        } else {
            bucket.push((tag_key, vec![i]));
        }
    }

    let mut albums: Vec<AlbumOut> = Vec::new();
    let mut used_keys: HashSet<String> = HashSet::new();
    let mut add = |key: String, scope: &str, artist: String, list: &[usize]| {
        let unique = if used_keys.contains(&key) {
            format!("{}\u{0}{}", key, scope)
        } else {
            key
        };
        used_keys.insert(unique.clone());

        let name = tracks[list[0]].album.clone();
        let mut sorted = list.to_vec();
        sorted.sort_by(|&a, &b| compare_tracks(tracks, a, b));

        let mut duration = 0.0;
        let mut added_at: f64 = 0.0;
        let mut year: Option<i64> = None;
        for &i in list {
            duration += tracks[i].duration.unwrap_or(0.0);
            added_at = added_at.max(tracks[i].added_at);
            if year.unwrap_or(0) == 0 {
                if let Some(y) = tracks[i].year {
                    if y != 0 {
                        year = Some(y);
                    }
                }
            }
        }
        albums.push(AlbumOut {
            key: unique,
            name,
            artist,
            year,
            track_indices: sorted,
            duration,
            added_at,
        });
    };

    for (bucket_key, groups) in &buckets {
        if groups.len() > 1 {
            let all_groups: Vec<Vec<usize>> =
                groups.iter().map(|(_, list)| list.clone()).collect();
            if belong_together(&all_groups, tracks) {
                let all: Vec<usize> = all_groups.into_iter().flatten().collect();
                let artist = merged_artist(&all, tracks);
                let key = format!("{}\u{0}{}", artist, tracks[all[0]].album);
                add(key, bucket_key, artist, &all);
                continue;
            }
        }
        for (key, list) in groups {
            let artist = tracks[list[0]].artist_key().to_string();
            add(key.clone(), bucket_key, artist, list);
        }
    }
    albums
}

fn has_album_name(name: &str) -> bool {
    let trimmed = name.trim();
    !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case(UNKNOWN_ALBUM)
}

/// Albums shown in the Albums tab: tracks without a real album tag are left
/// out instead of producing a pile of "Unknown Album" cards.
fn albums_for_display(tracks: &[CoreTrack]) -> Vec<AlbumOut> {
    let mut albums = compute_albums(tracks);
    albums.retain(|album| has_album_name(&album.name));
    albums
}

struct AlbumSortKey {
    key: String,
    name: String,
    artist: String,
    year: Option<i64>,
    added_at: f64,
    track_count: usize,
}

fn sort_album_list(albums: &[AlbumSortKey], sort: u32, desc: bool) -> Vec<String> {
    let mut order: Vec<usize> = (0..albums.len()).collect();
    order.sort_by(|&i, &j| {
        let (a, b) = (&albums[i], &albums[j]);
        match sort {
            1 => locale_cmp(&a.name, &b.name),
            2 => a
                .year
                .unwrap_or(0)
                .cmp(&b.year.unwrap_or(0))
                .then_with(|| locale_cmp(&a.artist, &b.artist)),
            3 => a.added_at.partial_cmp(&b.added_at).unwrap_or(Ordering::Equal),
            4 => a.track_count.cmp(&b.track_count),
            _ => locale_cmp(&a.artist, &b.artist).then_with(|| locale_cmp(&a.name, &b.name)),
        }
    });
    if desc {
        order.reverse();
    }
    order.into_iter().map(|i| albums[i].key.clone()).collect()
}

fn build_artists_json(tracks: &[CoreTrack]) -> String {
    let albums = compute_albums(tracks);
    let mut names: Vec<String> = Vec::new();
    let mut by_name: HashMap<String, (Vec<usize>, usize)> = HashMap::new();
    for (i, album) in albums.iter().enumerate() {
        if !by_name.contains_key(&album.artist) {
            names.push(album.artist.clone());
        }
        let entry = by_name
            .entry(album.artist.clone())
            .or_insert_with(|| (Vec::new(), 0));
        entry.0.push(i);
        entry.1 += album.track_indices.len();
    }
    names.sort_by(|a, b| locale_cmp(a, b));
    let mut out = format!("{{\"albums\":{},\"artists\":[", albums_json(&albums));
    for (i, name) in names.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let (album_indices, track_count) = by_name.remove(name).unwrap_or_default();
        out.push_str(&format!(
            "{{\"name\":{},\"albumIndices\":{},\"trackCount\":{}}}",
            json_string(name),
            json_usize_array(&album_indices),
            track_count
        ));
    }
    out.push_str("]}");
    out
}

fn build_folders_json(tracks: &[CoreTrack]) -> String {
    let mut order: Vec<String> = Vec::new();
    let mut groups: HashMap<String, (usize, f64)> = HashMap::new();
    for track in tracks {
        let key = if track.folder.is_empty() {
            "(streams)".to_string()
        } else {
            track.folder.clone()
        };
        if !groups.contains_key(&key) {
            order.push(key.clone());
        }
        let entry = groups.entry(key).or_insert((0, 0.0));
        entry.0 += 1;
        entry.1 += track.duration.unwrap_or(0.0);
    }
    order.sort_by(|a, b| locale_cmp(a, b));
    let mut out = String::from("[");
    for (i, path) in order.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let (track_count, duration) = groups.remove(path).unwrap_or((0, 0.0));
        out.push_str(&format!(
            "{{\"path\":{},\"trackCount\":{},\"duration\":{}}}",
            json_string(path),
            track_count,
            json_f64(duration)
        ));
    }
    out.push(']');
    out
}

struct CatalogAlbum {
    artist: String,
    album: String,
    year: Option<i64>,
    track_count: usize,
    duration: f64,
    tracks: Vec<String>,
}

struct CatalogArtist {
    name: String,
    track_count: usize,
    albums: Vec<String>,
}

fn catalog_track_json(track: &CoreTrack) -> String {
    let mut out = format!(
        "{{\"title\":{},\"artist\":{}",
        json_string(&track.title),
        json_string(&track.artist)
    );
    if let Some(track_no) = track.track_no {
        out.push_str(&format!(",\"trackNo\":{}", track_no));
    }
    if let Some(duration) = track.duration {
        out.push_str(&format!(",\"duration\":{}", json_f64(duration)));
    }
    out.push_str(&format!(
        ",\"file\":{}}}",
        json_string(&track.locator)
    ));
    out
}

/// Human-readable album/artist catalog for ~/Lagu/catalog.
fn build_catalog_json(tracks: &[CoreTrack]) -> String {
    let mut order: Vec<usize> = (0..tracks.len()).collect();
    order.sort_by(|&a, &b| compare_tracks(tracks, a, b));

    let mut albums: Vec<CatalogAlbum> = Vec::new();
    let mut album_lookup: HashMap<String, usize> = HashMap::new();
    let mut artists: Vec<CatalogArtist> = Vec::new();
    let mut artist_lookup: HashMap<String, usize> = HashMap::new();

    for &index in &order {
        let track = &tracks[index];
        let artist = if track.album_artist.is_empty() {
            track.artist.as_str()
        } else {
            track.album_artist.as_str()
        };
        let key = format!("{}\u{0}{}", artist, track.album);
        let album_idx = if let Some(&existing) = album_lookup.get(&key) {
            existing
        } else {
            albums.push(CatalogAlbum {
                artist: artist.to_string(),
                album: track.album.clone(),
                year: track.year.filter(|year| *year != 0),
                track_count: 0,
                duration: 0.0,
                tracks: Vec::new(),
            });
            let created = albums.len() - 1;
            album_lookup.insert(key, created);
            created
        };
        let album = &mut albums[album_idx];
        album.track_count += 1;
        album.duration += track.duration.unwrap_or(0.0);
        if album.year.is_none() {
            if let Some(year) = track.year.filter(|year| *year != 0) {
                album.year = Some(year);
            }
        }
        album.tracks.push(catalog_track_json(track));

        let artist_idx = if let Some(&existing) = artist_lookup.get(artist) {
            existing
        } else {
            artists.push(CatalogArtist {
                name: artist.to_string(),
                track_count: 0,
                albums: Vec::new(),
            });
            let created = artists.len() - 1;
            artist_lookup.insert(artist.to_string(), created);
            created
        };
        let group = &mut artists[artist_idx];
        group.track_count += 1;
        if !group.albums.iter().any(|name| *name == track.album) {
            group.albums.push(track.album.clone());
        }
    }

    let mut out = String::from("{\"albums\":[");
    for (i, album) in albums.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"artist\":{},\"album\":{}",
            json_string(&album.artist),
            json_string(&album.album)
        ));
        if let Some(year) = album.year {
            out.push_str(&format!(",\"year\":{}", year));
        }
        out.push_str(&format!(
            ",\"trackCount\":{},\"duration\":{},\"tracks\":[{}]}}",
            album.track_count,
            json_f64(album.duration),
            album.tracks.join(",")
        ));
    }
    out.push_str("],\"artists\":[");
    for (i, artist) in artists.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"name\":{},\"trackCount\":{},\"albums\":{}}}",
            json_string(&artist.name),
            artist.track_count,
            json_string_array(&artist.albums)
        ));
    }
    out.push_str("]}");
    out
}

// ---------------------------------------------------------------------------
// Exports
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn build_albums(ptr: *const u8, len: usize) -> *const u8 {
    let tracks = parse_tracks(input(ptr, len));
    set_out(albums_json(&albums_for_display(&tracks)))
}

#[no_mangle]
pub unsafe extern "C" fn build_artists(ptr: *const u8, len: usize) -> *const u8 {
    let tracks = parse_tracks(input(ptr, len));
    set_out(build_artists_json(&tracks))
}

#[no_mangle]
pub unsafe extern "C" fn build_folders(ptr: *const u8, len: usize) -> *const u8 {
    let tracks = parse_tracks(input(ptr, len));
    set_out(build_folders_json(&tracks))
}

#[no_mangle]
pub unsafe extern "C" fn album_key_of(ptr: *const u8, len: usize) -> *const u8 {
    let tracks = parse_tracks(input(ptr, len));
    match tracks.first() {
        Some(track) => set_out(json_string(&album_key_of_track(track))),
        None => set_out("null".to_string()),
    }
}

/// sort: 0 artist, 1 name, 2 year, 3 added, 4 tracks.
#[no_mangle]
pub unsafe extern "C" fn sort_albums(
    ptr: *const u8,
    len: usize,
    sort: u32,
    desc: u32,
) -> *const u8 {
    let bytes = input(ptr, len);
    let mut albums: Vec<AlbumSortKey> = Vec::new();
    if !bytes.is_empty() {
        for line in bytes.split(|&b| b == b'\n') {
            let parts: Vec<&[u8]> = line.split(|&b| b == b'\t').collect();
            if parts.len() < 6 {
                continue;
            }
            albums.push(AlbumSortKey {
                key: pct_decode(parts[0]),
                name: pct_decode(parts[1]),
                artist: pct_decode(parts[2]),
                year: parse_opt_i64(&pct_decode(parts[3])),
                added_at: pct_decode(parts[4]).parse::<f64>().unwrap_or(0.0),
                track_count: pct_decode(parts[5]).parse::<usize>().unwrap_or(0),
            });
        }
    }
    set_out(json_string_array(&sort_album_list(&albums, sort, desc != 0)))
}

// ---------------------------------------------------------------------------
// Queue helpers
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn queue_current_id(
    ptr: *const u8,
    len: usize,
    index: i32,
) -> *const u8 {
    let order = split_encoded_lines(input(ptr, len));
    if index < 0 || index as usize >= order.len() {
        set_out(String::new())
    } else {
        set_out(order[index as usize].clone())
    }
}

/// dir: 1 for next, -1 for previous. Returns the index or -1 when stopping.
#[no_mangle]
pub extern "C" fn queue_nav(index: i32, count: u32, dir: i32, repeat_all: u32) -> i32 {
    if count == 0 {
        return -1;
    }
    let len = count as i32;
    let next = index + if dir >= 0 { 1 } else { -1 };
    if next >= 0 && next < len {
        return next;
    }
    if repeat_all != 0 {
        if dir >= 0 {
            0
        } else {
            len - 1
        }
    } else {
        -1
    }
}

#[no_mangle]
pub unsafe extern "C" fn shuffle_items(ptr: *const u8, len: usize, seed: u32) -> *const u8 {
    let mut items = split_encoded_lines(input(ptr, len));
    let mut state: u64 = if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed as u64 };
    if items.len() > 1 {
        for i in (1..items.len()).rev() {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let j = (state % (i as u64 + 1)) as usize;
            items.swap(i, j);
        }
    }
    set_out(json_string_array(&items))
}

#[no_mangle]
pub unsafe extern "C" fn unshuffle_order(
    order_ptr: *const u8,
    order_len: usize,
    original_ptr: *const u8,
    original_len: usize,
) -> *const u8 {
    let order = split_encoded_lines(input(order_ptr, order_len));
    let original = split_encoded_lines(input(original_ptr, original_len));
    let mut remaining: HashMap<&str, usize> = HashMap::new();
    for id in &order {
        *remaining.entry(id.as_str()).or_insert(0) += 1;
    }
    let mut restored: Vec<String> = Vec::with_capacity(order.len());
    for id in &original {
        if let Some(count) = remaining.get_mut(id.as_str()) {
            if *count > 0 {
                restored.push(id.clone());
                *count -= 1;
            }
        }
    }
    for id in &order {
        if let Some(count) = remaining.get_mut(id.as_str()) {
            if *count > 0 {
                restored.push(id.clone());
                *count -= 1;
            }
        }
    }
    set_out(json_string_array(&restored))
}

#[no_mangle]
pub unsafe extern "C" fn move_item(
    ptr: *const u8,
    len: usize,
    from: i32,
    to: i32,
) -> *const u8 {
    let mut items = split_encoded_lines(input(ptr, len));
    let count = items.len() as i32;
    if from != to && from >= 0 && to >= 0 && from < count && to < count {
        let item = items.remove(from as usize);
        items.insert(to as usize, item);
    }
    set_out(json_string_array(&items))
}

// ---------------------------------------------------------------------------
// Palette helpers
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn palette_from_color(
    ptr: *const u8,
    len: usize,
    is_light: u32,
) -> *const u8 {
    let hex = pct_decode(input(ptr, len));
    set_out(palette::palette_to_json(&palette::palette_from_color(
        &hex,
        is_light != 0,
    )))
}

#[no_mangle]
pub unsafe extern "C" fn extract_palette(
    ptr: *const u8,
    len: usize,
    is_light: u32,
) -> *const u8 {
    let pixels = input(ptr, len);
    set_out(palette::palette_option_to_json(&palette::extract_palette(
        pixels,
        is_light != 0,
    )))
}

#[no_mangle]
pub unsafe extern "C" fn visualizer_colors(
    ptr: *const u8,
    len: usize,
    count: u32,
) -> *const u8 {
    let stops = split_encoded_lines(input(ptr, len));
    set_out(json_string_array(&palette::gradient_colors(
        &stops,
        count as usize,
    )))
}

// ---------------------------------------------------------------------------
// Online metadata discovery
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn discovery_plan(ptr: *const u8, len: usize) -> *const u8 {
    let text = String::from_utf8_lossy(input(ptr, len)).into_owned();
    set_out(discovery::plan_json(&text))
}

#[no_mangle]
pub unsafe extern "C" fn discovery_evaluate(ptr: *const u8, len: usize) -> *const u8 {
    let text = String::from_utf8_lossy(input(ptr, len)).into_owned();
    set_out(discovery::evaluate_json(&text))
}

// ---------------------------------------------------------------------------
// Lyrics, cover art, metadata helpers, queue state and catalog
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn lyrics_parse_lrc(ptr: *const u8, len: usize) -> *const u8 {
    let text = String::from_utf8_lossy(input(ptr, len)).into_owned();
    set_out(lyrics::parse_lrc_json(&text))
}

#[no_mangle]
pub unsafe extern "C" fn lyrics_parse_embedded(ptr: *const u8, len: usize) -> *const u8 {
    let text = String::from_utf8_lossy(input(ptr, len)).into_owned();
    set_out(lyrics::parse_embedded_json(&text))
}

#[no_mangle]
pub unsafe extern "C" fn lyrics_pick_search(ptr: *const u8, len: usize) -> *const u8 {
    let text = String::from_utf8_lossy(input(ptr, len)).into_owned();
    set_out(lyrics::pick_search_json(&text))
}

#[no_mangle]
pub unsafe extern "C" fn lyrics_pick_exact(ptr: *const u8, len: usize) -> *const u8 {
    let text = String::from_utf8_lossy(input(ptr, len)).into_owned();
    set_out(lyrics::pick_exact_text(&text))
}

#[no_mangle]
pub unsafe extern "C" fn cover_plan(ptr: *const u8, len: usize) -> *const u8 {
    let text = String::from_utf8_lossy(input(ptr, len)).into_owned();
    set_out(coverart::plan_json(&text))
}

#[no_mangle]
pub unsafe extern "C" fn cover_pick(ptr: *const u8, len: usize) -> *const u8 {
    let text = String::from_utf8_lossy(input(ptr, len)).into_owned();
    set_out(coverart::pick_json_from_input(&text))
}

#[no_mangle]
pub unsafe extern "C" fn filename_infer(ptr: *const u8, len: usize) -> *const u8 {
    let text = String::from_utf8_lossy(input(ptr, len)).into_owned();
    set_out(metadata::filename_infer_json(&text))
}

#[no_mangle]
pub unsafe extern "C" fn pick_folder_art(ptr: *const u8, len: usize) -> *const u8 {
    let text = String::from_utf8_lossy(input(ptr, len)).into_owned();
    set_out(metadata::pick_folder_art_json(&text))
}

#[no_mangle]
pub unsafe extern "C" fn queue_apply(ptr: *const u8, len: usize) -> *const u8 {
    let text = String::from_utf8_lossy(input(ptr, len)).into_owned();
    set_out(queue::apply_json(&text))
}

#[no_mangle]
pub unsafe extern "C" fn build_catalog(ptr: *const u8, len: usize) -> *const u8 {
    let tracks = parse_tracks(input(ptr, len));
    set_out(build_catalog_json(&tracks))
}

#[no_mangle]
pub unsafe extern "C" fn vinyl_spec(ptr: *const u8, len: usize) -> *const u8 {
    let seed = String::from_utf8_lossy(input(ptr, len)).into_owned();
    set_out(vinyl::spec_json(&seed))
}

#[no_mangle]
pub unsafe extern "C" fn settings_defaults(_ptr: *const u8, _len: usize) -> *const u8 {
    set_out(settings::default_settings_json())
}

#[no_mangle]
pub unsafe extern "C" fn mime_for(ptr: *const u8, len: usize) -> *const u8 {
    let file_path = String::from_utf8_lossy(input(ptr, len)).into_owned();
    set_out(protocol::mime_for(&file_path).to_string())
}

#[no_mangle]
pub unsafe extern "C" fn parse_range(ptr: *const u8, len: usize) -> *const u8 {
    let text = String::from_utf8_lossy(input(ptr, len)).into_owned();
    set_out(protocol::parse_range_json(&text))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(title: &str, artist: &str, album: &str, folder: &str) -> CoreTrack {
        CoreTrack {
            locator: format!("{}/{}.mp3", folder, title),
            title: title.to_string(),
            album: album.to_string(),
            album_artist: artist.to_string(),
            artist: artist.to_string(),
            track_no: None,
            disc_no: None,
            year: None,
            duration: Some(180.0),
            added_at: 1.0,
            folder: folder.to_string(),
        }
    }

    #[test]
    fn groups_album_and_merges_guest_artists() {
        let mut a = track("One", "Artist A", "Record", "/music/a");
        a.track_no = Some(1);
        let mut b = track("Two", "Artist A feat. Guest", "Record", "/music/a");
        b.track_no = Some(2);
        let albums = compute_albums(&[a, b]);
        assert_eq!(albums.len(), 1);
        assert_eq!(albums[0].artist, "Artist A");
        assert_eq!(albums[0].track_indices, vec![0, 1]);
        assert_eq!(albums[0].duration, 360.0);
    }

    #[test]
    fn cd_subfolder_belongs_to_parent_album() {
        let a = track("One", "Artist", "Record", "/music/artist/record/CD1");
        let b = track("Two", "Artist", "Record", "/music/artist/record/CD2");
        let albums = compute_albums(&[a, b]);
        assert_eq!(albums.len(), 1);
    }

    #[test]
    fn albums_without_a_name_are_hidden_from_album_lists() {
        let known = track("One", "Artist", "Record", "/music/a");
        let loose = track("Loose", "Artist", "Unknown Album", "/music/b");
        let display = albums_for_display(&[known, loose]);
        assert_eq!(display.len(), 1);
        assert_eq!(display[0].name, "Record");
        assert_eq!(display[0].track_indices, vec![0]);

        // Loose tracks stay in the internal grouping so artist pages keep them.
        let all = compute_albums(&[track("Loose", "Artist", "Unknown Album", "/music/b")]);
        assert_eq!(all.len(), 1);
        let unnamed = albums_for_display(&[track("Blank", "Artist", "", "/music/c")]);
        assert!(unnamed.is_empty());
    }

    #[test]
    fn queue_navigation() {
        assert_eq!(queue_nav(2, 3, 1, 0), -1);
        assert_eq!(queue_nav(2, 3, 1, 1), 0);
        assert_eq!(queue_nav(0, 3, -1, 1), 2);
        assert_eq!(queue_nav(-1, 3, 1, 0), 0);
        assert_eq!(queue_nav(0, 0, 1, 1), -1);
    }

    #[test]
    fn lead_artist_splits_common_separators() {
        assert_eq!(lead_artist("A feat. B"), "a");
        assert_eq!(lead_artist("A & B"), "a");
        assert_eq!(lead_artist("Alex"), "alex");
        assert_eq!(lead_artist("A x B"), "a");
    }
}

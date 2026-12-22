use crate::json::json_string;
use std::cmp::Ordering;
use std::collections::HashMap;

pub struct Palette {
    pub accent: String,
    pub accent_bright: String,
    pub accent_soft: String,
    pub tint: String,
    pub contrast: String,
    pub colors: Vec<String>,
}

pub fn palette_to_json(p: &Palette) -> String {
    let colors: Vec<String> = p.colors.iter().map(|c| json_string(c)).collect();
    format!(
        "{{\"accent\":{},\"accentBright\":{},\"accentSoft\":{},\"tint\":{},\"contrast\":{},\"colors\":[{}]}}",
        json_string(&p.accent),
        json_string(&p.accent_bright),
        json_string(&p.accent_soft),
        json_string(&p.tint),
        json_string(&p.contrast),
        colors.join(",")
    )
}

pub fn palette_option_to_json(p: &Option<Palette>) -> String {
    match p {
        Some(p) => palette_to_json(p),
        None => "null".to_string(),
    }
}

#[derive(Clone, Copy)]
struct Rgb {
    r: f64,
    g: f64,
    b: f64,
}

const BLACK: Rgb = Rgb { r: 12.0, g: 12.0, b: 12.0 };
const WHITE: Rgb = Rgb { r: 255.0, g: 255.0, b: 255.0 };

fn to_hex(rgb: Rgb) -> String {
    let Rgb { r, g, b } = rgb;
    let f = |n: f64| -> String {
        let v = n.round().clamp(0.0, 255.0) as u32;
        format!("{:02x}", v)
    };
    format!("#{}{}{}", f(r), f(g), f(b))
}

fn from_hex(hex: &str) -> Rgb {
    let clean = hex.trim().trim_start_matches('#');
    let full = if clean.len() == 3 {
        clean.chars().flat_map(|c| [c, c]).collect::<String>()
    } else {
        clean.to_string()
    };
    let pair = |start: usize| -> f64 {
        full.get(start..start + 2)
            .and_then(|s| u8::from_str_radix(s, 16).ok())
            .unwrap_or(0) as f64
    };
    Rgb { r: pair(0), g: pair(2), b: pair(4) }
}

fn relative_luminance(rgb: Rgb) -> f64 {
    let Rgb { r, g, b } = rgb;
    let channel = |v: f64| {
        let s = v / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
}

fn saturation(rgb: Rgb) -> f64 {
    let Rgb { r, g, b } = rgb;
    let max = r.max(g).max(b) / 255.0;
    let min = r.min(g).min(b) / 255.0;
    if max == min {
        return 0.0;
    }
    let l = (max + min) / 2.0;
    if l > 0.5 {
        (max - min) / (2.0 - max - min)
    } else {
        (max - min) / (max + min)
    }
}

fn lightness(rgb: Rgb) -> f64 {
    let Rgb { r, g, b } = rgb;
    (r.max(g).max(b) + r.min(g).min(b)) / (2.0 * 255.0)
}

fn hue_of(rgb: Rgb) -> f64 {
    let Rgb { r, g, b } = rgb;
    let rn = r / 255.0;
    let gn = g / 255.0;
    let bn = b / 255.0;
    let max = rn.max(gn).max(bn);
    let min = rn.min(gn).min(bn);
    let d = max - min;
    if d == 0.0 {
        return 0.0;
    }
    let mut h = if max == rn {
        ((gn - bn) / d) % 6.0
    } else if max == gn {
        (bn - rn) / d + 2.0
    } else {
        (rn - gn) / d + 4.0
    };
    h *= 60.0;
    if h < 0.0 {
        h + 360.0
    } else {
        h
    }
}

fn hue_distance(a: f64, b: f64) -> f64 {
    let d = (a - b).abs() % 360.0;
    if d > 180.0 {
        360.0 - d
    } else {
        d
    }
}

fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    Rgb {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
    }
}

fn with_alpha(c: Rgb, alpha: f64) -> String {
    format!(
        "rgba({}, {}, {}, {})",
        c.r.round() as i64,
        c.g.round() as i64,
        c.b.round() as i64,
        alpha
    )
}

fn build_palette(source: Rgb, is_light: bool, gradient: Option<&[Rgb]>) -> Palette {
    let mut toned = source;
    if is_light {
        if relative_luminance(toned) > 42.0 / 100.0 {
            toned = mix(toned, BLACK, 0.45);
        }
    } else if relative_luminance(toned) < 12.0 / 100.0 {
        toned = mix(toned, WHITE, 0.35);
    }
    let bright = if is_light {
        mix(toned, BLACK, 0.18)
    } else {
        mix(toned, WHITE, 0.28)
    };
    let tint = if is_light {
        mix(toned, WHITE, 0.88)
    } else {
        mix(toned, BLACK, 0.82)
    };
    let colors = match gradient {
        Some(stops) if stops.len() >= 2 => stops.iter().map(|c| to_hex(*c)).collect(),
        _ => vec![to_hex(toned), to_hex(bright)],
    };
    Palette {
        accent: to_hex(toned),
        accent_bright: to_hex(bright),
        accent_soft: with_alpha(toned, if is_light { 0.14 } else { 0.16 }),
        tint: to_hex(tint),
        contrast: if relative_luminance(toned) > 0.5 {
            "#121212".to_string()
        } else {
            "#f4f4f4".to_string()
        },
        colors,
    }
}

pub fn palette_from_color(hex: &str, is_light: bool) -> Palette {
    build_palette(from_hex(hex), is_light, None)
}

fn parse_hex_color(hex: &str) -> Option<Rgb> {
    let clean = hex.trim().trim_start_matches('#');
    if !(clean.len() == 3 || clean.len() == 6 || clean.len() == 8)
        || !clean.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return None;
    }
    let full: String = if clean.len() == 3 {
        clean.chars().flat_map(|c| [c, c]).collect()
    } else {
        clean[..6].to_string()
    };
    let pair = |start: usize| -> Option<f64> {
        u8::from_str_radix(full.get(start..start + 2)?, 16)
            .ok()
            .map(|v| v as f64)
    };
    Some(Rgb {
        r: pair(0)?,
        g: pair(2)?,
        b: pair(4)?,
    })
}

fn sample_gradient(stops: &[Rgb], t: f64) -> String {
    if stops.is_empty() {
        return "rgb(125, 151, 184)".to_string();
    }
    if stops.len() == 1 {
        let s = stops[0];
        return format!(
            "rgb({}, {}, {})",
            s.r.round() as i64,
            s.g.round() as i64,
            s.b.round() as i64
        );
    }
    let scaled = t.clamp(0.0, 1.0) * (stops.len() - 1) as f64;
    let index = (scaled.floor() as usize).min(stops.len() - 2);
    let local = scaled - index as f64;
    let a = stops[index];
    let b = stops[index + 1];
    format!(
        "rgb({}, {}, {})",
        (a.r + (b.r - a.r) * local).round() as i64,
        (a.g + (b.g - a.g) * local).round() as i64,
        (a.b + (b.b - a.b) * local).round() as i64
    )
}

/// Sample `count` evenly spaced CSS colours across a list of hex stops.
/// Invalid stops are skipped; an empty palette falls back to slate.
pub fn gradient_colors(hex_colors: &[String], count: usize) -> Vec<String> {
    let stops: Vec<Rgb> = hex_colors
        .iter()
        .filter_map(|color| parse_hex_color(color))
        .collect();
    if count == 0 {
        return Vec::new();
    }
    if count == 1 {
        return vec![sample_gradient(&stops, 0.0)];
    }
    (0..count)
        .map(|i| sample_gradient(&stops, i as f64 / (count - 1) as f64))
        .collect()
}

struct Bucket {
    r: f64,
    g: f64,
    b: f64,
    count: u32,
}

struct Candidate {
    color: Rgb,
    count: u32,
    saturation: f64,
    hue: f64,
    score: f64,
}

/// Extract a restrained palette from raw RGBA pixels using a coarse histogram.
pub fn extract_palette(pixels: &[u8], is_light: bool) -> Option<Palette> {
    let mut buckets: HashMap<u32, Bucket> = HashMap::new();
    for px in pixels.chunks_exact(4) {
        if px[3] < 125 {
            continue;
        }
        let (r, g, b) = (px[0] as u32, px[1] as u32, px[2] as u32);
        let key = ((r >> 3) << 10) | ((g >> 3) << 5) | (b >> 3);
        let bucket = buckets.entry(key).or_insert_with(|| Bucket {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            count: 0,
        });
        bucket.r += r as f64;
        bucket.g += g as f64;
        bucket.b += b as f64;
        bucket.count += 1;
    }

    let mut candidates: Vec<Candidate> = Vec::new();
    for bucket in buckets.values() {
        let color = Rgb {
            r: bucket.r / bucket.count as f64,
            g: bucket.g / bucket.count as f64,
            b: bucket.b / bucket.count as f64,
        };
        let l = lightness(color);
        if !(0.12..=0.92).contains(&l) {
            continue;
        }
        let sat = saturation(color);
        let mid_bonus = 1.0 - (l - 0.5).abs() * 1.2;
        let score = (sat * 1.6 + 0.25)
            * (bucket.count as f64).powf(0.35)
            * mid_bonus.max(0.15);
        candidates.push(Candidate {
            color,
            count: bucket.count,
            saturation: sat,
            hue: hue_of(color),
            score,
        });
    }

    if candidates.is_empty() {
        return None;
    }
    candidates.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(Ordering::Equal));

    // Pick up to seven distinct hues, ordered by hue.
    let mut picked: Vec<&Candidate> = Vec::new();
    for candidate in &candidates {
        if candidate.saturation < 0.2 || candidate.count < 2 {
            continue;
        }
        if picked
            .iter()
            .any(|existing| hue_distance(existing.hue, candidate.hue) < 24.0)
        {
            continue;
        }
        picked.push(candidate);
        if picked.len() >= 7 {
            break;
        }
    }
    picked.sort_by(|a, b| a.hue.partial_cmp(&b.hue).unwrap_or(Ordering::Equal));

    let picked_colors: Vec<Rgb> = picked.iter().map(|c| c.color).collect();
    Some(build_palette(
        candidates[0].color,
        is_light,
        if picked_colors.len() >= 2 {
            Some(&picked_colors)
        } else {
            None
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_palette_shape() {
        let p = palette_from_color("#7d97b8", false);
        assert_eq!(p.accent, "#7d97b8");
        assert_eq!(p.colors.len(), 2);
        assert!(p.accent_soft.starts_with("rgba("));
    }

    #[test]
    fn dark_source_is_lightened_on_dark_chrome() {
        let p = palette_from_color("#010101", false);
        assert_ne!(p.accent, "#010101");
    }

    #[test]
    fn gradients_sample_stops_and_fallbacks() {
        let stops: Vec<String> = vec!["#000000".into(), "#ffffff".into()];
        assert_eq!(
            gradient_colors(&stops, 3),
            vec!["rgb(0, 0, 0)", "rgb(128, 128, 128)", "rgb(255, 255, 255)"]
        );
        assert_eq!(
            gradient_colors(&[], 2),
            vec!["rgb(125, 151, 184)", "rgb(125, 151, 184)"]
        );
        assert_eq!(
            gradient_colors(&["#f00".into()], 2),
            vec!["rgb(255, 0, 0)", "rgb(255, 0, 0)"]
        );
        let mixed: Vec<String> = vec![
            "not-a-color".into(),
            "#112233cc".into(),
            "#445566".into(),
        ];
        assert_eq!(
            gradient_colors(&mixed, 3),
            vec!["rgb(17, 34, 51)", "rgb(43, 60, 77)", "rgb(68, 85, 102)"]
        );
        assert!(gradient_colors(&stops, 0).is_empty());
    }

    #[test]
    fn extracts_rainbow_colours_from_pixels() {
        let colours: [[u8; 3]; 7] = [
            [230, 40, 40],
            [240, 130, 30],
            [240, 210, 40],
            [60, 190, 70],
            [50, 170, 200],
            [50, 90, 210],
            [140, 70, 200],
        ];
        let mut pixels: Vec<u8> = Vec::new();
        for c in colours {
            for _ in 0..16 {
                pixels.extend_from_slice(&[c[0], c[1], c[2], 255]);
            }
        }
        let p = extract_palette(&pixels, false).expect("palette");
        assert!(p.colors.len() >= 2);
    }
}

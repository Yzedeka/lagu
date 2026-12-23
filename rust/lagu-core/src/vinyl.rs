//! Vinyl record artwork specification for album tiles.
//!
//! Given an album key as a seed, this module deterministically picks a vintage
//! record-label palette and generates the groove rings and curved light glints
//! for the SVG vinyl disc. The renderer only draws the returned geometry, so
//! the visual logic stays testable and reusable.

use crate::json::{json_f64, json_string};

const LABEL_PALETTES: &[(&str, &str, &str, &str)] = &[
    // label, bright, dark, ink
    ("#c89a32", "#e8c05a", "#8c681d", "#1b1406"),
    ("#b8663a", "#dd8c5a", "#80411f", "#1a0c07"),
    ("#c7a43e", "#e5c96e", "#8a6f22", "#1b1607"),
    ("#a8523f", "#cc7662", "#713222", "#1a0a07"),
    ("#7f8a45", "#a7b266", "#555f2b", "#12140a"),
    ("#3d8d82", "#66b8ac", "#275f58", "#071513"),
    ("#3f6fa8", "#6797d3", "#284a77", "#08101a"),
    ("#7f5b9e", "#a683c6", "#553a6d", "#110b15"),
    ("#b05e7c", "#d386a2", "#783b53", "#180a10"),
];

struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        Rng {
            state: if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed },
        }
    }

    fn next(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / ((1u64 << 53) as f64)
    }

    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
}

fn fnv1a(seed: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in seed.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn arc_path(cx: f64, cy: f64, radius: f64, start_deg: f64, sweep_deg: f64) -> String {
    let a1 = start_deg.to_radians();
    let a2 = (start_deg + sweep_deg).to_radians();
    let x1 = cx + radius * a1.cos();
    let y1 = cy + radius * a1.sin();
    let x2 = cx + radius * a2.cos();
    let y2 = cy + radius * a2.sin();
    let large = if sweep_deg.abs() > 180.0 { 1 } else { 0 };
    format!(
        "M {:.2} {:.2} A {:.2} {:.2} 0 {} 1 {:.2} {:.2}",
        x1, y1, radius, radius, large, x2, y2
    )
}

/// Build the deterministic vinyl disc specification JSON for a seed.
pub fn spec_json(seed: &str) -> String {
    let hash = fnv1a(seed);
    let (label, label_bright, label_dark, label_ink) =
        LABEL_PALETTES[(hash % LABEL_PALETTES.len() as u64) as usize];
    let mut rng = Rng::new(hash);

    let label_radius = 31.5;
    let hole_radius = 2.6;
    let spin_seconds = 2.4;

    // Fine concentric grooves from just outside the label to the rim, with
    // periodic wider bands like the track gaps on a pressed record.
    let mut grooves = String::from("[");
    let groove_count = 32usize;
    for i in 0..groove_count {
        let t = i as f64 / (groove_count - 1) as f64;
        let band = i % 7 == 3;
        let radius = 37.5 + t * 55.0 + rng.range(-0.35, 0.35);
        let width = if band {
            rng.range(0.9, 1.5)
        } else {
            rng.range(0.28, 0.62)
        };
        let opacity = if band {
            rng.range(0.1, 0.2)
        } else {
            rng.range(0.045, 0.17)
        };
        if i > 0 {
            grooves.push(',');
        }
        grooves.push_str(&format!(
            "{{\"r\":{},\"width\":{},\"opacity\":{}}}",
            json_f64(radius),
            json_f64(width),
            json_f64(opacity)
        ));
    }
    grooves.push(']');

    // Curved glints rotate with the record so motion is visible even though
    // the groove rings are mostly symmetric.
    let glints_spec: [(f64, f64, f64); 4] = [
        (54.0, 0.085, 1.5),
        (68.0, 0.07, 1.9),
        (81.0, 0.06, 1.2),
        (90.0, 0.08, 0.9),
    ];
    let base_angle = rng.range(0.0, 360.0);
    let mut glints = String::from("[");
    for (i, (radius, opacity, width)) in glints_spec.iter().enumerate() {
        let start = (base_angle + i as f64 * 74.0 + rng.range(-18.0, 18.0)) % 360.0;
        let sweep = rng.range(26.0, 68.0);
        let path = arc_path(100.0, 100.0, *radius, start, sweep);
        if i > 0 {
            glints.push(',');
        }
        glints.push_str(&format!(
            "{{\"d\":{},\"width\":{},\"opacity\":{}}}",
            json_string(&path),
            json_f64(*width),
            json_f64(*opacity)
        ));
    }
    glints.push(']');

    format!(
        "{{\"label\":{},\"labelBright\":{},\"labelDark\":{},\"labelInk\":{},\"spinSeconds\":{},\"labelRadius\":{},\"holeRadius\":{},\"grooves\":{},\"glints\":{}}}",
        json_string(label),
        json_string(label_bright),
        json_string(label_dark),
        json_string(label_ink),
        json_f64(spin_seconds),
        json_f64(label_radius),
        json_f64(hole_radius),
        grooves,
        glints
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spec_is_deterministic_and_complete() {
        let a = spec_json("Artist\u{0}Album");
        let b = spec_json("Artist\u{0}Album");
        assert_eq!(a, b);
        assert!(a.contains("\"grooves\":["));
        assert!(a.contains("\"glints\":["));
        assert!(a.contains("\"spinSeconds\":2.4"));
    }

    #[test]
    fn arc_path_spans_requested_sweep() {
        let path = arc_path(100.0, 100.0, 50.0, 0.0, 90.0);
        assert!(path.starts_with("M 150.00 100.00 A 50.00 50.00 0 0 1 "));
        assert!(path.ends_with("150.00"));
    }
}

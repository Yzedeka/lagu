//! Vinyl record artwork specification for album tiles and the album detail page.
//!
//! These values mirror the original Lagu `cover3d` record: the sleeve takes
//! two thirds of a 3:2 stage, the disc sits half behind it at the same height,
//! and the album artwork is clipped as a circular 42% label. The renderer
//! (`VinylDisc.tsx`) applies the returned CSS variables.

use crate::json::{json_f64, json_string};

/// Exact groove pattern from the original Lagu record.
const DISC_BACKGROUND: &str =
    "repeating-radial-gradient(circle at 50% 50%, #131313 0 2px, #232323 2px 4px)";

/// Build the vinyl disc specification JSON.
pub fn spec_json(_seed: &str) -> String {
    format!(
        "{{\"discBackground\":{},\"spinSeconds\":{},\"perspectivePx\":{},\"tiltDegrees\":{},\"labelPercent\":{},\"coverPercent\":{},\"discLeftPercent\":{}}}",
        json_string(DISC_BACKGROUND),
        json_f64(4.0),
        json_f64(1200.0),
        json_f64(-16.0),
        json_f64(42.0),
        json_f64(66.6667),
        json_f64(33.3333)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spec_matches_original_cover3d_geometry() {
        let spec = spec_json("Artist\u{0}Album");
        assert!(spec.contains("repeating-radial-gradient"));
        assert!(spec.contains("#131313 0 2px, #232323 2px 4px"));
        assert!(spec.contains("\"spinSeconds\":4.0"));
        assert!(spec.contains("\"perspectivePx\":1200.0"));
        assert!(spec.contains("\"tiltDegrees\":-16.0"));
        assert!(spec.contains("\"labelPercent\":42.0"));
        assert!(spec.contains("\"coverPercent\":66.6667"));
        assert!(spec.contains("\"discLeftPercent\":33.3333"));
    }
}

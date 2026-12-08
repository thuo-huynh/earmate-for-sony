//! The app icon, drawn in code so there is no binary asset to keep in sync: a rounded accent
//! square with a white "E"-like mark made of three bars.

/// Returns `size`×`size` RGBA pixels.
pub fn rgba(size: u32) -> Vec<u8> {
    let s = size as f32;
    let radius = s * 0.28;
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let inside = rounded_rect_coverage(fx, fy, s, radius);
            let bar = is_mark(fx / s, fy / s);
            let (r, g, b) = if bar { (255, 255, 255) } else { (0x4A, 0x5B, 0xD9) };
            out.extend_from_slice(&[r, g, b, (inside * 255.0) as u8]);
        }
    }
    out
}

fn rounded_rect_coverage(x: f32, y: f32, s: f32, r: f32) -> f32 {
    let cx = x.clamp(r, s - r);
    let cy = y.clamp(r, s - r);
    let d = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
    (r - d + 0.5).clamp(0.0, 1.0)
}

fn is_mark(u: f32, v: f32) -> bool {
    let stem = (0.30..0.42).contains(&u) && (0.25..0.75).contains(&v);
    let bar = |top: f32, len: f32| (0.30..0.30 + len).contains(&u) && (top..top + 0.11).contains(&v);
    stem || bar(0.25, 0.42) || bar(0.445, 0.34) || bar(0.64, 0.42)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_has_transparent_corners_and_opaque_centre() {
        let px = rgba(32);
        assert_eq!(px.len(), 32 * 32 * 4);
        assert_eq!(px[3], 0, "top-left corner is transparent");
        let centre = ((16 * 32 + 16) * 4) as usize;
        assert_eq!(px[centre + 3], 255);
    }
}

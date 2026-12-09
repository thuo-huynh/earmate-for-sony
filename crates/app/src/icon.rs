//! The app icon, drawn in code: Earmate's mark from the README banner and the title bar, a violet
//! rounded square with dark outlined headphones. The tray uses it directly; the exe icon
//! (`icons/`) and the MSIX tiles (`packaging/Images/`) are files made from it, and a test checks
//! they are up to date (`EARMATE_WRITE_ICONS=1 cargo test -p earmate icon` rewrites them).

/// The accent violet (`--accent` in the UI).
const VIOLET: [f32; 3] = [123.0, 116.0, 255.0];
/// The page background, used for the headphones' lines.
const INK: [f32; 3] = [10.0, 12.0, 17.0];

/// The mark is drawn on a 128-unit square, matching `docs/banner.svg`.
const UNIT: f32 = 128.0;
const CORNER: f32 = 36.0;
const LINE: f32 = 10.0;
/// The headband's arc: centre and radius.
const BAND: (f32, f32, f32) = (64.0, 66.0, 34.0);
/// Straight strokes: the headband's sides and the two ear cups' outlines.
const SEGMENTS: [[f32; 4]; 10] = [
    [30.0, 66.0, 30.0, 78.0],
    [98.0, 66.0, 98.0, 78.0],
    [30.0, 78.0, 44.0, 78.0],
    [44.0, 78.0, 44.0, 102.0],
    [44.0, 102.0, 30.0, 102.0],
    [30.0, 102.0, 30.0, 78.0],
    [84.0, 78.0, 98.0, 78.0],
    [98.0, 78.0, 98.0, 102.0],
    [98.0, 102.0, 84.0, 102.0],
    [84.0, 102.0, 84.0, 78.0],
];

/// Returns `size`×`size` RGBA pixels of the mark, filling the square.
pub fn rgba(size: u32) -> Vec<u8> {
    tile(size, size, size)
}

/// Returns `width`×`height` RGBA pixels: the mark, `mark` pixels wide, centred on a transparent
/// background.
pub fn tile(width: u32, height: u32, mark: u32) -> Vec<u8> {
    let scale = UNIT / mark as f32;
    // Keep the lines at least 1.6 pixels thick so the headphones stay readable at 16 pixels.
    let line = LINE.max(1.6 * scale);
    let (left, top) = ((width - mark) as f32 / 2.0, (height - mark) as f32 / 2.0);
    let mut out = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            // Work in the mark's units; half a pixel there is `scale / 2` units.
            let u = (x as f32 + 0.5 - left) * scale;
            let v = (y as f32 + 0.5 - top) * scale;
            let inside = coverage(CORNER - rounded_square_distance(u, v), scale);
            let ink = coverage(line / 2.0 - stroke_distance(u, v), scale);
            let rgb = |i: usize| (VIOLET[i] + (INK[i] - VIOLET[i]) * ink).round() as u8;
            out.extend_from_slice(&[rgb(0), rgb(1), rgb(2), (inside * 255.0).round() as u8]);
        }
    }
    out
}

/// How much of a pixel lies inside an edge `d` units away (positive inside), for pixels `scale`
/// units wide.
fn coverage(d: f32, scale: f32) -> f32 {
    (d / scale + 0.5).clamp(0.0, 1.0)
}

/// Distance from the centre of the square's rounded corners (inside is below `CORNER`).
fn rounded_square_distance(u: f32, v: f32) -> f32 {
    let cu = u.clamp(CORNER, UNIT - CORNER);
    let cv = v.clamp(CORNER, UNIT - CORNER);
    (u - cu).hypot(v - cv)
}

/// Distance to the nearest centre line of the headphones' strokes.
fn stroke_distance(u: f32, v: f32) -> f32 {
    let (cx, cy, r) = BAND;
    let arc = if v <= cy { ((u - cx).hypot(v - cy) - r).abs() } else { f32::INFINITY };
    SEGMENTS.iter().map(|&[x0, y0, x1, y1]| segment_distance(u, v, x0, y0, x1, y1)).fold(arc, f32::min)
}

fn segment_distance(u: f32, v: f32, x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let t = (((u - x0) * dx + (v - y0) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (u - x0 - t * dx).hypot(v - y0 - t * dy)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    #[test]
    fn icon_has_transparent_corners_violet_centre_and_dark_headband() {
        let px = rgba(128);
        assert_eq!(px.len(), 128 * 128 * 4);
        assert_eq!(px[3], 0, "top-left corner is transparent");
        let at = |x: usize, y: usize| &px[(y * 128 + x) * 4..][..4];
        assert_eq!(at(64, 64), [123, 116, 255, 255], "centre is violet");
        assert_eq!(at(64, 32), [10, 12, 17, 255], "top of the headband is dark");
    }

    #[test]
    fn tile_centres_the_mark_on_a_transparent_background() {
        let px = tile(310, 150, 110);
        let alpha = |x: usize, y: usize| px[(y * 310 + x) * 4 + 3];
        assert_eq!(alpha(10, 75), 0);
        assert_eq!(alpha(155, 75), 255);
    }

    /// Each file made from the mark: path from the repo root, size, and mark size (smaller than
    /// the size when the file has a margin).
    const PNGS: [(&str, u32, u32, u32); 8] = [
        ("crates/app/icons/32x32.png", 32, 32, 32),
        ("crates/app/icons/128x128.png", 128, 128, 128),
        ("crates/app/icons/icon.png", 512, 512, 512),
        ("packaging/Images/Square44x44Logo.png", 44, 44, 44),
        ("packaging/Images/Square44x44Logo.targetsize-256.png", 256, 256, 256),
        ("packaging/Images/StoreLogo.png", 50, 50, 50),
        ("packaging/Images/Square150x150Logo.png", 150, 150, 110),
        ("packaging/Images/Wide310x150Logo.png", 310, 150, 110),
    ];
    const ICO: &str = "crates/app/icons/icon.ico";
    const ICO_SIZES: [u32; 6] = [16, 24, 32, 48, 64, 256];

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn encode_png(width: u32, height: u32, px: &[u8]) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut enc = png::Encoder::new(&mut bytes, width, height);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(px).unwrap();
        bytes
    }

    fn decode_png(path: &Path) -> Option<(u32, u32, Vec<u8>)> {
        let mut reader = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).ok()?)).read_info().ok()?;
        let mut buf = vec![0; reader.output_buffer_size()?];
        let info = reader.next_frame(&mut buf).ok()?;
        (info.color_type == png::ColorType::Rgba).then(|| (info.width, info.height, buf[..info.buffer_size()].to_vec()))
    }

    fn decode_ico(path: &Path) -> Option<Vec<(u32, Vec<u8>)>> {
        let dir = ico::IconDir::read(std::fs::File::open(path).ok()?).ok()?;
        dir.entries().iter().map(|e| e.decode().ok().map(|i| (i.width(), i.rgba_data().to_vec()))).collect()
    }

    /// The exe icon and MSIX tiles must show the same mark as the tray. Rewrite them with
    /// `EARMATE_WRITE_ICONS=1 cargo test -p earmate icon`.
    #[test]
    fn icon_files_are_up_to_date() {
        let write = std::env::var_os("EARMATE_WRITE_ICONS").is_some();
        let stale = "icon files are stale: run EARMATE_WRITE_ICONS=1 cargo test -p earmate icon";
        for (path, width, height, mark) in PNGS {
            let px = tile(width, height, mark);
            let path = root().join(path);
            if write {
                std::fs::write(&path, encode_png(width, height, &px)).unwrap();
            }
            assert!(decode_png(&path) == Some((width, height, px)), "{} differs: {stale}", path.display());
        }
        let want: Vec<(u32, Vec<u8>)> = ICO_SIZES.iter().map(|&s| (s, rgba(s))).collect();
        let path = root().join(ICO);
        if write {
            let mut dir = ico::IconDir::new(ico::ResourceType::Icon);
            for (size, px) in &want {
                let image = ico::IconImage::from_rgba_data(*size, *size, px.clone());
                dir.add_entry(ico::IconDirEntry::encode_as_png(&image).unwrap());
            }
            dir.write(std::fs::File::create(&path).unwrap()).unwrap();
        }
        assert!(decode_ico(&path) == Some(want), "{} differs: {stale}", path.display());
    }
}

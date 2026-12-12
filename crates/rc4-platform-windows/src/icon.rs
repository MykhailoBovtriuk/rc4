pub const ICON_SIZE: u32 = 64;

/// Encodes top-down BGRA pixels (as GDI returns them) as an RGBA PNG.
pub fn bgra_to_png(width: u32, height: u32, bgra: &[u8]) -> Option<Vec<u8>> {
    if bgra.len() != (width * height * 4) as usize {
        return None;
    }
    let mut rgba = bgra.to_vec();
    for px in rgba.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
    // Icons without an alpha mask come back from GetDIBits with alpha 0 everywhere.
    if rgba.as_chunks::<4>().0.iter().all(|px| px[3] == 0) {
        for px in rgba.as_chunks_mut::<4>().0 {
            px[3] = 255;
        }
    }
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().ok()?.write_image_data(&rgba).ok()?;
    Some(out)
}

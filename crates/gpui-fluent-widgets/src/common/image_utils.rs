use gpui::Rgba;
use std::collections::HashMap;

/// Dominant color extraction helper (`DominantColor`).
pub struct DominantColor;

impl DominantColor {
    /// Extracts the most prominent quantized color from raw RGBA8 pixel bytes.
    /// Ignores nearly transparent pixels and extreme pure black/white backgrounds when possible.
    pub fn from_rgba_pixels(pixels: &[u8]) -> Option<Rgba> {
        type BucketKey = (u8, u8, u8);
        type BucketSum = (u64, u64, u64, u64);
        let mut buckets: HashMap<BucketKey, BucketSum> = HashMap::new();
        for &[r, g, b, a] in pixels.as_chunks::<4>().0 {
            if a < 128 {
                continue;
            }
            let lum = r as u16 + g as u16 + b as u16;
            if !(36..=720).contains(&lum) {
                continue;
            }
            let key = (r >> 4, g >> 4, b >> 4);
            let entry = buckets.entry(key).or_insert((0, 0, 0, 0));
            entry.0 += r as u64;
            entry.1 += g as u64;
            entry.2 += b as u64;
            entry.3 += 1;
        }
        let best = buckets.into_values().max_by_key(|v| v.3)?;
        let count = best.3.max(1) as f32;
        Some(Rgba {
            r: (best.0 as f32 / count) / 255.0,
            g: (best.1 as f32 / count) / 255.0,
            b: (best.2 as f32 / count) / 255.0,
            a: 1.0,
        })
    }
}

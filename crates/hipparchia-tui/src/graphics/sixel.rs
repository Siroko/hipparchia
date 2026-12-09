use ratatui::layout::Rect;
use std::collections::HashMap;
use std::fmt::Write as _;

/// Encodes an RGBA8 frame as a Sixel DCS sequence positioned at `target`,
/// scaled with nearest-neighbor to fit `target` cells given `cell_px`.
///
/// Hipparchia frames use at most 128 gray levels + 1 highlight spot color (<= 129
/// unique colors), which maps losslessly into Sixel's 256-color palette without
/// lossy quantization. Arbitrary user images with >256 colors fall back to a
/// deterministic 240-color palette (6x6x6 RGB cube + 24 grayscale steps).
pub fn encode_sixel_frame(
    rgba: &[u8],
    width: u32,
    height: u32,
    target: Rect,
    cell_px: (u16, u16),
) -> String {
    if width == 0 || height == 0 || target.width == 0 || target.height == 0 {
        return String::new();
    }
    let expected = (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(4);
    if rgba.len() < expected {
        return String::new();
    }

    let max_px_w = u32::from(target.width) * u32::from(cell_px.0.max(1));
    let max_px_h = u32::from(target.height) * u32::from(cell_px.1.max(1));

    // Preserve aspect ratio in pixels; prefer crisp integer upscaling when larger.
    let (dst_w, dst_h) = if max_px_w >= width && max_px_h >= height {
        let factor = (max_px_w / width).min(max_px_h / height).max(1);
        (width * factor, height * factor)
    } else {
        let scale = (f64::from(max_px_w) / f64::from(width))
            .min(f64::from(max_px_h) / f64::from(height));
        (
            (f64::from(width) * scale).round().max(1.0) as u32,
            (f64::from(height) * scale).round().max(1.0) as u32,
        )
    };

    // Build palette & indexed pixel buffer at source resolution first (fast!).
    let (palette, src_indices) = build_palette(&rgba[..expected]);

    let mut out = String::with_capacity((dst_w * dst_h / 2) as usize + 512);
    // Position cursor at top-left of target area.
    let _ = write!(out, "\x1b[{};{}H", target.y + 1, target.x + 1);
    // Enter Sixel mode: P2=1 (preserve background), raster attributes 1:1 aspect.
    let _ = write!(out, "\x1bP0;1q\"1;1;{dst_w};{dst_h}");

    for (idx, &(r, g, b)) in palette.iter().enumerate() {
        let rp = (u32::from(r) * 100 + 127) / 255;
        let gp = (u32::from(g) * 100 + 127) / 255;
        let bp = (u32::from(b) * 100 + 127) / 255;
        let _ = write!(out, "#{idx};2;{rp};{gp};{bp}");
    }

    let dst_w_usize = dst_w as usize;
    let mut row_colors = vec![0u8; dst_w_usize * 6];
    let mut used_in_band = [false; 256];
    let mut band_bits = vec![0u8; dst_w_usize];

    let mut band_y = 0u32;
    while band_y < dst_h {
        let band_rows = (dst_h - band_y).min(6);
        used_in_band.fill(false);

        for dy in 0..band_rows {
            let sy = ((band_y + dy) * height / dst_h).min(height - 1);
            let row_offset = (dy as usize) * dst_w_usize;
            for dx in 0..dst_w {
                let sx = (dx * width / dst_w).min(width - 1);
                let color_idx = src_indices[(sy * width + sx) as usize];
                row_colors[row_offset + dx as usize] = color_idx;
                used_in_band[color_idx as usize] = true;
            }
        }

        let mut first_color_in_band = true;
        for (color_idx, &is_used) in used_in_band.iter().enumerate().take(palette.len()) {
            if !is_used {
                continue;
            }
            if !first_color_in_band {
                out.push('$'); // Graphics carriage return to start of same 6px band
            }
            first_color_in_band = false;
            let _ = write!(out, "#{color_idx}");

            band_bits.fill(0);
            for dy in 0..band_rows {
                let bit = 1u8 << dy;
                let row_offset = (dy as usize) * dst_w_usize;
                for dx in 0..dst_w_usize {
                    if usize::from(row_colors[row_offset + dx]) == color_idx {
                        band_bits[dx] |= bit;
                    }
                }
            }

            write_sixel_rle(&mut out, &band_bits);
        }

        band_y += 6;
        if band_y < dst_h {
            out.push('-'); // Graphics newline (advance 6 pixels)
        }
    }

    out.push_str("\x1b\\");
    out
}

fn write_sixel_rle(out: &mut String, bits: &[u8]) {
    let mut i = 0;
    while i < bits.len() {
        let b = bits[i];
        let mut run = 1usize;
        while i + run < bits.len() && bits[i + run] == b {
            run += 1;
        }
        let ch = (b + 63) as char;
        if run >= 4 {
            let _ = write!(out, "!{run}{ch}");
        } else {
            for _ in 0..run {
                out.push(ch);
            }
        }
        i += run;
    }
}

fn build_palette(rgba: &[u8]) -> (Vec<(u8, u8, u8)>, Vec<u8>) {
    let mut palette: Vec<(u8, u8, u8)> = Vec::new();
    let mut map: HashMap<(u8, u8, u8), u8> = HashMap::new();
    let mut indices = Vec::with_capacity(rgba.len() / 4);
    let mut overflow = false;

    for px in rgba.as_chunks::<4>().0 {
        let rgb = (px[0], px[1], px[2]);
        if let Some(&idx) = map.get(&rgb) {
            indices.push(idx);
        } else if palette.len() < 256 {
            let idx = palette.len() as u8;
            palette.push(rgb);
            map.insert(rgb, idx);
            indices.push(idx);
        } else {
            overflow = true;
            break;
        }
    }

    if !overflow {
        return (palette, indices);
    }

    // Fallback for arbitrary loaded images (>256 unique RGB colors):
    // 6x6x6 RGB cube (216 colors) = exact deterministic quantization.
    let mut fallback_palette = Vec::with_capacity(216);
    for r in 0..6u8 {
        for g in 0..6u8 {
            for b in 0..6u8 {
                fallback_palette.push((r * 51, g * 51, b * 51));
            }
        }
    }
    let fallback_indices = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .map(|px| {
            let ri = (u16::from(px[0]) * 5 + 127) / 255;
            let gi = (u16::from(px[1]) * 5 + 127) / 255;
            let bi = (u16::from(px[2]) * 5 + 127) / 255;
            (ri * 36 + gi * 6 + bi) as u8
        })
        .collect();
    (fallback_palette, fallback_indices)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_valid_sixel_dcs_with_exact_palette() {
        // 4x6 image: half gray, half highlight blue
        let mut rgba = Vec::with_capacity(4 * 6 * 4);
        for y in 0..6 {
            for x in 0..4 {
                if x < 2 {
                    rgba.extend_from_slice(&[120, 120, 120, 255]);
                } else {
                    rgba.extend_from_slice(&[0, 0, 255, 255]);
                }
                let _ = y;
            }
        }
        let seq = encode_sixel_frame(&rgba, 4, 6, Rect::new(2, 1, 20, 10), (8, 16));
        assert!(seq.starts_with("\x1b[2;3H\x1bP0;1q\"1;1;"));
        assert!(seq.contains("#0;2;47;47;47"));
        assert!(seq.contains("#1;2;0;0;100"));
        assert!(seq.ends_with("\x1b\\"));
    }
}

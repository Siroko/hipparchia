use super::{fit_rect_in_cells, ColorDepth};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::widgets::Widget;

/// Renders an RGBA8 frame using Unicode upper half-blocks (`▀`, U+2580),
/// packing 2 vertical pixels per terminal cell (foreground = top, background = bottom).
pub struct HalfBlockCanvas<'a> {
    pub rgba: &'a [u8],
    pub width: u32,
    pub height: u32,
    pub color_depth: ColorDepth,
    pub cell_px: (u16, u16),
}

impl Widget for HalfBlockCanvas<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let target = fit_rect_in_cells(area, self.width, self.height, self.cell_px, true);
        if target.width == 0 || target.height == 0 {
            return;
        }
        let expected_len = (self.width as usize)
            .saturating_mul(self.height as usize)
            .saturating_mul(4);
        if self.rgba.len() < expected_len {
            return;
        }

        let dst_w = u32::from(target.width);
        let dst_h = u32::from(target.height) * 2;

        for row in 0..target.height {
            let sy_top = ((u32::from(row) * 2) * self.height / dst_h).min(self.height - 1);
            let sy_bot = ((u32::from(row) * 2 + 1) * self.height / dst_h).min(self.height - 1);

            for col in 0..target.width {
                let sx = (u32::from(col) * self.width / dst_w).min(self.width - 1);

                let top = pixel_rgb(self.rgba, self.width, sx, sy_top);
                let bot = pixel_rgb(self.rgba, self.width, sx, sy_bot);

                let fg = map_color(top, self.color_depth);
                let bg = map_color(bot, self.color_depth);

                if let Some(cell) = buf.cell_mut((target.x + col, target.y + row)) {
                    cell.set_char('▀').set_fg(fg).set_bg(bg);
                }
            }
        }
    }
}

#[inline]
fn pixel_rgb(rgba: &[u8], width: u32, x: u32, y: u32) -> (u8, u8, u8) {
    let idx = ((y * width + x) * 4) as usize;
    (rgba[idx], rgba[idx + 1], rgba[idx + 2])
}

#[inline]
pub fn map_color((r, g, b): (u8, u8, u8), depth: ColorDepth) -> Color {
    match depth {
        ColorDepth::TrueColor => Color::Rgb(r, g, b),
        ColorDepth::Ansi256 => Color::Indexed(rgb_to_ansi256(r, g, b)),
    }
}

/// Accurate RGB -> xterm-256 mapping comparing both the 6x6x6 color cube (16..231)
/// and the 24-step grayscale ramp (232..255). Preserves Hipparchia's gray steps
/// as well as its highlight spot colors cleanly on 256-color terminals.
pub fn rgb_to_ansi256(r: u8, g: u8, b: u8) -> u8 {
    // Best candidate in 6x6x6 color cube.
    let ri = cube_index(r);
    let gi = cube_index(g);
    let bi = cube_index(b);
    let cube_code = 16 + 36 * ri + 6 * gi + bi;
    let cr = CUBE_LEVELS[ri as usize];
    let cg = CUBE_LEVELS[gi as usize];
    let cb = CUBE_LEVELS[bi as usize];
    let cube_dist = color_dist_sq((r, g, b), (cr, cg, cb));

    // Best candidate in 24-step grayscale ramp (8, 18, ..., 238).
    let avg = ((u16::from(r) + u16::from(g) + u16::from(b)) / 3) as u8;
    let gray_idx = if avg < 8 {
        0
    } else if avg > 238 {
        23
    } else {
        ((avg - 8) as u16 * 23 / 230) as u8
    };
    let gray_val = 8 + gray_idx * 10;
    let gray_code = 232 + gray_idx;
    let gray_dist = color_dist_sq((r, g, b), (gray_val, gray_val, gray_val));

    if gray_dist < cube_dist {
        gray_code
    } else {
        cube_code
    }
}

const CUBE_LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];

fn cube_index(v: u8) -> u8 {
    let mut best = 0u8;
    let mut best_err = u16::MAX;
    for (idx, &lvl) in CUBE_LEVELS.iter().enumerate() {
        let err = v.abs_diff(lvl) as u16;
        if err < best_err {
            best_err = err;
            best = idx as u8;
        }
    }
    best
}

fn color_dist_sq(a: (u8, u8, u8), b: (u8, u8, u8)) -> u32 {
    let dr = i32::from(a.0) - i32::from(b.0);
    let dg = i32::from(a.1) - i32::from(b.1);
    let db = i32::from(a.2) - i32::from(b.2);
    (dr * dr + dg * dg + db * db) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_top_and_bottom_pixels_into_halfblock_cell() {
        // 2x2 image: top row white, bottom row black
        let rgba = vec![
            255, 255, 255, 255, 255, 255, 255, 255, // row 0
            0, 0, 0, 255, 0, 0, 0, 255, // row 1
        ];
        let area = Rect::new(0, 0, 2, 1);
        let mut buf = Buffer::empty(area);
        HalfBlockCanvas {
            rgba: &rgba,
            width: 2,
            height: 2,
            color_depth: ColorDepth::TrueColor,
            cell_px: (8, 16),
        }
        .render(area, &mut buf);

        let cell = buf.cell((0, 0)).unwrap();
        assert_eq!(cell.symbol(), "▀");
        assert_eq!(cell.fg, Color::Rgb(255, 255, 255));
        assert_eq!(cell.bg, Color::Rgb(0, 0, 0));
    }

    #[test]
    fn ansi256_maps_black_white_gray_and_spot_blue() {
        assert_eq!(rgb_to_ansi256(0, 0, 0), 16);
        assert_eq!(rgb_to_ansi256(255, 255, 255), 231);
        assert_eq!(rgb_to_ansi256(0, 0, 255), 21); // pure blue in 6x6x6 cube
        let mid_gray = rgb_to_ansi256(128, 128, 128);
        assert!(mid_gray >= 232, "expected grayscale ramp, got {mid_gray}");
    }
}

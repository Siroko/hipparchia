//! Gray-level color state on the [`Context`]: `background`, `fill`, `stroke`,
//! `no_fill`, `no_stroke` and `stroke_weight`. TRCC has no color — everything
//! is one of [`GRAY_LEVELS`] gray levels (0 = black, 127 = white), with a
//! single exception: [`Context::highlight`] sets the fill to pure green
//! `#00ff00`.

use crate::context::Context;
use crate::GRAY_LEVELS;

/// Stroke cap style for `line`. Only [`StrokeCap::Rect`] exists: lines are
/// rendered as quads that end exactly at their endpoints (butt cap), which is
/// what Processing's `strokeCap(RECT)` means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrokeCap {
    /// Butt cap — the line ends exactly at the endpoint (the only style).
    Rect,
}

/// Map a gray level (0..=127, clamped) to a linear RGBA intensity in [0, 1].
pub(crate) fn gray_color(level: u8) -> [f32; 4] {
    let v = gray_f64(level) as f32;
    [v, v, v, 1.0]
}

/// Map a gray level to a linear intensity in [0, 1] (clamped to 0..=127).
fn gray_f64(level: u8) -> f64 {
    level.min(GRAY_LEVELS - 1) as f64 / (GRAY_LEVELS - 1) as f64
}

impl Context {
    /// Set the background/clear gray level (0 = black, 127 = white).
    pub fn background(&mut self, gray: u8) {
        let v = gray_f64(gray);
        self.clear = wgpu::Color { r: v, g: v, b: v, a: 1.0 };
    }

    /// Set the fill gray level (0 = black, 127 = white).
    pub fn fill(&mut self, gray: u8) {
        self.fill = gray_color(gray);
        self.do_fill = true;
    }

    /// Set the fill to the one non-gray exception color: pure green `#00ff00`
    /// (like Processing's `fill(#00ff00)`). Takes no arguments.
    pub fn highlight(&mut self) {
        self.fill = [0.0, 1.0, 0.0, 1.0];
        self.do_fill = true;
    }

    /// Disable filling.
    pub fn no_fill(&mut self) {
        self.do_fill = false;
    }

    /// Set the stroke gray level (0 = black, 127 = white).
    pub fn stroke(&mut self, gray: u8) {
        self.stroke = gray_color(gray);
        self.do_stroke = true;
    }

    /// Set the stroke width in canvas pixels (default 1.0; values <= 0 draw no stroke).
    pub fn stroke_weight(&mut self, w: f32) {
        self.stroke_weight = w.max(0.0);
    }

    /// Set the stroke cap. Only [`StrokeCap::Rect`] is supported (and is the
    /// default behavior of `line`), so this is accepted for sketch
    /// compatibility and currently has no further effect.
    pub fn stroke_cap(&mut self, _cap: StrokeCap) {}

    /// Disable stroking.
    pub fn no_stroke(&mut self) {
        self.do_stroke = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gray_levels_are_clamped_to_128_and_achromatic() {
        let mut h = Context::new(128, 128);
        h.fill(200); // clamped to 127 = white
        assert_eq!(h.fill, [1.0, 1.0, 1.0, 1.0]);
        h.fill(64);
        let v = 64.0 / 127.0;
        assert!((h.fill[0] - v as f32).abs() < 1e-6);
        assert_eq!(h.fill[0], h.fill[1]);
        assert_eq!(h.fill[1], h.fill[2]);
        assert_eq!(h.fill[3], 1.0);
        h.background(12);
        let b = 12.0 / 127.0;
        assert!((h.clear.r - b).abs() < 1e-6);
        assert_eq!(h.clear.r, h.clear.g);
        assert_eq!(h.clear.g, h.clear.b);
    }

    #[test]
    fn highlight_is_pure_00ff00_and_enables_fill() {
        let mut h = Context::new(128, 128);
        h.fill(64);
        h.highlight();
        assert_eq!(h.fill, [0.0, 1.0, 0.0, 1.0]); // #00ff00, not a gray level
        assert!(h.do_fill);
        h.no_fill();
        h.highlight(); // re-enables fill, like fill()
        assert!(h.do_fill);
        assert_eq!(h.fill, [0.0, 1.0, 0.0, 1.0]);
    }
}

//! Remix of a Processing invert sketch: FG/BG swap every 90 frames and the
//! centered circle grows/shrinks. 900x900 -> 128x128, #F1F1F1 -> gray 120,
//! #000000 -> gray 0, diameter 600 -> 85 (scaled), step 4 -> 0.6.
//! Run: cargo run --example invert_circle -> invert_circle-1.gif (128x128, 180 frames @ 15 fps)
use hipparchia::prelude::*;

struct InvertCircle {
    invert: bool,
    diameter: f32,
}

impl Sketch for InvertCircle {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128); // was size(900, 900)
        h.dur(180); // two invert toggles (every 90 frames)
        h.save_gif(15, 180, GifMode::EveryFrame);
        self.invert = false;
        self.diameter = 600.0 * 128.0 / 900.0; // 85.3
    }
    fn draw(&mut self, h: &mut Context) {
        if h.frame_count % 90 == 0 {
            self.invert = !self.invert;
        }
        let (fg, bg) = if self.invert { (120u8, 0u8) } else { (0u8, 120u8) };
        self.diameter += if self.invert { 0.6 } else { -0.6 }; // 4 * 128/900
        h.background(bg);
        h.fill(fg);
        h.no_stroke();
        h.circle(h.width as f32 / 2.0, h.height as f32 / 2.0, self.diameter);
    }
}

fn main() { hipparchia::run(InvertCircle { invert: false, diameter: 0.0 }); }

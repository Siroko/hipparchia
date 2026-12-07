//! Port of "Circular Distribution (Examples)" (Mastering the For-Loop):
//! a rotating spiral of 120 squares, each rotated by i * step * frameCount.
//!
//! Run with: cargo run --example circular_spiral
//! Writes circular_spiral-1.gif (128x128, 60 frames at 10 fps).
//!
//! Porting notes (framework constraints):
//! - size(900, 900) is clamped to MAX_SIZE (128) for canvas + GIF; zoom(900/128)
//!   enlarges only the preview window — the GIF stays 128x128
//! - sizes (i*3 offset, 55px rect) are scaled by 128/900
//! - rectMode(CENTER) -> h.rect_mode(RectMode::Center), so rect(0, 0, w, h)
//!   keeps its Processing meaning (centered)
//! - the original calls noFill() after fill(), which would draw nothing;
//!   the port keeps the black fill so the squares are visible
//! - frameRate(10) -> save_gif(10, 60, GifMode::EveryFrame); dur(60) stops the sketch afterwards

use hipparchia::prelude::*;

struct CircularSpiral;

impl Sketch for CircularSpiral {
    fn setup(&mut self, h: &mut Context) {
        h.size(900, 900); // canvas/GIF clamped to 128x128
        h.zoom(900.0 / MAX_SIZE as f32); // window: 900x900 preview
        h.dur(60); // stop after 60 frames
        h.save_gif(10, 60, GifMode::EveryFrame); // frameRate(10) -> circular_spiral-1.gif
    }

    fn draw(&mut self, h: &mut Context) {
        let s = MAX_SIZE as f32 / 900.0; // 900px original -> 128px canvas

        h.background(120); // #f1f1f1 as gray level
        h.no_stroke();
        h.fill(0); // #000000 as gray level

        let tiles = 120;
        let step = 360.0 / tiles as f32;

        h.push();
        h.translate(h.width as f32 / 2.0, h.height as f32 / 2.0);
        for i in 0..tiles {
            h.push();
            h.rotate((i as f32 * step * h.frame_count as f32).to_radians());
            h.translate(i as f32 * 3.0 * s, 0.0);
            let w = 55.0 * s;
            h.rect(-w / 2.0, -w / 2.0, w, w); // rectMode(CENTER) adaptation
            h.pop();
        }
        h.pop();
    }
}

fn main() {
    hipparchia::run(CircularSpiral);
}

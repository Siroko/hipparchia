//! Port of "Linear Distribution" (Mastering the For-Loop): a row of circles
//! distributed evenly across the width.
//!
//! Run with: cargo run --example linear_distribution
//! Writes linear_distribution-1.gif (128x128, 60 frames at 15 fps).
//!
//! Porting notes (framework constraints):
//! - size(900, 900) is clamped to MAX_SIZE (128) for canvas + GIF; zoom(900/128)
//!   enlarges only the preview window — the GIF stays 128x128
//! - drawing happens in canvas coordinates (128), sizes are scaled by 128/900
//! - the mouse-driven variant (amount = 1 + mouseX * 0.1) is animated with
//!   frame_count instead: the tile count cycles 1..=20
//! - fill(#f1f1f1) -> gray level 120, background(0) -> gray level 0
//! - dur(60) stops the sketch after 60 frames; save_gif(15, 60, GifMode::EveryFrame) records them

use hipparchia::prelude::*;

struct LinearDistribution;

impl Sketch for LinearDistribution {
    fn setup(&mut self, h: &mut Context) {
        h.size(900, 900); // canvas/GIF clamped to 128x128
        h.zoom(900.0 / MAX_SIZE as f32); // window: 900x900 preview
        h.dur(60); // stop after 60 frames
        h.save_gif(15, 60, GifMode::EveryFrame); // -> linear_distribution-1.gif
    }

    fn draw(&mut self, h: &mut Context) {
        h.background(0); // black
        h.no_stroke();
        h.fill(120); // #f1f1f1 as gray level

        // float amount = int(1 + mouseX * 0.1) -> animated via frame_count
        let amount = 1.0 + ((h.frame_count / 3) % 20) as f32;
        let diameter = h.width as f32 / amount;

        h.push();
        h.translate(diameter / 2.0, h.height as f32 / 2.0);
        for i in 0..amount as i32 {
            h.ellipse(i as f32 * diameter, 0.0, diameter, diameter);
        }
        h.pop();
    }
}

fn main() {
    hipparchia::run(LinearDistribution);
}

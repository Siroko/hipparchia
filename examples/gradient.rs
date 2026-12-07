//! Sketch: horizontal gray gradient (0..=127) scrolling across the canvas.
//! One 1px-wide rect per column, fill level mapped from the x position.
//!
//! Run with: cargo run --example gradient
//! Writes gradient-1.gif (128x128, 60 frames at 15 fps).

use hipparchia::prelude::*;

struct Gradient;

impl Sketch for Gradient {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.zoom(4.0); // preview window: 512x512 (GIF stays 128x128)
        h.dur(60); // stop after 60 frames
        h.save_gif(15, 60, GifMode::EveryFrame); // -> gradient-1.gif
    }

    fn draw(&mut self, h: &mut Context) {
        h.no_stroke();
        let offset = h.frame_count as u32 % h.width;
        for x in 0..h.width {
            let level =
                map(((x + offset) % h.width) as f32, 0.0, h.width as f32, 0.0, 127.0) as u8;
            h.fill(level);
            h.rect(x as f32, 0.0, 1.0, h.height as f32);
        }
    }
}

fn main() {
    hipparchia::run(Gradient);
}

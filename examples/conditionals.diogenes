//! Conditionals: if/else picks what to draw — the circle switches side halfway
//! through, and a small square blinks every 20 frames.
//! Run: cargo run --example conditionals -> conditionals-1.gif (128x128, 60 frames @ 15 fps)
use hipparchia::prelude::*;

struct Conditionals;

impl Sketch for Conditionals {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(60);
        h.save_gif(15, 60, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        let cx = h.width as f32 / 2.0;
        let cy = h.height as f32 / 2.0;
        if h.frame_count < 30 {
            h.fill(0); // first half: black, left
            h.circle(cx - 24.0, cy, 24.0);
        } else {
            h.fill(100); // second half: gray, right
            h.circle(cx + 24.0, cy, 24.0);
        }
        if h.frame_count % 20 < 10 {
            h.fill(127); // blink: visible only in the first half of each 20 frames
            h.rect(cx - 4.0, 8.0, 8.0, 8.0);
        }
    }
}

fn main() { hipparchia::run(Conditionals); }

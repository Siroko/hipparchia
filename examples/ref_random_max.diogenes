//! Demo for `random_max`: a circle at a random position in [0, high) each frame.
//! Run: cargo run --example ref_random_max -> ref_random_max-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefRandomMax;
impl Sketch for RefRandomMax {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(0);
        h.circle(random_max(h.width as f32), random_max(h.height as f32), 24.0);
    }
}
fn main() { hipparchia::run(RefRandomMax); }

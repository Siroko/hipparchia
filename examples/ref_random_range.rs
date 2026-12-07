//! Demo for `random_range`: a circle with random position AND random diameter.
//! Run: cargo run --example ref_random_range -> ref_random_range-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefRandomRange;
impl Sketch for RefRandomRange {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(0);
        let diameter = random_range(8.0, 60.0);
        h.circle(random_range(0.0, h.width as f32), random_range(0.0, h.height as f32), diameter);
    }
}
fn main() { hipparchia::run(RefRandomRange); }

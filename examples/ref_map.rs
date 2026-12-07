//! Demo for `map`: frame_count mapped onto the x position of a square.
//! Run: cargo run --example ref_map -> ref_map-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefMap;
impl Sketch for RefMap {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(0);
        let x = map(h.frame_count as f32, 1.0, 30.0, 8.0, 104.0);
        h.rect(x, 54.0, 16.0, 20.0);
    }
}
fn main() { hipparchia::run(RefMap); }

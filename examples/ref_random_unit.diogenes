//! Demo for `random_unit`: 150 dots with random position AND random gray fill.
//! Run: cargo run --example ref_random_unit -> ref_random_unit-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefRandomUnit;
impl Sketch for RefRandomUnit {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(0);
        h.no_stroke();
        for _ in 0..150 {
            h.fill((random_unit() * 127.0) as u8);
            h.rect(random_max(h.width as f32), random_max(h.height as f32), 2.0, 2.0);
        }
    }
}
fn main() { hipparchia::run(RefRandomUnit); }

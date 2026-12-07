//! Demo for `fill`: four rects with different gray fill levels.
//! Run: cargo run --example ref_fill -> ref_fill-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefFill;
impl Sketch for RefFill {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(0);
        h.no_stroke();
        for i in 0..4 {
            h.fill((i as u8 * 42) + 20); // 20, 62, 104, 146 -> clamped 127
            h.rect(8.0 + i as f32 * 30.0, 44.0, 24.0, 40.0);
        }
    }
}
fn main() { hipparchia::run(RefFill); }

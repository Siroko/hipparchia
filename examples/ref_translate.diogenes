//! Demo for `translate`: a square moving across the canvas with frame_count.
//! Run: cargo run --example ref_translate -> ref_translate-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefTranslate;
impl Sketch for RefTranslate {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(0);
        let x = 8.0 + (h.frame_count as f32 * 3.5 % 104.0);
        h.push();
        h.translate(x, 64.0);
        h.rect(-10.0, -10.0, 20.0, 20.0);
        h.pop();
    }
}
fn main() { hipparchia::run(RefTranslate); }

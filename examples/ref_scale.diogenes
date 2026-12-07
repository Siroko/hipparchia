//! Demo for `scale`: non-uniform scaling (x grows, y shrinks) around the center.
//! Run: cargo run --example ref_scale -> ref_scale-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefScale;
impl Sketch for RefScale {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(0);
        let s = (h.frame_count as f32 * 0.15).sin().abs();
        h.push();
        h.translate(64.0, 64.0);
        h.scale(0.3 + s, 1.3 - s); // x and y scaled differently
        h.rect(-30.0, -30.0, 60.0, 60.0);
        h.pop();
    }
}
fn main() { hipparchia::run(RefScale); }

//! Demo for `tan`: tangent wave, clamped to keep it on the canvas.
//! Run: cargo run --example ref_tan -> ref_tan-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefTan;
impl Sketch for RefTan {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(0);
        for x in 0..h.width {
            let t = tan(x as f32 * 5.0 + h.frame_count as f32 * 6.0).clamp(-3.0, 3.0);
            let y = 64.0 - t * 16.0;
            h.rect(x as f32, y, 1.0, 2.0);
        }
    }
}
fn main() { hipparchia::run(RefTan); }

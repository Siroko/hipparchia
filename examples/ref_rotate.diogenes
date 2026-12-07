//! Demo for `rotate`: a bar rotating around the canvas center (angle in radians).
//! Run: cargo run --example ref_rotate -> ref_rotate-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefRotate;
impl Sketch for RefRotate {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(0);
        h.push();
        h.translate(h.width as f32 / 2.0, h.height as f32 / 2.0);
        h.rotate(h.frame_count as f32 * 0.12);
        h.rect(-40.0, -6.0, 80.0, 12.0);
        h.pop();
    }
}
fn main() { hipparchia::run(RefRotate); }

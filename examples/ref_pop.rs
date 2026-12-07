//! Demo for `pop`: restores the transform saved by the matching `push`.
//! Run: cargo run --example ref_pop -> ref_pop-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefPop;
impl Sketch for RefPop {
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
        h.translate(64.0, 64.0);
        h.rect(-30.0, -30.0, 60.0, 60.0); // translated
        h.push();
        h.rotate(h.frame_count as f32 * 0.1);
        h.rect(-12.0, -12.0, 24.0, 24.0); // translated + rotated
        h.pop(); // back to translated only
        h.fill(127);
        h.rect(20.0, 20.0, 16.0, 16.0); // translated, not rotated
        h.pop(); // back to identity
    }
}
fn main() { hipparchia::run(RefPop); }

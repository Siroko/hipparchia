//! Demo for `push`: the current transform is saved on the matrix stack.
//! Run: cargo run --example ref_push -> ref_push-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefPush;
impl Sketch for RefPush {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(0);
        h.rect(8.0, 8.0, 16.0, 16.0); // untransformed
        h.push();
        h.translate(64.0, 64.0);
        h.rotate(h.frame_count as f32 * 0.1);
        h.rect(-12.0, -12.0, 24.0, 24.0); // translated + rotated
        h.pop();
    }
}
fn main() { hipparchia::run(RefPush); }

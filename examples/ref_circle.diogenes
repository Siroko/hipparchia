//! Demo for `circle`: circles with pulsing diameter (ellipse(x, y, d, d)).
//! Run: cargo run --example ref_circle -> ref_circle-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefCircle;
impl Sketch for RefCircle {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(0);
        let d1 = 20.0 + (h.frame_count as f32 * 0.4).sin().abs() * 40.0;
        h.circle(44.0, 64.0, d1);
        h.fill(127);
        h.circle(92.0, 64.0, 80.0 - d1);
    }
}
fn main() { hipparchia::run(RefCircle); }

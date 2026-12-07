//! Demo for `line`: lines radiating from the center, angle driven by frame_count.
//! Run: cargo run --example ref_line -> ref_line-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefLine;
impl Sketch for RefLine {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.stroke(0);
        h.stroke_weight(2.0);
        let a0 = h.frame_count as f32 * 0.1;
        for i in 0..8 {
            let a = a0 + i as f32 * std::f32::consts::TAU / 8.0;
            h.line(64.0, 64.0, 64.0 + a.cos() * 50.0, 64.0 + a.sin() * 50.0);
        }
    }
}
fn main() { hipparchia::run(RefLine); }

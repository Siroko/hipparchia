//! Demo for `stroke_weight`: horizontal lines with growing stroke width.
//! Run: cargo run --example ref_stroke_weight -> ref_stroke_weight-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefStrokeWeight;
impl Sketch for RefStrokeWeight {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_fill();
        h.stroke(0);
        for i in 0..4 {
            h.stroke_weight(1.0 + i as f32 * 6.0); // 1, 7, 13, 19 px
            let y = 20.0 + i as f32 * 28.0;
            h.line(16.0, y, 112.0, y);
        }
    }
}
fn main() { hipparchia::run(RefStrokeWeight); }

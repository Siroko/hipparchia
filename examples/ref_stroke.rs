//! Demo for `stroke`: outlined shapes and a line in dark gray on light bg.
//! Run: cargo run --example ref_stroke -> ref_stroke-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefStroke;
impl Sketch for RefStroke {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_fill();
        h.stroke(0);
        h.stroke_weight(3.0);
        h.rect(20.0, 30.0, 50.0, 60.0);
        h.line(90.0, 20.0, 90.0 + h.frame_count as f32, 100.0);
    }
}
fn main() { hipparchia::run(RefStroke); }

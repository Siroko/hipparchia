//! Demo for `no_fill`: rects drawn as outlines only (fill disabled).
//! Run: cargo run --example ref_no_fill -> ref_no_fill-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefNoFill;
impl Sketch for RefNoFill {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_fill();
        h.stroke(0);
        h.stroke_weight(2.0);
        h.rect(24.0, 24.0, 40.0, 40.0);
        h.rect(64.0, 64.0, 40.0, 40.0);
    }
}
fn main() { hipparchia::run(RefNoFill); }

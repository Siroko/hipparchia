//! Demo for `no_stroke`: filled shapes only, no outlines.
//! Run: cargo run --example ref_no_stroke -> ref_no_stroke-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefNoStroke;
impl Sketch for RefNoStroke {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(0);
        h.no_stroke();
        h.fill(127);
        h.circle(40.0, 64.0, 30.0);
        h.fill(60);
        h.rect(70.0, 40.0, 40.0, 48.0);
    }
}
fn main() { hipparchia::run(RefNoStroke); }

//! Demo for `width`: canvas width used to frame a border and center a cross.
//! Run: cargo run --example ref_width -> ref_width-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefWidth;
impl Sketch for RefWidth {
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
        h.rect(1.0, 1.0, h.width as f32 - 2.0, h.height as f32 - 2.0); // border via width/height
        h.line(h.width as f32 / 2.0, 20.0, h.width as f32 / 2.0, 40.0); // center tick
    }
}
fn main() { hipparchia::run(RefWidth); }

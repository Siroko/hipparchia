//! Demo for `scale_uniform`: uniform pulsing scale around the center.
//! Run: cargo run --example ref_scale_uniform -> ref_scale_uniform-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefScaleUniform;
impl Sketch for RefScaleUniform {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(0);
        let s = 0.4 + (h.frame_count as f32 * 0.15).sin().abs() * 0.8;
        h.push();
        h.translate(64.0, 64.0);
        h.scale_uniform(s);
        h.square(-30.0, -30.0, 60.0);
        h.pop();
    }
}
fn main() { hipparchia::run(RefScaleUniform); }

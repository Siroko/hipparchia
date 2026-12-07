//! Demo for `sin`: a sine wave plotted as 1px columns, phase animated.
//! Run: cargo run --example ref_sin -> ref_sin-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefSin;
impl Sketch for RefSin {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(0);
        for x in 0..h.width {
            let y = 64.0 + sin(x as f32 * 7.0 + h.frame_count as f32 * 12.0) * 48.0;
            h.rect(x as f32, y, 1.0, 2.0);
        }
    }
}
fn main() { hipparchia::run(RefSin); }

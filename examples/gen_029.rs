//! Generated example gen_029 (template 5, count 9, base gray 97).
//! Run: cargo run --example gen_029 -> gen_029-1.gif (128x128, 60 frames @ 15 fps)
use hipparchia::prelude::*;
struct Gen29;
impl Sketch for Gen29 {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(60);
        h.save_gif(15, 60, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(97 as u8);
        let step = 128.0 / 9 as f32;
        let off = (h.frame_count as f32 * 5.0) % (step * 2.0);
        for k in 0..(9 * 2) {
            let x = off + k as f32 * step - 128.0;
            h.line(x, 0.0, x + 128.0, 128.0);
        }
    }
}
fn main() { hipparchia::run(Gen29); }

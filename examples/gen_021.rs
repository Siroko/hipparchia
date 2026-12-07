//! Generated example gen_021 (template 5, count 13, base gray 93).
//! Run: cargo run --example gen_021 -> gen_021-1.gif (128x128, 60 frames @ 15 fps)
use hipparchia::prelude::*;
struct Gen21;
impl Sketch for Gen21 {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(60);
        h.save_gif(15, 60, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(93 as u8);
        let step = 128.0 / 13 as f32;
        let off = (h.frame_count as f32 * 2.0) % (step * 2.0);
        for k in 0..(13 * 2) {
            let x = off + k as f32 * step - 128.0;
            h.line(x, 0.0, x + 128.0, 128.0);
        }
    }
}
fn main() { hipparchia::run(Gen21); }

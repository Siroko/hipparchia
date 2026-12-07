//! Generated example gen_069 (template 5, count 13, base gray 117).
//! Run: cargo run --example gen_069 -> gen_069-1.gif (128x128, 60 frames @ 15 fps)
use hipparchia::prelude::*;
struct Gen69;
impl Sketch for Gen69 {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(60);
        h.save_gif(15, 60, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(117 as u8);
        let step = 128.0 / 13 as f32;
        let off = (h.frame_count as f32 * 5.0) % (step * 2.0);
        for k in 0..(13 * 2) {
            let x = off + k as f32 * step - 128.0;
            h.line(x, 0.0, x + 128.0, 128.0);
        }
    }
}
fn main() { hipparchia::run(Gen69); }

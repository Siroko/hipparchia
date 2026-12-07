//! Generated example gen_007 (template 7, count 11, base gray 111).
//! Run: cargo run --example gen_007 -> gen_007-1.gif (128x128, 60 frames @ 15 fps)
use hipparchia::prelude::*;
struct Gen7;
impl Sketch for Gen7 {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(60);
        h.save_gif(15, 60, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(111 as u8);
        let total = 11 * 8;
        for k in 0..total {
            let a = k as f32 * 0.3 + h.frame_count as f32 * 3.0 * 0.05;
            let r = k as f32 * (120.0 / total as f32);
            h.circle(64.0 + cos(a * 3.0 / 10.0) * r, 64.0 + sin(a * 3.0 / 10.0) * r, 2.0);
        }
    }
}
fn main() { hipparchia::run(Gen7); }

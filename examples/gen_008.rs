//! Generated example gen_008 (template 0, count 12, base gray 24).
//! Run: cargo run --example gen_008 -> gen_008-1.gif (128x128, 60 frames @ 15 fps)
use hipparchia::prelude::*;
struct Gen8;
impl Sketch for Gen8 {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(60);
        h.save_gif(15, 60, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        let cell = 128.0 / 12 as f32;
        for k in 0..12 {
            let g = ((24 + k * 8) % 128) as u8;
            h.fill(g);
            let off = (h.frame_count as f32 * 4.0) % (cell * 2.0);
            h.rect(off + k as f32 * cell - 128.0, 0.0, cell - 1.0, 128.0);
        }
    }
}
fn main() { hipparchia::run(Gen8); }

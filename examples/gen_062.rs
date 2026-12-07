//! Generated example gen_062 (template 6, count 6, base gray 26).
//! Run: cargo run --example gen_062 -> gen_062-1.gif (128x128, 60 frames @ 15 fps)
use hipparchia::prelude::*;
struct Gen62;
impl Sketch for Gen62 {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(60);
        h.save_gif(15, 60, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        let cell = 128.0 / 6 as f32;
        for row in 0..6 {
            for col in 0..6 {
                if (row + col + (h.frame_count / 8) as usize) % 2 == 0 { h.fill(26 as u8); } else { h.fill(127); }
                h.rect(col as f32 * cell, row as f32 * cell, cell - 1.0, cell - 1.0);
            }
        }
    }
}
fn main() { hipparchia::run(Gen62); }

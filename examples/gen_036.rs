//! Generated example gen_036 (template 4, count 4, base gray 88).
//! Run: cargo run --example gen_036 -> gen_036-1.gif (128x128, 60 frames @ 15 fps)
use hipparchia::prelude::*;
struct Gen36;
impl Sketch for Gen36 {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(60);
        h.save_gif(15, 60, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        let cell = 128.0 / 4 as f32;
        for k in 0..4 {
            if (k + (h.frame_count / 10) as usize) % 2 == 0 { h.fill(88 as u8); } else { h.fill(127); }
            h.circle(64.0, 64.0, (k as f32 + 1.0) * cell);
        }
    }
}
fn main() { hipparchia::run(Gen36); }

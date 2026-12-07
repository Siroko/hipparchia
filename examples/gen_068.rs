//! Generated example gen_068 (template 4, count 12, base gray 104).
//! Run: cargo run --example gen_068 -> gen_068-1.gif (128x128, 60 frames @ 15 fps)
use hipparchia::prelude::*;
struct Gen68;
impl Sketch for Gen68 {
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
            if (k + (h.frame_count / 10) as usize) % 2 == 0 { h.fill(104 as u8); } else { h.fill(127); }
            h.circle(64.0, 64.0, (k as f32 + 1.0) * cell);
        }
    }
}
fn main() { hipparchia::run(Gen68); }

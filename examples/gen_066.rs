//! Generated example gen_066 (template 2, count 10, base gray 78).
//! Run: cargo run --example gen_066 -> gen_066-1.gif (128x128, 60 frames @ 15 fps)
use hipparchia::prelude::*;
struct Gen66;
impl Sketch for Gen66 {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(60);
        h.save_gif(15, 60, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(78 as u8);
        for x in 0..h.width {
            let y = 64.0 + sin(x as f32 * 8.0 + h.frame_count as f32 * 2.0 * 6.0) * 48.0;
            h.rect(x as f32, y, 1.0, 3.0);
        }
    }
}
fn main() { hipparchia::run(Gen66); }

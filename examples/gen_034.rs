//! Generated example gen_034 (template 2, count 14, base gray 62).
//! Run: cargo run --example gen_034 -> gen_034-1.gif (128x128, 60 frames @ 15 fps)
use hipparchia::prelude::*;
struct Gen34;
impl Sketch for Gen34 {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(60);
        h.save_gif(15, 60, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(62 as u8);
        for x in 0..h.width {
            let y = 64.0 + sin(x as f32 * 12.0 + h.frame_count as f32 * 5.0 * 6.0) * 48.0;
            h.rect(x as f32, y, 1.0, 3.0);
        }
    }
}
fn main() { hipparchia::run(Gen34); }

//! Generated example gen_035 (template 3, count 15, base gray 75).
//! Run: cargo run --example gen_035 -> gen_035-1.gif (128x128, 60 frames @ 15 fps)
use hipparchia::prelude::*;
struct Gen35;
impl Sketch for Gen35 {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(60);
        h.save_gif(15, 60, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        for _ in 0..15 {
            let g = ((75 as f32 + random_max(80.0)) % 128.0) as u8;
            h.fill(g);
            h.circle(random_range(0.0, 128.0), random_range(0.0, 128.0), random_range(2.0, 14.0));
        }
    }
}
fn main() { hipparchia::run(Gen35); }

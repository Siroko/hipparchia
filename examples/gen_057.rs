//! Generated example gen_057 (template 1, count 13, base gray 61).
//! Run: cargo run --example gen_057 -> gen_057-1.gif (128x128, 60 frames @ 15 fps)
use hipparchia::prelude::*;
struct Gen57;
impl Sketch for Gen57 {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(60);
        h.save_gif(15, 60, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        let cell = 128.0 / 13 as f32;
        for row in 0..13 {
            for col in 0..13 {
                let g = ((61 + row * 5 + col * 3) % 128) as u8;
                h.fill(g);
                let r = cell * 0.4 * (0.6 + sin(h.frame_count as f32 * 3.0 * 6.0 + (row + col) as f32 * 15.0).abs());
                h.circle((col as f32 + 0.5) * cell, (row as f32 + 0.5) * cell, r * 2.0);
            }
        }
    }
}
fn main() { hipparchia::run(Gen57); }

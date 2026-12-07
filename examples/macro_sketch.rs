//! A sketch written Processing-style with the `sketch!` macro: no struct, no
//! impl, no fn main — the macro generates them. Run: cargo run --example
//! macro_sketch -> macro_sketch-1.gif (128x128, 60 frames @ 15 fps)
use hipparchia::prelude::*;

sketch! {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(60);
        h.save_gif(15, 60, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(0);
        h.circle(64.0, 64.0, 10.0 + h.frame_count as f32 * 2.0);
    }
}

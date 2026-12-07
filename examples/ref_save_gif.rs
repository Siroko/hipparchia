//! Demo for `save_gif`: the sketch itself is exported as <sketch>-N.gif;
//! here a square moves across the canvas (the GIF is the demo).
//! Run: cargo run --example ref_save_gif -> ref_save_gif-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefSaveGif;
impl Sketch for RefSaveGif {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame); // -> ref_save_gif-1.gif
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(0);
        let x = map(h.frame_count as f32, 1.0, 30.0, 8.0, 104.0);
        h.square(x, 54.0, 20.0);
    }
}
fn main() { hipparchia::run(RefSaveGif); }

//! Demo for `image`: draws examples/img/hipparchia.png at its natural size (64x64),
//! moving across the canvas. Like Processing: image(path, x, y).
//! Run: cargo run --example ref_image -> ref_image-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefImage;
impl Sketch for RefImage {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        let x = map(h.frame_count as f32, 1.0, 30.0, 0.0, h.width as f32 - 64.0);
        h.image("examples/img/hipparchia.png", x, 32.0);
    }
}
fn main() { hipparchia::run(RefImage); }

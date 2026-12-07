//! Demo for `save_gif_to`: explicit output path instead of the sketch-name scheme.
//! Run: cargo run --example ref_save_gif_to -> writes ref_save_gif_to.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefSaveGifTo;
impl Sketch for RefSaveGifTo {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif_to("ref_save_gif_to.gif", 15, 30, GifMode::EveryFrame); // explicit path
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(0);
        h.no_stroke();
        h.fill(127);
        let y = map(h.frame_count as f32, 1.0, 30.0, 8.0, 104.0);
        h.circle(64.0, y, 20.0);
    }
}
fn main() { hipparchia::run(RefSaveGifTo); }

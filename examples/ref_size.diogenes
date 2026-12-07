//! Demo for `size`: canvas set to 64x64 - the GIF is exported at 64x64.
//! Run: cargo run --example ref_size -> ref_size-1.gif (64x64, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefSize;
impl Sketch for RefSize {
    fn setup(&mut self, h: &mut Context) {
        h.size(64, 64); // GIF will be 64x64
        h.zoom(4.0); // window preview: 256x256
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(0);
        let r = 6.0 + (h.frame_count as f32 * 0.4).sin().abs() * 20.0;
        h.circle(h.width as f32 / 2.0, h.height as f32 / 2.0, r);
    }
}
fn main() { hipparchia::run(RefSize); }

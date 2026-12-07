//! Demo for `height`: canvas height driving a growing vertical bar.
//! Run: cargo run --example ref_height -> ref_height-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefHeight;
impl Sketch for RefHeight {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(0);
        let bar = map(h.frame_count as f32, 1.0, 30.0, 4.0, h.height as f32 - 4.0);
        h.rect(60.0, h.height as f32 - bar, 8.0, bar); // bar grows up to canvas height
    }
}
fn main() { hipparchia::run(RefHeight); }

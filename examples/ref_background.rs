//! Demo for `background`: the clear gray level pulses with frame_count.
//! Run: cargo run --example ref_background -> ref_background-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefBackground;
impl Sketch for RefBackground {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background((h.frame_count * 4 % 128) as u8);
        h.no_stroke();
        h.fill(127);
        h.rect(44.0, 44.0, 40.0, 40.0);
    }
}
fn main() { hipparchia::run(RefBackground); }

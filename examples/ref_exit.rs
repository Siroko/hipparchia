//! Demo for `exit`: the sketch stops itself at frame 20 although the
//! recording asks for 100 frames - the GIF ends early with 20 frames.
//! Run: cargo run --example ref_exit -> ref_exit-1.gif (128x128, 20 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefExit;
impl Sketch for RefExit {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.save_gif(15, 100, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(0);
        h.no_stroke();
        h.fill(127);
        h.circle(64.0, 64.0, 10.0 + h.frame_count as f32 * 2.0);
        if h.frame_count >= 20 {
            h.exit(); // stop after this frame
        }
    }
}
fn main() { hipparchia::run(RefExit); }

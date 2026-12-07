//! Demo for `dur`: save_gif asks for 100 frames, dur(20) stops the sketch
//! after 20 - the GIF ends early with 20 frames.
//! Run: cargo run --example ref_dur -> ref_dur-1.gif (128x128, 20 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefDur;
impl Sketch for RefDur {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(20); // sketch length: 20 frames (wins over the 100 below)
        h.save_gif(15, 100, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(0);
        h.no_stroke();
        h.fill(127);
        h.circle(64.0, 64.0, 10.0 + h.frame_count as f32 * 2.0);
    }
}
fn main() { hipparchia::run(RefDur); }

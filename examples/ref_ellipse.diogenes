//! Demo for `ellipse`: ellipses with different widths/heights (default mode Center).
//! Run: cargo run --example ref_ellipse -> ref_ellipse-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefEllipse;
impl Sketch for RefEllipse {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(0);
        h.no_stroke();
        h.fill(127);
        let w = 20.0 + h.frame_count as f32 * 3.0;
        h.ellipse(40.0, 64.0, w.min(70.0), 40.0);
        h.fill(60);
        h.ellipse(92.0, 64.0, 50.0, 70.0 - w.min(70.0) + 20.0);
    }
}
fn main() { hipparchia::run(RefEllipse); }

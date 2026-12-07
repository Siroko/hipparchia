//! Demo for `println`: prints once (frame_count == 1) while the bar animates.
//! Run: cargo run --example ref_println -> ref_println-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefPrintln;
impl Sketch for RefPrintln {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(0);
        let w = map(h.frame_count as f32, 1.0, 30.0, 0.0, h.width as f32);
        h.rect(0.0, 60.0, w, 8.0);
        if h.frame_count == 1 {
            h.println(format!("hello from hipparchia (canvas {}x{})", h.width, h.height));
        }
    }
}
fn main() { hipparchia::run(RefPrintln); }

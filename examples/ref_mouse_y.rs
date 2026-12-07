//! Demo for `mouse_y`: a horizontal line + dot track the cursor's Y position.
//! In the live window the line follows the mouse; headless GIF runs keep
//! mouse_y at 0.0 (no window), so the line sits on the top edge.
//! Run: cargo run --example ref_mouse_y -> ref_mouse_y-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefMouseY;
impl Sketch for RefMouseY {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_fill();
        h.stroke(0);
        h.stroke_weight(1.0);
        h.line(0.0, h.mouse_y, h.width as f32, h.mouse_y); // horizontal line at mouse_y
        h.fill(0);
        h.circle(h.width as f32 / 2.0, h.mouse_y, 6.0); // dot on the line
    }
}
fn main() { hipparchia::run(RefMouseY); }

//! Demo for `mouse_x`: a vertical line + dot track the cursor's X position.
//! In the live window the line follows the mouse; headless GIF runs keep
//! mouse_x at 0.0 (no window), so the line sits on the left edge.
//! Run: cargo run --example ref_mouse_x -> ref_mouse_x-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefMouseX;
impl Sketch for RefMouseX {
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
        h.line(h.mouse_x, 0.0, h.mouse_x, h.height as f32); // vertical line at mouse_x
        h.fill(0);
        h.circle(h.mouse_x, h.height as f32 / 2.0, 6.0); // dot on the line
    }
}
fn main() { hipparchia::run(RefMouseX); }

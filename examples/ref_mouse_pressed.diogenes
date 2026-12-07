//! Demo for `mouse_pressed`: the circle at the cursor is black while a mouse
//! button is held, gray otherwise. Headless GIF runs have no window, so
//! mouse_pressed stays false and the circle sits gray at (0, 0).
//! Run: cargo run --example ref_mouse_pressed -> ref_mouse_pressed-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefMousePressed;
impl Sketch for RefMousePressed {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        if h.mouse_pressed {
            h.fill(0);
        } else {
            h.fill(100);
        }
        h.circle(h.mouse_x, h.mouse_y, 20.0);
    }
}
fn main() { hipparchia::run(RefMousePressed); }

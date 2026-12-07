//! Demo for `rect_mode`: the same nominal anchor point (crosshair) interpreted
//! as Corner, Corners, Center and Radius - the square grows in different directions.
//! Run: cargo run --example ref_rect_mode -> ref_rect_mode-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefRectMode;
impl Sketch for RefRectMode {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(0);
        let pts = [(32.0, 32.0), (96.0, 32.0), (32.0, 96.0), (96.0, 96.0)];
        h.rect_mode(RectMode::Corner);
        h.square(pts[0].0, pts[0].1, 24.0);
        h.rect_mode(RectMode::Corners);
        h.rect(pts[1].0, pts[1].1, pts[1].0 + 24.0, pts[1].1 + 24.0);
        h.rect_mode(RectMode::Center);
        h.square(pts[2].0, pts[2].1, 24.0);
        h.rect_mode(RectMode::Radius);
        h.square(pts[3].0, pts[3].1, 12.0);
        // anchor crosshairs
        h.fill(127);
        for p in pts {
            h.circle(p.0, p.1, 3.0);
        }
    }
}
fn main() { hipparchia::run(RefRectMode); }

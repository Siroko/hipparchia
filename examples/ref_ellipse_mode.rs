//! Demo for `ellipse_mode`: same anchor, interpreted as Center, Radius, Corner, Corners.
//! Run: cargo run --example ref_ellipse_mode -> ref_ellipse_mode-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefEllipseMode;
impl Sketch for RefEllipseMode {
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
        h.ellipse_mode(EllipseMode::Center);
        h.ellipse(pts[0].0, pts[0].1, 24.0, 24.0);
        h.ellipse_mode(EllipseMode::Radius);
        h.ellipse(pts[1].0, pts[1].1, 12.0, 12.0);
        h.ellipse_mode(EllipseMode::Corner);
        h.ellipse(pts[2].0, pts[2].1, 24.0, 24.0);
        h.ellipse_mode(EllipseMode::Corners);
        h.ellipse(pts[3].0, pts[3].1, pts[3].0 + 24.0, pts[3].1 + 24.0);
        h.fill(127);
        for p in pts {
            h.circle(p.0, p.1, 3.0);
        }
    }
}
fn main() { hipparchia::run(RefEllipseMode); }

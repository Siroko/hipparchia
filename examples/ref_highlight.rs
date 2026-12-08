//! Demo for `highlight`: the six HighlightColor spot colors are the only
//! non-gray exception colors (this sketch locks in blue #0000ff).
//! Run: cargo run --example ref_highlight -> ref_highlight-1.gif (128x128, 30 frames @ 15 fps)
use hipparchia::prelude::*;
struct RefHighlight;
impl Sketch for RefHighlight {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.highlight(HighlightColor::Blue); // #0000ff — locked once; also Red, Green, Yellow, Magenta, Cyan
        h.rect(24.0, 24.0, 80.0, 80.0);
        h.fill(0); // back to a gray level
        h.circle(64.0, 64.0, 24.0);
    }
}
fn main() { hipparchia::run(RefHighlight); }

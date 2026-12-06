//! Sketch: draws a rectangle, recorded as an animated GIF (sketch.gif).
//! Run with: cargo run --example rectangle

use trcc::{Context, Sketch};

struct Rectangle;

impl Sketch for Rectangle {
    fn setup(&mut self, ctx: &mut Context) {
        ctx.size(128, 128);
        // no save_gif here: trcc::run uses its defaults (sketch.gif, 30 fps, 120 frames)
    }

    fn draw(&mut self, ctx: &mut Context) {
        ctx.background(12); // gray level 12 (~black)

        ctx.fill(100); // fill gray level
        ctx.stroke(127); // stroke = white
        ctx.stroke_weight(2.0); // 2 px outline
        ctx.rect(20.0, 30.0, 60.0, 40.0);
    }
}

fn main() {
    trcc::run(Rectangle);
}

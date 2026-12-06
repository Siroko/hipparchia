//! Sketch: draws a rectangle, recorded as an animated GIF (sketch.gif).
//! Run with: cargo run --example rectangle

use diogenes::{Context, Sketch};

struct Rectangle;

impl Sketch for Rectangle {
    fn setup(&mut self, ctx: &mut Context) {
        ctx.size(128, 128);
        ctx.zoom(4.0); // preview window: 512x512 (GIF export would stay 128x128)
        // no save_gif here: diogenes::run just shows the window;
        // add ctx.save_gif(30, 120) in setup to also export sketch.gif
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
    diogenes::run(Rectangle);
}

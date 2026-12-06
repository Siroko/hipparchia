//! Sketch: rotating square around the canvas center + a moving scaled square.
//! Run with: cargo run --example transform
//! Writes sketch.gif (128x128, 90 frames at 30 fps).

use diogenes::{Context, Sketch};

struct Transform;

impl Sketch for Transform {
    fn setup(&mut self, ctx: &mut Context) {
        ctx.size(128, 128);
        ctx.save_gif(30, 90);
    }

    fn draw(&mut self, ctx: &mut Context) {
        ctx.background(12);
        ctx.fill(100);
        ctx.stroke(127);

        // rotating square around the center
        ctx.push();
        ctx.translate(ctx.width as f32 / 2.0, ctx.height as f32 / 2.0);
        ctx.rotate(ctx.frame_count as f32 * 0.05);
        ctx.rect(-20.0, -20.0, 40.0, 40.0);
        ctx.pop();

        // moving, uniformly scaled square
        ctx.push();
        ctx.translate(20.0 + (ctx.frame_count as f32 * 0.8) % 88.0, 100.0);
        ctx.scale_uniform(0.5);
        ctx.rect(-15.0, -15.0, 30.0, 30.0);
        ctx.pop();
    }
}

fn main() {
    diogenes::run(Transform);
}

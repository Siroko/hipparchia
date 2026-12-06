//! Sketch: moving rectangle recorded as an animated GIF.
//! Run with: cargo run --example save_gif
//! Writes sketch.gif (90 frames at 30 fps = 3 s) into the working directory.

use diogenes::prelude::*;

struct SaveGif;

impl Sketch for SaveGif {
    fn setup(&mut self, ctx: &mut Context) {
        ctx.size(128, 128);
        ctx.save_gif(30, 90);
    }

    fn draw(&mut self, ctx: &mut Context) {
        ctx.background(12);

        // move the rectangle left-to-right, mapped from the frame counter
        // onto the drawable x range
        let x = map(ctx.frame_count as f32, 1.0, 90.0, 8.0, ctx.width as f32 - 24.0);

        ctx.fill(100);
        ctx.stroke(127);
        ctx.rect(x, 44.0, 16.0, 16.0);

        // stop the sketch once the GIF recording is finished
        if ctx.frame_count > 1 && !ctx.is_recording_gif() {
            ctx.exit();
        }
    }
}

fn main() {
    diogenes::run(SaveGif);
}

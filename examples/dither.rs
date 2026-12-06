//! Sketch: vertical gray gradient + moving circle, dithered to 3 gray levels
//! with Floyd-Steinberg. Run with: cargo run --example dither
//! Window (zoomed 4x) shows the dithered canvas; the GIF (dither-1.gif) records
//! the same dithered frames at 128x128.

use diogenes::prelude::*;

struct DitherDemo;

impl Sketch for DitherDemo {
    fn setup(&mut self, ctx: &mut Context) {
        ctx.size(128, 128);
        ctx.zoom(4.0); // preview window: 512x512
        ctx.dither(DitherAlgorithm::Floyd, 3); // quantize to 3 gray levels
        ctx.save_gif(15, 30);
    }

    fn draw(&mut self, ctx: &mut Context) {
        // vertical gradient background, one 1px rect per row
        ctx.no_stroke();
        for y in 0..ctx.height {
            let level = map(y as f32, 0.0, ctx.height as f32, 0.0, 127.0) as u8;
            ctx.fill(level);
            ctx.rect(0.0, y as f32, ctx.width as f32, 1.0);
        }

        // moving white circle on top
        let x = map(ctx.frame_count as f32, 1.0, 30.0, 10.0, 118.0);
        ctx.fill(127);
        ctx.circle(x, 64.0, 30.0);
    }
}

fn main() {
    diogenes::run(DitherDemo);
}

//! Sketch: same gradient + circle as `dither`, but with Bayer ordered dithering
//! to 4 gray levels. Run with: cargo run --example dither_bayer

use diogenes::prelude::*;

struct BayerDemo;

impl Sketch for BayerDemo {
    fn setup(&mut self, ctx: &mut Context) {
        ctx.size(128, 128);
        ctx.zoom(4.0);
        ctx.dither(DitherAlgorithm::Bayer, 4); // quantize to 4 gray levels
        ctx.save_gif(15, 30);
    }

    fn draw(&mut self, ctx: &mut Context) {
        ctx.no_stroke();
        for y in 0..ctx.height {
            let level = map(y as f32, 0.0, ctx.height as f32, 0.0, 127.0) as u8;
            ctx.fill(level);
            ctx.rect(0.0, y as f32, ctx.width as f32, 1.0);
        }

        let x = map(ctx.frame_count as f32, 1.0, 30.0, 10.0, 118.0);
        ctx.fill(127);
        ctx.circle(x, 64.0, 30.0);
    }
}

fn main() {
    diogenes::run(BayerDemo);
}

//! Sketch: same gradient + circle as `dither`, but with Bayer ordered dithering
//! to 4 gray levels. Run with: cargo run --example dither_bayer

use hipparchia::prelude::*;

struct BayerDemo;

impl Sketch for BayerDemo {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.zoom(4.0);
        h.dither(DitherAlgorithm::Bayer, 4); // quantize to 4 gray levels
        h.dur(30); // stop automatically after the recorded frames
        h.save_gif(15, 30, GifMode::EveryFrame);
    }

    fn draw(&mut self, h: &mut Context) {
        h.no_stroke();
        for y in 0..h.height {
            let level = map(y as f32, 0.0, h.height as f32, 0.0, 127.0) as u8;
            h.fill(level);
            h.rect(0.0, y as f32, h.width as f32, 1.0);
        }

        let x = map(h.frame_count as f32, 1.0, 30.0, 10.0, 118.0);
        h.fill(127);
        h.circle(x, 64.0, 30.0);
    }
}

fn main() {
    hipparchia::run(BayerDemo);
}

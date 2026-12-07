//! Sketch: rotating square around the canvas center + a moving scaled square.
//! Run with: cargo run --example transform
//! Writes transform-1.gif (128x128, 90 frames at 30 fps).

use hipparchia::{Context, GifMode, Sketch};

struct Transform;

impl Sketch for Transform {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(90); // stop after 90 frames
        h.save_gif(30, 90, GifMode::EveryFrame); // -> transform-1.gif
    }

    fn draw(&mut self, h: &mut Context) {
        h.background(12);
        h.fill(100);
        h.stroke(127);

        // rotating square around the center
        h.push();
        h.translate(h.width as f32 / 2.0, h.height as f32 / 2.0);
        h.rotate(h.frame_count as f32 * 0.05);
        h.rect(-20.0, -20.0, 40.0, 40.0);
        h.pop();

        // moving, uniformly scaled square
        h.push();
        h.translate(20.0 + (h.frame_count as f32 * 0.8) % 88.0, 100.0);
        h.scale_uniform(0.5);
        h.rect(-15.0, -15.0, 30.0, 30.0);
        h.pop();
    }
}

fn main() {
    hipparchia::run(Transform);
}

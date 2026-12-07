//! Sketch: moving rectangle recorded as an animated GIF.
//! Run with: cargo run --example save_gif
//! Writes sketch.gif (90 frames at 30 fps = 3 s) into the working directory.

use hipparchia::prelude::*;

struct SaveGif;

impl Sketch for SaveGif {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.save_gif(30, 90, GifMode::EveryFrame);
    }

    fn draw(&mut self, h: &mut Context) {
        h.background(12);

        // move the rectangle left-to-right, mapped from the frame counter
        // onto the drawable x range
        let x = map(h.frame_count as f32, 1.0, 90.0, 8.0, h.width as f32 - 24.0);

        h.fill(100);
        h.stroke(127);
        h.rect(x, 44.0, 16.0, 16.0);

        // stop the sketch once the GIF recording is finished
        if h.frame_count > 1 && !h.is_recording_gif() {
            h.exit();
        }
    }
}

fn main() {
    hipparchia::run(SaveGif);
}

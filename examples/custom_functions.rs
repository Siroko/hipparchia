//! Custom functions: plain Rust functions outside the Sketch impl can draw too —
//! they just take &mut Context. Here `star()` draws a cross at (x, y, r).
//! Run: cargo run --example custom_functions -> custom_functions-1.gif (128x128, 60 frames @ 15 fps)
use hipparchia::prelude::*;

fn star(h: &mut Context, x: f32, y: f32, r: f32) {
    h.line(x - r, y, x + r, y);
    h.line(x, y - r, x, y + r);
}

struct CustomFunctions;

impl Sketch for CustomFunctions {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(60);
        h.save_gif(15, 60, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_fill();
        h.stroke(0);
        for i in 0..5 {
            let x = 16.0 + i as f32 * 24.0;
            // pulsing radius: sin() in degrees, abs() keeps it positive
            let r = 4.0 + sin(h.frame_count as f32 * 6.0 + i as f32 * 30.0).abs() * 6.0;
            star(h, x, 64.0, r);
        }
    }
}

fn main() { hipparchia::run(CustomFunctions); }

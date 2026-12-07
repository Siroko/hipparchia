//! Variables: sketch state (position + velocity) lives in the struct fields and
//! is updated every frame — a ball bouncing off the canvas edges.
//! Run: cargo run --example variables -> variables-1.gif (128x128, 60 frames @ 15 fps)
use hipparchia::prelude::*;

struct Variables {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

impl Sketch for Variables {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(60);
        h.save_gif(15, 60, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        // update state: move, bounce at the edges
        self.x += self.vx;
        self.y += self.vy;
        if self.x < 8.0 || self.x > h.width as f32 - 8.0 {
            self.vx = -self.vx;
        }
        if self.y < 8.0 || self.y > h.height as f32 - 8.0 {
            self.vy = -self.vy;
        }
        // draw with the current state
        h.no_stroke();
        h.fill(0);
        h.circle(self.x, self.y, 16.0);
    }
}

fn main() {
    hipparchia::run(Variables { x: 20.0, y: 64.0, vx: 2.0, vy: 1.5 });
}

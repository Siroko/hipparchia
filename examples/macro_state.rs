//! sketch! with state: the `state { .. }` arm declares struct fields with
//! initial values — here a bouncing ball. Run: cargo run --example
//! macro_state -> macro_state-1.gif (128x128, 60 frames @ 15 fps)
use hipparchia::prelude::*;

sketch! {
    state { x: f32 = 20.0, y: f32 = 64.0, vx: f32 = 2.0, vy: f32 = 1.5 }
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(60);
        h.save_gif(15, 60, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        self.x += self.vx;
        self.y += self.vy;
        if self.x < 8.0 || self.x > h.width as f32 - 8.0 { self.vx = -self.vx; }
        if self.y < 8.0 || self.y > h.height as f32 - 8.0 { self.vy = -self.vy; }
        h.no_stroke();
        h.fill(0);
        h.circle(self.x, self.y, 16.0);
    }
}

//! Remix of a Processing 4-scene sketch: scene cycles every 90 frames —
//! 1 growing circle, 2 rotating bar, 3 three rotating stroked bars, 4 shrinking
//! square. 900x900 -> 128x128; the original's undefined rec(30, 360) helper is
//! remixed as a small fixed marker rect. push/pop keeps the translate from
//! accumulating (the original relied on that quirk).
//! Run: cargo run --example scenes -> scenes-1.gif (128x128, 360 frames @ 15 fps)
use hipparchia::prelude::*;

struct Scenes {
    scene: u8,
    diameter: f32,
}

impl Sketch for Scenes {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128); // was size(900, 900)
        h.rect_mode(RectMode::Center); // rectMode(CENTER)
        h.dur(360); // 4 scenes x 90 frames
        h.save_gif(15, 360, GifMode::EveryFrame);
        self.scene = 1;
        self.diameter = 0.0;
    }
    fn draw(&mut self, h: &mut Context) {
        h.no_stroke();
        if h.frame_count % 90 == 0 {
            self.scene = if self.scene < 4 { self.scene + 1 } else { 1 };
        }
        let bar_w = 100.0 * 128.0 / 900.0; // 14.2
        let bar_h = 800.0 * 128.0 / 900.0; // 113.8
        match self.scene {
            1 => {
                self.diameter += 8.0 * 128.0 / 900.0; // 1.1
                h.background(0);
                h.fill(120);
                h.circle(h.width as f32 / 2.0, h.height as f32 / 2.0, self.diameter);
            }
            2 => {
                h.background(120);
                h.fill(0);
                h.push();
                h.translate(h.width as f32 / 2.0, h.height as f32 / 2.0);
                h.rotate((h.frame_count as f32).to_radians()); // rotate(radians(frameCount))
                h.rect(0.0, 0.0, bar_w, bar_h);
                h.pop();
            }
            3 => {
                h.background(0);
                h.no_fill();
                h.stroke(120);
                h.stroke_weight(15.0 * 128.0 / 900.0); // 2.1
                h.push();
                h.translate(h.width as f32 / 2.0, h.height as f32 / 2.0);
                for i in 0..3 {
                    h.rotate((h.frame_count as f32 + (i * i) as f32).to_radians());
                    h.rect(0.0, 0.0, bar_w, bar_h);
                }
                h.pop();
            }
            _ => {
                self.diameter -= 8.0 * 128.0 / 900.0;
                h.background(120);
                h.fill(0);
                h.push();
                h.translate(h.width as f32 / 2.0, h.height as f32 / 2.0);
                h.rotate((h.frame_count as f32).to_radians());
                h.rect(0.0, 0.0, self.diameter, self.diameter);
                h.pop();
            }
        }
        // rec(30, 360) was undefined in the original — marker rect, scaled
        h.no_stroke();
        h.fill(0);
        h.rect(30.0 * 128.0 / 900.0, 360.0 * 128.0 / 900.0, 6.0, 6.0);
    }
}

fn main() { hipparchia::run(Scenes { scene: 1, diameter: 0.0 }); }

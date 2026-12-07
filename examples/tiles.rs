//! Remix of a Processing tiles sketch: 12x12 grid of rects, each tile rotates
//! 90° when its counter is a multiple of frame_count. Processing's 900x900
//! canvas clamps to 128x128 here; #f1f1f1 background -> gray level 120.
//! Run: cargo run --example tiles -> tiles-1.gif (128x128, 60 frames @ 15 fps)
use hipparchia::prelude::*;

struct Tiles;

impl Sketch for Tiles {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128); // was size(900, 900) — clamped to MAX_SIZE
        h.dur(60);
        h.save_gif(15, 60, GifMode::EveryFrame);
    }
    fn draw(&mut self, h: &mut Context) {
        h.background(120); // #f1f1f1 as gray level
        h.no_stroke(); // noStroke()
        h.fill(0); // fill(0)
        h.rect_mode(RectMode::Center); // rectMode(CENTER)

        let tiles = 12.0; // tilesX = tilesY = 12
        let tile_w = h.width as f32 / tiles;
        let tile_h = h.height as f32 / tiles;

        h.translate(tile_w / 2.0, tile_h / 2.0);

        let mut count = 0usize;
        for x in 0..tiles as usize {
            for y in 0..tiles as usize {
                let rot = if count % h.frame_count as usize == 0 { 90.0f32 } else { 0.0 };
                h.push();
                h.translate(x as f32 * tile_w, y as f32 * tile_h);
                h.rotate(rot.to_radians()); // rotate(radians(rot)) — rotate() takes radians
                h.rect(0.0, 0.0, tile_w, tile_h * 20.0 / 75.0); // rect(0, 0, tileW, 20) scaled
                h.pop();
                count += 1;
            }
        }
    }
}

fn main() { hipparchia::run(Tiles); }

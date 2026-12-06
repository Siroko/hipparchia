---
title: "Getting Started"
description: "Run your first Diogenes sketch in two minutes: cargo run --example rectangle."
---

## Requirements

- Rust toolchain (cargo)
- A display for the sketch window; WebGPU-capable graphics stack (Vulkan/GL) —
  without a GPU, wgpu falls back to a software adapter (e.g. Lavapipe)

## Run your first sketch

```bash
cargo run --example rectangle
```

This opens the **sketch window** and shows the live canvas (a rectangle). The
window is just a preview — everything you draw also lands in a GIF if the
sketch asks for it.

More sketches: `cargo run --example save_gif`, `cargo run --example gradient`,
`cargo run --example random_lines` — see [Examples](/examples/).

## Your own sketch

A sketch is a `struct` implementing `diogenes::Sketch` with `setup()` (called
once) and `draw()` (called once per frame):

```rust
use diogenes::prelude::*;

struct MySketch;

impl Sketch for MySketch {
    fn setup(&mut self, d: &mut Context) {
        d.size(128, 128);   // canvas size (max 128x128)
        d.zoom(4.0);        // preview window 512x512, canvas stays 128x128
        d.dur(60);          // stop automatically after 60 frames
        d.save_gif(15, 60); // record 60 frames at 15 fps -> my_sketch-1.gif
    }

    fn draw(&mut self, d: &mut Context) {
        d.background(12);
        d.no_stroke();
        d.fill(100);
        // move a square across the canvas with the frame counter
        let x = map(d.frame_count as f32, 1.0, 60.0, 8.0, 104.0);
        d.rect(x, 54.0, 16.0, 20.0);
    }
}

fn main() {
    diogenes::run(MySketch);
}
```

Save it as `examples/my_sketch.diogenes`, register it in `Cargo.toml`
(see [Development](/development/)), then:

```bash
cargo run --example my_sketch
```

## The rules in one minute

- Canvas and GIF are at most **128 x 128 px**; `size(w, h)` is clamped.
- **128 gray levels** (0 = black, 127 = white), no color: `fill`, `stroke`,
  `background` take one `u8`.
- `zoom(factor)` scales only the preview **window** (sharp, pixelated) — never
  the canvas or the GIF.
- Output is **GIF only**: `save_gif(fps, frames)` writes `<sketch>-1.gif`,
  `<sketch>-2.gif`, ... ; `save_gif_to("out.gif", fps, frames)` uses a fixed
  path.
- A sketch runs until the window is closed, `d.exit()` is called, or
  `d.dur(n)` frames have elapsed.

All commands are documented in the [Reference](/reference/).

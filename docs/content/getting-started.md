---
title: "Getting Started"
description: "cargo run --example rectangle: opens the sketch window; save_gif adds a GIF export."
---

## Requirements

- Rust toolchain (cargo)
- WebGPU-capable graphics stack (Vulkan/GL); without a GPU, wgpu automatically
  falls back to a software adapter (e.g. Lavapipe) — no display required

## Project structure

```
├── Cargo.toml
├── src/
│   ├── lib.rs          # Sketch trait, run() (window), run_headless(), constants, prelude
│   ├── app.rs          # sketch window: winit event loop + live WebGPU surface
│   ├── context.rs      # Context struct: the single home of all fields + canvas state
│   ├── color.rs        # gray levels + fill/stroke state: background/fill/stroke/...
│   ├── shapes.rs       # line/rect/ellipse (transformed by the current matrix)
│   ├── transform.rs    # matrix stack: push/pop/translate/rotate/scale
│   ├── math.rs         # sin/cos/tan/map (free functions, re-exported + prelude)
│   ├── random.rs       # random_unit/random_max/random_range (xorshift PRNG)
│   ├── gif.rs          # GIF recording: save_gif/save_gif_to
│   ├── dither.rs       # dither() post-process: Floyd-Steinberg / Bayer quantization
│   └── renderer/       # WebGPU: mod.rs (device), pipeline.rs (scene), blit.rs (window), readback.rs
└── examples/
    ├── rectangle.rs     # sketch: rectangle in a zoomed window
    ├── save_gif.rs      # window + GIF export via map(frame_count, ...)
    ├── transform.rs     # rotating/scaled shapes via push/translate/rotate/scale
    ├── random_lines.rs  # ported Processing sketch: random circle + lines per frame
    ├── dither.rs        # Floyd-Steinberg dithering to 3 gray levels
    └── dither_bayer.rs  # Bayer ordered dithering to 4 gray levels
```

The `Context` API is split by category into one `impl Context` block per
module. Sketches can import everything they need with `use diogenes::prelude::*;`.

## Running a sketch

```bash
cargo run --example rectangle
```

opens the **sketch window** and shows the live canvas. The window size is
`canvas * zoom` (default 1:1); the canvas itself is at most 128x128.

For headless export (CI, no display) use `diogenes::run_headless(sketch, path, fps, frames)`.

## Configuring the GIF export

In `setup`, the sketch decides what gets recorded — without `save_gif`, no GIF
is written (the window still runs):

```rust
fn setup(&mut self, ctx: &mut Context) {
    ctx.size(128, 128);      // canvas + GIF size, clamped to 128x128
    ctx.save_gif(30, 90);    // 90 frames at 30 fps -> save_gif-1.gif
    // or with a path: ctx.save_gif_to("out.gif", 15, 60);
}
```

Each `draw()` call becomes one GIF frame at the canvas size. `save_gif(fps, frames)`
names the file after the sketch with a running suffix — `save_gif-1.gif`,
`save_gif-2.gif`, ... (first free suffix wins); `save_gif_to(path, ...)` uses an
explicit path. Headless alternative with defaults if the sketch doesn't call
`save_gif`: `diogenes::run_headless(sketch, "out.gif", 15, 60)`.

A sketch runs until the window is closed — or until it stops itself with
`ctx.exit()` (closes the window / ends the headless loop and finalizes a
running GIF recording).

## Zooming the window

`zoom` scales only the preview window (pixelated nearest-neighbor upscale of
the canvas); the canvas — and any exported GIF — stays at its size
(max 128x128):

```rust
fn setup(&mut self, ctx: &mut Context) {
    ctx.size(128, 128);                  // canvas/GIF: 128x128
    ctx.zoom(900.0 / MAX_SIZE as f32);   // window: 900x900 preview
    ctx.save_gif(2, 60);
}
```

## Your own sketch

A sketch is a `struct` implementing `diogenes::Sketch`:

```rust
use diogenes::{Context, Sketch};

struct Rectangle;

impl Sketch for Rectangle {
    fn setup(&mut self, ctx: &mut Context) {
        ctx.size(128, 128);
    }

    fn draw(&mut self, ctx: &mut Context) {
        ctx.background(12);
        ctx.fill(100);
        ctx.stroke(127);
        ctx.rect(20.0, 30.0, 60.0, 40.0);
    }
}

fn main() {
    diogenes::run(Rectangle);
}
```

Save it as `examples/my_sketch.rs` and start it with
`cargo run --example my_sketch`.

## How it works

`diogenes::run()` opens a winit window, creates a wgpu surface, calls `setup()`
once and then `draw()` once per frame. The draw calls land as vertices (pixel
coordinates + gray level) in a buffer; a WGSL shader converts them to clip
space via a resolution uniform (y axis pointing down). Each frame is rendered
at the canvas size into an offscreen RGBA8 texture; the window shows that
texture scaled by `zoom` (nearest-neighbor blit), and an active `save_gif`
recording reads the same texture back and appends it as a GIF frame (NeuQuant
palette). Gray level `g` is rendered as intensity `g / 127`.

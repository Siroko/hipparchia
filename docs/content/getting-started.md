---
title: "Getting Started"
description: "cargo run --example rectangle: a sketch renders a GIF (sketch.gif)."
---

## Requirements

- Rust toolchain (cargo)
- WebGPU-capable graphics stack (Vulkan/GL); without a GPU, wgpu automatically
  falls back to a software adapter (e.g. Lavapipe) — no display required

## Project structure

```
├── Cargo.toml
├── src/
│   ├── lib.rs          # Sketch trait, run()/run_with(), constants, prelude, re-exports
│   ├── context.rs      # Context struct: the single home of all fields + canvas state
│   ├── color.rs        # gray levels + fill/stroke state: background/fill/stroke/...
│   ├── shapes.rs       # line/rect/ellipse (transformed by the current matrix)
│   ├── transform.rs    # matrix stack: push/pop/translate/rotate/scale
│   ├── math.rs         # sin/cos/tan/map (free functions, re-exported + prelude)
│   ├── gif.rs          # GIF recording: save_gif/save_gif_to
│   └── renderer/       # WebGPU: mod.rs (device), pipeline.rs (shader/pipeline), readback.rs
└── examples/
    ├── rectangle.rs  # sketch: rectangle as GIF
    ├── save_gif.rs   # moving rectangle via map(frame_count, ...) as GIF
    └── transform.rs  # rotating/scaled shapes via push/translate/rotate/scale
```

The `Context` API is split by category into one `impl Context` block per
module. Sketches can import everything they need with `use trcc::prelude::*;`.

## Running a sketch

```bash
cargo run --example rectangle
```

renders headless and writes `sketch.gif` into the working directory
(for `rectangle`: 128x128, 30 fps, 120 frames — the defaults of `trcc::run`).

## Configuring the GIF

In `setup`, the sketch decides what gets recorded:

```rust
fn setup(&mut self, ctx: &mut Context) {
    ctx.size(128, 128);      // clamped to 128x128
    ctx.save_gif(30, 90);    // 90 frames at 30 fps -> sketch.gif
    // or with a path: ctx.save_gif_to("out.gif", 15, 60);
}
```

If the sketch does not call `save_gif`, `trcc::run` uses the defaults
(`sketch.gif`, 30 fps, 120 frames). Alternatively, call
`trcc::run_with(sketch, "out.gif", 15, 60)` directly.

## Your own sketch

A sketch is a `struct` implementing `trcc::Sketch`:

```rust
use trcc::{Context, Sketch};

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
    trcc::run(Rectangle);
}
```

Save it as `examples/my_sketch.rs` and start it with
`cargo run --example my_sketch`.

## How it works

`trcc::run()` creates a headless wgpu device, calls `setup()` once and then
`draw()` once per frame. The draw calls land as vertices (pixel coordinates +
gray level) in a buffer; a WGSL shader converts them to clip space via a
resolution uniform (y axis pointing down). Each frame is rendered offscreen
into an RGBA8 texture, read back through a buffer, and appended as a frame by
the `gif` encoder (NeuQuant palette). Gray level `g` is rendered as intensity
`g / 127`.

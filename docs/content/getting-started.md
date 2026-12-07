---
title: "Getting Started"
description: "Run your first Hipparchia sketch in two minutes: cargo run --example rectangle."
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

Alternatively, the `hipparchia` CLI binary runs any sketch by name
(`cargo run --bin hipparchia -- rectangle`, or just `hipparchia rectangle`
after `cargo install --path .`; `hipparchia --list` shows all sketches).

## Your own sketch

A sketch is a `struct` implementing `hipparchia::Sketch` with `setup()` (called
once) and `draw()` (called once per frame):

```rust
use hipparchia::prelude::*;

struct MySketch;

impl Sketch for MySketch {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);   // canvas size (max 128x128)
        h.zoom(4.0);        // preview window 512x512, canvas stays 128x128
        h.dur(60);          // stop automatically after 60 frames
        h.save_gif(15, 60, GifMode::EveryFrame); // record 60 frames at 15 fps -> my_sketch-1.gif
    }

    fn draw(&mut self, h: &mut Context) {
        h.background(12);
        h.no_stroke();
        h.fill(100);
        // move a square across the canvas with the frame counter
        let x = map(h.frame_count as f32, 1.0, 60.0, 8.0, 104.0);
        h.rect(x, 54.0, 16.0, 20.0);
    }
}

fn main() {
    hipparchia::run(MySketch);
}
```

Save it as `examples/my_sketch.rs` (cargo autodiscovers `examples/*.rs`,
no `Cargo.toml` entry needed — see [Development](/development/)), then:

```bash
cargo run --example my_sketch
```

### Shorthand: the `sketch!` macro

If you prefer the Processing style — just `setup()` and `draw()`, no `struct`,
no `impl`, no `main` — the `sketch!` macro generates all of that for you:

```rust
use hipparchia::prelude::*;

sketch! {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.dur(60);
        h.save_gif(15, 60, GifMode::EveryFrame);
    }

    fn draw(&mut self, h: &mut Context) {
        h.background(12);
        h.no_stroke();
        h.fill(100);
        let x = map(h.frame_count as f32, 1.0, 60.0, 8.0, 104.0);
        h.rect(x, 54.0, 16.0, 20.0);
    }
}
```

For sketch state, add a `state { .. }` arm — fields with type and initial
value, accessible via `self`:

```rust
sketch! {
    state { x: f32 = 20.0, vx: f32 = 2.0 }
    fn setup(&mut self, h: &mut Context) { h.size(128, 128); }
    fn draw(&mut self, h: &mut Context) {
        self.x += self.vx;
        // ...
    }
}
```

See `examples/macro_sketch.rs` and `examples/macro_state.rs`.

## The rules in one minute

- Canvas and GIF are at most **128 x 128 px**; `size(w, h)` is clamped.
- **128 gray levels** (0 = black, 127 = white): `fill`, `stroke`,
  `background` take one `u8` — with two color exceptions: `highlight()`
  (green `#00ff00`) and `image()` (image files, rendered in grayscale).
- `zoom(factor)` scales only the preview **window** (sharp, pixelated) — never
  the canvas or the GIF.
- Output is **GIF only**: `save_gif(fps, frames, mode)` writes `<sketch>-1.gif`,
  `<sketch>-2.gif`, ... ; `save_gif_to("out.gif", fps, frames, mode)` uses a fixed
  path.
- A sketch runs until the window is closed, `h.exit()` is called, or
  `h.dur(n)` frames have elapsed.

All commands are documented in the [Reference](/reference/).

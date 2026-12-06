---
title: "Examples"
description: "Rectangle and animated GIF (Rust/WebGPU, gray levels, 128x128)."
---

## Rectangle

`examples/rectangle.rs` — run with `cargo run --example rectangle`
(writes `sketch.gif`, 128x128, 30 fps, 120 frames via `run` defaults):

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
        ctx.stroke_weight(2.0);
        ctx.rect(20.0, 30.0, 60.0, 40.0);
    }
}

fn main() {
    trcc::run(Rectangle);
}
```

## Recording an animated GIF

`examples/save_gif.rs` — run with `cargo run --example save_gif`
(writes `sketch.gif`, 128x128, 90 frames at 30 fps):

```rust
use trcc::prelude::*;

fn setup(&mut self, ctx: &mut Context) {
    ctx.size(128, 128);
    ctx.save_gif(30, 90);
}

fn draw(&mut self, ctx: &mut Context) {
    ctx.background(12);
    // map the frame counter onto the drawable x range
    let x = map(ctx.frame_count as f32, 1.0, 90.0, 8.0, ctx.width as f32 - 24.0);
    ctx.fill(100);
    ctx.stroke(127);
    ctx.rect(x, 44.0, 16.0, 16.0);
}
```

After the 90 frames the console prints `GIF saved: sketch.gif (128x128, 90 frames)`.

## Transforms (push/translate/rotate/scale)

`examples/transform.rs` — run with `cargo run --example transform`
(writes `sketch.gif`, 128x128, 90 frames at 30 fps):

```rust
fn draw(&mut self, ctx: &mut Context) {
    ctx.background(12);
    ctx.fill(100);
    ctx.stroke(127);

    // rotating square around the center
    ctx.push();
    ctx.translate(ctx.width as f32 / 2.0, ctx.height as f32 / 2.0);
    ctx.rotate(ctx.frame_count as f32 * 0.05);
    ctx.rect(-20.0, -20.0, 40.0, 40.0);
    ctx.pop();

    // moving, uniformly scaled square
    ctx.push();
    ctx.translate(20.0 + (ctx.frame_count as f32 * 0.8) % 88.0, 100.0);
    ctx.scale_uniform(0.5);
    ctx.rect(-15.0, -15.0, 30.0, 30.0);
    ctx.pop();
}
```

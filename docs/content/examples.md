---
title: "Examples"
description: "Rectangle and animated GIF (Rust/WebGPU, gray levels, 128x128)."
---

## Rectangle

`examples/rectangle.rs` — run with `cargo run --example rectangle`
(window only (zoom 4); no GIF without save_gif):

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
        ctx.stroke_weight(2.0);
        ctx.rect(20.0, 30.0, 60.0, 40.0);
    }
}

fn main() {
    diogenes::run(Rectangle);
}
```

## Recording an animated GIF

`examples/save_gif.rs` — run with `cargo run --example save_gif`
(writes save_gif-1.gif (128x128, 90 frames at 30 fps)):

```rust
use diogenes::prelude::*;

fn setup(&mut self, ctx: &mut Context) {
    ctx.size(128, 128);
    ctx.save_gif(30, 90); // -> save_gif-1.gif, save_gif-2.gif, ...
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

After the 90 frames the console prints `GIF saved: save_gif-1.gif (128x128, 90 frames)`;
the example then stops itself via `ctx.exit()`:

```rust
if ctx.frame_count > 1 && !ctx.is_recording_gif() {
    ctx.exit();
}
```

## Ported Processing sketch: random circle + lines

`examples/random_lines.rs` — run with `cargo run --example random_lines`
(writes random_lines-1.gif (60 frames at 2 fps)). Each frame draws a random filled
circle and two random lines of different weight:

```rust
use diogenes::prelude::*;

fn setup(&mut self, ctx: &mut Context) {
    ctx.size(900, 900);                    // export clamped to 128x128
    ctx.zoom(900.0 / MAX_SIZE as f32);     // view/working space: 900x900
    ctx.stroke_cap(StrokeCap::Rect);       // only cap style
    ctx.save_gif(2, 60);                   // frameRate(2) equivalent
}

fn draw(&mut self, ctx: &mut Context) {
    ctx.background(120);                   // #f1f1f1 as gray level

    let x = random_max(ctx.width as f32);  // original 900x900 coordinates,
    let y = random_max(ctx.height as f32); // no manual scaling needed
    let d = random_range(50.0, 300.0);
    ctx.no_stroke();
    ctx.fill(0);                           // #000000 as gray level
    ctx.circle(x, y, d);

    // ... two random lines with stroke_weight(5.0) and stroke_weight(150.0)
}
```

Porting notes: `size(900, 900)` is clamped to `MAX_SIZE` for the export, and
`zoom(900 / 128)` enlarges the view so the sketch keeps its original 900x900
coordinates (the GIF stays 128x128); hex colors map to gray levels
(`#f1f1f1` ≈ 120, `#000000` = 0); `saveFrame("out/####.png")` becomes one GIF
frame (the framework renders GIFs only) and `frameRate(2)` becomes the `fps`
argument of `save_gif`.

## Dithering

`examples/dither.rs` and `examples/dither_bayer.rs` — run with
`cargo run --example dither` / `cargo run --example dither_bayer`
(write dither-1.gif / dither_bayer-1.gif, 128x128, 30 frames at 15 fps).
Both draw a vertical gray gradient with a moving circle; `dither` quantizes
it to 3 gray levels with Floyd-Steinberg, `dither_bayer` to 4 levels with the
Bayer matrix:

```rust
fn setup(&mut self, ctx: &mut Context) {
    ctx.size(128, 128);
    ctx.zoom(4.0);                              // preview only, GIF stays 128x128
    ctx.dither(DitherAlgorithm::Floyd, 3);      // or Bayer, 4
    ctx.save_gif(15, 30);
}

fn draw(&mut self, ctx: &mut Context) {
    ctx.no_stroke();
    for y in 0..ctx.height {
        let level = map(y as f32, 0.0, ctx.height as f32, 0.0, 127.0) as u8;
        ctx.fill(level);
        ctx.rect(0.0, y as f32, ctx.width as f32, 1.0);
    }
    let x = map(ctx.frame_count as f32, 1.0, 30.0, 10.0, 118.0);
    ctx.fill(127);
    ctx.circle(x, 64.0, 30.0);
}
```

Dithering is a post-process on the canvas: preview window and GIF always show
the same quantized image.

## Transforms (push/translate/rotate/scale)

`examples/transform.rs` — run with `cargo run --example transform`
(writes save_gif-1.gif (128x128, 90 frames at 30 fps)):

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

---
title: "API Reference"
description: "Sketch trait, Context API (gray levels, max 128x128), run()/run_with() and GIF recording."
---

Crate: `trcc` (lib), module root `src/lib.rs`. Sketches typically start with
`use trcc::prelude::*;` (re-exports `Context`, `Sketch`, `MAX_SIZE`,
`GRAY_LEVELS`, `sin`, `cos`, `tan`, `map`).

## Constants

| Constant | Value | Description |
|---|---|---|
| `trcc::MAX_SIZE` | 128 | maximum canvas width/height in px |
| `trcc::GRAY_LEVELS` | 128 | number of gray levels: 0 (black) to 127 (white) |

## Lifecycle

```rust
pub trait Sketch {
    fn setup(&mut self, ctx: &mut Context) {}  // once before the frames
    fn draw(&mut self, ctx: &mut Context) {}   // once per frame
}
```

| Function | Description |
|---|---|
| `trcc::run(sketch)` | renders a GIF headless (`sketch.gif`, 30 fps, 120 frames; defaults apply unless the sketch calls `save_gif`) |
| `trcc::run_with(sketch, path, fps, frames) -> Result<(), String>` | like `run`, with default path/fps/frames |

## Context

Passed to `setup`/`draw` as `&mut Context`.

### Fields

| Field | Description |
|---|---|
| `width: u32` / `height: u32` | canvas size in px, at most `MAX_SIZE` (128) |
| `frame_count: u64` | current frame number, starts at 1 and increments every frame |

### Methods

Gray levels are `u8` values from 0 (black) to 127 (white); higher values are
clamped to 127. There is no color API.

| Method | Description |
|---|---|
| `size(w: u32, h: u32)` | set canvas size (clamped to 128x128) |
| `background(gray: u8)` | background gray level (clear color) |
| `fill(gray: u8)` | fill gray level |
| `no_fill()` | disable filling |
| `stroke(gray: u8)` | stroke gray level |
| `stroke_weight(w: f32)` | stroke width in canvas px (default 1.0; <= 0 draws no stroke) |
| `no_stroke()` | disable stroking |
| `line(x1, y1, x2, y2: f32)` | line |
| `rect(x, y, w, h: f32)` | rectangle, (x, y) = top-left corner |
| `ellipse(x, y, w, h: f32)` | ellipse, (x, y) = center (64-segment fan) |

### Transforms (matrix stack)

All shapes are transformed by the current matrix when they are drawn.
Transforms compose in call order (post-multiplied); the canvas is y-down,
so positive `rotate` angles turn clockwise on screen.

| Method | Description |
|---|---|
| `push()` | push a copy of the current matrix onto the stack |
| `pop()` | pop the matrix (the bottom identity is never removed) |
| `translate(x: f32, y: f32)` | translate by (x, y) px |
| `rotate(angle: f32)` | rotate by `angle` radians |
| `scale(x: f32, y: f32)` | scale by (x, y) |
| `scale_uniform(s: f32)` | scale uniformly by `s` |

```rust
ctx.push();
ctx.translate(64.0, 64.0);                    // origin -> canvas center
ctx.rotate(ctx.frame_count as f32 * 0.05);     // spin with the frame counter
ctx.rect(-20.0, -20.0, 40.0, 40.0);
ctx.pop();
```
| `save_gif(fps: u16, frames: u64)` | record the next `frames` frames at `fps` as a GIF (`sketch.gif`) |
| `save_gif_to(path, fps, frames)` | like `save_gif`, with an explicit file path |
| `is_recording_gif() -> bool` | whether a GIF is currently being recorded |

### GIF recording

`save_gif` is typically called once in `setup`. Every frame drawn afterwards is
rendered offscreen to RGBA and written into the GIF file; after the last frame
the file is finalized. Use `frame_count` to drive the animation:

```rust
fn draw(&mut self, ctx: &mut Context) {
    ctx.background(12);
    let x = 8.0 + (ctx.frame_count as f32 * 1.2) % (ctx.width as f32 - 24.0);
    ctx.fill(100);
    ctx.stroke(127);
    ctx.rect(x, 44.0, 16.0, 16.0);
}
```

### Math helpers (free functions)

Also available as `trcc::sin(...)` etc. and via the prelude. Angles are in
radians, matching `rotate`.

| Function | Description |
|---|---|
| `sin(x: f32) -> f32` | sine of `x` radians |
| `cos(x: f32) -> f32` | cosine of `x` radians |
| `tan(x: f32) -> f32` | tangent of `x` radians |
| `map(value, from_min, from_max, to_min, to_max) -> f32` | linear remap between ranges, **not clamped** (`map(5, 0, 10, 0, 100) == 50`) |

## Known MVP limitations

- Canvas hard-limited to 128x128, gray levels only — no window or PNG output
- Strokes are filled quads around each segment; their width is in canvas px and
  is not affected by the `scale` transform
- `ellipse` is a 64-segment fan / line loop
- a fresh vertex buffer is created per frame (MVP, not for high load)

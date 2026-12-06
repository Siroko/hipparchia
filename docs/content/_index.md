---
title: "Diogenes"
description: "Creative coding framework (Rust/WebGPU): sketch window always on, optional GIF export, canvas max 128x128, 128 gray levels."
---

Diogenes is a creative coding framework in **Rust** with **WebGPU** rendering.
A sketch implements `setup()` and `draw()`; `diogenes::run()` always opens a
**sketch window** showing the live canvas. If the sketch calls `save_gif(...)`
in `setup`, an animated GIF is exported in parallel.

Ground rules:

- The canvas (and any exported GIF) is at most **128 x 128** pixels (`diogenes::MAX_SIZE`)
- **128 gray levels** (0 = black, 127 = white), no color (`diogenes::GRAY_LEVELS`)
- `ctx.zoom(factor)` in `setup` scales the preview **window** (`canvas * factor`,
  pixelated) — it never changes the canvas or the exported GIF size

## Quickstart

```bash
cargo run --example rectangle    # opens the sketch window (zoom 4 -> 512x512)
cargo run --example save_gif     # window + window + writes save_gif-1.gif (128x128, 90 frames @ 30 fps)
cargo run --example random_lines # window 900x900 via zoom, GIF stays 128x128
```

## Contents

- [Getting Started](/getting-started/)
- [API](/api/)
- [Examples](/examples/)

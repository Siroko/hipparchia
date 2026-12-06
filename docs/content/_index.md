---
title: "TRCC Core"
description: "Creative coding framework (Rust/WebGPU): renders animated GIFs only, canvas max 128x128, 128 gray levels."
---

TRCC Core is a creative coding framework in **Rust** with **WebGPU** rendering.
It renders **GIFs only** (headless, no window): a sketch implements `setup()`
and `draw()`, and `trcc::run()` draws the frames offscreen and writes them as an
animated GIF file.

Design constraints:

- Canvas is at most **128 x 128** pixels (`trcc::MAX_SIZE`)
- **128 gray levels** (0 = black, 127 = white), no color (`trcc::GRAY_LEVELS`)
- Output is **animated GIF only**

## Quickstart

```bash
cargo run --example rectangle   # writes sketch.gif (128x128, 30 fps, 120 frames)
cargo run --example save_gif    # moving rectangle, 90 frames at 30 fps
```

## Contents

- [Getting Started](/getting-started/)
- [API Reference](/api-reference/)
- [Examples](/examples/)

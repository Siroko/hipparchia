---
title: "Hipparchia"
description: "Creative coding framework (Rust/WebGPU): sketch window always on, optional GIF export, canvas max 128x128, 128 gray levels."
---

Hipparchia is an experimental Creative Coding framework inspired by Processing, built with tight limitations in mind, written in Rust by me, Tim Rodenbröker. It started as a bold experiment and turned out to work quite well.

I am not a Rust developer but I deeply resonate with it's aesthetics and it's low level character.

Hipparchia is one of the very few known female philosophers from ancient greece. She was following the school of the cynics, which advocated for radical minimalism, life within constraints and ascetism. The hipparchia framework experimentally translates a few of these ideas into Creative Coding: it is limited to 2d, basic geometry and images, the gif format, 128 colors plus one spot color and 128KB of final file size. I hope to make it one day my teaching framework when giving workshops circling around the 128KB framework.

I've built the foundation for this project as careful as I could with the help of Mistral Vibe in late 2026. I am aware if the contradiction.

Thanks for reading!

For long, Creative Coding frameworks have been following the philosophy of "Low Threshold, High Ceiling, Wide Walls", which translates to a low learning curve and many preferably many possibilities. In other words: Most Creative Coding frameworks reduce friction and lower the entry. Hipparchia keeps the entry step a little bit higher, with the benefit of learning the foundations of Rust and also applies a set of limits. This has many reasons. Hipparchia is not aiming to become an alternative to a highly versatile tool like Processing, it is simply not made to be versatile, it is made to be a great framework to develop works for the 128KB framework.

Hipparchia is a creative coding framework in **Rust** with **WebGPU** rendering.
A sketch implements `setup()` and `draw()`; `hipparchia::run()` always opens a
**sketch window** showing the live canvas. If the sketch calls `save_gif(...)`
in `setup`, an animated GIF is exported in parallel.

## Limits

These are deliberate design constraints of the framework, not bugs:

### Size

- Canvas and exported GIF are at most **128 x 128 px** (`hipparchia::MAX_SIZE`).
  `size(w, h)` is clamped to that.
- `h.zoom(factor)` only scales the preview **window** (`canvas * factor`,
  pixelated). It never changes the canvas or the GIF size.

### Color

- **128 gray levels**: 0 (black) ..= 127 (white), via
  `hipparchia::GRAY_LEVELS`. `fill`/`stroke`/`background` take a single `u8`
  gray level (values > 127 are clamped). Two exceptions break the grayscale
  rule: `highlight()` fills pure green `#00ff00`, and `image()`/`image_size()`
  draw image files (PNG/JPG/GIF/...) converted to grayscale.
- Gray level `g` is rendered as intensity `g / 127`.
- `dither(algorithm, colors)` post-processes each frame and quantizes the
  canvas to `colors` gray levels (clamped to **2..=16**).

### Output

- The sketch **window** (WebGPU surface) is always shown by `hipparchia::run()`;
  a display is required for `run`. Use `hipparchia::run_headless(...)` for
  display-less environments (also used by the automated tests).
- **GIF export only** — there is no PNG/frame-sequence output. `save_gif(fps, frames, mode)`
  names the file after the sketch with a running suffix
  (`<sketch>-1.gif`, `<sketch>-2.gif`, ...); `save_gif_to(path, fps, frames, mode)` uses an
  explicit path. `mode` is `GifMode::EveryFrame` (record every frame) or
  `GifMode::OnKey` (record a frame only when "s" is pressed in the window).
- A sketch runs until the window is closed, `h.exit()` is called, or the
  length set with `dur(frames)` in setup is reached.

### Rendering / geometry

- Strokes are filled quads around each segment with butt caps
  (`StrokeCap::Rect` is the only cap). Stroke width is in **canvas px** and is
  not affected by `scale()` transforms.
- `ellipse`/`circle` are approximated with 64 segments.
- `rect_mode`/`ellipse_mode` follow Processing (`Corner`/`Corners`/`Center`/
  `Radius`); `push`/`pop` save only the transform matrix, not the modes.
- Vertex buffers are recreated per frame (MVP: fine for 128x128, not for
  high-load scenes).

## Quickstart

```bash
cargo run --example rectangle    # opens the sketch window (zoom 4 -> 512x512)
cargo run --example save_gif     # window + writes save_gif-1.gif (128x128, 90 frames @ 30 fps)
cargo run --example random_lines # window 900x900 via zoom, GIF stays 128x128
```

## Contents

- [Getting Started](/getting-started/)
- [Development](/development/)
- [Reference](/reference/)
- [Examples](/examples/)

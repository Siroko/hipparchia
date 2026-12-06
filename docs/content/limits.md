---
title: "Limits"
description: "The constraints of the Diogenes framework: size, colors, output, zoom, performance."
---

These are deliberate design constraints of the framework, not bugs:

## Size

- Canvas and exported GIF are at most **128 x 128 px** (`diogenes::MAX_SIZE`).
  `size(w, h)` is clamped to that.
- `zoom(factor)` only scales the preview **window** (`canvas * factor`,
  pixelated). It never changes the canvas or the GIF size.

## Color

- **128 gray levels** only: 0 (black) ..= 127 (white), via
  `diogenes::GRAY_LEVELS`. There is no color API — `fill`/`stroke`/`background`
  take a single `u8` gray level (values > 127 are clamped).
- Gray level `g` is rendered as intensity `g / 127`.
- `dither(algorithm, colors)` post-processes each frame and quantizes the
  canvas to `colors` gray levels (clamped to **2..=16**) — e.g. `Floyd, 3`
  yields only black / mid gray / white in both window and GIF.

## Output

- The sketch **window** (WebGPU surface) is always shown by `diogenes::run()`;
  a display is required for `run`. Use `diogenes::run_headless(...)` for
  display-less environments.
- **GIF export only** — there is no PNG/frame-sequence output. `save_gif(fps,
  frames)` names the file after the sketch with a running suffix
  (`<sketch>-1.gif`, `<sketch>-2.gif`, ...); `save_gif_to(path, ...)` uses an
  explicit path.
- A sketch runs until the window is closed or `ctx.exit()` is called.

## Rendering / geometry

- Strokes are filled quads around each segment with butt caps
  (`StrokeCap::Rect` is the only cap). Stroke width is in **canvas px** and is
  not affected by `scale()` transforms.
- `ellipse`/`circle` are approximated with 64 segments.
- Vertex buffers are recreated per frame (MVP: fine for 128x128, not for
  high-load scenes).

# Hipparchia

Hipparchia is an experimental creative coding framework written in Rust by Tim Rodenbröker. It is inspired by Processing, but built around tight, deliberate limitations rather than versatility. It started as a teaching project for workshops around the 128KB framework — a starting point, not a dogma — and it is developing from there.

A sketch implements `setup()` and `draw()`. `hipparchia::run()` opens a sketch window showing the live canvas, rendered with WebGPU. If the sketch calls `save_gif(...)` in `setup`, an animated GIF is exported in parallel.

## Why limitations?

Most creative coding frameworks follow the philosophy of "low threshold, high ceiling, wide walls": an easy learning curve and as many possibilities as possible. They reduce friction.

Hipparchia raises the entry step a little, and applies a set of hard limits on top. The benefit: a small, well-defined space to work in, and a practical reason to learn the foundations of Rust. Hipparchia is not an alternative to a highly versatile tool like Processing. It is not made to be versatile — it is made to be a great framework for works built for the 128KB framework.

The name is a reference. Hipparchia of Maroneia was one of the very few known female philosophers of ancient Greece. A follower of the Cynic school, she lived by radical minimalism, life within constraints, and asceticism. The framework translates a few of these ideas into creative coding: it is limited to 2D, basic geometry and images, the GIF format, 128 colors plus one spot color, and 128KB of final file size.

## Limits

These are the deliberate design constraints of the framework. They define what a Hipparchia sketch is.

### Size

- Canvas and exported GIF are at most 128 × 128 px (`hipparchia::MAX_SIZE`). `size(w, h)` is clamped to that.
- `h.zoom(factor)` only scales the preview window (canvas × factor, pixelated). It never changes the canvas or the GIF size.

### Color

- 128 gray levels: 0 (black) ..= 127 (white), via `hipparchia::GRAY_LEVELS`. `fill`/`stroke`/`background` take a single `u8` gray level; values above 127 are clamped. Two exceptions break the grayscale rule: `highlight()` fills pure green `#00ff00`, and `image()`/`image_size()` draw image files (PNG/JPG/GIF/…) converted to grayscale.
- Gray level `g` is rendered as intensity `g / 127`.
- `dither(algorithm, colors)` post-processes each frame and quantizes the canvas to `colors` gray levels (clamped to `2..=16`).

### Output

- GIF export only — there is no PNG or frame-sequence output. `save_gif(fps, frames, mode)` names the file after the sketch with a running suffix (`<sketch>-1.gif`, `<sketch>-2.gif`, …); `save_gif_to(path, fps, frames, mode)` uses an explicit path. `mode` is `GifMode::EveryFrame` (record every frame) or `GifMode::OnKey` (record a frame only when "s" is pressed in the window).
- A sketch runs until the window is closed, `h.exit()` is called, or the length set with `dur(frames)` in `setup` is reached.

## Implementation notes

These are not deliberate design choices, but consequences of the current implementation. They may change as the framework evolves.

- `hipparchia::run()` always opens the sketch window (WebGPU surface); a display is required to run. Use `hipparchia::run_headless(...)` in display-less environments (also used by the automated tests).
- Strokes are filled quads around each segment with butt caps (`StrokeCap::Rect` is the only cap). Stroke width is in canvas px and is not affected by `scale()` transforms.
- `ellipse`/`circle` are approximated with 64 segments.
- `rect_mode`/`ellipse_mode` follow Processing (Corner/Corners/Center/Radius); `push`/`pop` save only the transform matrix, not the modes.
- Vertex buffers are recreated per frame (fine for 128 × 128; not designed for high-load scenes).

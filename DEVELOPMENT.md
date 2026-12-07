# Development

For working on the framework itself — not needed for writing sketches. (The
user-facing docs live at https://tim-rodenbroeker.github.io/Hipparchia/ .)

## Project structure

```
├── Cargo.toml
├── build.rs            # generates the sketch registry for the CLI binary
├── src/
│   ├── bin/hipparchia.rs  # CLI: `hipparchia <sketch>` runs any example by name
│   ├── lib.rs          # Sketch trait, run() (window), run_headless(), constants, prelude
│   ├── app.rs          # sketch window: winit event loop + live WebGPU surface
│   ├── context.rs      # Context struct: the single home of all fields + canvas state
│   ├── color.rs        # gray levels + fill/stroke state: background/fill/stroke/...
│   ├── shapes.rs       # line/rect/square/ellipse/circle (transformed by the current matrix)
│   ├── modes.rs        # rect_mode/ellipse_mode: Processing-style argument modes (Corner/Corners/Center/Radius)
│   ├── transform.rs    # matrix stack: push/pop/translate/rotate/scale
│   ├── math.rs         # sin/cos/tan/map (free functions, re-exported + prelude)
│   ├── random.rs       # random_unit/random_max/random_range (xorshift PRNG)
│   ├── gif.rs          # GIF recording: save_gif/save_gif_to
│   ├── image.rs        # image/image_size: load image files, draw textured quads
│   ├── dither.rs       # dither() post-process: Floyd-Steinberg / Bayer quantization
│   └── renderer/       # WebGPU: mod.rs (device), pipeline.rs (scene), blit.rs (window), readback.rs
├── examples/
│   ├── *.rs            # the example sketches (see https://tim-rodenbroeker.github.io/Hipparchia/examples/)
│   └── ref_*.rs        # one demo sketch per reference entry (see https://tim-rodenbroeker.github.io/Hipparchia/reference/)
└── docs/               # the Hugo website (deployed to GitHub Pages)
```

The `Context` API is split by category into one `impl Context` block per
module; the `Context` struct itself (all fields) lives only in `context.rs`.
Sketches import everything they need with `use hipparchia::prelude::*;`.

## Adding a sketch

Sketches are plain Rust files in `examples/`. Cargo autodiscovers
`examples/*.rs`, so no `Cargo.toml` registration is needed:

```
examples/my_sketch.rs
```

Then `cargo run --example my_sketch` works — or via the CLI binary, which
embeds all examples and dispatches by name: `cargo run --bin hipparchia --
my_sketch` (after `cargo install --path .` just `hipparchia my_sketch`,
`hipparchia --list` shows all).

## Adding a command

1. Pick the category module (e.g. `shapes.rs` for a new shape) and add a
   method in an `impl Context` block — fields go into the `Context` struct in
   `context.rs`.
2. Re-export free functions/enums at the crate root and in `prelude` (`lib.rs`)
   if sketches should use them directly.
3. Add unit tests in the module (`#[cfg(test)]`) and, if it renders, a
   `ref_<name>.rs` demo sketch + GIF (see the reference on the website).
4. Add a page in `docs/content/reference/<name>.md` (front matter: `title`,
   `description`, `category`, optional `arguments` list and `example_gif`).

## How it works

`hipparchia::run()` opens a winit window (logical size = `canvas * zoom`, so
HiDPI displays keep sharp pixels), creates a wgpu surface, calls `setup()`
once and then `draw()` once per frame. The draw calls land as vertices (pixel
coordinates + gray level) in a buffer; a WGSL shader converts them to clip
space via a resolution uniform (y axis pointing down). Each frame is rendered
at the canvas size into an offscreen RGBA8 texture; the window shows that
texture scaled by `zoom` (nearest-neighbor blit), and an active `save_gif`
recording reads the same texture back and appends it as a GIF frame (NeuQuant
palette). Gray level `g` is rendered as intensity `g / 127`. `dither()` is a
CPU post-process between readback and GIF encoding (and the write-back into
the canvas texture for the window).

`hipparchia::run_headless(sketch, path, fps, frames)` runs the same pipeline
without a window — used by the automated tests and for CI.

## Tests

```bash
cargo test --lib     # unit + headless end-to-end tests (GIF magic, dur, dither, ...)
```

## Docs website

The docs are a Hugo site in `docs/`, deployed to GitHub Pages on every push
to `main` (`.github/workflows/deploy-docs.yml`, Hugo build +
`actions/deploy-pages`; Pages source must be "GitHub Actions" in the repo
settings):

```bash
hugo -s docs --cleanDestinationDir   # local build
```

Content types: `docs/content/reference/` (one page per command, categorized
sidebar), `docs/content/examples/` (GIF grid + per-example pages with live
code from the `.rs` files via a module mount). Fonts: Suisse Int'l /
Suisse Int'l Mono from `docs/static/fonts/`. GIFs in `docs/static/gifs/` are
committed (rendered locally with `cargo run --example <name>`).

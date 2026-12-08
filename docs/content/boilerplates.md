---
title: "Boilerplates"
description: "Starter sketches to copy into examples/my_sketch.rs: minimal, GIF recording, state, mouse, image. All compile as-is."
---

Copy one of these into `examples/my_sketch.rs` and run it:

```bash
cargo run --example my_sketch
```

## Minimal

Window only — `setup()` once, `draw()` per frame:

```rust
use hipparchia::prelude::*;

struct MySketch;

impl Sketch for MySketch {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.zoom(4.0); // preview window 512x512, canvas stays 128x128
    }

    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(0);
        h.circle(64.0, 64.0, 32.0);
    }
}

fn main() {
    hipparchia::run(MySketch);
}
```

## GIF recording

`dur(n)` stops the sketch automatically after n frames; `save_gif` writes
`<sketch>-1.gif` (128x128):

```rust
use hipparchia::prelude::*;

struct MySketch;

impl Sketch for MySketch {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.zoom(4.0);
        h.dur(60); // stop automatically after 60 frames
        h.save_gif(15, 60, GifMode::EveryFrame); // -> my_sketch-1.gif
    }

    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(0);
        let x = map(h.frame_count as f32, 1.0, 60.0, 8.0, 120.0);
        h.circle(x, 64.0, 16.0);
    }
}

fn main() {
    hipparchia::run(MySketch);
}
```

## With state

Put sketch state in struct fields and initialize them in `main`:

```rust
use hipparchia::prelude::*;

struct MySketch {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

impl Sketch for MySketch {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.zoom(4.0);
        h.dur(120);
        h.save_gif(15, 120, GifMode::EveryFrame);
    }

    fn draw(&mut self, h: &mut Context) {
        self.x += self.vx;
        self.y += self.vy;
        if self.x < 8.0 || self.x > 120.0 { self.vx = -self.vx; }
        if self.y < 8.0 || self.y > 120.0 { self.vy = -self.vy; }
        h.background(120);
        h.no_stroke();
        h.fill(0);
        h.circle(self.x, self.y, 16.0);
    }
}

fn main() {
    hipparchia::run(MySketch { x: 20.0, y: 64.0, vx: 2.0, vy: 1.5 });
}
```

## Mouse interaction

`mouse_x` / `mouse_y` are canvas coordinates, `mouse_pressed` is true while a
button is held. `highlight(color)` fills one of the six spot colors — here blue `#0000ff`, locked on the first call:

```rust
use hipparchia::prelude::*;

struct MySketch;

impl Sketch for MySketch {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.zoom(4.0);
    }

    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        if h.mouse_pressed {
            h.fill(0);
        } else {
            h.highlight(HighlightColor::Blue); // #0000ff spot color — locked on the first call
        }
        h.circle(h.mouse_x as f32, h.mouse_y as f32, 24.0);
    }
}

fn main() {
    hipparchia::run(MySketch);
}
```

## Image

`image(path, x, y)` draws an image file (PNG/JPG/GIF/...), converted to
grayscale. Put the file next to the sketch and run from the repo root:

```rust
use hipparchia::prelude::*;

struct MySketch;

impl Sketch for MySketch {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.zoom(4.0);
        h.dur(30);
        h.save_gif(15, 30, GifMode::EveryFrame);
        h.image("photo.png", 0.0, 0.0); // images are rendered in grayscale
    }

    fn draw(&mut self, h: &mut Context) {
        h.background(127);
        // draw the image again, animated position
        h.image("photo.png", h.frame_count as f32, 0.0);
    }
}

fn main() {
    hipparchia::run(MySketch);
}
```

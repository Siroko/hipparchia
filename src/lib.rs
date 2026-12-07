//! **Hipparchia** — creative coding framework in Rust with WebGPU rendering.
//!
//! Ground rules: the canvas is at most [`MAX_SIZE`] x [`MAX_SIZE`] pixels and
//! everything is drawn in **128 gray levels** (0 = black, 127 = white) — no
//! color, with two exceptions: [`Context::highlight`] fills shapes in pure
//! green `#00ff00`, and [`Context::image`]/[`Context::image_size`] draw image
//! files converted to the same 128 gray levels. [`run`] always opens a sketch **window** showing the live canvas;
//! [`Context::zoom`] scales that window (preview only). If the sketch calls
//! [`Context::save_gif`] in `setup`, an animated GIF is exported in parallel
//! at the unscaled canvas size.
//!
//! A sketch implements [`Sketch`] (`setup` + `draw`) and is started with
//! [`run`]:
//!
//! ```no_run
//! use hipparchia::{Context, GifMode, Sketch};
//!
//! struct Rectangle;
//!
//! impl Sketch for Rectangle {
//!     fn setup(&mut self, h: &mut Context) {
//!         h.size(128, 128);
//!         h.save_gif(30, 60, GifMode::EveryFrame); // 60 frames at 30 fps
//!     }
//!     fn draw(&mut self, h: &mut Context) {
//!         h.background(12);
//!         h.push();
//!         h.translate(64.0, 64.0);
//!         h.rotate(h.frame_count as f32 * 0.05);
//!         h.fill(100);
//!         h.stroke(127);
//!         h.rect(-20.0, -20.0, 40.0, 40.0);
//!         h.pop();
//!     }
//! }
//!
//! fn main() {
//!     hipparchia::run(Rectangle);
//! }
//! ```
//!
//! The `Context` API is split by category into private modules: `color`
//! (gray levels, fill/stroke state), `shapes` (line/rect/ellipse/circle),
//! `transform` (matrix stack), `gif` (GIF recording), `context` (canvas
//! state). Free helpers live in `math` (`sin`/`cos`/`tan`/`map`) and `random`
//! (`random_unit`/`random_max`/`random_range`) and are re-exported here and in
//! [`prelude`].

mod app;
mod color;
mod context;
mod dither;
mod gif;
mod image;
mod math;
mod modes;
mod random;
mod renderer;
mod shapes;
mod transform;

pub use color::StrokeCap;
pub use context::Context;
pub use dither::DitherAlgorithm;
pub use gif::GifMode;
pub use math::{cos, map, sin, tan};
pub use modes::{EllipseMode, RectMode};
pub use random::{random_max, random_range, random_unit};

/// Convenience import for sketches: `use hipparchia::prelude::*;`
pub mod prelude {
    pub use crate::color::StrokeCap;
    pub use crate::dither::DitherAlgorithm;
    pub use crate::gif::GifMode;
    pub use crate::math::{cos, map, sin, tan};
    pub use crate::modes::{EllipseMode, RectMode};
    pub use crate::random::{random_max, random_range, random_unit};
    pub use crate::{Context, Sketch, GRAY_LEVELS, MAX_SIZE};
    pub use crate::sketch;
}

/// Derive a snake_case sketch name from the type name — for examples this is
/// the binary/module name (e.g. `random_lines::RandomLines` -> `random_lines`).
/// Used to name exported GIFs (`<name>-1.gif`, `<name>-2.gif`, ...).
/// The `HIPPARCHIA_SKETCH_NAME` env var overrides this (used by the
/// `hipparchia <sketch>` CLI binary, which embeds all examples in one crate).
pub(crate) fn sketch_name<S: 'static>() -> String {
    if let Ok(n) = std::env::var("HIPPARCHIA_SKETCH_NAME") {
        if !n.is_empty() {
            return n;
        }
    }
    let full = std::any::type_name::<S>();
    let first = full.split("::").next().unwrap_or(full);
    let mut out = String::new();
    for (i, ch) in first.chars().enumerate() {
        if ch.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.push(ch.to_ascii_lowercase());
    }
    out
}

/// Maximum canvas width and height in pixels.
pub const MAX_SIZE: u32 = 128;

/// Number of gray levels: 0 (black) ..= 127 (white).
pub const GRAY_LEVELS: u8 = 128;

/// A creative coding sketch: `setup` runs once, `draw` runs once per frame.
pub trait Sketch {
    fn setup(&mut self, _ctx: &mut Context) {}
    fn draw(&mut self, _ctx: &mut Context) {}
}

/// Write a sketch Processing-style — no `struct`, no `impl`, no `main`:
///
/// ```no_run
/// use hipparchia::prelude::*;
///
/// sketch! {
///     fn setup(&mut self, h: &mut Context) {
///         h.size(128, 128);
///         h.save_gif(15, 60, GifMode::EveryFrame);
///     }
///     fn draw(&mut self, h: &mut Context) {
///         h.background(120);
///         h.no_stroke();
///         h.fill(0);
///         h.circle(64.0, 64.0, 10.0 + h.frame_count as f32 * 2.0);
///     }
/// }
/// ```
///
/// The macro expands to a unit struct + `impl Sketch` + `fn main`, so the file
/// needs nothing else. Extra helper methods can be added the same way. For
/// sketch state, use the `state { .. }` arm:
///
/// ```no_run
/// use hipparchia::prelude::*;
///
/// sketch! {
///     state { x: f32 = 20.0, vx: f32 = 2.0 }
///     fn setup(&mut self, h: &mut Context) { h.size(128, 128); }
///     fn draw(&mut self, h: &mut Context) {
///         h.background(120);
///         self.x += self.vx;
///         h.no_stroke();
///         h.fill(0);
///         h.circle(self.x, 64.0, 16.0);
///     }
/// }
/// ```
#[macro_export]
macro_rules! sketch {
    // with state: sketch! { state { x: f32 = 0.0, .. } fn setup(..) {..} fn draw(..) {..} }
    (state { $($field:ident : $fty:ty = $fval:expr),* $(,)? } $($item:item)+) => {
        struct SketchImpl { $($field: $fty),* }
        impl $crate::Sketch for SketchImpl { $($item)+ }
        pub fn main() { $crate::run(SketchImpl { $($field: $fval),* }); }
    };
    // without state: re-emitted verbatim, so `&mut self` keeps call-site hygiene
    ($($item:item)+) => {
        struct SketchImpl;
        impl $crate::Sketch for SketchImpl { $($item)+ }
        pub fn main() { $crate::run(SketchImpl); }
    };
}

/// Run the sketch in a window (always). The window shows the canvas scaled by
/// [`Context::zoom`]; if the sketch called [`Context::save_gif`] in `setup`,
/// the GIF is recorded in parallel at the canvas size (max [`MAX_SIZE`]).
pub fn run<S: Sketch + 'static>(sketch: S) {
    app::run_window(sketch);
}

/// Run the sketch **headless** (no window) and record it as an animated GIF —
/// for CI/tests/export-only runs. If the sketch calls [`Context::save_gif_to`]
/// in `setup`, that configuration wins over the `default_*` arguments;
/// otherwise `default_path`/`default_fps`/`default_frames` are used.
pub fn run_headless<S: Sketch + 'static>(
    mut sketch: S,
    default_path: &str,
    default_fps: u16,
    default_frames: u64,
) -> Result<(), String> {
    let (device, queue) = renderer::create_device()?;

    let mut h = Context::new(MAX_SIZE, MAX_SIZE);
    h.sketch_name = sketch_name::<S>();
    h.set_gpu(device.clone(), queue.clone());
    sketch.setup(&mut h);
    // apply a size requested in setup (already clamped by `size()`)
    if let Some((cw, ch)) = h.take_pending_size() {
        h.set_canvas(cw, ch);
    }
    // if the sketch did not start a recording in setup, use the defaults
    if !h.is_recording_gif() {
        h.save_gif_to(default_path, default_fps, default_frames, GifMode::EveryFrame)
            .map_err(|e| e.to_string())?;
    }

    // rendering/export always happens at the canvas size (max MAX_SIZE),
    // never at the zoomed view size
    let (cw, ch) = h.canvas;
    let renderer = renderer::Renderer::new(&device, wgpu::TextureFormat::Rgba8Unorm);
    loop {
        // one frame: count up, stop if dur() length is reached, let the sketch
        // record geometry, render offscreen, encode into the GIF; stop when
        // the recording is finished
        h.frame_count += 1;
        h.check_duration();
        sketch.draw(&mut h);
        let (clear, fills, strokes, image_draws) = h.take_commands();
        let mut rgba = renderer::render_to_rgba(&device, &queue, &renderer, (cw, ch), clear, &fills, &strokes, &image_draws, &h.images)?;
        // post-process dithering (if enabled) before the frame is recorded
        if let Some((algo, colors)) = h.dither {
            dither::apply(&mut rgba, cw, ch, algo, colors);
        }
        let path = h.gif_path().unwrap_or_default();
        if h.record_gif_frame(cw, ch, &rgba) {
            println!("GIF saved: {path} ({cw}x{ch}, {} frames)", h.frame_count);
            return Ok(());
        }
        if h.should_exit {
            break;
        }
    }
    // early exit via h.exit(): finalize a still-running recording (the
    // encoder is dropped with the context and writes the GIF trailer)
    if h.is_recording_gif() {
        let path = h.gif_path().unwrap_or_default();
        println!("GIF saved (exit after {} frames): {path}", h.frame_count);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TinySketch;

    impl Sketch for TinySketch {
        fn setup(&mut self, h: &mut Context) {
            h.size(64, 32); // clamped fine, under MAX_SIZE
        }
        fn draw(&mut self, h: &mut Context) {
            h.background(12);
            h.no_stroke();
            h.fill(100);
            h.rect(10.0, 10.0, 20.0, 10.0);
        }
    }

    #[test]
    fn headless_run_records_gif() {
        let dir = std::env::temp_dir().join(format!("hipparchia-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.gif");
        // no save_gif in setup -> run_headless defaults are used
        run_headless(TinySketch, path.to_str().unwrap(), 10, 3).expect("headless run failed");
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(&bytes[0..6], b"GIF89a"); // GIF magic
        assert!(bytes.len() > 100);
        std::fs::remove_dir_all(&dir).ok();
    }

    static LAST_FRAME: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

    struct DurSketch;

    impl Sketch for DurSketch {
        fn setup(&mut self, h: &mut Context) {
            h.size(32, 32);
            h.dur(3); // sketch length: 3 frames, less than the 100 default frames
        }
        fn draw(&mut self, h: &mut Context) {
            h.background(12);
            LAST_FRAME.store(h.frame_count, std::sync::atomic::Ordering::SeqCst);
        }
    }

    #[test]
    fn dur_stops_headless_run_after_n_frames() {
        let dir = std::env::temp_dir().join(format!("hipparchia-dur-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("dur.gif");
        run_headless(DurSketch, path.to_str().unwrap(), 10, 100).expect("headless run failed");
        // dur(3) won over the 100 recording frames: stopped after frame 3
        assert_eq!(LAST_FRAME.load(std::sync::atomic::Ordering::SeqCst), 3);
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(&bytes[0..6], b"GIF89a"); // GIF finalized early, still valid
        std::fs::remove_dir_all(&dir).ok();
    }

    struct GreenSketch;

    impl Sketch for GreenSketch {
        fn setup(&mut self, h: &mut Context) {
            h.size(32, 32);
        }
        fn draw(&mut self, h: &mut Context) {
            h.background(0);
            h.no_stroke();
            h.highlight();
            h.rect(8.0, 8.0, 16.0, 16.0);
        }
    }

    #[test]
    fn highlight_renders_as_pure_00ff00() {
        let (device, queue) = renderer::create_device().expect("no GPU adapter");
        let mut h = Context::new(32, 32);
        let mut sketch = GreenSketch;
        sketch.setup(&mut h);
        let (cw, ch) = h.canvas;
        let renderer = renderer::Renderer::new(&device, wgpu::TextureFormat::Rgba8Unorm);
        h.frame_count = 1;
        sketch.draw(&mut h);
        let (clear, fills, strokes, image_draws) = h.take_commands();
        let rgba =
            renderer::render_to_rgba(&device, &queue, &renderer, (cw, ch), clear, &fills, &strokes, &image_draws, &h.images)
                .expect("render failed");
        // pixel inside the green rect -> #00ff00
        let i = (16 * cw + 16) as usize * 4;
        assert_eq!(&rgba[i..i + 4], &[0, 255, 0, 255]);
        // background pixel -> black
        assert_eq!(&rgba[0..4], &[0, 0, 0, 255]);
    }

    struct ImageSketch {
        png: String,
    }

    impl Sketch for ImageSketch {
        fn setup(&mut self, h: &mut Context) {
            h.size(32, 32);
        }
        fn draw(&mut self, h: &mut Context) {
            h.background(0);
            h.image(&self.png, 8.0, 8.0); // 4x4 image at natural size
        }
    }

    #[test]
    fn image_renders_file_pixels() {
        // write a 4x4 PNG of a known color
        let dir = std::env::temp_dir().join(format!("hipparchia-e2e-img-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let png = dir.join("px.png");
        let mut buf = ::image::RgbaImage::new(4, 4);
        for p in buf.pixels_mut() {
            *p = ::image::Rgba([10, 200, 30, 255]);
        }
        buf.save(&png).unwrap();

        let (device, queue) = renderer::create_device().expect("no GPU adapter");
        let mut h = Context::new(32, 32);
        let mut sketch = ImageSketch {
            png: png.to_str().unwrap().to_string(),
        };
        h.set_gpu(device.clone(), queue.clone());
        sketch.setup(&mut h);
        let (cw, ch) = h.canvas;
        let renderer = renderer::Renderer::new(&device, wgpu::TextureFormat::Rgba8Unorm);
        h.frame_count = 1;
        sketch.draw(&mut h);
        let (clear, fills, strokes, image_draws) = h.take_commands();
        let rgba = renderer::render_to_rgba(
            &device,
            &queue,
            &renderer,
            (cw, ch),
            clear,
            &fills,
            &strokes,
            &image_draws,
            &h.images,
        )
        .expect("render failed");
        // pixel inside the drawn image (8..12) -> the PNG converted to gray:
        // luma(10,200,30) = 123.81 -> level 62 -> byte 124, achromatic
        let i = (10 * cw + 10) as usize * 4;
        assert_eq!(&rgba[i..i + 4], &[124, 124, 124, 255]);
        // background pixel -> black
        assert_eq!(&rgba[0..4], &[0, 0, 0, 255]);
        std::fs::remove_dir_all(&dir).ok();
    }

    // compile-only: both sketch! arms must expand to a valid Sketch impl
    // (each in its own fn scope so SketchImpl/main don't collide; the
    // generated fn main is never called here)
    mod macro_arms {
        use crate::prelude::*;

        fn plain() {
            sketch! {
                fn setup(&mut self, h: &mut Context) { h.size(64, 64); }
                fn draw(&mut self, h: &mut Context) {
                    h.background(0);
                    h.no_stroke();
                    h.fill(127);
                    h.circle(32.0, 32.0, 8.0);
                }
            }
        }

        fn with_state() {
            sketch! {
                state { x: f32 = 4.0 }
                fn setup(&mut self, h: &mut Context) { h.size(64, 64); }
                fn draw(&mut self, h: &mut Context) {
                    self.x += 1.0;
                    h.background(0);
                    h.circle(self.x, 32.0, 8.0);
                }
            }
        }

        #[test]
        fn macro_sketches_compile() {
            let _ = plain;
            let _ = with_state;
        }
    }
}

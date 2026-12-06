//! **Diogenes** — creative coding framework in Rust with WebGPU rendering.
//!
//! Ground rules: the canvas is at most [`MAX_SIZE`] x [`MAX_SIZE`] pixels and
//! everything is drawn in **128 gray levels** (0 = black, 127 = white) — no
//! color. [`run`] always opens a sketch **window** showing the live canvas;
//! [`Context::zoom`] scales that window (preview only). If the sketch calls
//! [`Context::save_gif`] in `setup`, an animated GIF is exported in parallel
//! at the unscaled canvas size.
//!
//! A sketch implements [`Sketch`] (`setup` + `draw`) and is started with
//! [`run`]:
//!
//! ```no_run
//! use diogenes::{Context, Sketch};
//!
//! struct Rectangle;
//!
//! impl Sketch for Rectangle {
//!     fn setup(&mut self, ctx: &mut Context) {
//!         ctx.size(128, 128);
//!         ctx.save_gif(30, 60); // 60 frames at 30 fps
//!     }
//!     fn draw(&mut self, ctx: &mut Context) {
//!         ctx.background(12);
//!         ctx.push();
//!         ctx.translate(64.0, 64.0);
//!         ctx.rotate(ctx.frame_count as f32 * 0.05);
//!         ctx.fill(100);
//!         ctx.stroke(127);
//!         ctx.rect(-20.0, -20.0, 40.0, 40.0);
//!         ctx.pop();
//!     }
//! }
//!
//! fn main() {
//!     diogenes::run(Rectangle);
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
mod math;
mod random;
mod renderer;
mod shapes;
mod transform;

pub use color::StrokeCap;
pub use context::Context;
pub use dither::DitherAlgorithm;
pub use math::{cos, map, sin, tan};
pub use random::{random_max, random_range, random_unit};

/// Convenience import for sketches: `use diogenes::prelude::*;`
pub mod prelude {
    pub use crate::color::StrokeCap;
    pub use crate::dither::DitherAlgorithm;
    pub use crate::math::{cos, map, sin, tan};
    pub use crate::random::{random_max, random_range, random_unit};
    pub use crate::{Context, Sketch, GRAY_LEVELS, MAX_SIZE};
}

/// Derive a snake_case sketch name from the type name — for examples this is
/// the binary/module name (e.g. `random_lines::RandomLines` -> `random_lines`).
/// Used to name exported GIFs (`<name>-1.gif`, `<name>-2.gif`, ...).
pub(crate) fn sketch_name<S: 'static>() -> String {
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

    let mut ctx = Context::new(MAX_SIZE, MAX_SIZE);
    ctx.sketch_name = sketch_name::<S>();
    sketch.setup(&mut ctx);
    // apply a size requested in setup (already clamped by `size()`)
    if let Some((w, h)) = ctx.take_pending_size() {
        ctx.set_canvas(w, h);
    }
    // if the sketch did not start a recording in setup, use the defaults
    if !ctx.is_recording_gif() {
        ctx.save_gif_to(default_path, default_fps, default_frames)
            .map_err(|e| e.to_string())?;
    }

    // rendering/export always happens at the canvas size (max MAX_SIZE),
    // never at the zoomed view size
    let (cw, ch) = ctx.canvas;
    let renderer = renderer::Renderer::new(&device, wgpu::TextureFormat::Rgba8Unorm);
    loop {
        // one frame: count up, let the sketch record geometry, render offscreen,
        // encode into the GIF; stop when the recording is finished
        ctx.frame_count += 1;
        sketch.draw(&mut ctx);
        let (clear, fills, strokes) = ctx.take_commands();
        let mut rgba = renderer::render_to_rgba(&device, &queue, &renderer, (cw, ch), clear, &fills, &strokes)?;
        // post-process dithering (if enabled) before the frame is recorded
        if let Some((algo, colors)) = ctx.dither {
            dither::apply(&mut rgba, cw, ch, algo, colors);
        }
        let path = ctx.gif_path().unwrap_or_default();
        if ctx.record_gif_frame(cw, ch, &rgba) {
            println!("GIF saved: {path} ({cw}x{ch}, {} frames)", ctx.frame_count);
            return Ok(());
        }
        if ctx.should_exit {
            break;
        }
    }
    // early exit via ctx.exit(): finalize a still-running recording (the
    // encoder is dropped with the context and writes the GIF trailer)
    if ctx.is_recording_gif() {
        let path = ctx.gif_path().unwrap_or_default();
        println!("GIF saved (exit after {} frames): {path}", ctx.frame_count);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TinySketch;

    impl Sketch for TinySketch {
        fn setup(&mut self, ctx: &mut Context) {
            ctx.size(64, 32); // clamped fine, under MAX_SIZE
        }
        fn draw(&mut self, ctx: &mut Context) {
            ctx.background(12);
            ctx.no_stroke();
            ctx.fill(100);
            ctx.rect(10.0, 10.0, 20.0, 10.0);
        }
    }

    #[test]
    fn headless_run_records_gif() {
        let dir = std::env::temp_dir().join(format!("diogenes-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.gif");
        // no save_gif in setup -> run_headless defaults are used
        run_headless(TinySketch, path.to_str().unwrap(), 10, 3).expect("headless run failed");
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(&bytes[0..6], b"GIF89a"); // GIF magic
        assert!(bytes.len() > 100);
        std::fs::remove_dir_all(&dir).ok();
    }
}

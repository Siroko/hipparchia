//! TRCC core — creative coding framework in Rust with WebGPU rendering.
//!
//! TRCC renders **GIFs only** (headless, no window). The canvas is at most
//! [`MAX_SIZE`] x [`MAX_SIZE`] pixels and everything is drawn in **128 gray
//! levels** (0 = black, 127 = white) — no color.
//!
//! A sketch implements [`Sketch`] (`setup` + `draw`) and is started with
//! [`run`], which records the animation as `sketch.gif`:
//!
//! ```no_run
//! use trcc::{Context, Sketch};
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
//!     trcc::run(Rectangle);
//! }
//! ```
//!
//! The `Context` API is split by category into private modules: `color`
//! (gray levels, fill/stroke state), `shapes` (line/rect/ellipse), `transform`
//! (matrix stack), `gif` (GIF recording), `context` (canvas state). Math
//! helpers (`sin`/`cos`/`tan`/`map`) live in `math` and are re-exported here
//! and in [`prelude`].

mod color;
mod context;
mod gif;
mod math;
mod renderer;
mod shapes;
mod transform;

pub use context::Context;
pub use math::{cos, map, sin, tan};

/// Convenience import for sketches: `use trcc::prelude::*;`
pub mod prelude {
    pub use crate::math::{cos, map, sin, tan};
    pub use crate::{Context, Sketch, GRAY_LEVELS, MAX_SIZE};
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

/// Run the sketch headless and record it as `sketch.gif` (30 fps, 120 frames
/// unless the sketch calls [`Context::save_gif`] in `setup`).
pub fn run<S: Sketch + 'static>(sketch: S) {
    run_with(sketch, "sketch.gif", 30, 120).expect("trcc::run failed");
}

/// Run the sketch headless and record it as an animated GIF. If the sketch
/// calls [`Context::save_gif_to`] in `setup`, that configuration wins over
/// the `default_*` arguments.
pub fn run_with<S: Sketch + 'static>(
    mut sketch: S,
    default_path: &str,
    default_fps: u16,
    default_frames: u64,
) -> Result<(), String> {
    let (device, queue) = renderer::create_device()?;

    let mut ctx = Context::new(MAX_SIZE, MAX_SIZE);
    sketch.setup(&mut ctx);
    // apply a size requested in setup (already clamped by `size()`)
    if let Some((w, h)) = ctx.take_pending_size() {
        ctx.width = w.min(MAX_SIZE);
        ctx.height = h.min(MAX_SIZE);
    }
    // if the sketch did not start a recording in setup, use the defaults
    if !ctx.is_recording_gif() {
        ctx.save_gif_to(default_path, default_fps, default_frames)
            .map_err(|e| e.to_string())?;
    }

    let renderer = renderer::Renderer::new(&device, wgpu::TextureFormat::Rgba8Unorm);
    loop {
        // one frame: count up, let the sketch record geometry, render offscreen,
        // encode into the GIF; stop when the recording is finished
        ctx.frame_count += 1;
        sketch.draw(&mut ctx);
        let (clear, fills, strokes) = ctx.take_commands();
        let rgba = renderer::render_to_rgba(
            &device,
            &queue,
            &renderer,
            (ctx.width, ctx.height),
            clear,
            &fills,
            &strokes,
        )?;
        let path = ctx.gif_path().unwrap_or_default();
        if ctx.record_gif_frame(ctx.width, ctx.height, &rgba) {
            println!(
                "GIF saved: {path} ({}x{}, {} frames)",
                ctx.width, ctx.height, ctx.frame_count
            );
            return Ok(());
        }
    }
}

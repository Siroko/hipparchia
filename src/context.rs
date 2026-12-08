//! Core of the drawing [`Context`]: canvas state, frame counter, recorded
//! geometry and the transform stack. The API itself is split by category:
//! `crate::color` (gray levels/fill-stroke state), `crate::shapes` (geometry),
//! `crate::transform` (matrix stack), `crate::gif` (GIF recording).
//!
//! Two sizes matter: the **canvas** (`width`/`height`, at most [`MAX_SIZE`]) is
//! the sketch coordinate space and the GIF export size; [`Context::zoom`]
//! only scales the preview **window** (`window_size`), never the canvas/GIF.

use crate::dither::DitherAlgorithm;
use crate::gif::GifRecording;
use crate::modes::{EllipseMode, RectMode};
use crate::renderer;
use crate::transform::{Mat3, IDENTITY};
use crate::MAX_SIZE;

/// Per-frame drawing context handed to [`Sketch::setup`](crate::Sketch::setup)
/// and [`Sketch::draw`](crate::Sketch::draw): canvas size, frame counter,
/// gray fill/stroke state and the 2D drawing API.
pub struct Context {
    /// Canvas width in pixels (at most [`MAX_SIZE`]); also the GIF width.
    pub width: u32,
    /// Canvas height in pixels (at most [`MAX_SIZE`]); also the GIF height.
    pub height: u32,
    /// Number of the current frame, starts at 1 and counts up every frame.
    pub frame_count: u64,
    /// Mouse cursor X in canvas coordinates (0..=width), updated from window
    /// cursor movement. Starts at 0.0; in headless runs (no window) it stays 0.0.
    pub mouse_x: f32,
    /// Mouse cursor Y in canvas coordinates (0..=height), updated from window
    /// cursor movement. Starts at 0.0; in headless runs (no window) it stays 0.0.
    pub mouse_y: f32,
    /// Whether a mouse button is currently pressed in the window. Starts at
    /// `false`; in headless runs (no window) it stays `false`.
    pub mouse_pressed: bool,

    /// Current fill color (linear RGBA, achromatic — see `color`).
    pub(crate) fill: [f32; 4],
    /// Current stroke color (linear RGBA, achromatic).
    pub(crate) stroke: [f32; 4],
    /// Current stroke width in virtual (zoomed) pixels (default 1.0).
    pub(crate) stroke_weight: f32,
    /// Whether shapes are filled (`fill` sets this, `no_fill` clears it).
    pub(crate) do_fill: bool,
    /// Whether shapes are stroked (`stroke` sets this, `no_stroke` clears it).
    pub(crate) do_stroke: bool,
    /// Spot color locked by the first `highlight` call (None = not chosen yet).
    pub(crate) highlight_color: Option<crate::color::HighlightColor>,
    /// Whether the "spot color already locked" warning was already printed.
    pub(crate) highlight_color_warned: bool,
    /// How rect()/square() interpret their arguments (set by `rect_mode`).
    pub(crate) rect_mode: RectMode,
    /// How ellipse()/circle() interpret their arguments (set by `ellipse_mode`).
    pub(crate) ellipse_mode: EllipseMode,
    /// Export size requested via `size()`, applied by the runner.
    pub(crate) pending_size: Option<(u32, u32)>,

    /// Clear color for the next frame (`background` sets this).
    pub(crate) clear: wgpu::Color,
    /// Filled triangles recorded for the current frame.
    pub(crate) fills: Vec<renderer::Vertex>,
    /// Stroke quads (as triangles) recorded for the current frame.
    pub(crate) strokes: Vec<renderer::Vertex>,
    /// Active GIF recording, if any (see `gif`).
    pub(crate) gif: Option<GifRecording>,
    /// Transform stack; the bottom entry is the zoom base matrix (see `transform`).
    pub(crate) matrices: Vec<Mat3>,
    /// Canvas size in pixels (at most [`MAX_SIZE`]); identical to
    /// `width`/`height` and the GIF size.
    pub(crate) canvas: (u32, u32),
    /// Window zoom factor (1.0 = window shows the canvas 1:1).
    pub(crate) zoom_factor: f32,
    /// Sketch name (derived from the type name); used to name exported GIFs.
    pub(crate) sketch_name: String,
    /// Set by `exit()`: the runner stops after the current frame.
    pub(crate) should_exit: bool,
    /// Sketch length in frames, set by `dur()`: the runner stops
    /// automatically once `frame_count` reaches it.
    pub(crate) duration: Option<u64>,
    /// Active dithering (algorithm + color count 2..=16), set by `dither()`.
    pub(crate) dither: Option<(DitherAlgorithm, u8)>,
    /// Set by the window runner when "s" is pressed: record the next frame
    /// into an active [`crate::gif::GifMode::OnKey`] GIF recording.
    pub(crate) gif_frame_requested: bool,
    /// Image draws recorded this frame (`image`/`image_size`), path unresolved.
    pub(crate) image_draws: Vec<crate::image::ImageDraw>,
    /// Loaded image textures, indexed via `image_paths`.
    pub(crate) images: Vec<crate::image::Image>,
    /// path -> index into `images`.
    pub(crate) image_paths: std::collections::HashMap<String, usize>,
    /// path -> decoded pixel dimensions (None if unreadable), cached.
    pub(crate) image_dims: std::collections::HashMap<String, Option<(u32, u32)>>,
    /// GPU device/queue, set by the runner once available (for texture upload).
    pub(crate) gpu: Option<(wgpu::Device, wgpu::Queue)>,
}

impl Context {
    /// New context with defaults: white fill, black 1 px stroke, white
    /// background, no zoom. Size is clamped to [`MAX_SIZE`].
    pub(crate) fn new(width: u32, height: u32) -> Self {
        let canvas = (width.min(MAX_SIZE), height.min(MAX_SIZE));
        Context {
            width: canvas.0,
            height: canvas.1,
            frame_count: 0,
            mouse_x: 0.0,
            mouse_y: 0.0,
            mouse_pressed: false,
            fill: crate::color::gray_color(crate::GRAY_LEVELS - 1),
            stroke: crate::color::gray_color(0),
            stroke_weight: 1.0,
            do_fill: true,
            do_stroke: true,
            highlight_color: None,
            highlight_color_warned: false,
            rect_mode: RectMode::Corner, // Processing default
            ellipse_mode: EllipseMode::Center, // Processing default
            pending_size: None,
            clear: wgpu::Color::WHITE,
            fills: Vec::new(),
            strokes: Vec::new(),
            gif: None,
            matrices: vec![IDENTITY],
            canvas,
            zoom_factor: 1.0,
            sketch_name: "sketch".to_string(),
            should_exit: false,
            duration: None,
            dither: None,
            gif_frame_requested: false,
            image_draws: Vec::new(),
            images: Vec::new(),
            image_paths: std::collections::HashMap::new(),
            image_dims: std::collections::HashMap::new(),
            gpu: None,
        }
    }

    /// Stop the sketch after the current frame: the window closes (or the
    /// headless loop ends) and a running GIF recording is finalized.
    pub fn exit(&mut self) {
        self.should_exit = true;
    }

    /// Print a message to stdout, like Processing's `println`. Called from
    /// `draw` it prints once per frame — call it in `setup` or guard it with
    /// `frame_count`.
    pub fn println(&mut self, msg: impl std::fmt::Display) {
        println!("{msg}");
    }

    /// Set the sketch length in frames. Once `frame_count` reaches `frames`,
    /// the runner stops automatically after that frame — as if `exit()` had
    /// been called in `draw`. Call in `setup`.
    pub fn dur(&mut self, frames: u64) {
        self.duration = Some(frames);
    }

    /// Called by the runners after each frame count increment: if `dur()` was
    /// set and the length is reached, stop after the current frame.
    pub(crate) fn check_duration(&mut self) {
        if let Some(n) = self.duration {
            if self.frame_count >= n {
                self.should_exit = true;
            }
        }
    }

    /// Set the export canvas size. Values are clamped to [`MAX_SIZE`] x
    /// [`MAX_SIZE`] — the GIF is never larger than that. Call in `setup`.
    pub fn size(&mut self, w: u32, h: u32) {
        self.pending_size = Some((w.min(MAX_SIZE), h.min(MAX_SIZE)));
    }

    /// Zoom the preview **window** by `factor` (call in `setup`). The window
    /// is shown at `canvas * factor` pixels (pixelated upscale), while the
    /// canvas — and therefore the exported GIF — stays at its size (at most
    /// [`MAX_SIZE`]). Example: `size(128, 128)` + `zoom(4.0)` shows a 512x512
    /// window; the GIF remains 128x128.
    pub fn zoom(&mut self, factor: f32) {
        self.zoom_factor = factor.clamp(0.25, 64.0);
    }

    /// Window size in physical pixels: canvas scaled by the zoom factor.
    pub(crate) fn window_size(&self) -> (u32, u32) {
        (
            (self.canvas.0 as f32 * self.zoom_factor).round() as u32,
            (self.canvas.1 as f32 * self.zoom_factor).round() as u32,
        )
    }

    /// Apply a size requested via `size()` (called by the runner after `setup`).
    pub(crate) fn set_canvas(&mut self, w: u32, h: u32) {
        self.canvas = (w.min(MAX_SIZE), h.min(MAX_SIZE));
        self.width = self.canvas.0;
        self.height = self.canvas.1;
        self.matrices = vec![IDENTITY];
    }

    /// Take the size requested via `size()`, if any.
    pub(crate) fn take_pending_size(&mut self) -> Option<(u32, u32)> {
        self.pending_size.take()
    }

    /// Store a physical window cursor position as canvas coordinates in
    /// `mouse_x`/`mouse_y` (called by the window runner on cursor movement).
    /// `win_w`/`win_h` is the window's inner size in physical pixels; scaling
    /// by the actual window size (not the zoom factor) keeps the mapping
    /// correct on HiDPI displays.
    pub(crate) fn set_mouse_physical(&mut self, px: f64, py: f64, win_w: u32, win_h: u32) {
        let sx = win_w as f64 / self.canvas.0.max(1) as f64;
        let sy = win_h as f64 / self.canvas.1.max(1) as f64;
        self.mouse_x = (px / sx) as f32;
        self.mouse_y = (py / sy) as f32;
    }

    /// Hand the recorded geometry to the renderer and reset for the next frame.
    /// Image draws are resolved to loaded textures here (lazy upload, needs the
    /// GPU device set by the runner).
    pub(crate) fn take_commands(
        &mut self,
    ) -> (
        wgpu::Color,
        Vec<renderer::Vertex>,
        Vec<renderer::Vertex>,
        Vec<crate::image::ResolvedImageDraw>,
    ) {
        let clear = self.clear;
        self.clear = wgpu::Color::WHITE;
        let draws = self.resolve_image_draws();
        (
            clear,
            std::mem::take(&mut self.fills),
            std::mem::take(&mut self.strokes),
            draws,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canvas_is_clamped_to_max_size() {
        let mut h = Context::new(800, 600);
        assert_eq!(h.canvas, (MAX_SIZE, MAX_SIZE));
        h.size(640, 360);
        assert_eq!(h.take_pending_size(), Some((MAX_SIZE, MAX_SIZE)));
        h.size(64, 100);
        assert_eq!(h.take_pending_size(), Some((64, 100)));
    }

    #[test]
    fn zoom_scales_window_only() {
        let mut h = Context::new(128, 128);
        h.zoom(2.0);
        // canvas/coordinates unchanged ...
        assert_eq!((h.width, h.height), (128, 128));
        assert_eq!(h.canvas, (128, 128));
        assert_eq!(h.transform_point(64.0, 64.0), (64.0, 64.0));
        // ... only the window grows
        assert_eq!(h.window_size(), (256, 256));
    }

    #[test]
    fn mouse_maps_window_to_canvas_coords() {
        let mut h = Context::new(128, 128);
        // defaults: no cursor movement yet, no button pressed (headless case too)
        assert_eq!((h.mouse_x, h.mouse_y), (0.0, 0.0));
        assert!(!h.mouse_pressed);
        h.set_canvas(64, 32);
        // window = canvas * zoom(2): 128x64 physical at scale 1.0
        h.set_mouse_physical(64.0, 16.0, 128, 64);
        assert_eq!((h.mouse_x, h.mouse_y), (32.0, 8.0));
        // HiDPI: same canvas, double-resolution window 256x128
        h.set_mouse_physical(128.0, 32.0, 256, 128);
        assert_eq!((h.mouse_x, h.mouse_y), (32.0, 8.0));
        // window corner maps to the canvas corner
        h.set_mouse_physical(256.0, 128.0, 256, 128);
        assert_eq!((h.mouse_x, h.mouse_y), (64.0, 32.0));
    }

    #[test]
    fn zoom_applies_after_size() {
        let mut h = Context::new(128, 128);
        h.size(64, 64);
        let (cw, ch) = h.take_pending_size().unwrap();
        h.set_canvas(cw, ch);
        h.zoom(4.0);
        assert_eq!(h.canvas, (64, 64));
        assert_eq!((h.width, h.height), (64, 64)); // sketch coords = canvas
        assert_eq!(h.window_size(), (256, 256)); // window = canvas * zoom
    }
}

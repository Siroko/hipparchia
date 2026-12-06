//! Core of the drawing [`Context`]: canvas state, frame counter, recorded
//! geometry and the transform stack. The API itself is split by category:
//! `crate::color` (gray levels/fill-stroke state), `crate::shapes` (geometry),
//! `crate::transform` (matrix stack), `crate::gif` (GIF recording).

use crate::gif::GifRecording;
use crate::renderer;
use crate::transform::{Mat3, IDENTITY};
use crate::MAX_SIZE;

/// Per-frame drawing context handed to [`Sketch::setup`](crate::Sketch::setup)
/// and [`Sketch::draw`](crate::Sketch::draw): canvas size, frame counter,
/// gray fill/stroke state and the 2D drawing API.
pub struct Context {
    /// Current canvas width in pixels (at most [`MAX_SIZE`]).
    pub width: u32,
    /// Current canvas height in pixels (at most [`MAX_SIZE`]).
    pub height: u32,
    /// Number of the current frame, starts at 1 and counts up every frame.
    pub frame_count: u64,

    /// Current fill color (linear RGBA, achromatic — see `drawing`).
    pub(crate) fill: [f32; 4],
    /// Current stroke color (linear RGBA, achromatic).
    pub(crate) stroke: [f32; 4],
    /// Current stroke width in canvas pixels (default 1.0).
    pub(crate) stroke_weight: f32,
    /// Whether shapes are filled (`fill` sets this, `no_fill` clears it).
    pub(crate) do_fill: bool,
    /// Whether shapes are stroked (`stroke` sets this, `no_stroke` clears it).
    pub(crate) do_stroke: bool,
    /// Canvas size requested via `size()`, applied by the runner.
    pub(crate) pending_size: Option<(u32, u32)>,

    /// Clear color for the next frame (`background` sets this).
    pub(crate) clear: wgpu::Color,
    /// Filled triangles recorded for the current frame.
    pub(crate) fills: Vec<renderer::Vertex>,
    /// Stroke quads (as triangles) recorded for the current frame.
    pub(crate) strokes: Vec<renderer::Vertex>,
    /// Active GIF recording, if any (see `gif`).
    pub(crate) gif: Option<GifRecording>,
    /// Transform stack; the bottom entry is the identity matrix (see `transform`).
    pub(crate) matrices: Vec<Mat3>,
}

impl Context {
    /// New context with defaults: white fill, black 1 px stroke, white
    /// background, identity transform. Size is clamped to [`MAX_SIZE`].
    pub(crate) fn new(width: u32, height: u32) -> Self {
        Context {
            width: width.min(MAX_SIZE),
            height: height.min(MAX_SIZE),
            frame_count: 0,
            fill: crate::color::gray_color(crate::GRAY_LEVELS - 1),
            stroke: crate::color::gray_color(0),
            stroke_weight: 1.0,
            do_fill: true,
            do_stroke: true,
            pending_size: None,
            clear: wgpu::Color::WHITE,
            fills: Vec::new(),
            strokes: Vec::new(),
            gif: None,
            matrices: vec![IDENTITY],
        }
    }

    /// Set the canvas size. Values are clamped to [`MAX_SIZE`] x [`MAX_SIZE`].
    pub fn size(&mut self, w: u32, h: u32) {
        self.pending_size = Some((w.min(MAX_SIZE), h.min(MAX_SIZE)));
    }

    /// Take the size requested via `size()`, if any.
    pub(crate) fn take_pending_size(&mut self) -> Option<(u32, u32)> {
        self.pending_size.take()
    }

    /// Hand the recorded geometry to the renderer and reset for the next frame.
    pub(crate) fn take_commands(&mut self) -> (wgpu::Color, Vec<renderer::Vertex>, Vec<renderer::Vertex>) {
        let clear = self.clear;
        self.clear = wgpu::Color::WHITE;
        (clear, std::mem::take(&mut self.fills), std::mem::take(&mut self.strokes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canvas_is_clamped_to_max_size() {
        let mut ctx = Context::new(800, 600);
        assert_eq!((ctx.width, ctx.height), (MAX_SIZE, MAX_SIZE));
        ctx.size(640, 360);
        assert_eq!(ctx.take_pending_size(), Some((MAX_SIZE, MAX_SIZE)));
        ctx.size(64, 100);
        assert_eq!(ctx.take_pending_size(), Some((64, 100)));
    }
}

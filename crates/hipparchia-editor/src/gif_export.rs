use crate::runner::SketchRunner;
use eframe::egui::{
    self, Color32, ColorImage, RichText, Stroke, TextureHandle, TextureOptions, Vec2,
};
use image::codecs::gif::GifDecoder;
use image::AnimationDecoder;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Hipparchia's 128 KB GIF file-size budget (131,072 bytes).
pub const GIF_BUDGET_BYTES: usize = 128 * 1024;

/// Default fallback FPS when a sketch does not call `save_gif` / `save_gif_to`.
pub const DEFAULT_EXPORT_FPS: u16 = 15;

/// Default fallback frame count when a sketch sets neither `save_gif` nor `dur`.
pub const DEFAULT_EXPORT_FRAMES: u64 = 60;

/// Single decoded RGBA frame from an exported GIF.
#[derive(Debug, Clone)]
pub struct DecodedGifFrame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub delay: Duration,
}

/// Decoded exported GIF ready for animated preview and budget inspection.
pub struct ExportedGifPreview {
    pub path: PathBuf,
    pub file_size: usize,
    pub width: u32,
    pub height: u32,
    pub fps: u16,
    pub frames: Vec<DecodedGifFrame>,
    pub current_frame: usize,
    pub last_advance: Instant,
    pub playing: bool,
    pub texture: Option<TextureHandle>,
}

/// Background export completion message.
pub enum GifExportEvent {
    Succeeded(Box<ExportedGifPreview>),
    Failed(String),
}

/// Returns `true` when `file_size` is within Hipparchia's 128 KB budget.
pub fn is_within_budget(file_size: usize) -> bool {
    file_size <= GIF_BUDGET_BYTES
}

/// Formats a byte count in kilobytes (KiB) with one decimal place.
pub fn format_kb(bytes: usize) -> String {
    format!("{:.1} KB", bytes as f64 / 1024.0)
}

/// Runs `SketchRunner::export_gif` on a fresh runner instance (unaffected by
/// preview loop state), reads the written GIF back from disk, and decodes its
/// frames for preview.
pub fn export_gif_to_file(
    wasm_bytes: &[u8],
    assets_dir: &Path,
    output_path: &Path,
    fps: u16,
    frames: u64,
) -> Result<ExportedGifPreview, String> {
    let fps = fps.max(1);
    let frames = frames.max(1);

    let mut runner = SketchRunner::new(wasm_bytes, assets_dir).map_err(|e| e.to_string())?;
    runner
        .export_gif(output_path, fps, frames)
        .map_err(|e| e.to_string())?;

    let bytes = fs::read(output_path)
        .map_err(|e| format!("Failed to read exported GIF {}: {e}", output_path.display()))?;
    let file_size = bytes.len();
    let (width, height, decoded_frames) = decode_gif_bytes(&bytes)?;

    Ok(ExportedGifPreview {
        path: output_path.to_path_buf(),
        file_size,
        width,
        height,
        fps,
        frames: decoded_frames,
        current_frame: 0,
        last_advance: Instant::now(),
        playing: true,
        texture: None,
    })
}

/// Decodes all animation frames and delays from raw GIF file bytes.
pub fn decode_gif_bytes(bytes: &[u8]) -> Result<(u32, u32, Vec<DecodedGifFrame>), String> {
    let decoder = GifDecoder::new(Cursor::new(bytes))
        .map_err(|e| format!("Failed to decode exported GIF: {e}"))?;
    let raw_frames = decoder
        .into_frames()
        .collect_frames()
        .map_err(|e| format!("Failed to decode GIF frames: {e}"))?;

    if raw_frames.is_empty() {
        return Err("Exported GIF contains 0 frames".to_string());
    }

    let mut width = 0u32;
    let mut height = 0u32;
    let mut frames = Vec::with_capacity(raw_frames.len());
    for frame in raw_frames {
        let (numer, denom) = frame.delay().numer_denom_ms();
        let delay_ms = if denom == 0 {
            66
        } else {
            (u64::from(numer) / u64::from(denom)).max(10)
        };
        let buf = frame.into_buffer();
        width = buf.width();
        height = buf.height();
        frames.push(DecodedGifFrame {
            width,
            height,
            rgba: buf.into_raw(),
            delay: Duration::from_millis(delay_ms),
        });
    }

    Ok((width, height, frames))
}

impl ExportedGifPreview {
    fn tick(&mut self, ctx: &egui::Context) {
        if self.frames.is_empty() {
            return;
        }
        if self.texture.is_none() {
            self.upload_current_frame(ctx);
        }
        if !self.playing || self.frames.len() <= 1 {
            return;
        }
        let delay = self.frames[self.current_frame].delay;
        let elapsed = self.last_advance.elapsed();
        if elapsed >= delay {
            self.current_frame = (self.current_frame + 1) % self.frames.len();
            self.last_advance = Instant::now();
            self.upload_current_frame(ctx);
        }
        let remaining = self.frames[self.current_frame]
            .delay
            .saturating_sub(self.last_advance.elapsed());
        ctx.request_repaint_after(remaining.max(Duration::from_millis(10)));
    }

    fn upload_current_frame(&mut self, ctx: &egui::Context) {
        let Some(frame) = self.frames.get(self.current_frame) else {
            return;
        };
        let image = ColorImage::from_rgba_unmultiplied(
            [frame.width as usize, frame.height as usize],
            &frame.rgba,
        );
        match &mut self.texture {
            Some(tex) => tex.set(image, TextureOptions::NEAREST),
            None => {
                self.texture = Some(ctx.load_texture(
                    "hipparchia-gif-export-preview",
                    image,
                    TextureOptions::NEAREST,
                ));
            }
        }
    }
}

/// Renders the floating GIF export preview window showing the actual exported
/// animation and file size against the 128 KB Hipparchia budget.
pub fn show_gif_preview_window(
    ctx: &egui::Context,
    preview: &mut ExportedGifPreview,
    open: &mut bool,
) {
    if !*open {
        return;
    }
    preview.tick(ctx);

    let under_budget = is_within_budget(preview.file_size);
    let budget_color = if under_budget {
        Color32::from_rgb(80, 200, 120)
    } else {
        Color32::from_rgb(235, 85, 80)
    };
    let ratio = (preview.file_size as f32) / (GIF_BUDGET_BYTES as f32);
    let pct = ratio * 100.0;

    egui::Window::new("GIF Export Preview")
        .open(open)
        .collapsible(false)
        .resizable(true)
        .default_width(360.0)
        .default_pos(ctx.content_rect().center() - Vec2::new(180.0, 210.0))
        .show(ctx, |ui| {
            // File size vs 128 KB budget banner
            ui.horizontal(|ui| {
                ui.label(RichText::new("File size:").strong());
                let size_text = format!(
                    "{} / 128.0 KB ({:.0}%)",
                    format_kb(preview.file_size),
                    pct
                );
                ui.colored_label(budget_color, RichText::new(size_text).strong().monospace());
                if under_budget {
                    ui.colored_label(budget_color, RichText::new("Within budget").small());
                } else {
                    ui.colored_label(budget_color, RichText::new("OVER 128 KB BUDGET").strong().small());
                }
            });

            // Visual budget bar
            let bar = egui::ProgressBar::new(ratio.clamp(0.0, 1.0))
                .fill(budget_color)
                .desired_height(8.0);
            ui.add(bar);

            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "{}x{} · {} frames · {} fps · {} bytes",
                    preview.width,
                    preview.height,
                    preview.frames.len(),
                    preview.fps,
                    preview.file_size
                ))
                .monospace()
                .small()
                .weak(),
            );
            ui.label(
                RichText::new(preview.path.display().to_string())
                    .monospace()
                    .small()
                    .weak(),
            );

            ui.separator();

            // Animated GIF preview (nearest-neighbour zoomed to ~256px)
            ui.vertical_centered(|ui| {
                if let Some(tex) = &preview.texture {
                    let scale = if preview.width > 0 && preview.height > 0 {
                        (256.0 / preview.width.max(preview.height) as f32).clamp(1.0, 4.0)
                    } else {
                        2.0
                    };
                    let size = Vec2::new(preview.width as f32 * scale, preview.height as f32 * scale);
                    egui::Frame::NONE
                        .stroke(Stroke::new(1.0, Color32::from_gray(95)))
                        .show(ui, |ui| {
                            ui.add(egui::Image::new((tex.id(), size)));
                        });
                }
            });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let toggle_label = if preview.playing { "Pause" } else { "Play" };
                if ui.button(toggle_label).clicked() {
                    preview.playing = !preview.playing;
                    preview.last_advance = Instant::now();
                }
                if ui.button("Restart").clicked() {
                    preview.current_frame = 0;
                    preview.last_advance = Instant::now();
                    preview.upload_current_frame(ctx);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "Frame {} / {}",
                            preview.current_frame + 1,
                            preview.frames.len()
                        ))
                        .monospace()
                        .small(),
                    );
                });
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::{compile_sketch, CompilerConfig};
    use crate::library::find_bundled_example;
    use crate::toolchain::{ToolchainResolver, ToolchainStatus};

    #[test]
    fn budget_helpers_classify_128kb_boundary() {
        assert!(is_within_budget(0));
        assert!(is_within_budget(128 * 1024));
        assert!(!is_within_budget(128 * 1024 + 1));
        assert_eq!(format_kb(64 * 1024), "64.0 KB");
        assert_eq!(format_kb(128 * 1024), "128.0 KB");
    }

    #[test]
    fn export_gif_to_file_records_exact_frames_and_decodes_preview() {
        let toolchain = match ToolchainResolver::default().resolve() {
            ToolchainStatus::Ready(tc) => tc,
            other => panic!("expected wasm32 toolchain ready, got {other:?}"),
        };

        let temp = tempfile::tempdir().expect("tempdir");
        let ref_dur = find_bundled_example("ref_dur").expect("ref_dur example");
        let sketch_path = temp.path().join("ref_dur.rs");
        fs::write(&sketch_path, ref_dur.source).expect("write sketch");

        let config = CompilerConfig {
            cache_root: temp.path().join("cache"),
            ..CompilerConfig::default()
        };
        let compiled = compile_sketch(&toolchain, &config, &sketch_path).expect("compile ref_dur");

        let gif_path = temp.path().join("ref_dur.gif");
        // ref_dur calls dur(20) and save_gif(15, 100, EveryFrame) -> must stop at 20 frames.
        let preview =
            export_gif_to_file(&compiled.wasm_bytes, temp.path(), &gif_path, 15, 100)
                .expect("export gif");

        assert!(gif_path.is_file());
        assert_eq!(preview.width, 128);
        assert_eq!(preview.height, 128);
        assert_eq!(preview.frames.len(), 20);
        assert!(preview.file_size > 0);
        assert!(is_within_budget(preview.file_size));
    }
}

use crate::compiler::{BuildEvent, BuildWorker, CompilerConfig};
use crate::runner::{SketchError, SketchRunner};
use crate::starter::{ensure_default_sketch_file, DEFAULT_SKETCH_SOURCE};
use crate::toolchain::{ToolchainResolver, ToolchainStatus};
use crate::watcher::{SketchWatcher, WatchEvent};
use eframe::egui::{
    self, Color32, ColorImage, FontId, Key, KeyboardShortcut, Modifiers, RichText, ScrollArea,
    Stroke, TextEdit, TextureHandle, TextureOptions, Vec2,
};
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

const SAVE_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);
const OPEN_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);

#[derive(Debug, Clone, PartialEq, Eq)]
enum BuildUiState {
    Idle,
    Building { started_at: Instant },
    Ready { duration: Duration },
    Failed { summary: String, duration: Duration },
}

struct ActiveSketch {
    runner: SketchRunner,
    wasm_bytes: Vec<u8>,
    assets_dir: PathBuf,
    texture: Option<TextureHandle>,
    canvas_width: u32,
    canvas_height: u32,
}

impl ActiveSketch {
    fn from_wasm(wasm_bytes: Vec<u8>, assets_dir: PathBuf) -> Result<Self, SketchError> {
        let mut runner = SketchRunner::new(&wasm_bytes, &assets_dir)?;
        runner.setup()?;
        runner.step()?;
        let frame = runner.frame();
        let canvas_width = frame.width;
        let canvas_height = frame.height;
        Ok(Self {
            runner,
            wasm_bytes,
            assets_dir,
            texture: None,
            canvas_width,
            canvas_height,
        })
    }

    fn restart(&mut self) -> Result<(), SketchError> {
        let mut runner = SketchRunner::new(&self.wasm_bytes, &self.assets_dir)?;
        runner.setup()?;
        runner.step()?;
        let frame = runner.frame();
        self.canvas_width = frame.width;
        self.canvas_height = frame.height;
        self.runner = runner;
        Ok(())
    }

    fn sync_texture(&mut self, ctx: &egui::Context) {
        let frame = self.runner.frame();
        self.canvas_width = frame.width;
        self.canvas_height = frame.height;

        let expected_len = (frame.width as usize)
            .saturating_mul(frame.height as usize)
            .saturating_mul(4);
        if frame.width == 0 || frame.height == 0 || frame.rgba.len() != expected_len {
            return;
        }

        let image = ColorImage::from_rgba_unmultiplied(
            [frame.width as usize, frame.height as usize],
            frame.rgba,
        );
        match &mut self.texture {
            Some(tex) => tex.set(image, TextureOptions::NEAREST),
            None => {
                self.texture = Some(ctx.load_texture(
                    "hipparchia-live-canvas",
                    image,
                    TextureOptions::NEAREST,
                ));
            }
        }
    }
}

pub struct EditorApp {
    // Document state
    sketch_path: Option<PathBuf>,
    code: String,
    last_disk_contents: String,
    dirty: bool,
    pending_external_contents: Option<String>,
    io_error: Option<String>,

    // Toolchain & compiler
    toolchain_status: ToolchainStatus,
    compiler_config: CompilerConfig,
    build_worker: Option<BuildWorker>,
    build_tx: Sender<BuildEvent>,
    build_rx: Receiver<BuildEvent>,
    build_state: BuildUiState,
    compiler_output: String,
    latest_applied_build_id: u64,
    bottom_panel_open: bool,

    // File watcher
    watcher: Option<SketchWatcher>,
    watch_tx: Sender<WatchEvent>,
    watch_rx: Receiver<WatchEvent>,

    // Playback & host runner
    active_sketch: Option<ActiveSketch>,
    runtime_error: Option<String>,
    playing: bool,
    paused_at_duration: bool,
    last_step_tick: Option<Instant>,
    accumulator: Duration,
    frame_timestamps: VecDeque<Instant>,
}

impl EditorApp {
    pub fn new(cc: &eframe::CreationContext<'_>, initial_path: Option<PathBuf>) -> Self {
        let (build_tx, build_rx) = mpsc::channel();
        let (watch_tx, watch_rx) = mpsc::channel();

        let toolchain_status = ToolchainResolver::discover().resolve();
        let compiler_config = CompilerConfig::default();

        let build_worker = toolchain_status.toolchain().cloned().map(|tc| {
            let ctx_clone = cc.egui_ctx.clone();
            BuildWorker::spawn(tc, compiler_config.clone(), build_tx.clone(), move || {
                ctx_clone.request_repaint();
            })
        });

        let mut app = Self {
            sketch_path: None,
            code: DEFAULT_SKETCH_SOURCE.to_string(),
            last_disk_contents: DEFAULT_SKETCH_SOURCE.to_string(),
            dirty: false,
            pending_external_contents: None,
            io_error: None,
            toolchain_status,
            compiler_config,
            build_worker,
            build_tx,
            build_rx,
            build_state: BuildUiState::Idle,
            compiler_output: String::new(),
            latest_applied_build_id: 0,
            bottom_panel_open: true,
            watcher: None,
            watch_tx,
            watch_rx,
            active_sketch: None,
            runtime_error: None,
            playing: true,
            paused_at_duration: false,
            last_step_tick: None,
            accumulator: Duration::ZERO,
            frame_timestamps: VecDeque::new(),
        };

        let target_path = initial_path.or_else(|| ensure_default_sketch_file().ok());
        if let Some(path) = target_path {
            app.open_file(path, &cc.egui_ctx);
        }

        app
    }

    fn recheck_toolchain(&mut self, ctx: &egui::Context) {
        self.toolchain_status = ToolchainResolver::discover().resolve();
        self.build_worker = self.toolchain_status.toolchain().cloned().map(|tc| {
            let ctx_clone = ctx.clone();
            BuildWorker::spawn(
                tc,
                self.compiler_config.clone(),
                self.build_tx.clone(),
                move || {
                    ctx_clone.request_repaint();
                },
            )
        });
        if self.build_worker.is_some() {
            self.trigger_current_build();
        }
    }

    fn open_file(&mut self, path: PathBuf, ctx: &egui::Context) {
        match fs::read_to_string(&path) {
            Ok(contents) => {
                self.io_error = None;
                self.code = contents.clone();
                self.last_disk_contents = contents;
                self.dirty = false;
                self.pending_external_contents = None;
                self.sketch_path = Some(path.clone());
                self.install_watcher(path, ctx);
                self.trigger_current_build();
            }
            Err(e) => {
                self.io_error = Some(format!("Could not open {}: {e}", path.display()));
            }
        }
    }

    fn install_watcher(&mut self, path: PathBuf, ctx: &egui::Context) {
        let ctx_clone = ctx.clone();
        match SketchWatcher::start(path, self.watch_tx.clone(), move || {
            ctx_clone.request_repaint();
        }) {
            Ok(w) => self.watcher = Some(w),
            Err(e) => {
                self.watcher = None;
                self.io_error = Some(format!("File watcher unavailable: {e}"));
            }
        }
    }

    fn save_current_file(&mut self, ctx: &egui::Context) {
        let path = match &self.sketch_path {
            Some(p) => p.clone(),
            None => match rfd::FileDialog::new()
                .add_filter("Rust sketch", &["rs"])
                .set_file_name("sketch.rs")
                .save_file()
            {
                Some(p) => {
                    self.sketch_path = Some(p.clone());
                    self.install_watcher(p.clone(), ctx);
                    p
                }
                None => return,
            },
        };

        match fs::write(&path, &self.code) {
            Ok(()) => {
                self.io_error = None;
                self.last_disk_contents = self.code.clone();
                self.dirty = false;
                self.pending_external_contents = None;
                self.trigger_current_build();
            }
            Err(e) => {
                self.io_error = Some(format!("Failed to save {}: {e}", path.display()));
            }
        }
    }

    fn open_file_dialog(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Rust sketch", &["rs"])
            .pick_file()
        {
            self.open_file(path, ctx);
        }
    }

    fn new_sketch_dialog(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Rust sketch", &["rs"])
            .set_file_name("my_sketch.rs")
            .save_file()
        {
            if let Err(e) = fs::write(&path, DEFAULT_SKETCH_SOURCE) {
                self.io_error = Some(format!("Failed to create {}: {e}", path.display()));
                return;
            }
            self.open_file(path, ctx);
        }
    }

    fn trigger_current_build(&mut self) {
        let Some(path) = self.sketch_path.clone() else {
            return;
        };
        let Some(worker) = &self.build_worker else {
            return;
        };
        let assets_dir = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();
        worker.trigger_build(path, assets_dir);
    }

    fn poll_watch_events(&mut self) {
        while let Ok(ev) = self.watch_rx.try_recv() {
            if self.sketch_path.as_deref() != Some(ev.path.as_path()) {
                continue;
            }
            if ev.contents == self.last_disk_contents {
                // Self-write or no-op modification; ignore.
                continue;
            }

            if !self.dirty {
                self.code = ev.contents.clone();
                self.last_disk_contents = ev.contents;
                self.pending_external_contents = None;
                self.trigger_current_build();
            } else {
                // Preserve unsaved editor edits, offer one-click reload, and
                // still compile the saved disk file so external-editor flows stay live.
                self.pending_external_contents = Some(ev.contents);
                self.trigger_current_build();
            }
        }
    }

    fn poll_build_events(&mut self, ctx: &egui::Context) {
        while let Ok(ev) = self.build_rx.try_recv() {
            match ev {
                BuildEvent::Started { .. } => {
                    self.build_state = BuildUiState::Building {
                        started_at: Instant::now(),
                    };
                }
                BuildEvent::Succeeded {
                    request_id,
                    assets_dir,
                    wasm_bytes,
                    output,
                    duration,
                    ..
                } => {
                    if request_id < self.latest_applied_build_id {
                        continue;
                    }
                    self.latest_applied_build_id = request_id;
                    self.compiler_output = output;
                    self.build_state = BuildUiState::Ready { duration };

                    match ActiveSketch::from_wasm(wasm_bytes, assets_dir) {
                        Ok(mut sketch) => {
                            sketch.sync_texture(ctx);
                            let finished_on_first = sketch.runner.should_exit();
                            self.active_sketch = Some(sketch);
                            self.runtime_error = None;
                            if self.paused_at_duration {
                                self.playing = true;
                                self.paused_at_duration = false;
                            }
                            if finished_on_first {
                                self.playing = false;
                                self.paused_at_duration = true;
                            }
                            self.accumulator = Duration::ZERO;
                            self.last_step_tick = Some(Instant::now());
                            self.frame_timestamps.clear();
                        }
                        Err(err) => {
                            // Keep previous good sketch intact if instantiation/setup fails,
                            // and surface the runtime error in the console.
                            self.runtime_error = Some(err.to_string());
                            self.bottom_panel_open = true;
                        }
                    }
                }
                BuildEvent::Failed {
                    request_id,
                    summary,
                    output,
                    duration,
                    ..
                } => {
                    if request_id < self.latest_applied_build_id {
                        continue;
                    }
                    self.compiler_output = output;
                    self.build_state = BuildUiState::Failed { summary, duration };
                    self.bottom_panel_open = true;
                    // Intentionally keep `self.active_sketch` running uninterrupted.
                }
            }
        }
    }

    fn tick_playback(&mut self, ctx: &egui::Context) {
        if !self.playing || self.runtime_error.is_some() {
            self.last_step_tick = None;
            return;
        }

        let Some(sketch) = self.active_sketch.as_mut() else {
            return;
        };

        let target_fps = sketch.runner.target_fps().max(1);
        let frame_interval = Duration::from_secs_f64(1.0 / f64::from(target_fps));
        let now = Instant::now();

        let dt = match self.last_step_tick {
            Some(prev) => now.saturating_duration_since(prev).min(frame_interval * 4),
            None => frame_interval,
        };
        self.last_step_tick = Some(now);
        self.accumulator += dt;

        if self.accumulator >= frame_interval {
            // Advance one frame per UI tick so a heavy sketch cannot starve input.
            self.accumulator = self.accumulator.saturating_sub(frame_interval);
            if self.accumulator > frame_interval {
                self.accumulator = Duration::ZERO;
            }
            if let Err(err) = sketch.runner.step() {
                self.runtime_error = Some(err.to_string());
                self.playing = false;
                self.bottom_panel_open = true;
            } else {
                sketch.sync_texture(ctx);
                let finished = sketch.runner.should_exit();
                self.record_frame_timestamp(now);
                if finished {
                    self.playing = false;
                    self.paused_at_duration = true;
                }
            }
        }

        let remaining = frame_interval.saturating_sub(self.accumulator);
        ctx.request_repaint_after(remaining.max(Duration::from_millis(1)));
    }

    fn step_once(&mut self, ctx: &egui::Context) {
        let Some(sketch) = self.active_sketch.as_mut() else {
            return;
        };
        match sketch.runner.step() {
            Ok(()) => {
                sketch.sync_texture(ctx);
                self.runtime_error = None;
                self.record_frame_timestamp(Instant::now());
            }
            Err(err) => {
                self.runtime_error = Some(err.to_string());
                self.playing = false;
                self.bottom_panel_open = true;
            }
        }
    }

    fn restart_sketch(&mut self, ctx: &egui::Context) {
        let Some(sketch) = self.active_sketch.as_mut() else {
            return;
        };
        match sketch.restart() {
            Ok(()) => {
                sketch.sync_texture(ctx);
                self.runtime_error = None;
                self.paused_at_duration = sketch.runner.should_exit();
                if self.paused_at_duration {
                    self.playing = false;
                }
                self.accumulator = Duration::ZERO;
                self.last_step_tick = Some(Instant::now());
                self.frame_timestamps.clear();
            }
            Err(err) => {
                self.runtime_error = Some(err.to_string());
                self.playing = false;
                self.bottom_panel_open = true;
            }
        }
    }

    fn record_frame_timestamp(&mut self, now: Instant) {
        self.frame_timestamps.push_back(now);
        let cutoff = now.checked_sub(Duration::from_secs(1)).unwrap_or(now);
        while self.frame_timestamps.front().is_some_and(|&ts| ts < cutoff) {
            self.frame_timestamps.pop_front();
        }
    }

    fn measured_fps(&self) -> f32 {
        let len = self.frame_timestamps.len();
        if len < 2 {
            return 0.0;
        }
        let oldest = self.frame_timestamps.front().unwrap();
        let newest = self.frame_timestamps.back().unwrap();
        let span = newest.saturating_duration_since(*oldest).as_secs_f32();
        if span <= f32::EPSILON {
            0.0
        } else {
            (len - 1) as f32 / span
        }
    }

    fn render_top_bar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::Panel::top("top_toolbar").show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Open...").clicked() {
                    self.open_file_dialog(&ctx);
                }
                if ui.button("New...").clicked() {
                    self.new_sketch_dialog(&ctx);
                }
                let save_label = if self.dirty { "Save *" } else { "Save" };
                if ui.button(save_label).clicked() {
                    self.save_current_file(&ctx);
                }

                ui.separator();

                let path_text = self
                    .sketch_path
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "Untitled".to_string());
                let full_path = self
                    .sketch_path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default();
                let label = if self.dirty {
                    format!("{path_text} *")
                } else {
                    path_text
                };
                ui.label(RichText::new(label).strong())
                    .on_hover_text(full_path);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let toggle_text = if self.bottom_panel_open {
                        "Hide Output"
                    } else {
                        "Show Output"
                    };
                    if ui.button(toggle_text).clicked() {
                        self.bottom_panel_open = !self.bottom_panel_open;
                    }

                    ui.separator();
                    self.render_status_badge(ui);
                });
            });
        });

        if let Some(help) = self.toolchain_status.help_message() {
            egui::Panel::top("toolchain_banner").show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(
                        Color32::from_rgb(235, 110, 90),
                        RichText::new(format!(
                            "Toolchain issue: {}",
                            self.toolchain_status.summary()
                        ))
                        .strong(),
                    );
                    if ui.button("Re-check toolchain").clicked() {
                        self.recheck_toolchain(&ctx);
                    }
                });
                ui.label(RichText::new(help).monospace().small());
            });
        }

        if let Some(err) = self.io_error.clone() {
            egui::Panel::top("io_error_banner").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(Color32::from_rgb(235, 110, 90), err);
                    if ui.small_button("Dismiss").clicked() {
                        self.io_error = None;
                    }
                });
            });
        }
    }

    fn render_status_badge(&self, ui: &mut egui::Ui) {
        if self.toolchain_status.toolchain().is_none() {
            ui.colored_label(Color32::from_rgb(235, 110, 90), "Toolchain missing");
            return;
        }
        if self.runtime_error.is_some() {
            ui.colored_label(Color32::from_rgb(235, 110, 90), "Runtime error");
            return;
        }
        match &self.build_state {
            BuildUiState::Idle => {
                ui.label("Idle");
            }
            BuildUiState::Building { started_at } => {
                let secs = started_at.elapsed().as_secs_f32();
                ui.spinner();
                ui.colored_label(
                    Color32::from_rgb(240, 190, 75),
                    format!("Building... ({secs:.1}s)"),
                );
            }
            BuildUiState::Ready { duration } => {
                ui.colored_label(
                    Color32::from_rgb(100, 210, 130),
                    format!("Ready ({:.2}s)", duration.as_secs_f32()),
                );
            }
            BuildUiState::Failed { duration, .. } => {
                ui.colored_label(
                    Color32::from_rgb(235, 110, 90),
                    format!(
                        "Build failed ({:.2}s) — previous sketch running",
                        duration.as_secs_f32()
                    ),
                );
            }
        }
    }

    fn render_bottom_panel(&mut self, ui: &mut egui::Ui) {
        if !self.bottom_panel_open {
            return;
        }

        egui::Panel::bottom("compiler_output_panel")
            .resizable(true)
            .default_size(170.0)
            .min_size(80.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Build & Runtime Output").strong());
                    ui.separator();
                    ui.label(
                        RichText::new(self.toolchain_status.summary())
                            .small()
                            .weak(),
                    );
                    if let BuildUiState::Failed { summary, .. } = &self.build_state {
                        ui.separator();
                        ui.colored_label(Color32::from_rgb(235, 110, 90), summary);
                    }
                });
                ui.separator();

                ScrollArea::both()
                    .auto_shrink([false, false])
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        if let Some(err) = &self.runtime_error {
                            ui.colored_label(
                                Color32::from_rgb(235, 110, 90),
                                RichText::new(format!("Runtime error:\n{err}")).monospace(),
                            );
                            ui.add_space(6.0);
                        }

                        let text = if self.compiler_output.is_empty() {
                            match &self.build_state {
                                BuildUiState::Building { .. } => {
                                    "Compiling sketch to wasm32-unknown-unknown..."
                                }
                                BuildUiState::Ready { .. } => "Build succeeded with no warnings.",
                                _ => "Save the sketch (Cmd/Ctrl+S) to compile.",
                            }
                        } else {
                            self.compiler_output.as_str()
                        };

                        let mut read_only = text;
                        ui.add(
                            TextEdit::multiline(&mut read_only)
                                .font(FontId::monospace(12.0))
                                .desired_width(f32::INFINITY)
                                .frame(egui::Frame::NONE),
                        );
                    });
            });
    }

    fn render_code_pane(&mut self, ui: &mut egui::Ui) {
        let viewport_width = ui.ctx().content_rect().width();
        let default_width = if viewport_width > 500.0 {
            viewport_width * 0.5
        } else {
            590.0
        };

        egui::Panel::left("code_editor_panel")
            .resizable(true)
            .default_size(default_width)
            .min_size(240.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Sketch Code").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let shortcut_hint = if cfg!(target_os = "macos") {
                            "Cmd+S to save & reload"
                        } else {
                            "Ctrl+S to save & reload"
                        };
                        ui.label(RichText::new(shortcut_hint).small().weak());
                    });
                });

                if let Some(external) = self.pending_external_contents.clone() {
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        ui.colored_label(
                            Color32::from_rgb(240, 190, 75),
                            "File changed on disk while you have unsaved edits.",
                        );
                        if ui.small_button("Reload from disk").clicked() {
                            self.code = external.clone();
                            self.last_disk_contents = external;
                            self.dirty = false;
                            self.pending_external_contents = None;
                        }
                        if ui.small_button("Keep mine").clicked() {
                            self.pending_external_contents = None;
                        }
                    });
                }

                ui.separator();

                ScrollArea::both()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let available_height = ui.available_height().max(200.0);
                        let response = ui.add_sized(
                            [ui.available_width(), available_height],
                            TextEdit::multiline(&mut self.code)
                                .code_editor()
                                .desired_width(f32::INFINITY)
                                .lock_focus(true),
                        );
                        if response.changed() {
                            self.dirty = self.code != self.last_disk_contents;
                        }
                    });
            });
    }

    fn render_preview_pane(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::CentralPanel::default().show(ui, |ui| {
            // Transport & status HUD
            ui.horizontal(|ui| {
                let has_sketch = self.active_sketch.is_some();

                let play_label = if self.playing { "Pause" } else { "Play" };
                if ui
                    .add_enabled(has_sketch, egui::Button::new(play_label))
                    .clicked()
                {
                    let finished = self
                        .active_sketch
                        .as_ref()
                        .is_some_and(|s| s.runner.should_exit());
                    if !self.playing && (self.runtime_error.is_some() || finished) {
                        self.restart_sketch(&ctx);
                        if self.runtime_error.is_none() && !self.paused_at_duration {
                            self.playing = true;
                        }
                    } else {
                        self.playing = !self.playing;
                        self.paused_at_duration = false;
                        if self.playing {
                            self.last_step_tick = Some(Instant::now());
                        }
                    }
                }

                if ui
                    .add_enabled(has_sketch, egui::Button::new("Restart"))
                    .clicked()
                {
                    self.restart_sketch(&ctx);
                }

                if ui
                    .add_enabled(has_sketch && !self.playing, egui::Button::new("Step"))
                    .clicked()
                {
                    self.step_once(&ctx);
                }

                ui.separator();

                if let Some(sketch) = &self.active_sketch {
                    let frame_count = sketch.runner.frame_count();
                    let target_fps = sketch.runner.target_fps();
                    let zoom = sketch.runner.zoom();
                    let actual_fps = if self.playing {
                        self.measured_fps()
                    } else {
                        0.0
                    };

                    let frame_text = match sketch.runner.duration() {
                        Some(dur) => format!("Frame: {frame_count} / {dur}"),
                        None => format!("Frame: {frame_count}"),
                    };
                    ui.label(RichText::new(frame_text).monospace());
                    ui.separator();
                    ui.label(
                        RichText::new(format!("{actual_fps:.1} / {target_fps} fps")).monospace(),
                    );
                    ui.separator();
                    ui.label(
                        RichText::new(format!(
                            "{}x{} @ {:.1}x",
                            sketch.canvas_width, sketch.canvas_height, zoom
                        ))
                        .monospace()
                        .weak(),
                    );
                } else {
                    ui.label(RichText::new("No sketch loaded").weak());
                }
            });

            ui.separator();

            // Live render canvas scaled with nearest-neighbour by zoom
            let available = ui.available_size();
            let mut mouse_update: Option<(f32, f32, bool)> = None;
            ui.allocate_ui_with_layout(
                available,
                egui::Layout::centered_and_justified(egui::Direction::TopDown),
                |ui| {
                    if let Some(sketch) = &self.active_sketch {
                        if let Some(tex) = &sketch.texture {
                            let zoom = sketch.runner.zoom().max(0.25);
                            let desired = Vec2::new(
                                sketch.canvas_width as f32 * zoom,
                                sketch.canvas_height as f32 * zoom,
                            );
                            let display_size =
                                fit_preserving_aspect(desired, available - Vec2::splat(16.0));

                            egui::Frame::NONE
                                .stroke(Stroke::new(1.0, Color32::from_gray(90)))
                                .show(ui, |ui| {
                                    let response = ui.add(
                                        egui::Image::new((tex.id(), display_size))
                                            .sense(egui::Sense::click_and_drag()),
                                    );
                                    if let Some(pos) = response.hover_pos() {
                                        let rect = response.rect;
                                        if rect.width() > 0.0 && rect.height() > 0.0 {
                                            let nx = ((pos.x - rect.left()) / rect.width())
                                                .clamp(0.0, 1.0)
                                                * sketch.canvas_width as f32;
                                            let ny = ((pos.y - rect.top()) / rect.height())
                                                .clamp(0.0, 1.0)
                                                * sketch.canvas_height as f32;
                                            let pressed = ui.input(|i| i.pointer.primary_down());
                                            mouse_update = Some((nx, ny, pressed));
                                        }
                                    }
                                });
                        } else {
                            ui.label("Waiting for first frame...");
                        }
                    } else {
                        match &self.build_state {
                            BuildUiState::Building { .. } => {
                                ui.vertical_centered(|ui| {
                                    ui.spinner();
                                    ui.label("Compiling sketch...");
                                });
                            }
                            _ => {
                                ui.label(
                                    RichText::new(
                                        "Save your sketch to compile and preview it here.",
                                    )
                                    .weak(),
                                );
                            }
                        }
                    }
                },
            );
            if let (Some(sketch), Some((mx, my, pressed))) =
                (self.active_sketch.as_mut(), mouse_update)
            {
                sketch.runner.set_mouse(mx, my, pressed);
            }
        });
    }
}

impl eframe::App for EditorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        // Global shortcuts must be checked before widgets consume key events.
        if ctx.input_mut(|i| i.consume_shortcut(&SAVE_SHORTCUT)) {
            self.save_current_file(&ctx);
        }
        if ctx.input_mut(|i| i.consume_shortcut(&OPEN_SHORTCUT)) {
            self.open_file_dialog(&ctx);
        }

        self.poll_watch_events();
        self.poll_build_events(&ctx);
        self.tick_playback(&ctx);

        // Keep build elapsed timer animated while compiling.
        if matches!(self.build_state, BuildUiState::Building { .. }) {
            ctx.request_repaint_after(Duration::from_millis(100));
        }

        self.render_top_bar(ui);
        self.render_bottom_panel(ui);
        self.render_code_pane(ui);
        self.render_preview_pane(ui);
    }
}

/// Keeps exact `desired` size when it fits inside `bounds`; otherwise scales
/// uniformly down so the full canvas remains visible without clipping.
fn fit_preserving_aspect(desired: Vec2, bounds: Vec2) -> Vec2 {
    if desired.x <= 0.0 || desired.y <= 0.0 || bounds.x <= 0.0 || bounds.y <= 0.0 {
        return desired.max(Vec2::splat(1.0));
    }
    let scale = (bounds.x / desired.x).min(bounds.y / desired.y).min(1.0);
    desired * scale
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_preserving_aspect_keeps_exact_zoom_when_it_fits() {
        let size = fit_preserving_aspect(Vec2::new(512.0, 512.0), Vec2::new(700.0, 600.0));
        assert_eq!(size, Vec2::new(512.0, 512.0));
    }

    #[test]
    fn fit_preserving_aspect_scales_down_proportionally_when_constrained() {
        let size = fit_preserving_aspect(Vec2::new(512.0, 256.0), Vec2::new(256.0, 500.0));
        assert_eq!(size, Vec2::new(256.0, 128.0));
    }
}

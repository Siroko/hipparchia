use crate::code_editor::{severity_color, show_code_editor};
use crate::compiler::{BuildEvent, BuildWorker, CompilerConfig};
use crate::diagnostics::{CompilerDiagnostic, DiagnosticSeverity};
use crate::gif_export::{
    export_gif_to_file, format_kb, is_within_budget, show_gif_preview_window, ExportedGifPreview,
    GifExportEvent, DEFAULT_EXPORT_FPS, DEFAULT_EXPORT_FRAMES,
};
use crate::library::{
    create_sketch_from_template, duplicate_example_to_dir, list_user_sketches,
    materialize_bundled_assets, materialize_example_source, BundledExample, BundledTemplate,
};
use crate::runner::{SketchError, SketchRunner};
use crate::settings::EditorSettings;
use crate::sidebar::{show_sidebar, ActiveSidebarItem, SidebarAction};
use crate::starter::{ensure_default_sketch_file, DEFAULT_SKETCH_SOURCE};
use crate::syntax::RustSyntaxHighlighter;
use crate::toolchain::{ToolchainResolver, ToolchainStatus};
use crate::watcher::{SketchWatcher, WatchEvent};
use eframe::egui::{
    self, Color32, ColorImage, DragValue, FontId, Key, KeyboardShortcut, Modifiers, RichText,
    ScrollArea, Stroke, TextEdit, TextureHandle, TextureOptions, Vec2,
};
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

const SAVE_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);
const OPEN_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);
const JUMP_HIGHLIGHT_DURATION: Duration = Duration::from_millis(1600);
const MAX_CONSOLE_LOGS: usize = 200;

/// Optional launch arguments for [`EditorApp`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LaunchOptions {
    /// Initial sketch file to open on startup.
    pub initial_path: Option<PathBuf>,
    /// Optional GIF destination to export automatically once the initial sketch compiles.
    pub auto_export_gif: Option<PathBuf>,
}

impl LaunchOptions {
    /// Parses CLI arguments: `[<sketch.rs>] [--export-gif <out.gif>]`.
    pub fn from_args<I, S>(args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<std::ffi::OsString>,
    {
        let mut opts = Self::default();
        let mut iter = args.into_iter().skip(1);
        while let Some(arg) = iter.next() {
            let os: std::ffi::OsString = arg.into();
            if os == "--export-gif" {
                if let Some(out) = iter.next() {
                    opts.auto_export_gif = Some(PathBuf::from(out.into()));
                }
            } else if opts.initial_path.is_none() {
                opts.initial_path = Some(PathBuf::from(os));
            }
        }
        opts
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum BuildUiState {
    Idle,
    Building { started_at: Instant },
    Ready { duration: Duration },
    Failed { summary: String, duration: Duration },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutputTab {
    Problems,
    RawOutput,
}

#[derive(Debug, Clone)]
enum DocumentSource {
    UserFile(PathBuf),
    ReadOnlyExample(&'static BundledExample),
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
        self.runner.reset()?;
        self.runner.setup()?;
        self.runner.step()?;
        let frame = self.runner.frame();
        self.canvas_width = frame.width;
        self.canvas_height = frame.height;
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
    // Document & library state
    document: Option<DocumentSource>,
    code: String,
    last_disk_contents: String,
    dirty: bool,
    pending_external_contents: Option<String>,
    io_error: Option<String>,

    // Sidebar & settings
    settings: EditorSettings,
    sidebar_open: bool,
    sidebar_filter: String,
    user_sketches: Vec<PathBuf>,
    bundled_assets_dir: Option<PathBuf>,

    // Code editor visuals & inline diagnostics
    highlighter: RustSyntaxHighlighter,
    diagnostics: Vec<CompilerDiagnostic>,
    pending_jump: Option<(usize, usize)>,
    highlighted_line: Option<(usize, Instant)>,

    // Toolchain & compiler
    toolchain_status: ToolchainStatus,
    compiler_config: CompilerConfig,
    build_worker: Option<BuildWorker>,
    build_tx: Sender<BuildEvent>,
    build_rx: Receiver<BuildEvent>,
    build_state: BuildUiState,
    compiler_output: String,
    sketch_logs: VecDeque<String>,
    latest_applied_build_id: u64,
    bottom_panel_open: bool,
    output_tab: OutputTab,

    // File watcher
    watcher: Option<SketchWatcher>,
    watch_tx: Sender<WatchEvent>,
    watch_rx: Receiver<WatchEvent>,

    // Playback & host runner
    active_sketch: Option<ActiveSketch>,
    runtime_error: Option<String>,
    playing: bool,
    loop_playback: bool,
    paused_at_duration: bool,
    last_step_tick: Option<Instant>,
    accumulator: Duration,
    frame_timestamps: VecDeque<Instant>,

    // GIF export & preview
    export_fps: u16,
    export_frames: u64,
    gif_exporting: bool,
    gif_export_error: Option<String>,
    gif_tx: Sender<GifExportEvent>,
    gif_rx: Receiver<GifExportEvent>,
    gif_preview: Option<ExportedGifPreview>,
    gif_preview_open: bool,
    pending_auto_export_gif: Option<PathBuf>,
}

impl EditorApp {
    pub fn new(cc: &eframe::CreationContext<'_>, initial_path: Option<PathBuf>) -> Self {
        Self::with_options(
            cc,
            LaunchOptions {
                initial_path,
                auto_export_gif: None,
            },
        )
    }

    pub fn with_options(cc: &eframe::CreationContext<'_>, options: LaunchOptions) -> Self {
        let (build_tx, build_rx) = mpsc::channel();
        let (watch_tx, watch_rx) = mpsc::channel();
        let (gif_tx, gif_rx) = mpsc::channel();

        let toolchain_status = ToolchainResolver::discover().resolve();
        let compiler_config = CompilerConfig::default();
        let bundled_assets_dir = materialize_bundled_assets(&compiler_config.cache_root).ok();

        let settings = EditorSettings::load();
        let user_sketches = settings
            .my_sketches_dir
            .as_deref()
            .map(list_user_sketches)
            .unwrap_or_default();

        let build_worker = toolchain_status.toolchain().cloned().map(|tc| {
            let ctx_clone = cc.egui_ctx.clone();
            BuildWorker::spawn(tc, compiler_config.clone(), build_tx.clone(), move || {
                ctx_clone.request_repaint();
            })
        });

        let mut app = Self {
            document: None,
            code: DEFAULT_SKETCH_SOURCE.to_string(),
            last_disk_contents: DEFAULT_SKETCH_SOURCE.to_string(),
            dirty: false,
            pending_external_contents: None,
            io_error: None,
            settings,
            sidebar_open: true,
            sidebar_filter: String::new(),
            user_sketches,
            bundled_assets_dir,
            highlighter: RustSyntaxHighlighter::default(),
            diagnostics: Vec::new(),
            pending_jump: None,
            highlighted_line: None,
            toolchain_status,
            compiler_config,
            build_worker,
            build_tx,
            build_rx,
            build_state: BuildUiState::Idle,
            compiler_output: String::new(),
            sketch_logs: VecDeque::new(),
            latest_applied_build_id: 0,
            bottom_panel_open: true,
            output_tab: OutputTab::Problems,
            watcher: None,
            watch_tx,
            watch_rx,
            active_sketch: None,
            runtime_error: None,
            playing: true,
            loop_playback: true,
            paused_at_duration: false,
            last_step_tick: None,
            accumulator: Duration::ZERO,
            frame_timestamps: VecDeque::new(),
            export_fps: DEFAULT_EXPORT_FPS,
            export_frames: DEFAULT_EXPORT_FRAMES,
            gif_exporting: false,
            gif_export_error: None,
            gif_tx,
            gif_rx,
            gif_preview: None,
            gif_preview_open: false,
            pending_auto_export_gif: options.auto_export_gif,
        };

        let target_path = options
            .initial_path
            .or_else(|| ensure_default_sketch_file().ok());
        if let Some(path) = target_path {
            app.open_file(path, &cc.egui_ctx);
        }

        app
    }

    fn is_read_only(&self) -> bool {
        matches!(self.document, Some(DocumentSource::ReadOnlyExample(_)))
    }

    fn active_user_path(&self) -> Option<&Path> {
        match &self.document {
            Some(DocumentSource::UserFile(p)) => Some(p.as_path()),
            _ => None,
        }
    }

    fn active_example(&self) -> Option<&'static BundledExample> {
        match self.document {
            Some(DocumentSource::ReadOnlyExample(ex)) => Some(ex),
            _ => None,
        }
    }

    fn current_sketch_stem(&self) -> String {
        match &self.document {
            Some(DocumentSource::UserFile(p)) => p
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "sketch".to_string()),
            Some(DocumentSource::ReadOnlyExample(ex)) => ex.id.to_string(),
            None => "sketch".to_string(),
        }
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
            Ok(raw_contents) => {
                let contents = raw_contents.replace("\r\n", "\n");
                self.io_error = None;
                self.code = contents.clone();
                self.last_disk_contents = contents;
                self.dirty = false;
                self.pending_external_contents = None;
                self.diagnostics.clear();
                self.pending_jump = None;
                self.highlighted_line = None;
                self.document = Some(DocumentSource::UserFile(path.clone()));
                self.install_watcher(path, ctx);
                self.trigger_current_build();
            }
            Err(e) => {
                self.io_error = Some(format!("Could not open {}: {e}", path.display()));
            }
        }
    }

    fn open_example(&mut self, example: &'static BundledExample) {
        let normalized = example.source.replace("\r\n", "\n");
        self.io_error = None;
        self.code = normalized.clone();
        self.last_disk_contents = normalized;
        self.dirty = false;
        self.pending_external_contents = None;
        self.watcher = None;
        self.diagnostics.clear();
        self.pending_jump = None;
        self.highlighted_line = None;
        self.document = Some(DocumentSource::ReadOnlyExample(example));
        self.trigger_current_build();
    }

    fn pick_my_sketches_folder(&mut self) -> Option<PathBuf> {
        let mut dialog = rfd::FileDialog::new().set_title("Choose My Sketches Folder");
        if let Some(current) = &self.settings.my_sketches_dir {
            if current.is_dir() {
                dialog = dialog.set_directory(current);
            }
        }
        let picked = dialog.pick_folder()?;
        self.settings.my_sketches_dir = Some(picked.clone());
        if let Err(e) = self.settings.save() {
            self.io_error = Some(format!("Could not save settings: {e}"));
        }
        self.refresh_user_sketches();
        Some(picked)
    }

    fn ensure_my_sketches_dir(&mut self) -> Option<PathBuf> {
        if let Some(dir) = &self.settings.my_sketches_dir {
            if dir.is_dir() {
                return Some(dir.clone());
            }
        }
        self.pick_my_sketches_folder()
    }

    fn refresh_user_sketches(&mut self) {
        self.user_sketches = self
            .settings
            .my_sketches_dir
            .as_deref()
            .map(list_user_sketches)
            .unwrap_or_default();
    }

    fn duplicate_example_to_my_sketches(
        &mut self,
        example: &'static BundledExample,
        ctx: &egui::Context,
    ) {
        let Some(dest_dir) = self.ensure_my_sketches_dir() else {
            return;
        };
        match duplicate_example_to_dir(example, &dest_dir, None) {
            Ok(path) => {
                self.refresh_user_sketches();
                self.open_file(path, ctx);
            }
            Err(e) => {
                self.io_error = Some(format!(
                    "Failed to duplicate example '{}': {e}",
                    example.id
                ));
            }
        }
    }

    fn create_from_template(
        &mut self,
        template: &'static BundledTemplate,
        ctx: &egui::Context,
    ) {
        let Some(dest_dir) = self.ensure_my_sketches_dir() else {
            return;
        };
        match create_sketch_from_template(template, &dest_dir, None) {
            Ok(path) => {
                self.refresh_user_sketches();
                self.open_file(path, ctx);
            }
            Err(e) => {
                self.io_error = Some(format!(
                    "Failed to create sketch from '{}': {e}",
                    template.title
                ));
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
        if self.is_read_only() {
            return;
        }
        let path = match self.active_user_path() {
            Some(p) => p.to_path_buf(),
            None => match rfd::FileDialog::new()
                .add_filter("Rust sketch", &["rs"])
                .set_file_name("sketch.rs")
                .save_file()
            {
                Some(p) => {
                    self.document = Some(DocumentSource::UserFile(p.clone()));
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
                self.refresh_user_sketches();
                self.trigger_current_build();
            }
            Err(e) => {
                self.io_error = Some(format!("Failed to save {}: {e}", path.display()));
            }
        }
    }

    fn open_file_dialog(&mut self, ctx: &egui::Context) {
        let mut dialog = rfd::FileDialog::new().add_filter("Rust sketch", &["rs"]);
        if let Some(dir) = &self.settings.my_sketches_dir {
            if dir.is_dir() {
                dialog = dialog.set_directory(dir);
            }
        }
        if let Some(path) = dialog.pick_file() {
            self.open_file(path, ctx);
        }
    }

    fn new_sketch_dialog(&mut self, ctx: &egui::Context) {
        let mut dialog = rfd::FileDialog::new()
            .add_filter("Rust sketch", &["rs"])
            .set_file_name("my_sketch.rs");
        if let Some(dir) = &self.settings.my_sketches_dir {
            if dir.is_dir() {
                dialog = dialog.set_directory(dir);
            }
        }
        if let Some(path) = dialog.save_file() {
            if let Err(e) = fs::write(&path, DEFAULT_SKETCH_SOURCE) {
                self.io_error = Some(format!("Failed to create {}: {e}", path.display()));
                return;
            }
            self.refresh_user_sketches();
            self.open_file(path, ctx);
        }
    }

    fn trigger_current_build(&mut self) {
        let Some(worker) = &self.build_worker else {
            return;
        };
        let Some(doc) = &self.document else {
            return;
        };

        match doc {
            DocumentSource::UserFile(path) => {
                let assets_dir = path
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or_else(|| Path::new("."))
                    .to_path_buf();
                worker.trigger_build(path.clone(), assets_dir);
            }
            DocumentSource::ReadOnlyExample(example) => {
                let sketch_path = match materialize_example_source(
                    &self.compiler_config.cache_root,
                    example,
                ) {
                    Ok(p) => p,
                    Err(e) => {
                        self.io_error = Some(format!(
                            "Failed to prepare bundled example '{}': {e}",
                            example.id
                        ));
                        return;
                    }
                };
                let assets_dir = match &self.bundled_assets_dir {
                    Some(dir) => dir.clone(),
                    None => match materialize_bundled_assets(&self.compiler_config.cache_root) {
                        Ok(dir) => {
                            self.bundled_assets_dir = Some(dir.clone());
                            dir
                        }
                        Err(_) => self.compiler_config.cache_root.clone(),
                    },
                };
                worker.trigger_build(sketch_path, assets_dir);
            }
        }
    }

    fn trigger_gif_export(&mut self, ctx: &egui::Context) {
        if self.gif_exporting || self.active_sketch.is_none() {
            return;
        }

        let default_name = format!("{}.gif", self.current_sketch_stem());
        let mut dialog = rfd::FileDialog::new()
            .add_filter("GIF animation", &["gif"])
            .set_file_name(default_name);
        if let Some(user_path) = self.active_user_path() {
            if let Some(parent) = user_path.parent() {
                if parent.is_dir() {
                    dialog = dialog.set_directory(parent);
                }
            }
        } else if let Some(dir) = &self.settings.my_sketches_dir {
            if dir.is_dir() {
                dialog = dialog.set_directory(dir);
            }
        }

        let Some(save_path) = dialog.save_file() else {
            return;
        };

        self.start_gif_export_to_path(save_path, ctx);
    }

    fn start_gif_export_to_path(&mut self, save_path: PathBuf, ctx: &egui::Context) {
        if self.gif_exporting {
            return;
        }
        let Some(sketch) = &self.active_sketch else {
            return;
        };

        let (fps, frames) = match sketch.runner.gif_config() {
            Some(cfg) => (cfg.fps.max(1), cfg.frames.max(1)),
            None => (self.export_fps.max(1), self.export_frames.max(1)),
        };

        self.gif_exporting = true;
        self.gif_export_error = None;
        let wasm_bytes = sketch.wasm_bytes.clone();
        let assets_dir = sketch.assets_dir.clone();
        let tx = self.gif_tx.clone();
        let ctx_clone = ctx.clone();

        thread::Builder::new()
            .name("hipparchia-gif-export".into())
            .spawn(move || {
                let ev = match export_gif_to_file(&wasm_bytes, &assets_dir, &save_path, fps, frames)
                {
                    Ok(preview) => GifExportEvent::Succeeded(Box::new(preview)),
                    Err(err) => GifExportEvent::Failed(err),
                };
                let _ = tx.send(ev);
                ctx_clone.request_repaint();
            })
            .expect("failed to spawn GIF export thread");
    }

    fn poll_gif_events(&mut self) {
        while let Ok(ev) = self.gif_rx.try_recv() {
            self.gif_exporting = false;
            match ev {
                GifExportEvent::Succeeded(preview) => {
                    self.gif_export_error = None;
                    self.gif_preview = Some(*preview);
                    self.gif_preview_open = true;
                }
                GifExportEvent::Failed(err) => {
                    self.gif_export_error = Some(err);
                    self.bottom_panel_open = true;
                }
            }
        }
    }

    fn poll_watch_events(&mut self) {
        while let Ok(ev) = self.watch_rx.try_recv() {
            if self.active_user_path() != Some(ev.path.as_path()) {
                continue;
            }
            let normalized = ev.contents.replace("\r\n", "\n");
            if normalized == self.last_disk_contents {
                // Self-write or no-op modification; ignore.
                continue;
            }

            if !self.dirty {
                self.code = normalized.clone();
                self.last_disk_contents = normalized;
                self.pending_external_contents = None;
                self.trigger_current_build();
            } else {
                // Preserve unsaved editor edits, offer one-click reload, and
                // still compile the saved disk file so external-editor flows stay live.
                self.pending_external_contents = Some(normalized);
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
                    diagnostics,
                    duration,
                    ..
                } => {
                    if request_id < self.latest_applied_build_id {
                        continue;
                    }
                    self.latest_applied_build_id = request_id;
                    self.compiler_output = output;
                    self.diagnostics = diagnostics;
                    self.build_state = BuildUiState::Ready { duration };

                    match ActiveSketch::from_wasm(wasm_bytes, assets_dir) {
                        Ok(mut sketch) => {
                            sketch.sync_texture(ctx);
                            self.drain_sketch_logs(&mut sketch.runner);
                            let finished_on_first = sketch.runner.should_exit();
                            if sketch.runner.gif_config().is_none() {
                                self.export_frames = sketch
                                    .runner
                                    .duration()
                                    .unwrap_or(DEFAULT_EXPORT_FRAMES)
                                    .max(1);
                            }
                            self.active_sketch = Some(sketch);
                            self.runtime_error = None;
                            if self.paused_at_duration {
                                self.playing = true;
                                self.paused_at_duration = false;
                            }
                            if finished_on_first && !self.loop_playback {
                                self.playing = false;
                                self.paused_at_duration = true;
                            }
                            self.accumulator = Duration::ZERO;
                            self.last_step_tick = Some(Instant::now());
                            self.frame_timestamps.clear();
                            if let Some(auto_path) = self.pending_auto_export_gif.take() {
                                self.start_gif_export_to_path(auto_path, ctx);
                            }
                        }
                        Err(err) => {
                            // Keep previous good sketch intact if instantiation/setup fails,
                            // and surface the runtime error in the console.
                            self.runtime_error = Some(err.to_string());
                            self.bottom_panel_open = true;
                            self.output_tab = OutputTab::RawOutput;
                        }
                    }
                }
                BuildEvent::Failed {
                    request_id,
                    summary,
                    output,
                    diagnostics,
                    duration,
                    ..
                } => {
                    if request_id < self.latest_applied_build_id {
                        continue;
                    }
                    self.compiler_output = output;
                    self.diagnostics = diagnostics;
                    self.build_state = BuildUiState::Failed { summary, duration };
                    self.bottom_panel_open = true;
                    self.output_tab = if self.diagnostics.is_empty() {
                        OutputTab::RawOutput
                    } else {
                        OutputTab::Problems
                    };
                    // Intentionally keep `self.active_sketch` running uninterrupted.
                }
            }
        }
    }

    fn drain_sketch_logs(&mut self, runner: &mut SketchRunner) {
        for line in runner.take_logs() {
            if self.sketch_logs.len() >= MAX_CONSOLE_LOGS {
                self.sketch_logs.pop_front();
            }
            self.sketch_logs.push_back(line);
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

        let mut new_logs: Vec<String> = Vec::new();
        if self.accumulator >= frame_interval {
            // Advance one frame per UI tick so a heavy sketch cannot starve input.
            self.accumulator = self.accumulator.saturating_sub(frame_interval);
            if self.accumulator > frame_interval {
                self.accumulator = Duration::ZERO;
            }

            if sketch.runner.should_exit() {
                // Previous frame was the final frame and has now been displayed
                // for one full frame interval.
                if self.loop_playback {
                    if let Err(err) = sketch.restart() {
                        self.runtime_error = Some(err.to_string());
                        self.playing = false;
                        self.bottom_panel_open = true;
                    } else {
                        sketch.sync_texture(ctx);
                        new_logs = sketch.runner.take_logs();
                        self.record_frame_timestamp(now);
                    }
                } else {
                    self.playing = false;
                    self.paused_at_duration = true;
                }
            } else if let Err(err) = sketch.runner.step() {
                self.runtime_error = Some(err.to_string());
                self.playing = false;
                self.bottom_panel_open = true;
            } else {
                sketch.sync_texture(ctx);
                new_logs = sketch.runner.take_logs();
                let finished = sketch.runner.should_exit();
                self.record_frame_timestamp(now);
                if finished && !self.loop_playback {
                    self.playing = false;
                    self.paused_at_duration = true;
                }
            }
        }

        for line in new_logs {
            if self.sketch_logs.len() >= MAX_CONSOLE_LOGS {
                self.sketch_logs.pop_front();
            }
            self.sketch_logs.push_back(line);
        }

        if self.playing {
            let remaining = frame_interval.saturating_sub(self.accumulator);
            ctx.request_repaint_after(remaining.max(Duration::from_millis(1)));
        }
    }

    fn step_once(&mut self, ctx: &egui::Context) {
        let Some(sketch) = self.active_sketch.as_mut() else {
            return;
        };
        let step_result = if sketch.runner.should_exit() && self.loop_playback {
            sketch.restart()
        } else {
            sketch.runner.step()
        };
        match step_result {
            Ok(()) => {
                sketch.sync_texture(ctx);
                let logs = sketch.runner.take_logs();
                for line in logs {
                    if self.sketch_logs.len() >= MAX_CONSOLE_LOGS {
                        self.sketch_logs.pop_front();
                    }
                    self.sketch_logs.push_back(line);
                }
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
                let logs = sketch.runner.take_logs();
                self.sketch_logs.clear();
                for line in logs {
                    self.sketch_logs.push_back(line);
                }
                self.runtime_error = None;
                let finished_on_first = sketch.runner.should_exit();
                self.paused_at_duration = finished_on_first && !self.loop_playback;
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

    fn current_highlighted_line(&mut self, ctx: &egui::Context) -> Option<usize> {
        let (line, started) = self.highlighted_line?;
        if started.elapsed() >= JUMP_HIGHLIGHT_DURATION {
            self.highlighted_line = None;
            None
        } else {
            ctx.request_repaint_after(Duration::from_millis(120));
            Some(line)
        }
    }

    fn render_top_bar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::Panel::top("top_toolbar").show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(self.sidebar_open, "Sidebar")
                    .on_hover_text("Toggle Sketches / Templates / Examples sidebar")
                    .clicked()
                {
                    self.sidebar_open = !self.sidebar_open;
                }

                ui.separator();

                if ui.button("Open...").clicked() {
                    self.open_file_dialog(&ctx);
                }
                if ui.button("New...").clicked() {
                    self.new_sketch_dialog(&ctx);
                }
                let save_label = if self.dirty { "Save *" } else { "Save" };
                if ui
                    .add_enabled(!self.is_read_only(), egui::Button::new(save_label))
                    .clicked()
                {
                    self.save_current_file(&ctx);
                }

                ui.separator();

                match &self.document {
                    Some(DocumentSource::UserFile(path)) => {
                        let name = path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| "Untitled".to_string());
                        let label = if self.dirty {
                            format!("{name} *")
                        } else {
                            name
                        };
                        ui.label(RichText::new(label).strong())
                            .on_hover_text(path.display().to_string());
                    }
                    Some(DocumentSource::ReadOnlyExample(ex)) => {
                        ui.label(RichText::new(format!("{}.rs", ex.id)).strong());
                        ui.colored_label(
                            Color32::from_rgb(130, 175, 225),
                            RichText::new("Read-only example").small(),
                        );
                    }
                    None => {
                        ui.label(RichText::new("Untitled").strong());
                    }
                }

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
                let warn_count = self
                    .diagnostics
                    .iter()
                    .filter(|d| d.severity == DiagnosticSeverity::Warning)
                    .count();
                if warn_count > 0 {
                    ui.colored_label(
                        Color32::from_rgb(240, 190, 70),
                        format!("Ready ({:.2}s, {warn_count} warn)", duration.as_secs_f32()),
                    );
                } else {
                    ui.colored_label(
                        Color32::from_rgb(100, 210, 130),
                        format!("Ready ({:.2}s)", duration.as_secs_f32()),
                    );
                }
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

    fn render_sidebar(&mut self, ui: &mut egui::Ui) {
        if !self.sidebar_open {
            return;
        }
        let ctx = ui.ctx().clone();
        let active = match &self.document {
            Some(DocumentSource::UserFile(p)) => ActiveSidebarItem::UserFile(p.as_path()),
            Some(DocumentSource::ReadOnlyExample(ex)) => ActiveSidebarItem::Example(ex.id),
            None => ActiveSidebarItem::None,
        };
        let my_dir = self.settings.my_sketches_dir.as_deref();
        let action = show_sidebar(
            ui,
            &mut self.sidebar_filter,
            my_dir,
            &self.user_sketches,
            active,
        );

        if let Some(action) = action {
            match action {
                SidebarAction::PickMySketchesFolder => {
                    self.pick_my_sketches_folder();
                }
                SidebarAction::RefreshMySketches => {
                    self.refresh_user_sketches();
                }
                SidebarAction::OpenUserSketch(path) => {
                    self.open_file(path, &ctx);
                }
                SidebarAction::CreateFromTemplate(tpl) => {
                    self.create_from_template(tpl, &ctx);
                }
                SidebarAction::OpenExample(ex) => {
                    self.open_example(ex);
                }
                SidebarAction::DuplicateExample(ex) => {
                    self.duplicate_example_to_my_sketches(ex, &ctx);
                }
            }
        }
    }

    fn render_bottom_panel(&mut self, ui: &mut egui::Ui) {
        if !self.bottom_panel_open {
            return;
        }

        let error_count = self
            .diagnostics
            .iter()
            .filter(|d| d.severity == DiagnosticSeverity::Error)
            .count();
        let warning_count = self
            .diagnostics
            .iter()
            .filter(|d| d.severity == DiagnosticSeverity::Warning)
            .count();

        egui::Panel::bottom("compiler_output_panel")
            .resizable(true)
            .default_size(180.0)
            .min_size(90.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let problems_label = if error_count > 0 || warning_count > 0 {
                        format!("Problems ({})", self.diagnostics.len())
                    } else {
                        "Problems".to_string()
                    };
                    if ui
                        .selectable_label(self.output_tab == OutputTab::Problems, problems_label)
                        .clicked()
                    {
                        self.output_tab = OutputTab::Problems;
                    }
                    if ui
                        .selectable_label(self.output_tab == OutputTab::RawOutput, "Raw Output")
                        .clicked()
                    {
                        self.output_tab = OutputTab::RawOutput;
                    }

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

                match self.output_tab {
                    OutputTab::Problems => self.render_problems_list(ui),
                    OutputTab::RawOutput => self.render_raw_output(ui),
                }
            });
    }

    fn render_problems_list(&mut self, ui: &mut egui::Ui) {
        ScrollArea::vertical()
            .id_salt("hipparchia_problems_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if let Some(err) = &self.runtime_error {
                    ui.colored_label(
                        Color32::from_rgb(235, 110, 90),
                        RichText::new(format!("Runtime error: {err}")).monospace(),
                    );
                    ui.add_space(4.0);
                }
                if let Some(err) = &self.gif_export_error {
                    ui.colored_label(
                        Color32::from_rgb(235, 110, 90),
                        RichText::new(format!("GIF export error: {err}")).monospace(),
                    );
                    ui.add_space(4.0);
                }

                if self.diagnostics.is_empty() {
                    let msg = match &self.build_state {
                        BuildUiState::Building { .. } => {
                            "Compiling sketch to wasm32-unknown-unknown..."
                        }
                        BuildUiState::Ready { .. } => "No errors or warnings.",
                        BuildUiState::Failed { .. } => {
                            "Build failed with no line-mapped diagnostics. Check Raw Output."
                        }
                        BuildUiState::Idle => "Save the sketch (Cmd/Ctrl+S) to compile.",
                    };
                    ui.label(RichText::new(msg).weak());
                    return;
                }

                let mut jump_to: Option<(usize, usize)> = None;
                for (idx, diag) in self.diagnostics.iter().enumerate() {
                    let sev_color = severity_color(diag.severity);
                    let loc = format!("Line {}:{}", diag.line_start, diag.column_start);
                    let detail = match &diag.label {
                        Some(lbl) if !lbl.is_empty() && lbl != &diag.message => {
                            format!("{} — {}", diag.display_headline(), lbl)
                        }
                        _ => diag.display_headline(),
                    };

                    ui.push_id(idx, |ui| {
                        let resp = ui.horizontal(|ui| {
                            ui.colored_label(
                                sev_color,
                                RichText::new(format!("[{}]", diag.severity.label().to_uppercase()))
                                    .monospace()
                                    .strong()
                                    .small(),
                            );
                            let btn = ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(format!("{loc}  {detail}")).monospace(),
                                    )
                                    .frame(false),
                                )
                                .on_hover_text("Click to jump to this line in the code editor");
                            btn
                        });
                        if resp.inner.clicked() {
                            jump_to = Some((diag.line_start, diag.column_start));
                        }
                    });
                }

                if let Some((line, col)) = jump_to {
                    self.pending_jump = Some((line, col));
                    self.highlighted_line = Some((line, Instant::now()));
                }
            });
    }

    fn render_raw_output(&mut self, ui: &mut egui::Ui) {
        ScrollArea::both()
            .id_salt("hipparchia_raw_output_scroll")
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

                if let Some(err) = &self.gif_export_error {
                    ui.colored_label(
                        Color32::from_rgb(235, 110, 90),
                        RichText::new(format!("GIF export error:\n{err}")).monospace(),
                    );
                    ui.add_space(6.0);
                }

                if !self.sketch_logs.is_empty() {
                    ui.label(RichText::new("Sketch println output:").strong().small());
                    let logs = self.sketch_logs.iter().cloned().collect::<Vec<_>>().join("\n");
                    let mut logs_view = logs.as_str();
                    ui.add(
                        TextEdit::multiline(&mut logs_view)
                            .font(FontId::monospace(12.0))
                            .desired_width(f32::INFINITY)
                            .frame(egui::Frame::NONE),
                    );
                    ui.separator();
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
    }

    fn render_code_pane(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let viewport_width = ctx.content_rect().width();
        let sidebar_reserve = if self.sidebar_open { 235.0 } else { 0.0 };
        let remaining = (viewport_width - sidebar_reserve).max(480.0);
        let default_width = remaining * 0.52;

        let read_only = self.is_read_only();
        let active_example = self.active_example();
        let highlighted_line = self.current_highlighted_line(&ctx);

        let error_count = self
            .diagnostics
            .iter()
            .filter(|d| d.severity == DiagnosticSeverity::Error)
            .count();
        let warning_count = self
            .diagnostics
            .iter()
            .filter(|d| d.severity == DiagnosticSeverity::Warning)
            .count();

        let mut duplicate_clicked = false;

        egui::Panel::left("code_editor_panel")
            .resizable(true)
            .default_size(default_width)
            .min_size(260.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Sketch Code").strong());

                    if error_count > 0 {
                        ui.colored_label(
                            severity_color(DiagnosticSeverity::Error),
                            RichText::new(format!("{error_count} err")).small().strong(),
                        );
                    }
                    if warning_count > 0 {
                        ui.colored_label(
                            severity_color(DiagnosticSeverity::Warning),
                            RichText::new(format!("{warning_count} warn")).small().strong(),
                        );
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if read_only {
                            if ui
                                .small_button("Duplicate to My Sketches")
                                .on_hover_text("Copy this read-only example and its assets into My Sketches to edit")
                                .clicked()
                            {
                                duplicate_clicked = true;
                            }
                        } else {
                            let shortcut_hint = if cfg!(target_os = "macos") {
                                "Cmd+S to save & reload"
                            } else {
                                "Ctrl+S to save & reload"
                            };
                            ui.label(RichText::new(shortcut_hint).small().weak());
                        }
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

                let editor_result = show_code_editor(
                    ui,
                    &mut self.code,
                    read_only,
                    &self.diagnostics,
                    &mut self.highlighter,
                    self.pending_jump,
                    highlighted_line,
                );
                if editor_result.changed {
                    self.dirty = self.code != self.last_disk_contents;
                }
                if editor_result.jump_applied {
                    self.pending_jump = None;
                }
            });

        if duplicate_clicked {
            if let Some(ex) = active_example {
                self.duplicate_example_to_my_sketches(ex, &ctx);
            }
        }
    }

    fn render_preview_pane(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::CentralPanel::default().show(ui, |ui| {
            // Row 1: Playback transport, Loop toggle, and Export GIF controls
            let mut export_clicked = false;
            ui.horizontal_wrapped(|ui| {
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

                let prev_loop = self.loop_playback;
                ui.checkbox(&mut self.loop_playback, "Loop")
                    .on_hover_text(
                        "When on, restarts seamlessly from setup & frame 1 when the sketch ends. Does not affect GIF export.",
                    );
                if self.loop_playback && !prev_loop && self.paused_at_duration {
                    self.paused_at_duration = false;
                    self.playing = true;
                    self.last_step_tick = Some(Instant::now());
                }

                ui.separator();

                // GIF export button + sketch/fallback settings
                if self.gif_exporting {
                    ui.spinner();
                    ui.label("Exporting GIF...");
                } else {
                    if ui
                        .add_enabled(has_sketch, egui::Button::new("Export GIF"))
                        .on_hover_text(
                            "Export animated GIF from frame 1 using save_gif settings (or FPS/Frames below)",
                        )
                        .clicked()
                    {
                        export_clicked = true;
                    }

                    if let Some(sketch) = &self.active_sketch {
                        if let Some(cfg) = sketch.runner.gif_config() {
                            let effective_frames = match sketch.runner.duration() {
                                Some(d) if d < cfg.frames => d,
                                _ => cfg.frames,
                            };
                            ui.label(
                                RichText::new(format!("{}fps · {}f", cfg.fps, effective_frames))
                                    .monospace()
                                    .small()
                                    .weak(),
                            )
                            .on_hover_text(format!(
                                "Using sketch save_gif({} fps, {} frames)",
                                cfg.fps, cfg.frames
                            ));
                        } else {
                            ui.label(RichText::new("FPS").small().weak());
                            ui.add(
                                DragValue::new(&mut self.export_fps)
                                    .range(1..=60)
                                    .speed(0.5),
                            );
                            ui.label(RichText::new("Frames").small().weak());
                            ui.add(
                                DragValue::new(&mut self.export_frames)
                                    .range(1..=1000)
                                    .speed(1.0),
                            );
                        }
                    }
                }

                if let Some(preview) = &self.gif_preview {
                    let under = is_within_budget(preview.file_size);
                    let color = if under {
                        Color32::from_rgb(80, 200, 120)
                    } else {
                        Color32::from_rgb(235, 85, 80)
                    };
                    let pill = format!("GIF: {} / 128 KB", format_kb(preview.file_size));
                    if ui
                        .button(RichText::new(pill).color(color).small().monospace())
                        .on_hover_text("Click to open GIF export preview")
                        .clicked()
                    {
                        self.gif_preview_open = true;
                    }
                }
            });

            if export_clicked {
                self.trigger_gif_export(&ctx);
            }

            // Row 2: Live status HUD
            ui.horizontal(|ui| {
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
                    ui.label(RichText::new(frame_text).monospace().small());
                    ui.separator();
                    ui.label(
                        RichText::new(format!("{actual_fps:.1} / {target_fps} fps"))
                            .monospace()
                            .small(),
                    );
                    ui.separator();
                    ui.label(
                        RichText::new(format!(
                            "{}x{} @ {:.1}x",
                            sketch.canvas_width, sketch.canvas_height, zoom
                        ))
                        .monospace()
                        .small()
                        .weak(),
                    );
                } else {
                    ui.label(RichText::new("No sketch loaded").small().weak());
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
                                        "Save your sketch or pick an example from the sidebar.",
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
        self.poll_gif_events();
        self.tick_playback(&ctx);

        // Keep build/export spinners animated while background jobs run.
        if matches!(self.build_state, BuildUiState::Building { .. }) || self.gif_exporting {
            ctx.request_repaint_after(Duration::from_millis(100));
        }

        self.render_top_bar(ui);
        self.render_bottom_panel(ui);
        self.render_sidebar(ui);
        self.render_code_pane(ui);
        self.render_preview_pane(ui);

        if let Some(preview) = &mut self.gif_preview {
            show_gif_preview_window(&ctx, preview, &mut self.gif_preview_open);
        }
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

    #[test]
    fn launch_options_parses_path_and_export_gif_flag() {
        let opts = LaunchOptions::from_args([
            "hipparchia-editor",
            "examples/dither.rs",
            "--export-gif",
            "/tmp/out.gif",
        ]);
        assert_eq!(opts.initial_path, Some(PathBuf::from("examples/dither.rs")));
        assert_eq!(opts.auto_export_gif, Some(PathBuf::from("/tmp/out.gif")));
    }
}

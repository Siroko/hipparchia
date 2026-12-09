use crate::editor::TextBuffer;
use crate::explorer::FileExplorer;
use crate::graphics::{ActiveProtocol, RenderMode, TerminalCaps};
use crate::starter::{create_new_sketch_in, ensure_default_sketch_file, DEFAULT_SKETCH_SOURCE};
use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use hipparchia_build::compiler::{BuildEvent, BuildWorker, CompilerConfig};
use hipparchia_build::toolchain::{ToolchainResolver, ToolchainStatus};
use hipparchia_host::{Frame, SketchError, SketchRunner};
use ratatui::layout::Rect;
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

const MAX_LOG_LINES: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    Explorer,
    Code,
    Preview,
    Output,
}

impl Pane {
    pub fn label(self) -> &'static str {
        match self {
            Self::Explorer => "files",
            Self::Code => "code",
            Self::Preview => "preview",
            Self::Output => "output",
        }
    }

    pub fn next(self, explorer_visible: bool) -> Self {
        match self {
            Self::Explorer => Self::Code,
            Self::Code => Self::Preview,
            Self::Preview => Self::Output,
            Self::Output => {
                if explorer_visible {
                    Self::Explorer
                } else {
                    Self::Code
                }
            }
        }
    }

    pub fn prev(self, explorer_visible: bool) -> Self {
        match self {
            Self::Explorer => Self::Output,
            Self::Code => {
                if explorer_visible {
                    Self::Explorer
                } else {
                    Self::Output
                }
            }
            Self::Preview => Self::Code,
            Self::Output => Self::Preview,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildUiState {
    Idle,
    Building { started_at: Instant },
    Ready { duration: Duration },
    Failed { summary: String, duration: Duration },
}

/// Recorded rectangles from the last UI render pass, used for mouse hit-testing
/// and external graphics placement (Kitty / Sixel).
#[derive(Debug, Clone, Copy, Default)]
pub struct LayoutAreas {
    pub explorer: Option<Rect>,
    pub explorer_inner: Option<Rect>,
    pub code: Rect,
    pub code_inner: Rect,
    pub code_gutter_width: u16,
    pub preview: Rect,
    pub preview_inner: Rect,
    pub output: Rect,
    pub output_inner: Rect,
}

pub struct ActiveSketch {
    pub runner: SketchRunner,
    pub wasm_bytes: Vec<u8>,
    pub assets_dir: PathBuf,
    pub frame_seq: u64,
}

impl ActiveSketch {
    fn from_wasm(wasm_bytes: Vec<u8>, assets_dir: PathBuf) -> Result<Self, SketchError> {
        let mut runner = SketchRunner::new(&wasm_bytes, &assets_dir)?;
        runner.setup()?;
        runner.step()?;
        Ok(Self {
            runner,
            wasm_bytes,
            assets_dir,
            frame_seq: 1,
        })
    }

    fn restart(&mut self) -> Result<(), SketchError> {
        let mut runner = SketchRunner::new(&self.wasm_bytes, &self.assets_dir)?;
        runner.setup()?;
        runner.step()?;
        self.runner = runner;
        self.frame_seq = self.frame_seq.wrapping_add(1);
        Ok(())
    }
}

/// Complete state of the Hipparchia terminal editor.
pub struct TuiApp {
    pub focus: Pane,
    pub explorer_visible: bool,
    pub show_help: bool,
    pub should_quit: bool,
    pub quit_confirm_pending: bool,

    pub explorer: FileExplorer,
    pub editor: TextBuffer,
    pub sketch_path: Option<PathBuf>,

    pub toolchain_status: ToolchainStatus,
    pub build_state: BuildUiState,
    pub compiler_output: String,
    pub runtime_error: Option<String>,
    pub sketch_logs: VecDeque<String>,
    pub output_scroll: usize,
    pub status_notice: Option<String>,

    pub caps: TerminalCaps,
    pub render_mode: RenderMode,
    pub active_sketch: Option<ActiveSketch>,
    pub playing: bool,
    pub paused_at_duration: bool,
    next_frame_at: Option<Instant>,

    pub layout: LayoutAreas,
    pub graphics_dirty: bool,
    pub needs_kitty_clear: bool,

    build_worker: Option<BuildWorker>,
    build_rx: Receiver<BuildEvent>,
    latest_applied_build_id: u64,
}

impl TuiApp {
    pub fn new(
        initial_path: Option<PathBuf>,
        caps: TerminalCaps,
        render_mode: RenderMode,
        on_build_event: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let toolchain_status = ToolchainResolver::discover().resolve();
        let (build_tx, build_rx) = mpsc::channel();
        let build_worker = toolchain_status.toolchain().cloned().map(|tc| {
            BuildWorker::spawn(tc, CompilerConfig::default(), build_tx, on_build_event)
        });

        let explorer = FileExplorer::discover();
        let mut app = Self {
            focus: Pane::Code,
            explorer_visible: true,
            show_help: false,
            should_quit: false,
            quit_confirm_pending: false,
            explorer,
            editor: TextBuffer::from_text(DEFAULT_SKETCH_SOURCE),
            sketch_path: None,
            toolchain_status,
            build_state: BuildUiState::Idle,
            compiler_output: String::new(),
            runtime_error: None,
            sketch_logs: VecDeque::new(),
            output_scroll: 0,
            status_notice: None,
            caps,
            render_mode,
            active_sketch: None,
            playing: true,
            paused_at_duration: false,
            next_frame_at: None,
            layout: LayoutAreas::default(),
            graphics_dirty: true,
            needs_kitty_clear: false,
            build_worker,
            build_rx,
            latest_applied_build_id: 0,
        };

        if let Some(help) = app.toolchain_status.help_message() {
            app.compiler_output = help;
        }

        match initial_path {
            Some(path) => app.open_file(path),
            None => match ensure_default_sketch_file() {
                Ok(path) => {
                    app.explorer.refresh();
                    app.open_file(path);
                }
                Err(err) => {
                    app.status_notice = Some(format!("Could not create starter sketch: {err}"));
                }
            },
        }

        app
    }

    /// Minimal constructor for deterministic unit tests without spawning a compiler thread.
    #[cfg(test)]
    pub fn for_test(explorer: FileExplorer, source: &str) -> Self {
        let (_tx, rx) = mpsc::channel();
        Self {
            focus: Pane::Code,
            explorer_visible: true,
            show_help: false,
            should_quit: false,
            quit_confirm_pending: false,
            explorer,
            editor: TextBuffer::from_text(source),
            sketch_path: None,
            toolchain_status: ToolchainStatus::Error("test".into()),
            build_state: BuildUiState::Idle,
            compiler_output: String::new(),
            runtime_error: None,
            sketch_logs: VecDeque::new(),
            output_scroll: 0,
            status_notice: None,
            caps: TerminalCaps::default(),
            render_mode: RenderMode::Auto,
            active_sketch: None,
            playing: false,
            paused_at_duration: false,
            next_frame_at: None,
            layout: LayoutAreas::default(),
            graphics_dirty: true,
            needs_kitty_clear: false,
            build_worker: None,
            build_rx: rx,
            latest_applied_build_id: 0,
        }
    }

    pub fn active_protocol(&self) -> ActiveProtocol {
        self.caps.resolve_protocol(self.render_mode)
    }

    pub fn current_frame(&self) -> Option<(Frame<'_>, u64)> {
        self.active_sketch
            .as_ref()
            .map(|s| (s.runner.frame(), s.frame_seq))
    }

    pub fn display_filename(&self) -> String {
        self.sketch_path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "untitled.rs".to_string())
    }

    /// Returns the next frame deadline when the sketch is actively animating, or
    /// `None` when idle so the event loop can sleep with zero CPU usage.
    pub fn next_frame_deadline(&self) -> Option<Instant> {
        if !self.playing || self.runtime_error.is_some() || self.active_sketch.is_none() {
            return None;
        }
        self.next_frame_at
    }

    pub fn open_file(&mut self, path: PathBuf) {
        match fs::read_to_string(&path) {
            Ok(contents) => {
                self.editor.load_text(&contents);
                self.sketch_path = Some(path.clone());
                self.explorer.select_path(&path);
                self.runtime_error = None;
                self.sketch_logs.clear();
                self.output_scroll = 0;
                self.quit_confirm_pending = false;
                self.status_notice = Some(format!("Opened {}", self.display_filename()));
                self.trigger_build();
            }
            Err(err) => {
                self.status_notice = Some(format!("Failed to open {}: {err}", path.display()));
            }
        }
    }

    pub fn save_and_reload(&mut self) {
        let path = match &self.sketch_path {
            Some(p) => p.clone(),
            None => match ensure_default_sketch_file() {
                Ok(p) => {
                    self.sketch_path = Some(p.clone());
                    p
                }
                Err(err) => {
                    self.status_notice = Some(format!("Save failed: {err}"));
                    return;
                }
            },
        };

        let text = self.editor.to_text();
        match fs::write(&path, text) {
            Ok(()) => {
                self.editor.mark_clean();
                self.quit_confirm_pending = false;
                self.status_notice = Some(format!("Saved {}", self.display_filename()));
                self.trigger_build();
            }
            Err(err) => {
                self.status_notice = Some(format!("Save failed: {err}"));
            }
        }
    }

    pub fn create_new_sketch(&mut self) {
        let dir = self.explorer.my_sketches_root();
        match create_new_sketch_in(&dir) {
            Ok(path) => {
                self.explorer.refresh();
                self.open_file(path);
                self.focus = Pane::Code;
                self.status_notice = Some(format!("Created {}", self.display_filename()));
            }
            Err(err) => {
                self.status_notice = Some(format!("Could not create sketch: {err}"));
            }
        }
    }

    pub fn trigger_build(&mut self) {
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

    pub fn toggle_play_pause(&mut self) {
        if self.active_sketch.is_none() {
            return;
        }
        if self.paused_at_duration {
            self.restart_sketch();
            return;
        }
        self.playing = !self.playing;
        if self.playing {
            self.schedule_next_frame(Instant::now());
            self.status_notice = Some("Playback resumed".to_string());
        } else {
            self.next_frame_at = None;
            self.status_notice = Some("Playback paused (idle)".to_string());
        }
    }

    pub fn restart_sketch(&mut self) {
        if let Some(sketch) = self.active_sketch.as_mut() {
            match sketch.restart() {
                Ok(()) => {
                    let finished = sketch.runner.should_exit();
                    self.runtime_error = None;
                    self.sketch_logs.clear();
                    self.drain_sketch_logs();
                    self.paused_at_duration = finished;
                    self.playing = !finished;
                    if self.playing {
                        self.schedule_next_frame(Instant::now());
                    } else {
                        self.next_frame_at = None;
                    }
                    self.graphics_dirty = true;
                    self.status_notice = Some("Sketch restarted".to_string());
                }
                Err(err) => {
                    self.runtime_error = Some(err.to_string());
                    self.playing = false;
                    self.next_frame_at = None;
                }
            }
        } else {
            self.trigger_build();
        }
    }

    pub fn cycle_render_mode(&mut self) {
        let prev = self.active_protocol();
        self.render_mode = self.render_mode.next();
        let next = self.active_protocol();
        if prev == ActiveProtocol::Kitty && next != ActiveProtocol::Kitty {
            self.needs_kitty_clear = true;
        }
        self.graphics_dirty = true;
        self.status_notice = Some(format!(
            "Render mode: {} ({})",
            self.render_mode.label(),
            next.label()
        ));
    }

    /// Drains any pending compiler worker events. Returns `true` if UI state changed.
    pub fn poll_build_events(&mut self) -> bool {
        let mut changed = false;
        while let Ok(ev) = self.build_rx.try_recv() {
            changed = true;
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
                    self.output_scroll = 0;
                    self.build_state = BuildUiState::Ready { duration };

                    match ActiveSketch::from_wasm(wasm_bytes, assets_dir) {
                        Ok(sketch) => {
                            let finished_on_first = sketch.runner.should_exit();
                            self.active_sketch = Some(sketch);
                            self.runtime_error = None;
                            self.sketch_logs.clear();
                            self.drain_sketch_logs();
                            if finished_on_first {
                                self.playing = false;
                                self.paused_at_duration = true;
                                self.next_frame_at = None;
                            } else {
                                self.playing = true;
                                self.paused_at_duration = false;
                                self.schedule_next_frame(Instant::now());
                            }
                            self.graphics_dirty = true;
                            self.status_notice = Some(format!(
                                "Reloaded {} in {:.2}s",
                                self.display_filename(),
                                duration.as_secs_f32()
                            ));
                        }
                        Err(err) => {
                            self.runtime_error = Some(err.to_string());
                            self.playing = false;
                            self.next_frame_at = None;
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
                    self.output_scroll = 0;
                    self.build_state = BuildUiState::Failed { summary, duration };
                    self.status_notice = Some("Build failed — see Output pane".to_string());
                }
            }
        }
        changed
    }

    /// Advances the active sketch by one frame if due. Returns `true` if a new frame rendered.
    pub fn tick_frame(&mut self, now: Instant) -> bool {
        let Some(deadline) = self.next_frame_deadline() else {
            return false;
        };
        if now < deadline {
            return false;
        }
        let Some(sketch) = self.active_sketch.as_mut() else {
            self.next_frame_at = None;
            return false;
        };

        match sketch.runner.step() {
            Ok(()) => {
                sketch.frame_seq = sketch.frame_seq.wrapping_add(1);
                let finished = sketch.runner.should_exit();
                self.drain_sketch_logs();
                if finished {
                    self.playing = false;
                    self.paused_at_duration = true;
                    self.next_frame_at = None;
                } else {
                    self.schedule_next_frame(now);
                }
                self.graphics_dirty = true;
                true
            }
            Err(err) => {
                self.runtime_error = Some(err.to_string());
                self.playing = false;
                self.next_frame_at = None;
                true
            }
        }
    }

    fn schedule_next_frame(&mut self, now: Instant) {
        let fps = self
            .active_sketch
            .as_ref()
            .map(|s| s.runner.target_fps().max(1))
            .unwrap_or(60);
        let interval = Duration::from_secs_f64(1.0 / f64::from(fps));
        self.next_frame_at = Some(now + interval);
    }

    fn drain_sketch_logs(&mut self) {
        let Some(sketch) = self.active_sketch.as_mut() else {
            return;
        };
        for line in sketch.runner.take_logs() {
            if self.sketch_logs.len() >= MAX_LOG_LINES {
                self.sketch_logs.pop_front();
            }
            self.sketch_logs.push_back(line);
        }
    }

    /// Handles a terminal event. Returns `true` if the UI should redraw.
    pub fn handle_event(&mut self, event: Event) -> bool {
        match event {
            Event::Key(key) => self.handle_key(key),
            Event::Mouse(mouse) => self.handle_mouse(mouse),
            Event::Resize(_, _) => {
                if self.active_protocol() == ActiveProtocol::Kitty {
                    self.needs_kitty_clear = true;
                }
                self.graphics_dirty = true;
                true
            }
            Event::Paste(text) => {
                if self.focus == Pane::Code && !self.show_help {
                    self.editor.insert_str(&text);
                    self.status_notice = None;
                    return true;
                }
                false
            }
            _ => false,
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        if key.kind == KeyEventKind::Release {
            return false;
        }

        // Help overlay intercepts input until dismissed.
        if self.show_help {
            match key.code {
                KeyCode::Esc | KeyCode::F(1) | KeyCode::Char('?') | KeyCode::Char('q') => {
                    self.show_help = false;
                    self.graphics_dirty = true;
                    return true;
                }
                KeyCode::Char('h') | KeyCode::Char('/')
                    if has_primary_mod(key.modifiers) =>
                {
                    self.show_help = false;
                    self.graphics_dirty = true;
                    return true;
                }
                _ => return false,
            }
        }

        let primary = has_primary_mod(key.modifiers);
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);
        let alt = key.modifiers.contains(KeyModifiers::ALT);

        // Reset quit confirmation if user presses anything other than Ctrl/Cmd+Q.
        if !(primary && matches!(key.code, KeyCode::Char('q') | KeyCode::Char('Q'))) {
            self.quit_confirm_pending = false;
        }

        // Global shortcuts (ordinary non-modal controls).
        match key.code {
            KeyCode::F(1) => {
                self.open_help();
                return true;
            }
            KeyCode::F(6) => {
                self.focus = if shift {
                    self.focus.prev(self.explorer_visible)
                } else {
                    self.focus.next(self.explorer_visible)
                };
                self.status_notice = None;
                return true;
            }
            KeyCode::Char('h') | KeyCode::Char('/') if primary => {
                self.open_help();
                return true;
            }
            KeyCode::Char('s') | KeyCode::Char('S') if primary => {
                self.save_and_reload();
                return true;
            }
            KeyCode::Char('o') | KeyCode::Char('O') if primary => {
                self.explorer_visible = true;
                self.explorer.refresh();
                self.focus = Pane::Explorer;
                self.status_notice = Some("Explorer: arrows + Enter to open sketch".to_string());
                return true;
            }
            KeyCode::Char('n') | KeyCode::Char('N') if primary => {
                self.create_new_sketch();
                return true;
            }
            KeyCode::Char('b') | KeyCode::Char('B') if primary => {
                self.explorer_visible = !self.explorer_visible;
                if !self.explorer_visible && self.focus == Pane::Explorer {
                    self.focus = Pane::Code;
                }
                if self.active_protocol() == ActiveProtocol::Kitty {
                    self.needs_kitty_clear = true;
                }
                self.graphics_dirty = true;
                return true;
            }
            KeyCode::Char('q') | KeyCode::Char('Q') if primary => {
                if self.editor.is_dirty() && !self.quit_confirm_pending {
                    self.quit_confirm_pending = true;
                    self.status_notice = Some(
                        "Unsaved changes — press Ctrl+Q again to quit, or Ctrl+S to save"
                            .to_string(),
                    );
                } else {
                    self.should_quit = true;
                }
                return true;
            }
            KeyCode::Char('p') | KeyCode::Char('P') if primary => {
                self.toggle_play_pause();
                return true;
            }
            KeyCode::Char('r') | KeyCode::Char('R') if primary => {
                self.restart_sketch();
                return true;
            }
            KeyCode::Char('g') | KeyCode::Char('G') if primary => {
                self.cycle_render_mode();
                return true;
            }
            KeyCode::Char('w') | KeyCode::Char('W') if primary => {
                self.focus = self.focus.next(self.explorer_visible);
                self.status_notice = None;
                return true;
            }
            KeyCode::Char('1') if alt => {
                self.explorer_visible = true;
                self.focus = Pane::Explorer;
                return true;
            }
            KeyCode::Char('2') if alt => {
                self.focus = Pane::Code;
                return true;
            }
            KeyCode::Char('3') if alt => {
                self.focus = Pane::Preview;
                return true;
            }
            KeyCode::Char('4') if alt => {
                self.focus = Pane::Output;
                return true;
            }
            _ => {}
        }

        // Dispatch to focused pane.
        match self.focus {
            Pane::Code => self.handle_code_key(key),
            Pane::Explorer => self.handle_explorer_key(key),
            Pane::Preview => self.handle_preview_key(key),
            Pane::Output => self.handle_output_key(key),
        }
    }

    fn open_help(&mut self) {
        self.show_help = true;
        if self.active_protocol() == ActiveProtocol::Kitty {
            self.needs_kitty_clear = true;
        }
    }

    fn handle_code_key(&mut self, key: KeyEvent) -> bool {
        let primary = has_primary_mod(key.modifiers);
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let page_rows = self.layout.code_inner.height.saturating_sub(1).max(1) as usize;

        self.status_notice = None;

        if primary {
            match key.code {
                KeyCode::Char('z') | KeyCode::Char('Z') => {
                    if shift {
                        self.editor.redo();
                    } else {
                        self.editor.undo();
                    }
                    return true;
                }
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    self.editor.redo();
                    return true;
                }
                KeyCode::Char('a') | KeyCode::Char('A') => {
                    self.editor.select_all();
                    return true;
                }
                KeyCode::Char('c') | KeyCode::Char('C') => {
                    if self.editor.copy().is_some() {
                        self.status_notice = Some("Copied".to_string());
                    }
                    return true;
                }
                KeyCode::Char('x') | KeyCode::Char('X') => {
                    if self.editor.cut().is_some() {
                        self.status_notice = Some("Cut".to_string());
                    }
                    return true;
                }
                KeyCode::Char('v') | KeyCode::Char('V') => {
                    self.editor.paste();
                    return true;
                }
                KeyCode::Left => {
                    self.editor.move_word_left(shift);
                    return true;
                }
                KeyCode::Right => {
                    self.editor.move_word_right(shift);
                    return true;
                }
                KeyCode::Home => {
                    self.editor.set_cursor(0, 0, shift);
                    return true;
                }
                KeyCode::End => {
                    let last = self.editor.line_count().saturating_sub(1);
                    let col = self.editor.lines()[last].chars().count();
                    self.editor.set_cursor(last, col, shift);
                    return true;
                }
                _ => return false,
            }
        }

        match key.code {
            KeyCode::Left => {
                if alt {
                    self.editor.move_word_left(shift);
                } else {
                    self.editor.move_left(shift);
                }
            }
            KeyCode::Right => {
                if alt {
                    self.editor.move_word_right(shift);
                } else {
                    self.editor.move_right(shift);
                }
            }
            KeyCode::Up => self.editor.move_up(shift),
            KeyCode::Down => self.editor.move_down(shift),
            KeyCode::Home => self.editor.move_home(shift),
            KeyCode::End => self.editor.move_end(shift),
            KeyCode::PageUp => self.editor.move_page_up(page_rows, shift),
            KeyCode::PageDown => self.editor.move_page_down(page_rows, shift),
            KeyCode::Enter => self.editor.insert_newline(),
            KeyCode::Tab => self.editor.insert_tab(),
            KeyCode::Backspace => self.editor.backspace(),
            KeyCode::Delete => self.editor.delete(),
            KeyCode::Esc => self.editor.clear_selection(),
            KeyCode::Char(ch) if !alt => self.editor.insert_char(ch),
            _ => return false,
        }
        true
    }

    fn handle_explorer_key(&mut self, key: KeyEvent) -> bool {
        match key.code {
            KeyCode::Up => self.explorer.move_up(),
            KeyCode::Down => self.explorer.move_down(),
            KeyCode::Enter => {
                if let Some(path) = self.explorer.activate_selected() {
                    self.open_file(path);
                    self.focus = Pane::Code;
                }
            }
            KeyCode::Tab => {
                self.focus = self.focus.next(self.explorer_visible);
            }
            KeyCode::Esc => {
                self.focus = Pane::Code;
            }
            KeyCode::Char('?') => self.open_help(),
            _ => return false,
        }
        true
    }

    fn handle_preview_key(&mut self, key: KeyEvent) -> bool {
        match key.code {
            KeyCode::Char(' ') => self.toggle_play_pause(),
            KeyCode::Enter => self.restart_sketch(),
            KeyCode::Tab => self.focus = self.focus.next(self.explorer_visible),
            KeyCode::Esc => self.focus = Pane::Code,
            KeyCode::Char('?') => self.open_help(),
            _ => return false,
        }
        true
    }

    fn handle_output_key(&mut self, key: KeyEvent) -> bool {
        match key.code {
            KeyCode::Up => self.output_scroll = self.output_scroll.saturating_sub(1),
            KeyCode::Down => self.output_scroll = self.output_scroll.saturating_add(1),
            KeyCode::PageUp => self.output_scroll = self.output_scroll.saturating_sub(10),
            KeyCode::PageDown => self.output_scroll = self.output_scroll.saturating_add(10),
            KeyCode::Home => self.output_scroll = 0,
            KeyCode::Tab => self.focus = self.focus.next(self.explorer_visible),
            KeyCode::Esc => self.focus = Pane::Code,
            KeyCode::Char('?') => self.open_help(),
            _ => return false,
        }
        true
    }

    fn handle_mouse(&mut self, mouse: MouseEvent) -> bool {
        if self.show_help {
            if matches!(mouse.kind, MouseEventKind::Down(MouseButton::Left)) {
                self.show_help = false;
                self.graphics_dirty = true;
                return true;
            }
            return false;
        }

        let pos = (mouse.column, mouse.row);
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                if let Some(exp_rect) = self.layout.explorer {
                    if rect_contains(exp_rect, pos) {
                        self.focus = Pane::Explorer;
                        if let Some(inner) = self.layout.explorer_inner {
                            if rect_contains(inner, pos) {
                                let row_idx = self.explorer.scroll_offset()
                                    + (mouse.row - inner.y) as usize;
                                self.explorer.select_index(row_idx);
                                if let Some(path) = self.explorer.activate_selected() {
                                    self.open_file(path);
                                    self.focus = Pane::Code;
                                }
                            }
                        }
                        return true;
                    }
                }
                if rect_contains(self.layout.code, pos) {
                    self.focus = Pane::Code;
                    let inner = self.layout.code_inner;
                    if rect_contains(inner, pos) {
                        let row = self.editor.scroll_row() + (mouse.row - inner.y) as usize;
                        let rel_x = mouse.column.saturating_sub(inner.x);
                        let col_in_text = rel_x.saturating_sub(self.layout.code_gutter_width);
                        let col = self.editor.scroll_col() + col_in_text as usize;
                        self.editor.set_cursor(row, col, false);
                    }
                    return true;
                }
                if rect_contains(self.layout.preview, pos) {
                    self.focus = Pane::Preview;
                    return true;
                }
                if rect_contains(self.layout.output, pos) {
                    self.focus = Pane::Output;
                    return true;
                }
                false
            }
            MouseEventKind::ScrollUp => {
                if rect_contains(self.layout.code, pos) {
                    self.editor.scroll_by(-3);
                    true
                } else if rect_contains(self.layout.output, pos) {
                    self.output_scroll = self.output_scroll.saturating_sub(3);
                    true
                } else if self
                    .layout
                    .explorer
                    .is_some_and(|r| rect_contains(r, pos))
                {
                    self.explorer.move_up();
                    true
                } else {
                    false
                }
            }
            MouseEventKind::ScrollDown => {
                if rect_contains(self.layout.code, pos) {
                    self.editor.scroll_by(3);
                    true
                } else if rect_contains(self.layout.output, pos) {
                    self.output_scroll = self.output_scroll.saturating_add(3);
                    true
                } else if self
                    .layout
                    .explorer
                    .is_some_and(|r| rect_contains(r, pos))
                {
                    self.explorer.move_down();
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    pub fn output_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if let Some(err) = &self.runtime_error {
            lines.push(format!("runtime error: {err}"));
            lines.push(String::new());
        }
        if !self.compiler_output.trim().is_empty() {
            for l in self.compiler_output.lines() {
                lines.push(l.to_string());
            }
        }
        if !self.sketch_logs.is_empty() {
            if !lines.is_empty() {
                lines.push("── sketch stdout ──".to_string());
            }
            for l in &self.sketch_logs {
                lines.push(l.clone());
            }
        }
        if lines.is_empty() {
            lines.push("No errors or output.".to_string());
        }
        lines
    }
}

fn has_primary_mod(modifiers: KeyModifiers) -> bool {
    modifiers.contains(KeyModifiers::CONTROL) || modifiers.contains(KeyModifiers::SUPER)
}

fn rect_contains(rect: Rect, (x, y): (u16, u16)) -> bool {
    x >= rect.x
        && x < rect.x.saturating_add(rect.width)
        && y >= rect.y
        && y < rect.y.saturating_add(rect.height)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent::new(code, modifiers)
    }

    #[test]
    fn ordinary_editing_and_shortcuts_without_modes() {
        let temp = tempfile::tempdir().expect("tempdir");
        let explorer = FileExplorer::from_roots(temp.path().to_path_buf(), None);
        let mut app = TuiApp::for_test(explorer, "fn main() {}\n");

        // Direct typing works immediately (no insert mode required).
        app.handle_key(key(KeyCode::Char('/'), KeyModifiers::NONE));
        app.handle_key(key(KeyCode::Char('/'), KeyModifiers::NONE));
        assert!(app.editor.lines()[0].starts_with("//fn main"));

        // Ctrl+Q asks for confirmation when dirty, second Ctrl+Q quits.
        app.handle_key(key(KeyCode::Char('q'), KeyModifiers::CONTROL));
        assert!(!app.should_quit);
        assert!(app.quit_confirm_pending);
        app.handle_key(key(KeyCode::Char('q'), KeyModifiers::CONTROL));
        assert!(app.should_quit);
    }

    #[test]
    fn help_overlay_and_new_sketch_shortcuts() {
        let temp = tempfile::tempdir().expect("tempdir");
        let explorer = FileExplorer::from_roots(temp.path().to_path_buf(), None);
        let mut app = TuiApp::for_test(explorer, "");

        // F1 toggles help overlay; Esc closes it.
        app.handle_key(key(KeyCode::F(1), KeyModifiers::NONE));
        assert!(app.show_help);
        app.handle_key(key(KeyCode::Esc, KeyModifiers::NONE));
        assert!(!app.show_help);

        // Ctrl+N creates sketch_1.rs in my sketches/ and opens it.
        app.handle_key(key(KeyCode::Char('n'), KeyModifiers::CONTROL));
        assert_eq!(app.display_filename(), "sketch_1.rs");
        assert!(temp.path().join("sketch_1.rs").is_file());
    }

    #[test]
    fn idle_app_has_no_frame_deadline() {
        let temp = tempfile::tempdir().expect("tempdir");
        let explorer = FileExplorer::from_roots(temp.path().to_path_buf(), None);
        let app = TuiApp::for_test(explorer, "");
        assert!(app.next_frame_deadline().is_none());
    }
}

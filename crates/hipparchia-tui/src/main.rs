use crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use hipparchia_tui::app::{Pane, TuiApp};
use hipparchia_tui::graphics::detect::detect_terminal_caps;
use hipparchia_tui::graphics::kitty::{encode_kitty_frame, KITTY_CLEAR_SEQ};
use hipparchia_tui::graphics::sixel::encode_sixel_frame;
use hipparchia_tui::graphics::{fit_rect_in_cells, ActiveProtocol, RenderMode};
use hipparchia_tui::ui;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::Rect;
use ratatui::Terminal;
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Instant;

enum LoopEvent {
    Terminal(Event),
    BuildWake,
    InputClosed,
}

#[derive(Debug, Default)]
struct CliArgs {
    sketch_path: Option<PathBuf>,
    render_mode: RenderMode,
    print_help: bool,
}

fn parse_args() -> Result<CliArgs, String> {
    let mut args = std::env::args().skip(1);
    let mut out = CliArgs::default();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                out.print_help = true;
                return Ok(out);
            }
            "--render" => {
                let Some(val) = args.next() else {
                    return Err("--render requires a value: auto|kitty|sixel|halfblock".into());
                };
                out.render_mode = RenderMode::parse(&val).ok_or_else(|| {
                    format!("unknown --render value `{val}` (expected auto|kitty|sixel|halfblock)")
                })?;
            }
            other if other.starts_with("--render=") => {
                let val = &other["--render=".len()..];
                out.render_mode = RenderMode::parse(val).ok_or_else(|| {
                    format!("unknown --render value `{val}` (expected auto|kitty|sixel|halfblock)")
                })?;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown flag `{other}` (use --help)"));
            }
            path => {
                out.sketch_path = Some(PathBuf::from(path));
            }
        }
    }
    Ok(out)
}

fn print_usage() {
    println!(
        "hipparchia-tui — minimalist terminal editor & live wasm preview for Hipparchia\n\n\
         USAGE:\n    \
         hipparchia-tui [OPTIONS] [SKETCH.rs]\n\n\
         OPTIONS:\n    \
         --render <auto|kitty|sixel|halfblock>   Select preview renderer (default: auto)\n    \
         -h, --help                              Show this help message"
    );
}

fn restore_terminal() {
    let _ = disable_raw_mode();
    let mut stdout = io::stdout();
    let _ = stdout.write_all(KITTY_CLEAR_SEQ.as_bytes());
    let _ = execute!(stdout, DisableMouseCapture, LeaveAlternateScreen);
    let _ = stdout.flush();
}

fn main() -> io::Result<()> {
    let cli = match parse_args() {
        Ok(args) => args,
        Err(msg) => {
            eprintln!("error: {msg}");
            std::process::exit(2);
        }
    };

    if cli.print_help {
        print_usage();
        return Ok(());
    }

    // Install panic hook so terminal state is always restored cleanly.
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_terminal();
        prev_hook(info);
    }));

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;

    // Detect Kitty/Sixel/HalfBlock capabilities while in raw mode so probe
    // responses are consumed silently without leaking to the screen.
    let caps = detect_terminal_caps();

    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;

    let (loop_tx, loop_rx) = mpsc::channel::<LoopEvent>();
    let build_wake_tx = loop_tx.clone();
    let mut app = TuiApp::new(cli.sketch_path, caps, cli.render_mode, move || {
        let _ = build_wake_tx.send(LoopEvent::BuildWake);
    });

    // Dedicated blocking terminal input reader so the main loop can sleep with
    // zero CPU when idle instead of polling in a busy loop.
    let input_tx = loop_tx;
    let _input_thread = thread::Builder::new()
        .name("hipparchia-tui-input".into())
        .spawn(move || loop {
            match event::read() {
                Ok(ev) => {
                    if input_tx.send(LoopEvent::Terminal(ev)).is_err() {
                        break;
                    }
                }
                Err(_) => {
                    let _ = input_tx.send(LoopEvent::InputClosed);
                    break;
                }
            }
        });

    let mut last_drawn_graphics: Option<(ActiveProtocol, u64, Rect)> = None;
    let mut needs_redraw = true;

    let run_result: io::Result<()> = loop {
        if needs_redraw {
            if let Err(err) = terminal.draw(|f| ui::render(f, &mut app)) {
                break Err(err);
            }

            if let Err(err) = flush_external_graphics(&mut app, &mut last_drawn_graphics) {
                break Err(err);
            }
            needs_redraw = false;
        }

        if app.should_quit {
            break Ok(());
        }

        // Permacomputing idle loop:
        // - If animating, sleep until the exact next frame deadline or an input/build event.
        // - If idle (paused, finished, or waiting), block completely with 0.0% CPU.
        let recv_result = match app.next_frame_deadline() {
            Some(deadline) => {
                let wait = deadline.saturating_duration_since(Instant::now());
                loop_rx.recv_timeout(wait)
            }
            None => loop_rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };

        match recv_result {
            Ok(first_ev) => {
                if handle_loop_event(&mut app, first_ev) {
                    needs_redraw = true;
                }
                // Coalesce burst input/build events before redrawing once.
                while let Ok(ev) = loop_rx.try_recv() {
                    if handle_loop_event(&mut app, ev) {
                        needs_redraw = true;
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break Ok(()),
        }

        if app.tick_frame(Instant::now()) {
            needs_redraw = true;
        }
    };

    restore_terminal();
    run_result
}

fn handle_loop_event(app: &mut TuiApp, ev: LoopEvent) -> bool {
    match ev {
        LoopEvent::Terminal(term_ev) => app.handle_event(term_ev),
        LoopEvent::BuildWake => app.poll_build_events(),
        LoopEvent::InputClosed => {
            app.should_quit = true;
            true
        }
    }
}

fn flush_external_graphics(
    app: &mut TuiApp,
    last_drawn: &mut Option<(ActiveProtocol, u64, Rect)>,
) -> io::Result<()> {
    let mut stdout = io::stdout();

    if app.needs_kitty_clear {
        stdout.write_all(KITTY_CLEAR_SEQ.as_bytes())?;
        app.needs_kitty_clear = false;
        *last_drawn = None;
    }

    let proto = app.active_protocol();
    if proto == ActiveProtocol::HalfBlock || app.show_help {
        return Ok(());
    }

    let inner = app.layout.preview_inner;
    if inner.width == 0 || inner.height == 0 {
        return Ok(());
    }

    let Some((canvas, seq)) = app.current_frame() else {
        return Ok(());
    };

    let target = fit_rect_in_cells(inner, canvas.width, canvas.height, app.caps.cell_px, false);
    if target.width == 0 || target.height == 0 {
        return Ok(());
    }

    let key = (proto, seq, target);
    if !app.graphics_dirty && *last_drawn == Some(key) {
        return Ok(());
    }

    let payload = match proto {
        ActiveProtocol::Kitty => encode_kitty_frame(canvas.rgba, canvas.width, canvas.height, target),
        ActiveProtocol::Sixel => {
            encode_sixel_frame(canvas.rgba, canvas.width, canvas.height, target, app.caps.cell_px)
        }
        ActiveProtocol::HalfBlock => return Ok(()),
    };

    if !payload.is_empty() {
        // Save cursor, emit graphics payload, restore cursor so ratatui's
        // hardware cursor stays positioned cleanly inside the code pane.
        stdout.write_all(b"\x1b7")?;
        stdout.write_all(payload.as_bytes())?;
        stdout.write_all(b"\x1b8")?;
        if app.focus == Pane::Code {
            stdout.write_all(b"\x1b[?25h")?;
        }
        stdout.flush()?;
    }

    *last_drawn = Some(key);
    app.graphics_dirty = false;
    Ok(())
}

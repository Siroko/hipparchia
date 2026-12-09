use super::{ActiveProtocol, ColorDepth, TerminalCaps};
use std::env;
#[cfg(unix)]
use std::io::{self, Write};
use std::time::Duration;
#[cfg(unix)]
use std::time::Instant;

const PROBE_TIMEOUT: Duration = Duration::from_millis(80);

/// Detects terminal graphics protocol (Kitty > Sixel > HalfBlock), color depth,
/// and cell pixel geometry. Must be called AFTER raw mode is enabled so any
/// escape responses from the terminal are read silently and never echoed.
pub fn detect_terminal_caps() -> TerminalCaps {
    let cell_px = query_cell_pixel_size().unwrap_or((8, 16));
    let in_multiplexer = env::var_os("TMUX").is_some() || env::var_os("STY").is_some();
    let color_depth = detect_color_depth();

    let probe_response = if !in_multiplexer {
        probe_terminal_escape_responses(PROBE_TIMEOUT)
    } else {
        String::new()
    };

    let detected_protocol = parse_probe_and_env(&probe_response, in_multiplexer);

    TerminalCaps {
        detected_protocol,
        color_depth,
        cell_px,
        in_multiplexer,
    }
}

fn query_cell_pixel_size() -> Option<(u16, u16)> {
    let ws = crossterm::terminal::window_size().ok()?;
    if ws.columns == 0 || ws.rows == 0 || ws.width == 0 || ws.height == 0 {
        return None;
    }
    let cw = (ws.width / ws.columns).clamp(4, 64);
    let ch = (ws.height / ws.rows).clamp(8, 128);
    Some((cw, ch))
}

fn detect_color_depth() -> ColorDepth {
    if let Ok(colorterm) = env::var("COLORTERM") {
        let lower = colorterm.to_ascii_lowercase();
        if lower.contains("truecolor") || lower.contains("24bit") {
            return ColorDepth::TrueColor;
        }
    }
    if env::var_os("WT_SESSION").is_some()
        || env::var_os("KITTY_WINDOW_ID").is_some()
        || env::var_os("GHOSTTY_RESOURCES_DIR").is_some()
        || env::var_os("WEZTERM_EXECUTABLE").is_some()
        || env::var_os("ITERM_SESSION_ID").is_some()
    {
        return ColorDepth::TrueColor;
    }
    if let Ok(tp) = env::var("TERM_PROGRAM") {
        let lower = tp.to_ascii_lowercase();
        if matches!(
            lower.as_str(),
            "vscode" | "wezterm" | "ghostty" | "iterm.app" | "alacritty" | "warpterminal" | "rio"
        ) {
            return ColorDepth::TrueColor;
        }
    }
    ColorDepth::Ansi256
}

/// Pure parsing logic combining live probe responses with safe environment hints.
pub fn parse_probe_and_env(probe_response: &str, in_multiplexer: bool) -> ActiveProtocol {
    if probe_response.contains("\x1b_Gi=31;OK") {
        return ActiveProtocol::Kitty;
    }
    if da1_reports_sixel(probe_response) {
        return ActiveProtocol::Sixel;
    }

    if in_multiplexer {
        return ActiveProtocol::HalfBlock;
    }

    let term_program = env::var("TERM_PROGRAM")
        .unwrap_or_default()
        .to_ascii_lowercase();
    let term = env::var("TERM").unwrap_or_default().to_ascii_lowercase();

    if env::var_os("KITTY_WINDOW_ID").is_some()
        || env::var_os("GHOSTTY_RESOURCES_DIR").is_some()
        || term_program == "ghostty"
        || term.contains("xterm-kitty")
        || term.contains("xterm-ghostty")
    {
        return ActiveProtocol::Kitty;
    }

    if env::var_os("WEZTERM_EXECUTABLE").is_some() || term_program == "wezterm" {
        return ActiveProtocol::Kitty;
    }

    ActiveProtocol::HalfBlock
}

/// Checks whether a Primary Device Attributes response (`\x1b[?...c`) includes
/// attribute `4` (Sixel graphics).
pub fn da1_reports_sixel(response: &str) -> bool {
    let mut rest = response;
    while let Some(idx) = rest.find("\x1b[?") {
        let after = &rest[idx + 3..];
        let Some(end) = after.find('c') else {
            break;
        };
        let params = &after[..end];
        if params.split(';').any(|p| p == "4") {
            return true;
        }
        rest = &after[end + 1..];
    }
    false
}

#[cfg(unix)]
fn probe_terminal_escape_responses(timeout: Duration) -> String {
    use std::os::fd::AsRawFd;

    let stdin_fd = io::stdin().as_raw_fd();
    if unsafe { libc::isatty(stdin_fd) } == 0 {
        return String::new();
    }

    // Send a 1x1 Kitty graphics query (id=31) followed by Primary Device Attributes (DA1).
    let mut stdout = io::stdout();
    if stdout
        .write_all(b"\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\\x1b[c")
        .is_err()
    {
        return String::new();
    }
    let _ = stdout.flush();

    let deadline = Instant::now() + timeout;
    let mut buf = Vec::with_capacity(128);
    let mut tmp = [0u8; 64];

    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        let mut pfd = libc::pollfd {
            fd: stdin_fd,
            events: libc::POLLIN,
            revents: 0,
        };
        let timeout_ms = remaining.as_millis().min(i32::MAX as u128) as libc::c_int;
        let ready = unsafe { libc::poll(&mut pfd, 1, timeout_ms) };
        if ready <= 0 {
            break;
        }
        if (pfd.revents & libc::POLLIN) != 0 {
            let n = unsafe {
                libc::read(
                    stdin_fd,
                    tmp.as_mut_ptr() as *mut libc::c_void,
                    tmp.len(),
                )
            };
            if n <= 0 {
                break;
            }
            buf.extend_from_slice(&tmp[..n as usize]);
            let text = String::from_utf8_lossy(&buf);
            if da1_complete(&text) {
                break;
            }
        }
    }

    String::from_utf8_lossy(&buf).into_owned()
}

#[cfg(not(unix))]
fn probe_terminal_escape_responses(_timeout: Duration) -> String {
    String::new()
}

#[cfg(unix)]
fn da1_complete(text: &str) -> bool {
    if let Some(idx) = text.find("\x1b[?") {
        text[idx + 3..].contains('c')
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_kitty_from_probe_ok() {
        let resp = "\x1b_Gi=31;OK\x1b\\\x1b[?62;4;22c";
        assert_eq!(parse_probe_and_env(resp, false), ActiveProtocol::Kitty);
    }

    #[test]
    fn detects_sixel_from_da1_param_4() {
        let resp = "\x1b[?62;1;4;6;22c";
        assert!(da1_reports_sixel(resp));
        assert_eq!(parse_probe_and_env(resp, false), ActiveProtocol::Sixel);
    }

    #[test]
    fn ignores_non_sixel_da1_like_42() {
        let resp = "\x1b[?62;42;14c";
        assert!(!da1_reports_sixel(resp));
    }

    #[test]
    fn multiplexer_falls_back_to_halfblock_without_probe_ok() {
        assert_eq!(parse_probe_and_env("", true), ActiveProtocol::HalfBlock);
    }
}

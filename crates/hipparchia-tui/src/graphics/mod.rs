pub mod detect;
pub mod halfblock;
pub mod kitty;
pub mod sixel;

use ratatui::layout::Rect;

/// User-selected rendering mode (CLI flag or runtime toggle).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RenderMode {
    #[default]
    Auto,
    Kitty,
    Sixel,
    HalfBlock,
}

impl RenderMode {
    pub fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "auto" => Some(Self::Auto),
            "kitty" => Some(Self::Kitty),
            "sixel" => Some(Self::Sixel),
            "halfblock" | "half-block" | "blocks" => Some(Self::HalfBlock),
            _ => None,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Auto => Self::Kitty,
            Self::Kitty => Self::Sixel,
            Self::Sixel => Self::HalfBlock,
            Self::HalfBlock => Self::Auto,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Kitty => "kitty",
            Self::Sixel => "sixel",
            Self::HalfBlock => "halfblock",
        }
    }
}

/// Concrete graphics protocol currently active for rendering the 128x128 canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveProtocol {
    Kitty,
    Sixel,
    HalfBlock,
}

impl ActiveProtocol {
    pub fn label(self) -> &'static str {
        match self {
            Self::Kitty => "kitty",
            Self::Sixel => "sixel",
            Self::HalfBlock => "halfblock",
        }
    }
}

/// Color fidelity supported by the host terminal for character-cell rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorDepth {
    TrueColor,
    Ansi256,
}

/// Detected terminal graphics and color capabilities.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalCaps {
    pub detected_protocol: ActiveProtocol,
    pub color_depth: ColorDepth,
    /// Estimated pixel dimensions `(width, height)` of one terminal cell.
    pub cell_px: (u16, u16),
    pub in_multiplexer: bool,
}

impl TerminalCaps {
    pub fn resolve_protocol(&self, mode: RenderMode) -> ActiveProtocol {
        match mode {
            RenderMode::Auto => self.detected_protocol,
            RenderMode::Kitty => ActiveProtocol::Kitty,
            RenderMode::Sixel => ActiveProtocol::Sixel,
            RenderMode::HalfBlock => ActiveProtocol::HalfBlock,
        }
    }
}

impl Default for TerminalCaps {
    fn default() -> Self {
        Self {
            detected_protocol: ActiveProtocol::HalfBlock,
            color_depth: ColorDepth::TrueColor,
            cell_px: (8, 16),
            in_multiplexer: false,
        }
    }
}

/// Computes a centered, aspect-ratio-preserving sub-rectangle in terminal cells
/// for displaying a `src_w x src_h` sketch inside `area`.
///
/// When `cap_to_source_halfcells` is true (half-block mode), the rectangle is
/// capped to at most `src_w` columns and `src_h.div_ceil(2)` rows so pixels stay
/// 1:1 with half-cells on huge terminals.
pub fn fit_rect_in_cells(
    area: Rect,
    src_w: u32,
    src_h: u32,
    cell_px: (u16, u16),
    cap_to_source_halfcells: bool,
) -> Rect {
    if area.width == 0 || area.height == 0 || src_w == 0 || src_h == 0 {
        return Rect::new(area.x, area.y, 0, 0);
    }

    let cw = f64::from(cell_px.0.max(1));
    let ch = f64::from(cell_px.1.max(1));

    let max_cols = if cap_to_source_halfcells {
        u32::from(area.width).min(src_w)
    } else {
        u32::from(area.width)
    };
    let max_rows = if cap_to_source_halfcells {
        u32::from(area.height).min(src_h.div_ceil(2))
    } else {
        u32::from(area.height)
    };

    if max_cols == 0 || max_rows == 0 {
        return Rect::new(area.x, area.y, 0, 0);
    }

    let avail_px_w = f64::from(max_cols) * cw;
    let avail_px_h = f64::from(max_rows) * ch;
    let scale = (avail_px_w / f64::from(src_w)).min(avail_px_h / f64::from(src_h));

    let cols = ((f64::from(src_w) * scale) / cw).round().max(1.0) as u32;
    let rows = ((f64::from(src_h) * scale) / ch).round().max(1.0) as u32;

    let cols = cols.min(max_cols) as u16;
    let rows = rows.min(max_rows) as u16;

    let offset_x = (area.width.saturating_sub(cols)) / 2;
    let offset_y = (area.height.saturating_sub(rows)) / 2;

    Rect::new(area.x + offset_x, area.y + offset_y, cols, rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn square_canvas_fits_2_to_1_cells_preserving_aspect() {
        // 8x16 cells: 40 cols x 20 rows = 320x320 px (square)
        let area = Rect::new(10, 5, 60, 20);
        let fitted = fit_rect_in_cells(area, 128, 128, (8, 16), true);
        assert_eq!(fitted.width, 40);
        assert_eq!(fitted.height, 20);
        assert_eq!(fitted.x, 20); // centered horizontally
        assert_eq!(fitted.y, 5);
    }

    #[test]
    fn halfblock_caps_at_128_by_64_on_huge_terminals() {
        let area = Rect::new(0, 0, 200, 100);
        let fitted = fit_rect_in_cells(area, 128, 128, (8, 16), true);
        assert_eq!(fitted.width, 128);
        assert_eq!(fitted.height, 64);
    }
}

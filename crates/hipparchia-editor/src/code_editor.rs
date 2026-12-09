use crate::diagnostics::{CompilerDiagnostic, DiagnosticSeverity};
use crate::syntax::{line_col_to_char_index, RustSyntaxHighlighter};
use eframe::egui::{
    self,
    text::{CCursor, CCursorRange},
    Align, Align2, Color32, FontId, Margin, Pos2, Rect, RichText, ScrollArea, Sense, Stroke,
    TextEdit, Vec2,
};

const CODE_FONT_SIZE: f32 = 13.0;
const EDITOR_ID_SALT: &str = "hipparchia_code_text_edit";

/// Outcome returned by [`show_code_editor`] for the current frame.
#[derive(Debug, Default)]
pub struct CodeEditorResult {
    /// True if editable sketch text was modified this frame.
    pub changed: bool,
    /// True if a pending jump-to-line request was fulfilled this frame.
    pub jump_applied: bool,
}

/// Renders the Rust code editor with syntax highlighting, a line-number gutter,
/// inline error/warning markers with hover tooltips, and jump-to-line support.
#[allow(clippy::too_many_arguments)]
pub fn show_code_editor(
    ui: &mut egui::Ui,
    code: &mut String,
    read_only: bool,
    diagnostics: &[CompilerDiagnostic],
    highlighter: &mut RustSyntaxHighlighter,
    pending_jump: Option<(usize, usize)>,
    highlighted_line: Option<usize>,
) -> CodeEditorResult {
    let mut result = CodeEditorResult::default();
    let dark_mode = ui.visuals().dark_mode;
    let line_count = code.lines().count().max(1);
    let digits = line_count.to_string().len().max(2);
    // Reserve space for diagnostic dot + right-aligned line number + padding.
    let gutter_width = (22.0 + digits as f32 * 8.5 + 10.0).max(52.0);
    let min_editor_height = ui.available_height().max(200.0);

    let gutter_bg = if dark_mode {
        Color32::from_gray(24)
    } else {
        Color32::from_gray(242)
    };
    let gutter_sep = if dark_mode {
        Color32::from_gray(52)
    } else {
        Color32::from_gray(210)
    };
    let line_num_color = if dark_mode {
        Color32::from_gray(120)
    } else {
        Color32::from_gray(135)
    };

    ScrollArea::vertical()
        .id_salt("hipparchia_code_scroll_v")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let outer_top = ui.cursor().top();
            let outer_left = ui.cursor().left();

            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;

                // Reserve horizontal space for the gutter; we paint the gutter
                // after TextEdit so row Y coordinates match the rendered galley exactly.
                let (gutter_placeholder, _) =
                    ui.allocate_exact_size(Vec2::new(gutter_width, 1.0), Sense::hover());

                let mut layouter =
                    |ui: &egui::Ui, buf: &dyn egui::TextBuffer, _wrap_width: f32| {
                        let job = highlighter.layout_job(
                            buf.as_str(),
                            diagnostics,
                            ui.visuals().dark_mode,
                            highlighted_line,
                            CODE_FONT_SIZE,
                        );
                        ui.fonts_mut(|f| f.layout_job(job))
                    };

                let editor_id = ui.make_persistent_id(EDITOR_ID_SALT);
                let text_output = ScrollArea::horizontal()
                    .id_salt("hipparchia_code_scroll_h")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let available_w = ui.available_width().max(200.0);
                        if read_only {
                            let mut read_only_view = code.as_str();
                            TextEdit::multiline(&mut read_only_view)
                                .id(editor_id)
                                .font(FontId::monospace(CODE_FONT_SIZE))
                                .desired_width(f32::INFINITY)
                                .min_size(Vec2::new(available_w, min_editor_height))
                                .frame(egui::Frame::NONE)
                                .margin(Margin::symmetric(8, 4))
                                .layouter(&mut layouter)
                                .show(ui)
                        } else {
                            TextEdit::multiline(code)
                                .id(editor_id)
                                .font(FontId::monospace(CODE_FONT_SIZE))
                                .desired_width(f32::INFINITY)
                                .min_size(Vec2::new(available_w, min_editor_height))
                                .frame(egui::Frame::NONE)
                                .margin(Margin::symmetric(8, 4))
                                .lock_focus(true)
                                .layouter(&mut layouter)
                                .show(ui)
                        }
                    })
                    .inner;

                if !read_only && text_output.response.changed() {
                    result.changed = true;
                }

                // Compute exact gutter bounding box aligned to the TextEdit height.
                let gutter_bottom = text_output
                    .response
                    .rect
                    .bottom()
                    .max(outer_top + min_editor_height);
                let gutter_rect = Rect::from_min_max(
                    Pos2::new(outer_left.min(gutter_placeholder.left()), outer_top),
                    Pos2::new(outer_left + gutter_width, gutter_bottom),
                );

                let painter = ui.painter();
                painter.rect_filled(gutter_rect, 0.0, gutter_bg);
                painter.line_segment(
                    [
                        Pos2::new(gutter_rect.right() - 0.5, gutter_rect.top()),
                        Pos2::new(gutter_rect.right() - 0.5, gutter_rect.bottom()),
                    ],
                    Stroke::new(1.0, gutter_sep),
                );

                // Paint each logical line number + diagnostic gutter marker aligned to galley rows.
                let mut clicked_line: Option<usize> = None;
                let clip_rect = ui.clip_rect();
                let num_font = FontId::monospace(CODE_FONT_SIZE - 1.0);

                for (row_idx, placed_row) in text_output.galley.rows.iter().enumerate() {
                    let line_no = row_idx + 1;
                    let row_rect = placed_row.rect();
                    let min_y = text_output.galley_pos.y + row_rect.min.y;
                    let max_y = text_output.galley_pos.y + row_rect.max.y;

                    // Skip rows completely outside the visible clip region.
                    if max_y < clip_rect.top() - 40.0 || min_y > clip_rect.bottom() + 40.0 {
                        continue;
                    }

                    let row_gutter_rect = Rect::from_min_max(
                        Pos2::new(gutter_rect.left(), min_y),
                        Pos2::new(gutter_rect.right() - 1.0, max_y),
                    );

                    let line_diags: Vec<&CompilerDiagnostic> = diagnostics
                        .iter()
                        .filter(|d| line_no >= d.line_start && line_no <= d.line_end)
                        .collect();
                    let worst_sev = line_diags.iter().map(|d| d.severity).min();

                    // Row highlight in gutter for diagnostics or jump target
                    if highlighted_line == Some(line_no) {
                        painter.rect_filled(
                            row_gutter_rect,
                            0.0,
                            Color32::from_rgba_unmultiplied(70, 130, 220, 70),
                        );
                    } else if let Some(sev) = worst_sev {
                        let tint = match sev {
                            DiagnosticSeverity::Error => {
                                Color32::from_rgba_unmultiplied(220, 60, 60, 46)
                            }
                            DiagnosticSeverity::Warning => {
                                Color32::from_rgba_unmultiplied(230, 175, 45, 38)
                            }
                            _ => Color32::TRANSPARENT,
                        };
                        if tint != Color32::TRANSPARENT {
                            painter.rect_filled(row_gutter_rect, 0.0, tint);
                        }
                    }

                    // Diagnostic dot marker on the left edge of the gutter
                    if let Some(sev) = worst_sev {
                        let marker_color = severity_color(sev);
                        let center = Pos2::new(
                            row_gutter_rect.left() + 10.0,
                            row_gutter_rect.center().y,
                        );
                        painter.circle_filled(center, 4.0, marker_color);
                    }

                    // Right-aligned line number
                    let num_color = match worst_sev {
                        Some(DiagnosticSeverity::Error) => Color32::from_rgb(245, 115, 115),
                        Some(DiagnosticSeverity::Warning) => Color32::from_rgb(240, 195, 85),
                        _ => line_num_color,
                    };
                    painter.text(
                        Pos2::new(row_gutter_rect.right() - 8.0, row_gutter_rect.center().y),
                        Align2::RIGHT_CENTER,
                        line_no.to_string(),
                        num_font.clone(),
                        num_color,
                    );

                    // Hover tooltip + click-to-jump for gutter lines
                    let row_resp = ui.interact(
                        row_gutter_rect,
                        ui.make_persistent_id(("hipparchia_gutter_line", line_no)),
                        Sense::hover().union(Sense::click()),
                    );
                    if row_resp.clicked() {
                        clicked_line = Some(line_no);
                    }
                    if !line_diags.is_empty() {
                        row_resp.on_hover_ui(|ui| {
                            ui.set_max_width(460.0);
                            for (i, diag) in line_diags.iter().enumerate() {
                                if i > 0 {
                                    ui.separator();
                                }
                                ui.horizontal_wrapped(|ui| {
                                    ui.colored_label(
                                        severity_color(diag.severity),
                                        RichText::new(diag.severity.label().to_uppercase())
                                            .strong()
                                            .small(),
                                    );
                                    ui.label(
                                        RichText::new(diag.display_headline())
                                            .strong()
                                            .monospace(),
                                    );
                                });
                                if let Some(label) = &diag.label {
                                    if !label.is_empty() && label != &diag.message {
                                        ui.label(RichText::new(label).monospace().small());
                                    }
                                }
                                for note in &diag.notes {
                                    ui.label(RichText::new(note).monospace().small().weak());
                                }
                            }
                        });
                    }
                }

                // Fulfill jump-to-line (either from clicking a diagnostic in the output panel
                // or clicking a gutter line number).
                let jump_target = pending_jump.or_else(|| clicked_line.map(|line| (line, 1)));
                if let Some((target_line, target_col)) = jump_target {
                    let char_idx = line_col_to_char_index(code, target_line, target_col);
                    let mut state = text_output.state.clone();
                    state
                        .cursor
                        .set_char_range(Some(CCursorRange::one(CCursor::new(char_idx))));
                    state.store(ui.ctx(), text_output.response.id);
                    ui.ctx()
                        .memory_mut(|m| m.request_focus(text_output.response.id));

                    let row_idx = target_line
                        .saturating_sub(1)
                        .min(text_output.galley.rows.len().saturating_sub(1));
                    if let Some(row) = text_output.galley.rows.get(row_idx) {
                        let r = row.rect();
                        let target_rect = Rect::from_min_max(
                            Pos2::new(gutter_rect.left(), text_output.galley_pos.y + r.min.y),
                            Pos2::new(gutter_rect.right(), text_output.galley_pos.y + r.max.y),
                        );
                        ui.scroll_to_rect(target_rect, Some(Align::Center));
                    }
                    if pending_jump.is_some() {
                        result.jump_applied = true;
                    }
                }
            });
        });

    result
}

pub fn severity_color(severity: DiagnosticSeverity) -> Color32 {
    match severity {
        DiagnosticSeverity::Error => Color32::from_rgb(235, 95, 90),
        DiagnosticSeverity::Warning => Color32::from_rgb(240, 190, 70),
        DiagnosticSeverity::Note => Color32::from_rgb(115, 175, 240),
        DiagnosticSeverity::Help => Color32::from_rgb(110, 205, 145),
    }
}

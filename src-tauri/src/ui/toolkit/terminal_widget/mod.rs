mod colors;
mod input;

use crate::runtime::pty_terminal::EmbeddedPtyTerminal;
use crate::ui::toolkit::theme::Palette;
use colors::vt_color_to_egui;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, Event, FontId, Key, Pos2, Rect, Sense, Stroke, Vec2,
};
use input::map_key_to_pty_bytes;

/*
 * Widget de terminal VT100 embebido 100% en Rust puro (egui + vt100 + portable-pty).
 * Renderiza la matriz de celdas del PTY nativo del SO y captura teclado, scroll y portapapeles.
 */
pub fn render_embedded_terminal(
    ui: &mut egui::Ui,
    terminal: &mut EmbeddedPtyTerminal,
    palette: Palette,
    auto_focus: bool,
) {
    let available = ui.available_size();
    let desired = Vec2::new(available.x.max(240.0), available.y.max(180.0));
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

    if response.clicked() || auto_focus {
        response.request_focus();
    }

    let focused = response.has_focus();
    let painter = ui.painter_at(rect);

    let border_color = if focused {
        palette.accent
    } else {
        palette.border
    };
    painter.rect(
        rect,
        CornerRadius::same(6),
        palette.terminal_bg,
        Stroke::new(1.0_f32, border_color),
        egui::StrokeKind::Inside,
    );

    let inner = Rect::from_min_max(
        Pos2::new(rect.min.x + 10.0, rect.min.y + 8.0),
        Pos2::new(rect.max.x - 10.0, rect.max.y - 8.0),
    );
    if inner.width() <= 16.0 || inner.height() <= 16.0 {
        return;
    }

    let font_id = FontId::monospace(13.0);
    let (char_w, row_h) = ui.fonts(|f| {
        let w = f.glyph_width(&font_id, 'M').max(7.2);
        let h = f.row_height(&font_id).max(16.0);
        (w, h)
    });

    let cols = ((inner.width() / char_w).floor() as u16).max(20);
    let rows = ((inner.height() / row_h).floor() as u16).max(6);
    terminal.resize(rows, cols);

    if response.hovered() {
        let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll_y.abs() > 2.0 {
            let lines = (scroll_y / row_h).round() as isize;
            if lines != 0 {
                terminal.scroll_lines(lines);
            }
        }
    }

    if focused {
        handle_terminal_input(ui, terminal);
    }

    paint_vt100_screen(&painter, inner, &font_id, char_w, row_h, focused, terminal, palette);
}

fn handle_terminal_input(ui: &egui::Ui, terminal: &mut EmbeddedPtyTerminal) {
    let events = ui.input(|i| i.events.clone());
    let mut copy_requested = false;
    let mut bytes_to_send: Vec<u8> = Vec::new();

    for ev in &events {
        match ev {
            Event::Text(text) | Event::Paste(text) if !text.is_empty() => {
                bytes_to_send.extend_from_slice(text.as_bytes());
            }
            Event::Copy => copy_requested = true,
            Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } => {
                if modifiers.ctrl && modifiers.shift && *key == Key::C {
                    copy_requested = true;
                    continue;
                }
                if let Some(seq) = map_key_to_pty_bytes(*key, *modifiers) {
                    bytes_to_send.extend_from_slice(&seq);
                }
            }
            _ => {}
        }
    }

    if copy_requested {
        let parser_arc = terminal.parser();
        if let Ok(parser) = parser_arc.lock() {
            ui.ctx().copy_text(parser.screen().contents());
        }
    }
    if !bytes_to_send.is_empty() {
        terminal.write_bytes(&bytes_to_send);
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_vt100_screen(
    painter: &egui::Painter,
    inner: Rect,
    font_id: &FontId,
    char_w: f32,
    row_h: f32,
    focused: bool,
    terminal: &EmbeddedPtyTerminal,
    palette: Palette,
) {
    let parser_arc = terminal.parser();
    let Ok(parser) = parser_arc.lock() else {
        return;
    };
    let screen = parser.screen();
    let (screen_rows, screen_cols) = screen.size();
    let (cur_row, cur_col) = screen.cursor_position();
    let show_cursor = !screen.hide_cursor() && screen.scrollback() == 0 && !terminal.is_exited();

    for r in 0..screen_rows {
        let y = inner.min.y + (r as f32) * row_h;
        if y + row_h > inner.max.y + 1.0 {
            break;
        }

        let mut c = 0u16;
        while c < screen_cols {
            let Some(cell) = screen.cell(r, c) else {
                c += 1;
                continue;
            };
            if cell.is_wide_continuation() {
                c += 1;
                continue;
            }

            let mut fg = vt_color_to_egui(cell.fgcolor(), palette.terminal_fg);
            let mut bg = vt_color_to_egui(cell.bgcolor(), palette.terminal_bg);
            if cell.inverse() {
                std::mem::swap(&mut fg, &mut bg);
            }

            let is_cursor = show_cursor && r == cur_row && c == cur_col;
            let cell_x = inner.min.x + (c as f32) * char_w;
            let span_cols = if cell.is_wide() { 2 } else { 1 };
            let cell_rect = Rect::from_min_size(
                Pos2::new(cell_x, y),
                Vec2::new(char_w * (span_cols as f32), row_h),
            );

            if is_cursor {
                let cursor_fill = if focused {
                    palette.accent
                } else {
                    Color32::from_rgb(90, 96, 108)
                };
                painter.rect_filled(cell_rect, CornerRadius::ZERO, cursor_fill);
                fg = Color32::WHITE;
            } else if bg != palette.terminal_bg {
                painter.rect_filled(cell_rect, CornerRadius::ZERO, bg);
            }

            let contents = cell.contents();
            if !contents.is_empty() && contents != " " {
                painter.text(
                    Pos2::new(cell_x, y),
                    Align2::LEFT_TOP,
                    contents,
                    font_id.clone(),
                    fg,
                );
            }

            if cell.underline() {
                painter.line_segment(
                    [
                        Pos2::new(cell_rect.min.x, cell_rect.max.y - 1.0),
                        Pos2::new(cell_rect.max.x, cell_rect.max.y - 1.0),
                    ],
                    Stroke::new(1.0_f32, fg),
                );
            }
            c += span_cols;
        }
    }
}

use super::super::state::DevToolkitApp;
use super::super::widgets::section_header;
use crate::ui::toolkit::terminal_widget::render_embedded_terminal;
use crate::ui::toolkit::theme::{card_frame, Palette};
use eframe::egui::{self, RichText};

/*
 * Vista de terminal PTY embebida heredada del sistema operativo (SRP).
 */
pub(super) fn render(app: &mut DevToolkitApp, ui: &mut egui::Ui, p: Palette) {
    let shell_info = app
        .terminal
        .as_ref()
        .map(|t| {
            let (rows, cols) = t.dimensions();
            app.labels
                .message("inherited_shell")
                .replace("{shell}", t.shell_label())
                .replace("{size}", &format!("{}x{}", cols, rows))
                .replace(
                    "{path}",
                    &app.sandbox.mask_host_paths(&t.work_dir().to_string_lossy()),
                )
        })
        .unwrap_or_else(|| app.labels.message("system_terminal"));

    let mut want_clear = false;
    let mut want_respawn = false;

    let terminal_title = app.labels.message("nav_terminal");
    section_header(ui, p, &terminal_title, &shell_info, |ui| {
        if ui.button(app.labels.message("clear")).clicked() {
            want_clear = true;
        }
        if ui.button(app.labels.message("restart_session")).clicked() {
            want_respawn = true;
        }
    });

    if want_clear {
        if let Some(ref mut term) = app.terminal {
            term.clear_screen();
        }
    }
    if want_respawn {
        app.respawn_terminal();
    }

    ui.add_space(8.0);

    if let Some(ref err) = app.terminal_error {
        card_frame(p).show(ui, |ui| {
            ui.label(
                RichText::new(app.labels.message("pty_error").replace("{error}", err))
                    .color(p.status_err),
            );
        });
        return;
    }

    if let Some(ref mut term) = app.terminal {
        if term.is_exited() {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(app.labels.message("shell_ended"))
                        .size(12.5)
                        .color(p.status_warn),
                );
                if ui.button(app.labels.message("new_session")).clicked() {
                    want_respawn = true;
                }
            });
            ui.add_space(6.0);
        }
    }
    if want_respawn {
        app.respawn_terminal();
    }

    if let Some(ref mut term) = app.terminal {
        let auto_focus = app.focus_terminal_once;
        app.focus_terminal_once = false;
        render_embedded_terminal(ui, term, p, auto_focus);
    }
}

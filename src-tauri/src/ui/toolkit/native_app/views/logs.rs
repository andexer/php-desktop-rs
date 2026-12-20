use super::super::state::DevToolkitApp;
use super::super::widgets::section_header;
use crate::ui::toolkit::ipc::ToolkitCommand;
use crate::ui::toolkit::model::LogTagKind;
use crate::ui::toolkit::theme::{card_frame, Palette};
use eframe::egui::{
    self, Color32, CornerRadius, FontId, Margin, RichText, ScrollArea, Sense, Stroke, TextEdit,
};

/*
 * Vista estructurada de logs HTTP y trazas de runtime con filtros (SRP).
 */
pub(super) fn render(app: &mut DevToolkitApp, ui: &mut egui::Ui, p: Palette) {
    let mut want_clear = false;
    let title = app.labels.message("logs_title");
    let description = app.labels.message("logs_desc");
    section_header(ui, p, &title, &description, |ui| {
        if ui.button(app.labels.message("clear_logs")).clicked() {
            want_clear = true;
        }
    });
    if want_clear {
        app.logs.clear();
        app.selected_log_idx = None;
        app.dispatch_ipc_action(ToolkitCommand::ClearLogs);
    }

    ui.add_space(8.0);

    ui.horizontal(|ui| {
        ui.add(
            TextEdit::singleline(&mut app.log_filter)
                .hint_text(app.labels.message("filter"))
                .desired_width(280.0),
        );
        let levels: [(Option<LogTagKind>, String); 4] = [
            (None, app.labels.message("all")),
            (Some(LogTagKind::Ok), app.labels.message("status_ok")),
            (Some(LogTagKind::Warn), app.labels.message("warnings")),
            (Some(LogTagKind::Error), app.labels.message("errors")),
        ];
        for (lvl, label) in levels {
            if ui
                .selectable_label(app.log_level_filter == lvl, label)
                .clicked()
            {
                app.log_level_filter = lvl;
            }
        }
    });

    ui.add_space(8.0);

    let filter_lower = app.log_filter.trim().to_lowercase();
    let filtered_indices: Vec<usize> = app
        .logs
        .iter()
        .enumerate()
        .filter(|(_, row)| {
            if let Some(lvl) = app.log_level_filter {
                if row.kind != lvl {
                    return false;
                }
            }
            if filter_lower.is_empty() {
                return true;
            }
            row.target.to_lowercase().contains(&filter_lower)
                || row.status.to_lowercase().contains(&filter_lower)
                || row.action.to_lowercase().contains(&filter_lower)
                || row.error_detail.to_lowercase().contains(&filter_lower)
        })
        .map(|(idx, _)| idx)
        .collect();

    let table_height = (ui.available_height() * 0.62).max(160.0);

    egui::Frame::new()
        .fill(p.card_bg)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(6))
        .show(ui, |ui| {
            render_table_header(app, ui, p);
            ScrollArea::vertical()
                .id_salt("logs_table_scroll")
                .max_height(table_height)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for (pos, idx) in filtered_indices.iter().enumerate() {
                        let row = &app.logs[*idx];
                        let is_selected = app.selected_log_idx == Some(*idx);
                        let row_bg = if is_selected {
                            p.accent_soft
                        } else if pos % 2 == 1 {
                            p.table_alt_row
                        } else {
                            Color32::TRANSPARENT
                        };
                        let status_color = match row.kind {
                            LogTagKind::Ok => p.status_ok,
                            LogTagKind::Warn => p.status_warn,
                            LogTagKind::Error => p.status_err,
                            LogTagKind::Info => p.status_info,
                        };

                        let resp = egui::Frame::new()
                            .fill(row_bg)
                            .inner_margin(Margin::symmetric(10, 5))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.add_sized(
                                        [72.0, 18.0],
                                        egui::Label::new(
                                            RichText::new(&row.status)
                                                .monospace()
                                                .strong()
                                                .size(12.0)
                                                .color(status_color),
                                        ),
                                    );
                                    ui.add_sized(
                                        [76.0, 18.0],
                                        egui::Label::new(
                                            RichText::new(&row.action)
                                                .monospace()
                                                .size(12.0)
                                                .color(p.text_secondary),
                                        ),
                                    );
                                    ui.add_sized(
                                        [82.0, 18.0],
                                        egui::Label::new(
                                            RichText::new(&row.duration)
                                                .monospace()
                                                .size(12.0)
                                                .color(p.text_secondary),
                                        ),
                                    );
                                    ui.label(
                                        RichText::new(&row.target)
                                            .size(12.0)
                                            .color(p.text_primary),
                                    );
                                });
                            })
                            .response
                            .interact(Sense::click());

                        if resp.clicked() {
                            app.selected_log_idx = Some(*idx);
                        }
                    }
                });
        });

    ui.add_space(10.0);

    card_frame(p).show(ui, |ui| {
        ui.label(
            RichText::new(app.labels.message("log_detail"))
                .size(12.5)
                .strong()
                .color(p.text_secondary),
        );
        ui.add_space(4.0);
        let detail = app
            .selected_log_idx
            .and_then(|i| app.logs.get(i))
            .map(|r| r.full_detail.clone())
            .unwrap_or_else(|| app.labels.message("select_row"));
        ScrollArea::vertical()
            .id_salt("log_detail_scroll")
            .max_height(ui.available_height().max(70.0))
            .show(ui, |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(detail)
                            .font(FontId::monospace(12.0))
                            .color(p.text_primary),
                    )
                    .selectable(true),
                );
            });
    });
}

fn render_table_header(app: &DevToolkitApp, ui: &mut egui::Ui, p: Palette) {
    egui::Frame::new()
        .fill(p.table_header_bg)
        .inner_margin(Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                for (width, key) in [
                    (72.0, "status"),
                    (76.0, "source"),
                    (82.0, "latency"),
                ] {
                    ui.add_sized(
                        [width, 18.0],
                        egui::Label::new(
                            RichText::new(app.labels.message(key))
                                .size(11.5)
                                .strong()
                                .color(p.text_secondary),
                        ),
                    );
                }
                ui.label(
                    RichText::new(app.labels.message("route_message"))
                        .size(11.5)
                        .strong()
                        .color(p.text_secondary),
                );
            });
        });
}

use super::super::state::DevToolkitApp;
use super::super::widgets::{kv_row, section_header};
use crate::ui::toolkit::ipc::ToolkitCommand;
use crate::ui::toolkit::theme::{card_frame, Palette};
use eframe::egui::{self, RichText, ScrollArea, TextEdit};

/*
 * Vista de navegación interna y trazado de rutas de la ventana principal (SRP).
 */
pub(super) fn render(app: &mut DevToolkitApp, ui: &mut egui::Ui, p: Palette) {
    let title = app.labels.message("nav_navigation");
    let description = app.labels.message("navigation_desc");
    section_header(ui, p, &title, &description, |_| {});
    ui.add_space(10.0);

    card_frame(p).show(ui, |ui| {
        ui.horizontal(|ui| {
            if ui.button(app.labels.message("back")).clicked() {
                app.dispatch_ipc_action(ToolkitCommand::NavBack);
            }
            if ui.button(app.labels.message("forward")).clicked() {
                app.dispatch_ipc_action(ToolkitCommand::NavForward);
            }
            if ui.button(app.labels.message("reload")).clicked() {
                app.dispatch_ipc_action(ToolkitCommand::NavReload);
            }
            let resp = ui.add(
                TextEdit::singleline(&mut app.route_input)
                    .hint_text(app.labels.message("route_hint"))
                    .desired_width(ui.available_width() - 70.0),
            );
            let submit = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if submit || ui.button(app.labels.message("navigate")).clicked() {
                let target = app.route_input.trim().to_string();
                if !target.is_empty() {
                    app.dispatch_ipc_action(ToolkitCommand::Navigate { path: target });
                }
            }
        });
        ui.add_space(6.0);
        kv_row(
            ui,
            p,
            &app.labels.message("current_route"),
            &app.snapshot.current_route,
        );
        if !app.snapshot.current_url.is_empty() {
            kv_row(
                ui,
                p,
                &app.labels.message("active_url"),
                &app.snapshot.current_url,
            );
        }
    });

    ui.add_space(10.0);
    card_frame(p).show(ui, |ui| {
        ui.label(
            RichText::new(app.labels.message("recent_history"))
                .size(13.0)
                .strong()
                .color(p.text_primary),
        );
        ui.add_space(6.0);
        ScrollArea::vertical()
            .id_salt("route_hist_scroll")
            .show(ui, |ui| {
                if app.route_history.is_empty() {
                    ui.label(
                        RichText::new(app.labels.message("no_transitions"))
                            .size(12.0)
                            .color(p.text_secondary),
                    );
                } else {
                    for route in app.route_history.iter().rev() {
                        if ui
                            .selectable_label(false, RichText::new(route).monospace().size(12.0))
                            .clicked()
                        {
                            app.route_input = route.clone();
                            app.dispatch_ipc_action(ToolkitCommand::Navigate {
                                path: route.clone(),
                            });
                        }
                    }
                }
            });
    });
}

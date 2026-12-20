use super::super::state::DevToolkitApp;
use super::super::widgets::{section_header, status_dot};
use crate::platform::desktop::open_os_target;
use crate::ui::toolkit::theme::{card_frame, Palette};
use eframe::egui::{self, Align, FontId, Layout, RichText, ScrollArea};

/*
 * Vista de gestión e instalación portable de servicios embebidos (SRP).
 */
pub(super) fn render(app: &mut DevToolkitApp, ui: &mut egui::Ui, p: Palette) {
    let mut trigger_status = false;
    let mut trigger_list = false;
    let title = app.labels.message("nav_services");
    let description = app.labels.message("services_desc");
    section_header(ui, p, &title, &description, |ui| {
        if ui.button(app.labels.message("check_status")).clicked() {
            trigger_status = true;
        }
        if ui.button(app.labels.message("list_recipes")).clicked() {
            trigger_list = true;
        }
    });
    if trigger_status {
        app.run_service_cli(vec!["status".to_string()]);
    }
    if trigger_list {
        app.run_service_cli(vec!["list".to_string()]);
    }

    ui.add_space(10.0);
    render_install_wizard(app, ui, p);
    render_recipe_catalog(app, ui, p);

    if !app.service_output.is_empty() {
        ui.add_space(10.0);
        card_frame(p).show(ui, |ui| {
            ui.label(
                RichText::new(app.labels.message("service_output"))
                    .size(12.5)
                    .strong()
                    .color(p.text_secondary),
            );
            ui.add_space(4.0);
            ScrollArea::vertical()
                .id_salt("svc_out_scroll")
                .max_height(ui.available_height().max(110.0))
                .show(ui, |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(&app.service_output)
                                .font(FontId::monospace(12.0))
                                .color(p.text_primary),
                        )
                        .selectable(true),
                    );
                });
        });
    }
}

fn render_install_wizard(app: &mut DevToolkitApp, ui: &mut egui::Ui, p: Palette) {
    let mut close_wizard = false;
    let mut retry_service: Option<String> = None;

    if let Some(ref outcome) = app.active_install {
        card_frame(p).show(ui, |ui| {
            ui.horizontal(|ui| {
                let dot_color = if outcome.binary_ready {
                    p.status_ok
                } else {
                    p.status_warn
                };
                status_dot(ui, dot_color, 3.5);
                ui.label(
                    RichText::new(
                        app.labels
                            .message("portable_service")
                            .replace("{name}", &outcome.service_name)
                            .replace("{status}", &outcome.description),
                    )
                    .strong()
                    .size(13.0)
                    .color(p.text_primary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button(app.labels.message("close")).clicked() {
                        close_wizard = true;
                    }
                });
            });
            ui.add_space(6.0);
            if outcome.binary_ready {
                ui.label(
                    RichText::new(
                        app.labels
                            .message("binary_detected")
                            .replace("{path}", &outcome.expected_binary_rel),
                    )
                    .size(12.5)
                    .color(p.text_secondary),
                );
            } else {
                ui.label(
                    RichText::new(
                        app.labels
                            .message("download_steps")
                            .replace("{path}", &outcome.extract_dir_rel),
                    )
                    .size(12.5)
                    .color(p.text_secondary),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if !outcome.download_url.is_empty()
                        && ui.button(app.labels.message("download_file")).clicked()
                    {
                        let _ = open_os_target(&outcome.download_url);
                    }
                    if ui.button(app.labels.message("open_folder")).clicked() {
                        let _ = open_os_target(&outcome.extract_dir_abs);
                    }
                    if ui.button(app.labels.message("retry_install")).clicked() {
                        retry_service = Some(outcome.service_name.clone());
                    }
                });
            }
        });
        ui.add_space(10.0);
    }

    if close_wizard {
        app.active_install = None;
    }
    if let Some(svc) = retry_service {
        app.run_service_install(svc);
    }
}

fn render_recipe_catalog(app: &mut DevToolkitApp, ui: &mut egui::Ui, p: Palette) {
    let recipes = app.snapshot.recipe_names.clone();
    card_frame(p).show(ui, |ui| {
        ui.label(
            RichText::new(app.labels.message("catalog"))
                .size(13.5)
                .strong()
                .color(p.text_primary),
        );
        ui.add_space(6.0);
        if recipes.is_empty() {
            ui.label(
                RichText::new(app.labels.message("no_recipes"))
                    .size(12.5)
                    .color(p.text_secondary),
            );
            return;
        }
        for name in recipes {
            let runtime_info = app
                .snapshot
                .services
                .iter()
                .find(|s| s.name.eq_ignore_ascii_case(&name));
            ui.horizontal(|ui| {
                let (dot_color, status_lbl) = match runtime_info {
                    Some(s) if s.running => (
                        p.status_ok,
                        app.labels
                            .message("active_at")
                            .replace("{host}", &s.host)
                            .replace("{port}", &s.port.to_string()),
                    ),
                    Some(s) => (p.status_warn, s.message.clone()),
                    None => (p.text_muted, app.labels.message("not_enabled")),
                };
                status_dot(ui, dot_color, 3.5);
                ui.add_sized(
                    [120.0, 22.0],
                    egui::Label::new(
                        RichText::new(&name)
                            .strong()
                            .size(13.0)
                            .color(p.text_primary),
                    ),
                );
                ui.label(RichText::new(status_lbl).size(12.0).color(p.text_secondary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button(app.labels.message("remove")).clicked() {
                        app.run_service_cli(vec!["remove".to_string(), name.clone()]);
                    }
                    if ui.button(app.labels.message("install_activate")).clicked() {
                        app.run_service_install(name.clone());
                    }
                });
            });
            ui.separator();
        }
    });
}

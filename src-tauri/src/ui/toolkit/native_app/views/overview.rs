use super::super::state::DevToolkitApp;
use super::super::widgets::{kv_row, metric_card, section_header, status_dot};
use super::super::NavSection;
use crate::constants::{DIR_SERVER, DIR_WWW};
use crate::ui::toolkit::ipc::ToolkitCommand;
use crate::ui::toolkit::theme::{card_frame, Palette};
use eframe::egui::{self, Align, Layout, RichText};

/*
 * Vista de resumen general estilo panel empresarial (SRP).
 */
pub(super) fn render(app: &mut DevToolkitApp, ui: &mut egui::Ui, p: Palette) {
    let header_title = app.labels.message("overview_title");
    let header_description = app.labels.message("overview_desc");
    section_header(ui, p, &header_title, &header_description, |ui| {
        if ui.button(app.labels.message("restart_server")).clicked() {
            app.dispatch_ipc_action(ToolkitCommand::RestartServer);
        }
        if ui.button(app.labels.message("open_terminal")).clicked() {
            app.section = NavSection::Terminal;
            app.focus_terminal_once = true;
        }
    });

    ui.add_space(12.0);

    let srv = &app.snapshot.server;
    let active_svcs = app.snapshot.services.iter().filter(|s| s.running).count();
    let total_svcs = app.snapshot.services.len();
    let runtime_mode = if srv.worker_mode {
        app.labels.message("worker_active")
    } else {
        app.labels.message("classic_mode")
    };

    ui.columns(4, |cols| {
        let state_label = if srv.running {
            app.labels.message("running")
        } else {
            app.labels.message("stopped")
        };
        let pid_str = srv
            .pid
            .map(|v| v.to_string())
            .unwrap_or_else(|| "—".to_string());
        metric_card(
            &mut cols[0],
            p,
            &app.labels.message("frankenphp"),
            &state_label,
            &app.labels.message("pid").replace("{pid}", &pid_str),
            if srv.running {
                p.status_ok
            } else {
                p.status_err
            },
        );
        metric_card(
            &mut cols[1],
            p,
            &app.labels.message("framework"),
            &app.snapshot.framework,
            &runtime_mode,
            p.status_info,
        );
        metric_card(
            &mut cols[2],
            p,
            &app.labels.message("services"),
            &format!("{} / {}", active_svcs, total_svcs),
            &app.labels.message("active_configured"),
            if active_svcs == total_svcs {
                p.status_ok
            } else {
                p.status_warn
            },
        );
        metric_card(
            &mut cols[3],
            p,
            &app.labels.message("http_events"),
            &app.logs.len().to_string(),
            &app.labels
                .message("route")
                .replace("{route}", &app.snapshot.current_route),
            p.text_secondary,
        );
    });

    ui.add_space(12.0);

    card_frame(p).show(ui, |ui| {
        ui.label(
            RichText::new(app.labels.message("server_details"))
                .size(13.5)
                .strong()
                .color(p.text_primary),
        );
        ui.add_space(8.0);
        let masked_root = app.sandbox.mask_host_paths(&srv.document_root);
        kv_row(
            ui,
            p,
            &app.labels.message("local_url"),
            if srv.url.is_empty() { "—" } else { &srv.url },
        );
        kv_row(
            ui,
            p,
            &app.labels.message("root_dir"),
            if masked_root.is_empty() {
                "—"
            } else {
                &masked_root
            },
        );
        let debug_status = if app.snapshot.debug {
            app.labels.message("enabled")
        } else {
            app.labels.message("disabled")
        };
        kv_row(ui, p, &app.labels.message("debug_mode"), &debug_status);
        kv_row(ui, p, &app.labels.message("locale"), &app.snapshot.locale);
        kv_row(
            ui,
            p,
            &app.labels.message("php_folder"),
            &format!("/{}", DIR_WWW),
        );
        kv_row(
            ui,
            p,
            &app.labels.message("services_folder"),
            &format!("/{}", DIR_SERVER),
        );
    });

    ui.add_space(12.0);

    card_frame(p).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(app.labels.message("services_configured"))
                    .size(13.5)
                    .strong()
                    .color(p.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button(app.labels.message("manage_services")).clicked() {
                    app.section = NavSection::Services;
                }
            });
        });
        ui.add_space(6.0);
        if app.snapshot.services.is_empty() {
            ui.label(
                RichText::new(app.labels.message("no_services"))
                    .size(12.5)
                    .color(p.text_secondary),
            );
        } else {
            for svc in &app.snapshot.services {
                ui.horizontal(|ui| {
                    let dot_color = if svc.running {
                        p.status_ok
                    } else {
                        p.status_warn
                    };
                    status_dot(ui, dot_color, 3.5);
                    ui.label(
                        RichText::new(&svc.name)
                            .strong()
                            .size(12.5)
                            .color(p.text_primary),
                    );
                    ui.label(
                        RichText::new(format!("{}:{}", svc.host, svc.port))
                            .monospace()
                            .size(12.0)
                            .color(p.text_secondary),
                    );
                    ui.label(RichText::new(&svc.message).size(12.0).color(p.text_muted));
                });
            }
        }
    });
}

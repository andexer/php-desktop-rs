use super::state::DevToolkitApp;
use super::widgets::{nav_rail_button, status_dot};
use super::NavSection;
use crate::constants::DEFAULT_SHORTCUT_TOOLKIT;
use crate::ui::toolkit::theme::{EnterpriseTheme, Palette};
use eframe::egui::{self, Align, Layout, Margin, RichText, Stroke, Vec2};

/*
 * Barra lateral de navegación y controles de tema del Developer Toolkit (SRP).
 */
pub(super) fn render_sidebar(app: &mut DevToolkitApp, ctx: &egui::Context, p: Palette) {
    egui::SidePanel::left("toolkit_nav_rail")
        .resizable(false)
        .exact_width(220.0)
        .frame(
            egui::Frame::new()
                .fill(p.sidebar_bg)
                .stroke(Stroke::new(1.0_f32, p.divider))
                .inner_margin(Margin::symmetric(12, 14)),
        )
        .show(ctx, |ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(&app.snapshot.app_name)
                        .size(15.0)
                        .strong()
                        .color(p.text_primary),
                );
                ui.label(
                    RichText::new(format!(
                        "v{} · {}",
                        app.snapshot.app_version, app.snapshot.framework
                    ))
                    .size(11.5)
                    .color(p.text_secondary),
                );

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let dot_color = if app.snapshot.server.running {
                        p.status_ok
                    } else {
                        p.status_warn
                    };
                    status_dot(ui, dot_color, 3.5);
                    let status_text = if app.snapshot.server.running {
                        app.labels.message("active_pid").replace(
                            "{pid}",
                            &app.snapshot
                                .server
                                .pid
                                .map(|v| v.to_string())
                                .unwrap_or_else(|| "—".to_string()),
                        )
                    } else {
                        app.labels.message("server_inactive")
                    };
                    ui.label(
                        RichText::new(status_text)
                            .size(11.5)
                            .color(p.text_secondary),
                    );
                });

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);

                let items = [
                    (NavSection::Overview, app.labels.message("overview_title")),
                    (NavSection::Terminal, app.labels.message("nav_terminal")),
                    (NavSection::Logs, app.labels.message("nav_logs")),
                    (NavSection::Services, app.labels.message("nav_services")),
                    (NavSection::Navigation, app.labels.message("nav_navigation")),
                    (NavSection::Config, app.labels.message("nav_config")),
                ];

                for (section, label) in items {
                    let active = app.section == section;
                    if nav_rail_button(ui, &label, active, p) {
                        app.section = section;
                        if section == NavSection::Terminal {
                            app.focus_terminal_once = true;
                        } else if section == NavSection::Config {
                            app.reload_config_preview();
                        }
                    }
                    ui.add_space(2.0);
                }

                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    let shortcut = app.config.ui.shortcuts.actions.toolkit.trim();
                    let sc_label = if shortcut.is_empty() {
                        DEFAULT_SHORTCUT_TOOLKIT
                    } else {
                        shortcut
                    };
                    ui.label(
                        RichText::new(
                            app.labels
                                .message("shortcut")
                                .replace("{shortcut}", sc_label),
                        )
                        .size(11.0)
                        .color(p.text_muted),
                    );
                    ui.add_space(4.0);

                    let next_label = match app.theme {
                        EnterpriseTheme::Dark => app.labels.message("theme_light"),
                        EnterpriseTheme::Light => app.labels.message("theme_dark"),
                    };
                    if ui
                        .add_sized(
                            Vec2::new(ui.available_width(), 28.0),
                            egui::Button::new(
                                RichText::new(next_label).size(12.0).color(p.text_primary),
                            ),
                        )
                        .clicked()
                    {
                        app.theme = match app.theme {
                            EnterpriseTheme::Dark => EnterpriseTheme::Light,
                            EnterpriseTheme::Light => EnterpriseTheme::Dark,
                        };
                        app.theme.apply(ctx);
                    }
                    ui.add_space(6.0);
                    ui.separator();
                });
            });
        });
}

use super::super::state::DevToolkitApp;
use super::super::widgets::section_header;
use crate::constants::CONFIG_FILE_NAME;
use crate::platform::desktop::open_os_target;
use crate::ui::toolkit::theme::{card_frame, Palette};
use eframe::egui::{self, FontId, RichText, ScrollArea};

/*
 * Vista de inspección del archivo config.json activo (SRP).
 */
pub(super) fn render(app: &mut DevToolkitApp, ui: &mut egui::Ui, p: Palette) {
    let cfg_path = app.base_dir.join(CONFIG_FILE_NAME);
    let mut want_reload = false;
    let title = app.labels.message("config_title");
    let description = app.labels.message("config_desc");
    section_header(ui, p, &title, &description, |ui| {
        if ui.button(app.labels.message("reload_view")).clicked() {
            want_reload = true;
        }
        if ui.button(app.labels.message("open_editor")).clicked() {
            let _ = open_os_target(&cfg_path.to_string_lossy());
        }
    });
    if want_reload {
        app.reload_config_preview();
    }

    ui.add_space(10.0);
    card_frame(p).show(ui, |ui| {
        ScrollArea::vertical()
            .id_salt("config_json_scroll")
            .show(ui, |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(&app.config_text)
                            .font(FontId::monospace(12.5))
                            .color(p.text_primary),
                    )
                    .selectable(true),
                );
            });
    });
}

mod config;
mod logs;
mod navigation;
mod overview;
mod services;
mod terminal;

use super::state::DevToolkitApp;
use super::NavSection;
use crate::ui::toolkit::theme::Palette;
use eframe::egui;

/*
 * Enrutador abierto a extensión (OCP) hacia cada vista especializada del Toolkit.
 */
pub(super) fn render_active_section(app: &mut DevToolkitApp, ui: &mut egui::Ui, p: Palette) {
    match app.section {
        NavSection::Overview => overview::render(app, ui, p),
        NavSection::Terminal => terminal::render(app, ui, p),
        NavSection::Logs => logs::render(app, ui, p),
        NavSection::Services => services::render(app, ui, p),
        NavSection::Navigation => navigation::render(app, ui, p),
        NavSection::Config => config::render(app, ui, p),
    }
}

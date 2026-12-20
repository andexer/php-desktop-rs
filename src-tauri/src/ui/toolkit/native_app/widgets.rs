use crate::ui::toolkit::theme::{card_frame, Palette};
use eframe::egui::{self, Align, Color32, CornerRadius, FontId, Layout, RichText, Sense, Vec2};

/*
 * Componentes visuales empresariales reutilizables del Developer Toolkit (SRP / DRY).
 */
pub(super) fn status_dot(ui: &mut egui::Ui, color: Color32, radius: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(radius * 2.2), Sense::hover());
    ui.painter().circle_filled(rect.center(), radius, color);
}

pub(super) fn nav_rail_button(ui: &mut egui::Ui, label: &str, active: bool, p: Palette) -> bool {
    let desired = Vec2::new(ui.available_width(), 34.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

    let bg = if active {
        p.surface_active
    } else if response.hovered() {
        p.surface_hover
    } else {
        Color32::TRANSPARENT
    };

    ui.painter().rect_filled(rect, CornerRadius::same(6), bg);

    if active {
        let indicator = egui::Rect::from_min_size(
            egui::Pos2::new(rect.min.x + 2.0, rect.min.y + 7.0),
            Vec2::new(3.0, rect.height() - 14.0),
        );
        ui.painter()
            .rect_filled(indicator, CornerRadius::same(2), p.accent);
    }

    let text_color = if active {
        p.text_primary
    } else {
        p.text_secondary
    };
    ui.painter().text(
        egui::Pos2::new(rect.min.x + 14.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        text_color,
    );

    response.clicked()
}

pub(super) fn section_header<F: FnOnce(&mut egui::Ui)>(
    ui: &mut egui::Ui,
    p: Palette,
    title: &str,
    subtitle: &str,
    actions: F,
) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new(title)
                    .size(18.0)
                    .strong()
                    .color(p.text_primary),
            );
            ui.label(
                RichText::new(subtitle)
                    .size(12.0)
                    .color(p.text_secondary),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), actions);
    });
}

pub(super) fn metric_card(
    ui: &mut egui::Ui,
    p: Palette,
    eyebrow: &str,
    value: &str,
    sub: &str,
    dot_color: Color32,
) {
    card_frame(p).show(ui, |ui| {
        ui.set_min_height(74.0);
        ui.horizontal(|ui| {
            status_dot(ui, dot_color, 3.2);
            ui.label(
                RichText::new(eyebrow)
                    .size(10.5)
                    .strong()
                    .color(p.text_muted),
            );
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(value)
                .size(16.0)
                .strong()
                .color(p.text_primary),
        );
        ui.label(RichText::new(sub).size(11.5).color(p.text_secondary));
    });
}

pub(super) fn kv_row(ui: &mut egui::Ui, p: Palette, key: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [150.0, 18.0],
            egui::Label::new(RichText::new(key).size(12.5).color(p.text_secondary)),
        );
        ui.add(
            egui::Label::new(
                RichText::new(value)
                    .monospace()
                    .size(12.5)
                    .color(p.text_primary),
            )
            .selectable(true),
        );
    });
}

use eframe::egui::{self, Color32, CornerRadius, Margin, Stroke, Vec2, Visuals};

/*
 * Paleta empresarial neutra inspirada en GNOME Control Center y Windows 11 Settings / Task Manager.
 * Sin colores estridentes ni estilos web: jerarquía limpia basada en neutros y un único acento sobrio.
 */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnterpriseTheme {
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub canvas_bg: Color32,
    pub sidebar_bg: Color32,
    pub card_bg: Color32,
    pub surface_hover: Color32,
    pub surface_active: Color32,
    pub border: Color32,
    pub divider: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub status_ok: Color32,
    pub status_warn: Color32,
    pub status_err: Color32,
    pub status_info: Color32,
    pub table_header_bg: Color32,
    pub table_alt_row: Color32,
    pub terminal_bg: Color32,
    pub terminal_fg: Color32,
}

impl EnterpriseTheme {
    pub fn palette(self) -> Palette {
        match self {
            EnterpriseTheme::Dark => Palette {
                canvas_bg: Color32::from_rgb(30, 31, 34),
                sidebar_bg: Color32::from_rgb(24, 25, 28),
                card_bg: Color32::from_rgb(37, 39, 43),
                surface_hover: Color32::from_rgb(47, 50, 56),
                surface_active: Color32::from_rgb(52, 56, 64),
                border: Color32::from_rgb(56, 60, 68),
                divider: Color32::from_rgb(44, 47, 53),
                text_primary: Color32::from_rgb(235, 237, 241),
                text_secondary: Color32::from_rgb(162, 168, 179),
                text_muted: Color32::from_rgb(120, 126, 138),
                accent: Color32::from_rgb(76, 122, 184),
                accent_soft: Color32::from_rgba_unmultiplied(76, 122, 184, 34),
                status_ok: Color32::from_rgb(79, 157, 105),
                status_warn: Color32::from_rgb(198, 149, 59),
                status_err: Color32::from_rgb(194, 89, 89),
                status_info: Color32::from_rgb(106, 147, 198),
                table_header_bg: Color32::from_rgb(31, 33, 37),
                table_alt_row: Color32::from_rgb(33, 35, 39),
                terminal_bg: Color32::from_rgb(20, 21, 24),
                terminal_fg: Color32::from_rgb(220, 224, 232),
            },
            EnterpriseTheme::Light => Palette {
                canvas_bg: Color32::from_rgb(243, 244, 246),
                sidebar_bg: Color32::from_rgb(235, 237, 240),
                card_bg: Color32::from_rgb(255, 255, 255),
                surface_hover: Color32::from_rgb(226, 229, 234),
                surface_active: Color32::from_rgb(218, 224, 234),
                border: Color32::from_rgb(214, 218, 224),
                divider: Color32::from_rgb(222, 226, 232),
                text_primary: Color32::from_rgb(28, 30, 33),
                text_secondary: Color32::from_rgb(92, 99, 112),
                text_muted: Color32::from_rgb(130, 138, 152),
                accent: Color32::from_rgb(43, 94, 167),
                accent_soft: Color32::from_rgba_unmultiplied(43, 94, 167, 24),
                status_ok: Color32::from_rgb(46, 125, 76),
                status_warn: Color32::from_rgb(168, 118, 24),
                status_err: Color32::from_rgb(176, 58, 58),
                status_info: Color32::from_rgb(43, 94, 167),
                table_header_bg: Color32::from_rgb(246, 247, 249),
                table_alt_row: Color32::from_rgb(249, 250, 251),
                terminal_bg: Color32::from_rgb(26, 28, 32),
                terminal_fg: Color32::from_rgb(224, 228, 234),
            },
        }
    }

    pub fn apply(self, ctx: &egui::Context) {
        let p = self.palette();
        let mut visuals = match self {
            EnterpriseTheme::Dark => Visuals::dark(),
            EnterpriseTheme::Light => Visuals::light(),
        };

        visuals.panel_fill = p.canvas_bg;
        visuals.window_fill = p.card_bg;
        visuals.extreme_bg_color = p.sidebar_bg;
        visuals.faint_bg_color = p.table_alt_row;
        visuals.override_text_color = Some(p.text_primary);
        visuals.selection.bg_fill = p.accent_soft;
        visuals.selection.stroke = Stroke::new(1.0_f32, p.accent);

        visuals.widgets.noninteractive.bg_fill = p.card_bg;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);

        visuals.widgets.inactive.bg_fill = p.card_bg;
        visuals.widgets.inactive.weak_bg_fill = p.card_bg;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

        visuals.widgets.hovered.bg_fill = p.surface_hover;
        visuals.widgets.hovered.weak_bg_fill = p.surface_hover;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

        visuals.widgets.active.bg_fill = p.surface_active;
        visuals.widgets.active.weak_bg_fill = p.surface_active;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
        visuals.widgets.active.corner_radius = CornerRadius::same(6);

        ctx.set_visuals(visuals);

        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(12.0, 6.0);
        style.spacing.window_margin = Margin::same(14);
        ctx.set_style(style);
    }
}

pub fn card_frame(p: Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.card_bg)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(14, 12))
}

/*
 * Registra fuentes Unicode/CJK del sistema operativo como fallback en egui
 * para evitar glifos faltantes (□) en idiomas como japonés, chino o coreano.
 */
pub fn install_system_unicode_fonts(ctx: &egui::Context) {
    let candidates: &[&str] = &[
        #[cfg(target_os = "linux")]
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        #[cfg(target_os = "linux")]
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        #[cfg(target_os = "linux")]
        "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
        #[cfg(target_os = "linux")]
        "/usr/share/fonts/noto/NotoSansJP-Regular.otf",
        #[cfg(target_os = "linux")]
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        #[cfg(target_os = "windows")]
        "C:\\Windows\\Fonts\\YuGothR.ttc",
        #[cfg(target_os = "windows")]
        "C:\\Windows\\Fonts\\meiryo.ttc",
        #[cfg(target_os = "windows")]
        "C:\\Windows\\Fonts\\segoeui.ttf",
        #[cfg(target_os = "macos")]
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
    ];

    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert(
                "system_unicode_fallback".to_string(),
                std::sync::Arc::new(egui::FontData::from_owned(bytes)),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .push("system_unicode_fallback".to_string());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .push("system_unicode_fallback".to_string());
            ctx.set_fonts(fonts);
            return;
        }
    }
}

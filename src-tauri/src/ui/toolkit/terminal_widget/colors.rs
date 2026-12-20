use eframe::egui::Color32;

/*
 * Conversión de paleta ANSI-256 / VT100 a colores egui empresariales (SRP).
 */
pub(super) fn vt_color_to_egui(color: vt100::Color, default_color: Color32) -> Color32 {
    match color {
        vt100::Color::Default => default_color,
        vt100::Color::Rgb(r, g, b) => Color32::from_rgb(r, g, b),
        vt100::Color::Idx(idx) => ansi_256_to_egui(idx),
    }
}

fn ansi_256_to_egui(idx: u8) -> Color32 {
    const BASE16: [(u8, u8, u8); 16] = [
        (36, 39, 46),
        (194, 89, 89),
        (95, 168, 118),
        (206, 162, 76),
        (96, 146, 204),
        (164, 118, 186),
        (92, 168, 178),
        (208, 213, 222),
        (110, 116, 128),
        (220, 114, 114),
        (124, 194, 146),
        (228, 188, 102),
        (126, 174, 230),
        (192, 146, 212),
        (122, 194, 204),
        (240, 243, 248),
    ];

    if idx < 16 {
        let (r, g, b) = BASE16[idx as usize];
        return Color32::from_rgb(r, g, b);
    }
    if idx < 232 {
        let v = idx - 16;
        let r = (v / 36) * 51;
        let g = ((v % 36) / 6) * 51;
        let b = (v % 6) * 51;
        return Color32::from_rgb(r, g, b);
    }
    let gray = 8 + (idx - 232) * 10;
    Color32::from_rgb(gray, gray, gray)
}

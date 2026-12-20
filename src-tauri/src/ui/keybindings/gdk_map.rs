use super::model::KeyCombo;
use gdk::keys::constants as k;

/*
 * Traducción bidireccional entre KeyCombo normalizado y keyvals GDK (SRP).
 */
pub(super) fn combo_to_gdk_keyvals(key: &str, shift: bool) -> Vec<gdk::keys::Key> {
    match key {
        "f1" => vec![k::F1],
        "f2" => vec![k::F2],
        "f3" => vec![k::F3],
        "f4" => vec![k::F4],
        "f5" => vec![k::F5],
        "f6" => vec![k::F6],
        "f7" => vec![k::F7],
        "f8" => vec![k::F8],
        "f9" => vec![k::F9],
        "f10" => vec![k::F10],
        "f11" => vec![k::F11],
        "f12" => vec![k::F12],
        "+" => vec![k::plus, k::equal, k::KP_Add],
        "-" => vec![k::minus, k::KP_Subtract],
        "0" => vec![k::_0, k::KP_0],
        "arrowleft" => vec![k::Left],
        "arrowright" => vec![k::Right],
        other => {
            let mut chars = other.chars();
            let Some(ch) = chars.next() else {
                return Vec::new();
            };
            if chars.next().is_some() {
                return Vec::new();
            }
            let lower = gdk::keys::Key::from_unicode(ch.to_ascii_lowercase());
            let mut out = vec![lower];
            if shift && ch.is_ascii_alphabetic() {
                let upper = gdk::keys::Key::from_unicode(ch.to_ascii_uppercase());
                if upper != lower {
                    out.push(upper);
                }
            }
            out
        }
    }
}

pub(super) fn combo_to_gdk_modifiers(combo: &KeyCombo) -> gdk::ModifierType {
    let mut mods = gdk::ModifierType::empty();
    if combo.ctrl {
        mods |= gdk::ModifierType::CONTROL_MASK;
    }
    if combo.alt {
        mods |= gdk::ModifierType::MOD1_MASK;
    }
    if combo.shift {
        mods |= gdk::ModifierType::SHIFT_MASK;
    }
    mods
}

pub(super) fn gdk_event_to_combo(event: &gdk::EventKey) -> Option<KeyCombo> {
    let lower = event.keyval().to_lower();
    let key = gdk_key_to_name(lower)?;
    let state = event.state();

    Some(KeyCombo {
        ctrl: state.contains(gdk::ModifierType::CONTROL_MASK),
        alt: state.contains(gdk::ModifierType::MOD1_MASK),
        shift: state.contains(gdk::ModifierType::SHIFT_MASK),
        key,
    })
}

fn gdk_key_to_name(key: gdk::keys::Key) -> Option<String> {
    if matches!(
        key,
        k::Control_L
            | k::Control_R
            | k::Shift_L
            | k::Shift_R
            | k::Alt_L
            | k::Alt_R
            | k::Super_L
            | k::Super_R
            | k::Meta_L
            | k::Meta_R
    ) {
        return None;
    }

    let mapped = match key {
        k::F1 => "f1",
        k::F2 => "f2",
        k::F3 => "f3",
        k::F4 => "f4",
        k::F5 => "f5",
        k::F6 => "f6",
        k::F7 => "f7",
        k::F8 => "f8",
        k::F9 => "f9",
        k::F10 => "f10",
        k::F11 => "f11",
        k::F12 => "f12",
        k::Left => "arrowleft",
        k::Right => "arrowright",
        k::Up => "arrowup",
        k::Down => "arrowdown",
        k::Escape => "escape",
        k::plus | k::equal | k::KP_Add => "+",
        k::minus | k::underscore | k::KP_Subtract => "-",
        k::_0 | k::KP_0 => "0",
        _ => {
            if let Some(ch) = key.to_unicode() {
                return Some(ch.to_lowercase().to_string());
            }
            return key.name().map(|n| n.as_str().to_lowercase());
        }
    };
    Some(mapped.to_string())
}

use super::{debug_events_enabled, DevtoolsPanel};
use gdk::prelude::SeatExt;
use glib::translate::ToGlibPtr;
use gtk::prelude::WidgetExt;

/*
 * Envía el atajo nativo del WebKit Inspector (`Ctrl+Alt+1` para Elements, `Ctrl+Alt+2`
 * para Console) directamente al widget `WebKitWebViewBase` mediante `GdkEventKey`.
 * Independiente de resolución, escala HiDPI, tema o modo acoplado/desacoplado.
 * 100% Rust puro / GDK (cero HTML, CSS ni JavaScript).
 */
pub(super) fn dispatch_native_tab_shortcut(widget: &gtk::Widget, panel: DevtoolsPanel) {
    let Some(gdk_win) = widget.window() else {
        return;
    };

    let digit = panel.inspector_tab_digit();
    let keyval = gdk::keys::Key::from_unicode(digit);
    let display = gdk_win.display();
    let keyboard = display.default_seat().and_then(|seat| seat.keyboard());

    let (hardware_keycode, group) = gdk::Keymap::for_display(&display)
        .and_then(|km| km.entries_for_keyval(*keyval).into_iter().next())
        .map(|entry| (entry.keycode() as u16, entry.group() as u8))
        .unwrap_or((0, 0));

    let modifiers = gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::MOD1_MASK;
    widget.grab_focus();

    for event_type in [gdk::EventType::KeyPress, gdk::EventType::KeyRelease] {
        let mut ev = gdk::Event::new(event_type);
        if let Some(ref dev) = keyboard {
            ev.set_device(Some(dev));
        }
        if let Ok(mut key_ev) = ev.downcast::<gdk::EventKey>() {
            {
                let raw = key_ev.as_mut();
                raw.window = gdk_win.to_glib_full();
                raw.send_event = 1;
                raw.time = gdk::ffi::GDK_CURRENT_TIME as u32;
                raw.state = modifiers.bits();
                raw.keyval = *keyval;
                raw.hardware_keycode = hardware_keycode;
                raw.group = group;
                raw.is_modifier = 0;
            }
            let handled = widget.event(&key_ev);
            if debug_events_enabled() && event_type == gdk::EventType::KeyPress {
                eprintln!(
                    "[php-desktop-rs][devtools] Ctrl+Alt+{} ({}) kc={} handled={}",
                    digit,
                    panel.label(),
                    hardware_keycode,
                    handled
                );
            }
        }
    }
}

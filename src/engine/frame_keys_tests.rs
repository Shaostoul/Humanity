// Child of engine/frame_keys.rs (#[path]): the phone's own Back button at the key-handling level
// (2026-11-30, question 4 of docs/design/navigation-redesign.md). Android gives the button to winit
// as `Key::Named(NamedKey::BrowserBack)` with no physical key code (read from winit 0.30's
// platform_impl/android/keycodes.rs, not seen on a device: the phone must confirm it); `run` sends
// that key to the Menu's `phone_back` (whose order is tested in pages/menu/menu_tests.rs).

use super::{is_focus_key, is_go_back};
use winit::keyboard::{Key, NamedKey, SmolStr};

/// THE GO-BACK KEY IS ANDROID'S BACK BUTTON, AND NO OTHER KEY IS. Seen red 2026-11-30 with the
/// match on `NamedKey::GoBack` (a name winit also has, which its Android backend does not send for
/// the Back button): "Android's Back button arrives as BrowserBack".
#[test]
fn the_go_back_key_is_androids_back_button_and_nothing_else() {
    assert!(is_go_back(&Key::Named(NamedKey::BrowserBack)), "Android's Back button arrives as BrowserBack");
    for other in [Key::Named(NamedKey::Escape), Key::Named(NamedKey::Backspace), Key::Named(NamedKey::ArrowLeft), Key::Character(SmolStr::new("b"))] {
        assert!(!is_go_back(&other), "{other:?} is not the go-back key");
    }
}

/// THE KEY KEPT FROM EGUI IS THE ONE EGUI WALKS THE PAGE WITH, AND NO OTHER (navigation-redesign.md 13.31).
#[test]
fn the_focus_key_is_tab_and_nothing_else() {
    assert!(is_focus_key(&Key::Named(NamedKey::Tab)), "egui moves the keyboard on Tab");
    for other in [Key::Named(NamedKey::Enter), Key::Named(NamedKey::Alt), Key::Named(NamedKey::ArrowRight), Key::Character(SmolStr::new("\t"))] {
        assert!(!is_focus_key(&other), "{other:?} does not");
    }
}

/// NO KEY IS COMPARED BY NAME IN THE KEY HANDLER (2026-12-08): every key goes through the keymap
/// (data/keybinds.toml and the person's own key file), so a `KeyCode::` here may only be one of the
/// modifier trackers, which say what is HELD with a key, never what a key does. (The phone's Back
/// button above is the operating system's, as the Windows key is on a desktop, and the focus key is egui's.)
///
/// Seen red 2026-12-08 against the handler as it was (576c4ff38's frame_keys.rs): "the key handler
/// compares a key by name: KeyCode::Escape".
#[test]
fn no_key_is_compared_by_name_in_the_key_handler() {
    const TRACKERS: [&str; 8] = ["ControlLeft", "ControlRight", "SuperLeft", "SuperRight", "ShiftLeft", "ShiftRight", "AltLeft", "AltRight"];
    let src = include_str!("frame_keys.rs");
    let code = src.split("#[cfg(test)]").next().unwrap_or(src);
    for (at, _) in code.match_indices("KeyCode::") {
        let name: String = code[at + "KeyCode::".len()..].chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
        assert!(TRACKERS.contains(&name.as_str()), "the key handler compares a key by name: KeyCode::{name}");
    }
}

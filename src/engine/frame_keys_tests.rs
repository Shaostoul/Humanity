// Child of engine/frame_keys.rs (#[path]): the phone's own Back button at the key-handling level
// (2026-11-30, question 4 of docs/design/navigation-redesign.md). Android gives the button to winit
// as `Key::Named(NamedKey::BrowserBack)` with no physical key code (read from winit 0.30's
// platform_impl/android/keycodes.rs, not seen on a device: the phone must confirm it); `run` sends
// that key to the Menu's `phone_back` (whose order is tested in pages/menu/menu_tests.rs).

use super::is_go_back;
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

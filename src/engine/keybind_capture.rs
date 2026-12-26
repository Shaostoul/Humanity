//! Keybind CAPTURE step (Settings > Controls, 2026-08-12), extracted from
//! lib.rs's raw winit keyboard arm per the monolith ratchet.
//!
//! While a bind cell is armed (`GuiState.prefs.keybind_capture` is Some: a cell on
//! the Controls page, or Settings > Audio's push key), the next key press
//! becomes that bind:
//!   - the Back key (the keymap's menu_back, Esc as shipped) cancels,
//!   - Delete clears the slot (unbinds),
//!   - Ctrl, Shift and Alt held with the key make a chord ("Ctrl+KeyZ"); one of
//!     them pressed on its own is a key of its own (Left Shift can sprint),
//!   - a key the operating system keeps (the Windows key, Alt+F4, Print Screen:
//!     `input::key_names::OS_RESERVED`) is refused with the reason in words,
//!   - a key another action holds arms `keybind_conflict` so the page can ask
//!     before moving it (never a silent double-bind),
//!   - anything else binds and marks the KEY FILE dirty: the frame's tail writes
//!     the person's own keybinds.toml (`config::keybinds_file::save_if_changed`),
//!     never config.json (2026-12-08).
//!
//! Key identity is the KeyCode debug name ("Escape", "Delete", "KeyT"), the
//! same convention as the rest of the keymap, so this module needs no winit
//! import and its tests run headless.

use crate::gui::GuiState;
use humanity_core::i18n::{t_dyn, tf};
use humanity_core::input::bindings::{chord_text, pretty_key_name, reserved_reason, BindOutcome, GameAction, Mods};
use humanity_core::input::key_names;

/// The key that clears a slot while a capture is armed. A control of the capture itself, like the
/// Back key that cancels it: the page says so in its words (`controls.keybinds_hint`).
const CLEAR_KEY: &str = "Delete";

/// Apply one keyboard event to an armed capture. Returns true when the event
/// was CONSUMED (a capture was armed and this was a press): the caller must
/// then skip every other key handler for this event. Releases are never
/// consumed, so held-state trackers (voice push key, reveal peek, movement)
/// clear correctly while a capture is armed -- the same hygiene as the
/// in-world modal guard. A modifier pressed on its own is not consumed either
/// while it might start a chord: the capture waits for the key it is held with.
pub fn handle_keybind_capture(gui: &mut GuiState, key_name: &str, mods: Mods, pressed: bool) -> bool {
    let Some((action, secondary)) = gui.prefs.keybind_capture else {
        return false;
    };
    if !pressed {
        // Letting go of a modifier with no key pressed binds the modifier itself.
        if key_names::is_modifier(key_name) && gui.prefs.keybind_capture_modifier.as_deref() == Some(key_name) {
            gui.prefs.keybind_capture_modifier = None;
            bind(gui, action, secondary, key_name);
        }
        return false;
    }
    if key_names::is_modifier(key_name) {
        // Wait: either a key comes while it is held (a chord) or it is let go (the modifier alone).
        gui.prefs.keybind_capture_modifier = Some(key_name.to_string());
        return true;
    }
    gui.prefs.keybind_capture_modifier = None;
    if gui.prefs.keybinds.matches(GameAction::MenuBack, key_name, mods) && !mods_differ_from_back(gui, key_name, mods) {
        gui.prefs.keybind_capture = None;
        gui.prefs.keybind_status.clear();
        return true;
    }
    if key_name == CLEAR_KEY && mods == Mods::NONE {
        gui.prefs.keybinds.clear_slot(action, secondary);
        gui.prefs.keybind_capture = None;
        gui.prefs.keybind_status.clear();
        gui.prefs.keybinds_dirty = true;
        return true;
    }
    bind(gui, action, secondary, &chord_text(mods, key_name));
    true
}

/// The Back key cancels only when pressed as bound: Shift+Escape may be a key of its own.
fn mods_differ_from_back(gui: &GuiState, key_name: &str, mods: Mods) -> bool {
    mods != Mods::NONE && gui.prefs.keybinds.keys(GameAction::MenuBack).iter().all(|c| c != &chord_text(mods, key_name))
}

/// Bind `chord` to the armed slot: refused with a reason for a key the operating system keeps, a
/// confirm for a key another action holds, else bound and the key file marked for writing.
fn bind(gui: &mut GuiState, action: GameAction, secondary: bool, chord: &str) {
    gui.prefs.keybind_capture = None;
    if let Some(why) = reserved_reason(chord) {
        gui.prefs.keybind_status = tf("controls.capture_reserved", &[("key", &pretty_key_name(chord)), ("why", &t_dyn(why))]);
        return;
    }
    match gui.prefs.keybinds.try_bind(action, secondary, chord) {
        BindOutcome::Bound | BindOutcome::AlreadyBound => {
            gui.prefs.keybind_status.clear();
            gui.prefs.keybinds_dirty = true;
        }
        BindOutcome::Conflict(holder) => {
            gui.prefs.keybind_conflict = Some((action, secondary, chord.to_string(), holder));
            gui.prefs.keybind_status.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn armed(action: GameAction, secondary: bool) -> GuiState {
        let mut gui = GuiState::default();
        gui.prefs.keybind_capture = Some((action, secondary));
        gui.prefs.settings_dirty = false;
        gui
    }

    const CTRL: Mods = Mods { ctrl: true, shift: false, alt: false };

    #[test]
    fn nothing_armed_consumes_nothing() {
        let mut gui = GuiState::default();
        gui.prefs.keybind_capture = None;
        assert!(!handle_keybind_capture(&mut gui, "KeyT", Mods::NONE, true));
    }

    #[test]
    fn the_back_key_cancels_without_binding() {
        let mut gui = armed(GameAction::Inventory, false);
        assert!(handle_keybind_capture(&mut gui, "Escape", Mods::NONE, true));
        assert_eq!(gui.prefs.keybind_capture, None);
        assert!(gui.prefs.keybinds.is(GameAction::Inventory, "KeyI"), "bind unchanged");
        assert!(!gui.prefs.keybinds_dirty);
    }

    #[test]
    fn delete_clears_the_slot() {
        let mut gui = armed(GameAction::Inventory, false);
        assert!(handle_keybind_capture(&mut gui, "Delete", Mods::NONE, true));
        assert!(!gui.prefs.keybinds.is(GameAction::Inventory, "KeyI"));
        assert!(gui.prefs.keybinds_dirty, "an unbind must persist");
    }

    /// A key the operating system keeps is refused, in words that say why. The F row is NOT
    /// refused any more (2026-12-08): F2 is a developer key of the keymap, so taking it raises the
    /// confirm like any other taken key.
    #[test]
    fn a_key_the_system_keeps_is_refused_with_a_reason() {
        let mut gui = armed(GameAction::Inventory, false);
        assert!(handle_keybind_capture(&mut gui, "F4", Mods { alt: true, ..Mods::NONE }, true));
        assert_eq!(gui.prefs.keybind_capture, None);
        assert!(gui.prefs.keybind_status.contains("Alt+F4"), "the person must see why: {}", gui.prefs.keybind_status);
        assert!(gui.prefs.keybinds.is(GameAction::Inventory, "KeyI"), "bind unchanged");
        assert!(!gui.prefs.keybinds_dirty);
        let mut gui = armed(GameAction::Inventory, false);
        assert!(handle_keybind_capture(&mut gui, "F2", Mods::NONE, true));
        assert_eq!(gui.prefs.keybind_conflict.as_ref().map(|c| c.3), Some(GameAction::PerfOverlay));
    }

    /// THE CONTROLS PAGE WRITES THE PERSON'S KEY FILE, NOT config.json: a bind marks the key file
    /// for writing and leaves the settings alone.
    ///
    /// Seen red 2026-12-08 with a bind also marking `settings_dirty`: "config.json is not saved
    /// for a key".
    #[test]
    fn free_key_binds_and_marks_the_key_file() {
        let mut gui = armed(GameAction::Inventory, false);
        assert!(handle_keybind_capture(&mut gui, "KeyN", Mods::NONE, true));
        assert!(gui.prefs.keybinds.is(GameAction::Inventory, "KeyN"));
        assert!(!gui.prefs.keybinds.is(GameAction::Inventory, "KeyI"));
        assert!(gui.prefs.keybinds_dirty);
        assert!(!gui.prefs.settings_dirty, "config.json is not saved for a key");
        assert_eq!(gui.prefs.keybind_capture, None);
    }

    /// Ctrl held with a key makes a chord; a modifier pressed and let go alone is a key of its own.
    #[test]
    fn modifiers_make_chords_or_bind_alone() {
        let mut gui = armed(GameAction::Inventory, false);
        assert!(handle_keybind_capture(&mut gui, "ControlLeft", CTRL, true), "a modifier waits");
        assert_eq!(gui.prefs.keybind_capture, Some((GameAction::Inventory, false)), "still armed");
        assert!(handle_keybind_capture(&mut gui, "KeyK", CTRL, true));
        assert_eq!(gui.prefs.keybinds.keys(GameAction::Inventory)[0], "Ctrl+KeyK");

        let mut gui = armed(GameAction::Crouch, false);
        handle_keybind_capture(&mut gui, "ControlLeft", CTRL, true);
        handle_keybind_capture(&mut gui, "ControlLeft", Mods::NONE, false);
        assert_eq!(gui.prefs.keybinds.keys(GameAction::Crouch)[0], "ControlLeft", "Ctrl alone may crouch");
    }

    #[test]
    fn taken_key_raises_the_confirm_instead_of_binding() {
        let mut gui = armed(GameAction::Inventory, false);
        assert!(handle_keybind_capture(&mut gui, "KeyE", Mods::NONE, true)); // Interact's key
        assert!(gui.prefs.keybinds.is(GameAction::Interact, "KeyE"), "map unchanged");
        assert!(!gui.prefs.keybinds.is(GameAction::Inventory, "KeyE"));
        let (action, secondary, key, holder) =
            gui.prefs.keybind_conflict.clone().expect("conflict armed");
        assert_eq!(action, GameAction::Inventory);
        assert!(!secondary);
        assert_eq!(key, "KeyE");
        assert_eq!(holder, GameAction::Interact);
        assert!(!gui.prefs.keybinds_dirty);
    }

    #[test]
    fn releases_fall_through_unconsumed() {
        let mut gui = armed(GameAction::Inventory, false);
        assert!(!handle_keybind_capture(&mut gui, "KeyT", Mods::NONE, false));
        assert_eq!(gui.prefs.keybind_capture, Some((GameAction::Inventory, false)));
    }

    /// The push key is a binding like any other: taking CapsLock for another action asks first,
    /// rather than both firing.
    #[test]
    fn the_voice_push_key_is_one_more_binding() {
        let mut gui = armed(GameAction::Inventory, false);
        assert!(handle_keybind_capture(&mut gui, "CapsLock", Mods::NONE, true));
        assert_eq!(gui.prefs.keybind_conflict.as_ref().map(|c| c.3), Some(GameAction::PushToTalk));
    }
}

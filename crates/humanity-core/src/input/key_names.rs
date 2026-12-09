//! What a keyboard has and what the operating system keeps: the facts the keymap files are checked
//! against (2026-12-08). Not bindings: which key does what lives in `data/keybinds.toml` and in the
//! person's own copy beside their settings (`bindings.rs` says how the two meet).
//!
//! KEY NAMES are the W3C "UI Events KeyboardEvent code" values (https://www.w3.org/TR/uievents-code/),
//! which are winit 0.30's `KeyCode` variant names exactly, so the game's key handler names a key by
//! `format!("{:?}", KeyCode)` and finds it here with no table between them, and a browser's
//! `KeyboardEvent.code` names keys the same way. A code is where the key SITS (on a US layout), not
//! the letter printed on it, so "KeyW" is the key above "KeyS" on any keyboard: movement keeps its
//! shape on AZERTY. The list is the keyboard's vocabulary, a closed set fixed by the standard, not a
//! list of things that grow (docs/design/infinite-of-x.md), so it is code.
//!
//! In the files, letters and digits are written bare ("W", "1") and every other key by its code
//! ("Space", "ShiftLeft", "F1"); [`canonical`] reads both, any case, and [`file_name`] writes the
//! short form back.

/// Every key code winit 0.30 reports (its `KeyCode` enum, read from winit-0.30.13
/// `src/keyboard.rs`). The order is winit's.
pub const KEY_CODES: &[&str] = &[
    "Backquote", "Backslash", "BracketLeft", "BracketRight", "Comma", "Digit0", "Digit1", "Digit2", "Digit3", "Digit4",
    "Digit5", "Digit6", "Digit7", "Digit8", "Digit9", "Equal", "IntlBackslash", "IntlRo", "IntlYen", "KeyA", "KeyB",
    "KeyC", "KeyD", "KeyE", "KeyF", "KeyG", "KeyH", "KeyI", "KeyJ", "KeyK", "KeyL", "KeyM", "KeyN", "KeyO", "KeyP", "KeyQ",
    "KeyR", "KeyS", "KeyT", "KeyU", "KeyV", "KeyW", "KeyX", "KeyY", "KeyZ", "Minus", "Period", "Quote", "Semicolon",
    "Slash", "AltLeft", "AltRight", "Backspace", "CapsLock", "ContextMenu", "ControlLeft", "ControlRight", "Enter",
    "SuperLeft", "SuperRight", "ShiftLeft", "ShiftRight", "Space", "Tab", "Convert", "KanaMode", "Lang1", "Lang2",
    "Lang3", "Lang4", "Lang5", "NonConvert", "Delete", "End", "Help", "Home", "Insert", "PageDown", "PageUp", "ArrowDown",
    "ArrowLeft", "ArrowRight", "ArrowUp", "NumLock", "Numpad0", "Numpad1", "Numpad2", "Numpad3", "Numpad4", "Numpad5",
    "Numpad6", "Numpad7", "Numpad8", "Numpad9", "NumpadAdd", "NumpadBackspace", "NumpadClear", "NumpadClearEntry",
    "NumpadComma", "NumpadDecimal", "NumpadDivide", "NumpadEnter", "NumpadEqual", "NumpadHash", "NumpadMemoryAdd",
    "NumpadMemoryClear", "NumpadMemoryRecall", "NumpadMemoryStore", "NumpadMemorySubtract", "NumpadMultiply",
    "NumpadParenLeft", "NumpadParenRight", "NumpadStar", "NumpadSubtract", "Escape", "Fn", "FnLock", "PrintScreen",
    "ScrollLock", "Pause", "BrowserBack", "BrowserFavorites", "BrowserForward", "BrowserHome", "BrowserRefresh",
    "BrowserSearch", "BrowserStop", "Eject", "LaunchApp1", "LaunchApp2", "LaunchMail", "MediaPlayPause", "MediaSelect",
    "MediaStop", "MediaTrackNext", "MediaTrackPrevious", "Power", "Sleep", "AudioVolumeDown", "AudioVolumeMute",
    "AudioVolumeUp", "WakeUp", "Meta", "Hyper", "Turbo", "Abort", "Resume", "Suspend", "Again", "Copy", "Cut", "Find",
    "Open", "Paste", "Props", "Select", "Undo", "Hiragana", "Katakana", "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8",
    "F9", "F10", "F11", "F12", "F13", "F14", "F15", "F16", "F17", "F18", "F19", "F20", "F21", "F22", "F23", "F24", "F25",
    "F26", "F27", "F28", "F29", "F30", "F31", "F32", "F33", "F34", "F35",
];

/// The code a name in a keymap file means, or None when no key is called that: a code as listed
/// in [`KEY_CODES`] in any case ("space" is "Space"), or a bare letter or digit ("w" is "KeyW",
/// "1" is "Digit1").
pub fn canonical(name: &str) -> Option<&'static str> {
    let name = name.trim();
    let mut chars = name.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        let wanted = if c.is_ascii_alphabetic() {
            format!("Key{}", c.to_ascii_uppercase())
        } else if c.is_ascii_digit() {
            format!("Digit{c}")
        } else {
            return None;
        };
        return KEY_CODES.iter().copied().find(|k| *k == wanted);
    }
    KEY_CODES.iter().copied().find(|k| k.eq_ignore_ascii_case(name))
}

/// A code as a keymap file writes it: "KeyW" as "W", "Digit1" as "1", every other code as itself.
pub fn file_name(code: &str) -> &str {
    code.strip_prefix("Key")
        .or_else(|| code.strip_prefix("Digit"))
        .filter(|rest| rest.len() == 1)
        .unwrap_or(code)
}

/// A keyboard's modifier keys, which a chord may also name as `Ctrl+`, `Shift+` and `Alt+`.
/// Pressed alone they are ordinary keys (Shift is the default sprint, Alt frees the cursor).
pub fn is_modifier(code: &str) -> bool {
    matches!(code, "ShiftLeft" | "ShiftRight" | "ControlLeft" | "ControlRight" | "AltLeft" | "AltRight" | "SuperLeft" | "SuperRight")
}

/// The reason given for the Windows (Command) key, alone or as a modifier.
pub const SUPER_REASON: &str = "controls.reserved.super";

/// A modifier word naming the Windows key (Command on a Mac): a chord written with it is the
/// operating system's ([`SUPER_REASON`]), not an unknown word.
pub fn is_os_modifier_word(word: &str) -> bool {
    ["win", "windows", "super", "cmd", "command", "meta", "os"].iter().any(|w| w.eq_ignore_ascii_case(word))
}

/// Keys and combinations the operating system acts on before the game sees them, each with the
/// i18n key of the words that say why (Settings > Controls lists them; data/keybinds.toml's
/// header names them too). A keymap file that binds one is refused. Written in the files' own
/// chord form ("Alt+Tab"); `Super` is the Windows key, Command on a Mac.
pub const OS_RESERVED: &[(&str, &str)] = &[
    ("SuperLeft", SUPER_REASON),
    ("SuperRight", SUPER_REASON),
    ("PrintScreen", "controls.reserved.print_screen"),
    ("Alt+Tab", "controls.reserved.alt_tab"),
    ("Alt+F4", "controls.reserved.alt_f4"),
    ("Alt+Space", "controls.reserved.alt_space"),
    ("Alt+Escape", "controls.reserved.alt_escape"),
    ("Ctrl+Escape", "controls.reserved.ctrl_escape"),
    ("Ctrl+Shift+Escape", "controls.reserved.ctrl_shift_escape"),
    ("Ctrl+Alt+Delete", "controls.reserved.ctrl_alt_delete"),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Letters and digits read bare and in any case; codes read in any case; nothing else does.
    #[test]
    fn names_read_bare_or_as_codes() {
        assert_eq!(canonical("W"), Some("KeyW"));
        assert_eq!(canonical("w"), Some("KeyW"));
        assert_eq!(canonical("1"), Some("Digit1"));
        assert_eq!(canonical("space"), Some("Space"));
        assert_eq!(canonical("ShiftLeft"), Some("ShiftLeft"));
        assert_eq!(canonical("KeyW"), Some("KeyW"));
        assert_eq!(canonical("Spce"), None);
        assert_eq!(canonical("+"), None);
        assert_eq!(canonical(""), None);
        assert_eq!(file_name("KeyW"), "W");
        assert_eq!(file_name("Digit0"), "0");
        assert_eq!(file_name("Space"), "Space");
        assert_eq!(file_name("KeyboardThing"), "KeyboardThing");
    }

    /// Every reserved combination is written in a form the files can read (so the refusal can
    /// match it), and names a reason.
    #[test]
    fn every_reserved_combination_parses() {
        for (chord, why) in OS_RESERVED {
            let key = chord.rsplit('+').next().unwrap_or(chord);
            assert!(canonical(key).is_some(), "{chord}: {key} is not a key name");
            assert!(why.starts_with("controls.reserved."), "{chord}: {why}");
        }
    }
}

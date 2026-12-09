//! Input types shared across the engine.
//!
//! `bindings` is the keymap (Settings > Controls): the actions, the chord grammar, the live map and
//! its one-key-one-action rule. Which key does what is DATA (2026-12-08): `data/keybinds.toml` holds
//! the defaults and the person's own `keybinds.toml` beside their settings holds what they changed;
//! `keymap_file` reads and writes both, and `key_names` is what a keyboard has and what the
//! operating system keeps. The engine's key handler (src/engine/frame_keys.rs) asks the map.

// The keymap is the desktop's (a keyboard, and its words from the native-only i18n); the relay
// reads no keys.
#[cfg(feature = "native")]
pub mod bindings;
#[cfg(feature = "native")]
pub mod key_names;
#[cfg(feature = "native")]
pub mod keymap_file;

/// Current frame's input state, stored in DataStore as "input_state".
/// Updated each frame by the platform layer (native winit or WASM event listeners).
#[derive(Debug, Clone, Default)]
pub struct InputState {
    /// Movement keys (WASD or equivalent).
    pub forward: bool,
    pub backward: bool,
    pub left: bool,
    pub right: bool,
    /// Jump (Space).
    pub jump: bool,
    /// Interact key (E or left click).
    pub interact: bool,
    /// Mouse delta this frame (pixels of motion).
    pub mouse_dx: f32,
    pub mouse_dy: f32,
}

/// Processes raw input events into game actions.
pub struct InputManager {
    // TODO: action map, pressed/released state
}

impl InputManager {
    pub fn new() -> Self {
        Self {}
    }
}

//! Key bindings: which key drives which action (Settings > Controls since 2026-08-12; the keys
//! moved into data files on 2026-12-08).
//!
//! WHERE THE KEYS LIVE. Operator, 2026-12-08: "Can we not make all bindings rebindable in a human
//! readable format editable with a text editor like notepad++? The notepad fallback always ensure
//! people can edit variables we want editable without requiring rebuilding the exe." So:
//! - `data/keybinds.toml` holds the DEFAULT key of every action (built into the exe as well, and read
//!   from the data folder first, as every data file is: `embedded_data.rs`).
//! - The person's own `keybinds.toml`, beside their config.json, holds only what they changed, in the
//!   same format; Settings > Controls writes it and nothing else (src/config/keybinds_file.rs).
//! - Both are read again while the game runs (the data folder's watcher); a file that does not read
//!   is refused whole, the keys stay as they were, and the screen says which line and why
//!   ([`super::keymap_file`]).
//! - The website has no copy of this keymap, because the website does not run the 3D game (its own
//!   page shortcuts are `data/keybindings/web.json`); the web-mirrors-native rule has nothing to
//!   mirror here.
//!
//! THIS MODULE holds what code must: the actions (each one welded to the handler that does it), their
//! stable ids, the chord grammar, the live map and its one rule (one key, one action). No key is
//! written here as a default: `no_key_is_written_into_rust_as_a_default` reads this file and fails
//! on one.
//!
//! KEY NAMES are W3C key codes, which are winit's `KeyCode` names (`key_names.rs`): the handler
//! names a key `format!("{:?}", KeyCode)` and asks [`Keybinds::matches`]. A CHORD is a key with the
//! modifiers held, stored as `Ctrl+Shift+Alt+KeyZ` (that order, those words, any of the three). A
//! key bound ALONE works whatever modifiers are held (so walking and sprinting mix); a chord with
//! modifiers needs exactly those held (so Ctrl+Z undoes and Ctrl+Shift+Z redoes).

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use super::key_names;
use crate::i18n::{t, t_dyn, tf};

/// Declares the actions: the enum, the list of them all (so a test can hold every one to a default
/// in the data file) and each one's stable id, the name the files use. One line each, so the three
/// cannot drift.
macro_rules! game_actions {
    ($($(#[$meta:meta])* $variant:ident => $id:literal,)*) => {
        /// Every action a key can drive. An action exists here only if code somewhere does it; its
        /// keys, its group on the Controls page and its words are data (data/keybinds.toml,
        /// data/i18n/en.json `controls.action.<id>`).
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum GameAction {
            $($(#[$meta])* $variant,)*
        }

        impl GameAction {
            /// Every action, in declaration order.
            pub const ALL: &'static [GameAction] = &[$(GameAction::$variant,)*];

            /// The stable id the keymap files name this action by.
            pub fn id(self) -> &'static str {
                match self {
                    $(GameAction::$variant => $id,)*
                }
            }
        }
    };
}

game_actions! {
    // Movement (held)
    MoveForward => "move_forward",
    MoveBack => "move_back",
    MoveLeft => "move_left",
    MoveRight => "move_right",
    /// Jump on foot; ascend in dev flight; an elevator's car up one stop.
    Jump => "jump",
    /// Sprint on foot; descend in dev flight; an elevator's car down one stop.
    Sprint => "sprint",
    /// Held (or toggled, Settings > Controls > Crouch) to crouch on foot (character animation rung 2a).
    Crouch => "crouch",
    // Interaction
    /// Talk, doors, machines, vehicles, seats; banks right in dev flight; builds a piece in hand.
    Interact => "interact",
    /// Swing the held tool (or bare hands) at the faced creature; takes down a piece in hand.
    AttackSwing => "attack_swing",
    /// Held: put down what is in the hand. Tapped: pick up again what was put down last (engine/giving.rs).
    DropThing => "drop_thing",
    /// Held down at a plot on the town square's floor map: move your home there (engine/floor_map.rs).
    ChooseHome => "choose_home",
    Inventory => "inventory",
    /// The light you carry, on or off (engine/held_light.rs).
    HeldLight => "held_light",
    /// Leave the copy of a home you look round, back to where you were (engine/home_look.rs).
    GoBackHome => "go_back_home",
    /// Held: peek hidden labels through walls.
    RevealPeek => "reveal_peek",
    /// Open the in-world chat panel.
    OpenChat => "open_chat",
    // Hotbar (the HUD ability bar's slots 1 to 9)
    Hotbar1 => "hotbar_1",
    Hotbar2 => "hotbar_2",
    Hotbar3 => "hotbar_3",
    Hotbar4 => "hotbar_4",
    Hotbar5 => "hotbar_5",
    Hotbar6 => "hotbar_6",
    Hotbar7 => "hotbar_7",
    Hotbar8 => "hotbar_8",
    Hotbar9 => "hotbar_9",
    // Camera
    /// First or third person.
    ToggleView => "toggle_view",
    /// Enter or leave the orbit camera.
    OrbitCamera => "orbit_camera",
    /// Perspective or orthographic (orbit camera only).
    ToggleOrtho => "toggle_ortho",
    /// Swap the third-person shoulder; banks left in dev flight.
    ShoulderSwap => "shoulder_swap",
    /// Held: free the mouse cursor in the world (v0.735).
    FreeCursor => "free_cursor",
    /// Take a photograph: a camera of its own beside you (engine/photo_mode.rs).
    PhotoMode => "photo_mode",
    /// Save a picture of the screen, with the date and the place in its name (engine/pictures.rs).
    Screenshot => "screenshot",
    // World
    /// Open or close the construction editor.
    BuildEditor => "build_editor",
    /// Show or hide the home's roof; turns a built piece in hand a quarter (engine/build_place.rs).
    ToggleRoof => "toggle_roof",
    /// Step the ship generator's zone view: your ship, every size, cut in half, cut across.
    ToggleZoneView => "toggle_zone_view",
    /// Swap the zone view's look: zone colours or materials.
    ShipLook => "ship_look",
    /// The walk-up creature editor (Dev play mode and cheats only).
    CreatureEditor => "creature_editor",
    /// Edit look: to the figure looked at before, and back (gui/pages/showroom/figures.rs).
    CompareBodies => "compare_bodies",
    // The construction editor
    Undo => "undo",
    Redo => "redo",
    /// Stamp a copy of the selection.
    Duplicate => "duplicate",
    /// Turn the held structure piece 15 degrees one way or the other.
    RotatePieceLeft => "rotate_piece_left",
    RotatePieceRight => "rotate_piece_right",
    // On every screen
    /// Close what is nearest, go back a page, or go into the world (gui/history.rs `escape`);
    /// cancels a key capture on the Controls page.
    MenuBack => "menu_back",
    /// Held: the keymap overlay for the current screen.
    KeymapOverlay => "keymap_overlay",
    /// Back and forward through the pages visited (navigation rung 4); never while a text box has
    /// the keyboard, where the same keys may move the cursor.
    HistoryBack => "history_back",
    HistoryForward => "history_forward",
    /// The "Size of everything" setting, which is the whole app's zoom (gui/font_size.rs).
    FontLarger => "font_larger",
    FontSmaller => "font_smaller",
    FontReset => "font_reset",
    /// Open or close the chat box on a page, as its button does (gui/chat_box.rs).
    ChatBox => "chat_box",
    /// Every button's name at once, as the question mark at the end of System's column does (gui/widgets/hint/every.rs).
    ShowNames => "show_names",
    /// Paste a clipboard image on the Chat page.
    PasteImage => "paste_image",
    /// Held: talk in a call in push-to-talk or push-to-mute (Settings > Audio > Voice).
    PushToTalk => "push_to_talk",
    // Diagnostics and developer tools
    PerfOverlay => "perf_overlay",
    NetworkOverlay => "network_overlay",
    SystemOverlay => "system_overlay",
    /// Save the camera's place and aim to debug/bookmarks.json.
    SaveBookmark => "save_bookmark",
    /// Mark this moment for the play journal.
    PlayMark => "play_mark",
    /// Fly mode on or off: no gravity, through walls (a cheat: the Cheats page, 2026-12-11).
    LeaveBody => "leave_body",
    /// The sliders of the cloud you are, on yourself (engine/cloud_panel.rs).
    CloudSliders => "cloud_sliders",
    CloudDevPanel => "cloud_dev_panel",
    WeatherPanel => "weather_panel",
    DebugConsole => "debug_console",
}

impl GameAction {
    /// The action a file names, or None.
    pub fn from_id(id: &str) -> Option<GameAction> {
        Self::ALL.iter().copied().find(|a| a.id() == id)
    }

    /// The action's name as a person reads it (data/i18n/en.json `controls.action.<id>`).
    pub fn label(self) -> &'static str {
        t_dyn(&format!("controls.action.{}", self.id()))
    }

    /// Does this act at one place in the world only, where it has its key to itself? F swings a tool everywhere,
    /// and on the town square's floor map it chooses a home.
    pub fn of_a_place(self) -> bool {
        matches!(self, GameAction::ChooseHome)
    }

    /// May one key drive both? Only an action of a place and one that acts everywhere: at the place the
    /// first has it, and anywhere else the second ([`Keybinds::actions_at`]).
    pub fn may_share(self, other: GameAction) -> bool {
        self.of_a_place() != other.of_a_place()
    }

    /// The i18n key of the action's plain-language hint.
    pub fn hint_key(self) -> String {
        format!("controls.action.{}_hint", self.id())
    }
}

/// Hotbar actions in slot order, so the key handler maps a press to a slot index.
pub const HOTBAR: &[GameAction] = &[
    GameAction::Hotbar1,
    GameAction::Hotbar2,
    GameAction::Hotbar3,
    GameAction::Hotbar4,
    GameAction::Hotbar5,
    GameAction::Hotbar6,
    GameAction::Hotbar7,
    GameAction::Hotbar8,
    GameAction::Hotbar9,
];

/// The modifiers held with a key. Ctrl is Control or, on a Mac, Command (the key handler tracks
/// both as one).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Mods {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

impl Mods {
    pub const NONE: Mods = Mods { ctrl: false, shift: false, alt: false };

    fn any(self) -> bool {
        self.ctrl || self.shift || self.alt
    }
}

/// The modifier words of the chord grammar, in their written order.
const CTRL: &str = "Ctrl";
const SHIFT: &str = "Shift";
const ALT: &str = "Alt";

/// A chord as stored: `Ctrl+Shift+Alt+<code>`, the modifiers held (in that order) and the key code.
pub fn chord_text(mods: Mods, code: &str) -> String {
    let mut s = String::new();
    for (on, word) in [(mods.ctrl, CTRL), (mods.shift, SHIFT), (mods.alt, ALT)] {
        if on {
            s.push_str(word);
            s.push('+');
        }
    }
    s.push_str(code);
    s
}

/// A stored chord's modifiers and key code. Stored chords are canonical (every way into the map
/// checks them), so this only splits.
pub fn split_chord(chord: &str) -> (Mods, &str) {
    let mut mods = Mods::NONE;
    let mut rest = chord;
    while let Some((word, tail)) = rest.split_once('+') {
        match word {
            CTRL => mods.ctrl = true,
            SHIFT => mods.shift = true,
            ALT => mods.alt = true,
            _ => break,
        }
        rest = tail;
    }
    (mods, rest)
}

/// Why a chord written in a file cannot be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChordProblem {
    /// An empty string.
    Empty,
    /// No key is called that.
    UnknownKey(String),
    /// A modifier that is not Ctrl, Shift or Alt.
    UnknownModifier(String),
    /// The operating system acts on it first; the i18n key of the reason.
    Reserved(&'static str),
}

/// Read a chord as a person writes it ("Ctrl+Shift+Z", "space", "W") into its stored form
/// ("Ctrl+Shift+KeyZ", "Space", "KeyW"). Modifiers in any case and order; Control is Ctrl.
pub fn parse_chord(text: &str) -> Result<String, ChordProblem> {
    let text = text.trim();
    if text.is_empty() {
        return Err(ChordProblem::Empty);
    }
    let parts: Vec<&str> = text.split('+').map(str::trim).collect();
    let (key, modifiers) = parts.split_last().expect("split yields at least one part");
    let mut mods = Mods::NONE;
    for word in modifiers {
        if word.eq_ignore_ascii_case(CTRL) || word.eq_ignore_ascii_case("control") {
            mods.ctrl = true;
        } else if word.eq_ignore_ascii_case(SHIFT) {
            mods.shift = true;
        } else if word.eq_ignore_ascii_case(ALT) {
            mods.alt = true;
        } else if key_names::is_os_modifier_word(word) {
            return Err(ChordProblem::Reserved(key_names::SUPER_REASON));
        } else {
            return Err(ChordProblem::UnknownModifier(word.to_string()));
        }
    }
    let code = key_names::canonical(key).ok_or_else(|| ChordProblem::UnknownKey(key.to_string()))?;
    let chord = chord_text(mods, code);
    if let Some(why) = reserved_reason(&chord) {
        return Err(ChordProblem::Reserved(why));
    }
    Ok(chord)
}

/// The i18n key of why the operating system keeps this stored chord, or None when the game may
/// have it. Matches the key alone too: the Windows key is the system's with or without Ctrl.
pub fn reserved_reason(chord: &str) -> Option<&'static str> {
    let (mods, code) = split_chord(chord);
    key_names::OS_RESERVED.iter().find_map(|(written, why)| {
        let (want_mods, want_key) = split_written(written)?;
        let alone = !want_mods.any();
        (want_key == code && (alone || want_mods == mods)).then_some(*why)
    })
}

/// One of `key_names::OS_RESERVED`'s written chords as modifiers and a code.
fn split_written(written: &str) -> Option<(Mods, &'static str)> {
    let (mods, key) = split_chord(written);
    Some((mods, key_names::canonical(key)?))
}

/// A stored chord as the files write it: "Ctrl+Shift+KeyZ" as "Ctrl+Shift+Z".
pub fn file_chord(chord: &str) -> String {
    let (mods, code) = split_chord(chord);
    chord_text(mods, key_names::file_name(code))
}

/// A stored chord as a person reads it on screen ("Ctrl+Z", "Left Shift", "Space"), the words from
/// data/i18n/en.json (`keys.<code>`; letters, digits and F keys show as themselves). An empty
/// string is no key: "(none)".
pub fn pretty_key_name(chord: &str) -> String {
    if chord.is_empty() {
        return t("keys.none").to_string();
    }
    let (mods, code) = split_chord(chord);
    let mut s = String::new();
    for (on, key) in [(mods.ctrl, "keys.ctrl"), (mods.shift, "keys.shift"), (mods.alt, "keys.alt")] {
        if on {
            s.push_str(t_dyn(key));
            s.push('+');
        }
    }
    let own = format!("keys.{code}");
    if crate::i18n::has(&own) {
        s.push_str(t_dyn(&own));
    } else if let Some(n) = code.strip_prefix("Numpad").filter(|n| n.len() == 1) {
        s.push_str(&tf("keys.numpad_digit", &[("n", &n)]));
    } else {
        s.push_str(key_names::file_name(code));
    }
    s
}

/// One action's default, as data/keybinds.toml gives it.
#[derive(Debug, Clone, PartialEq)]
pub struct DefaultKeys {
    pub action: GameAction,
    /// The `[group]` line it sits under: its group on the Controls page (`controls.group.<group>`).
    pub group: String,
    /// Stored chords, first is the primary.
    pub keys: Vec<String>,
}

/// The default keymap: every action's default keys, in the data file's order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Keymap {
    pub entries: Vec<DefaultKeys>,
}

impl Keymap {
    /// The keymap built into the exe (data/keybinds.toml as compiled), read once. Its file is
    /// pinned by `the_shipped_keymap_reads_and_gives_every_action_a_default`.
    pub fn shipped() -> Arc<Keymap> {
        static SHIPPED: OnceLock<Arc<Keymap>> = OnceLock::new();
        SHIPPED
            .get_or_init(|| {
                let text = crate::embedded_data::KEYBINDS_TOML;
                Arc::new(super::keymap_file::parse_defaults(text).unwrap_or_else(|problems| {
                    panic!("the keymap built into the exe does not read: {problems:?}")
                }))
            })
            .clone()
    }

    /// The default keys of an action (empty when it has none, or is missing).
    pub fn keys_of(&self, action: GameAction) -> &[String] {
        self.entries.iter().find(|e| e.action == action).map(|e| e.keys.as_slice()).unwrap_or(&[])
    }

    /// The groups in the order the file first names them.
    pub fn groups(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for e in &self.entries {
            if !out.contains(&e.group.as_str()) {
                out.push(&e.group);
            }
        }
        out
    }

    /// The actions of one group, in the file's order.
    pub fn in_group<'a>(&'a self, group: &'a str) -> impl Iterator<Item = GameAction> + 'a {
        self.entries.iter().filter(move |e| e.group == group).map(|e| e.action)
    }
}

/// Outcome of a bind attempt. `Conflict` carries the action holding the key so the page can name
/// it and offer a confirmed move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindOutcome {
    Bound,
    /// The key is already on this action; at most it moved between slots.
    AlreadyBound,
    Conflict(GameAction),
}

/// The live map: every action's keys (the defaults with the person's changes over them).
/// Invariant: one stored chord belongs to at most one action, and one more of a place ([`GameAction::may_share`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Keybinds {
    defaults: Arc<Keymap>,
    binds: HashMap<GameAction, Vec<String>>,
}

impl Default for Keybinds {
    /// The keys built into the exe, with no changes: what a test starts from, and what the game
    /// shows until boot reads the files (src/config/keybinds_file.rs).
    fn default() -> Self {
        Self::from_defaults(Keymap::shipped())
    }
}

impl Keybinds {
    /// The map with every action on its defaults.
    pub fn from_defaults(defaults: Arc<Keymap>) -> Self {
        let binds = GameAction::ALL.iter().map(|a| (*a, defaults.keys_of(*a).to_vec())).collect();
        Self { defaults, binds }
    }

    /// The defaults this map sits on.
    pub fn defaults(&self) -> &Keymap {
        &self.defaults
    }

    /// An action's keys, primary first.
    pub fn keys(&self, action: GameAction) -> &[String] {
        self.binds.get(&action).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// The first two keys: (primary, secondary), "" for an empty slot.
    pub fn pair(&self, action: GameAction) -> (&str, &str) {
        let k = self.keys(action);
        (k.first().map(String::as_str).unwrap_or(""), k.get(1).map(String::as_str).unwrap_or(""))
    }

    /// The first key as a person reads it, or "(none)": what a hint names ("Press E to use").
    pub fn key_words(&self, action: GameAction) -> String {
        pretty_key_name(self.pair(action).0)
    }

    /// Does `code` alone drive `action`? A key bound alone, whatever modifiers are held: what a
    /// HELD key (movement, the reveal peek) and a key's release ask. Consults the LIVE map, never
    /// the defaults (`a_change_moves_what_the_key_does`).
    pub fn is(&self, action: GameAction, code: &str) -> bool {
        !code.is_empty() && self.keys(action).iter().any(|c| split_chord(c) == (Mods::NONE, code))
    }

    /// Does pressing `code` with `mods` held drive `action`? A key bound alone matches whatever is
    /// held; a chord with modifiers needs exactly those.
    pub fn matches(&self, action: GameAction, code: &str, mods: Mods) -> bool {
        !code.is_empty()
            && self.keys(action).iter().any(|c| {
                let (want, key) = split_chord(c);
                key == code && (!want.any() || want == mods)
            })
    }

    /// Every action a key event drives, in the defaults' order. A press matches by [`matches`],
    /// except that a chord held exactly wins over the same key bound alone (Ctrl+D duplicates in the
    /// construction editor without also stepping right on D); a release matches by the key alone,
    /// so a held action lets go even when a modifier was let go first.
    pub fn actions_for(&self, code: &str, mods: Mods, pressed: bool) -> Vec<GameAction> {
        if !pressed {
            return self.order().filter(|a| self.keys(*a).iter().any(|c| split_chord(c).1 == code)).collect();
        }
        let chord = |a: &GameAction| {
            mods.any() && self.keys(*a).iter().any(|c| split_chord(c) == (mods, code))
        };
        let exact: Vec<GameAction> = self.order().filter(chord).collect();
        if !exact.is_empty() {
            return exact;
        }
        self.order().filter(|a| self.matches(*a, code, mods)).collect()
    }

    /// [`Keybinds::actions_for`] where somebody stands: `has_it` says which actions of a place have their key now.
    /// A press at such a place is that action's alone, and anywhere else never its. A release goes to all of
    /// them, so nothing stays held for who walked off meanwhile.
    pub fn actions_at(&self, code: &str, mods: Mods, pressed: bool, has_it: impl Fn(GameAction) -> bool) -> Vec<GameAction> {
        let mut acts = self.actions_for(code, mods, pressed);
        if pressed {
            let place = acts.iter().copied().find(|a| a.of_a_place() && has_it(*a));
            acts.retain(|a| place.map_or(!a.of_a_place(), |p| p == *a));
        }
        acts
    }

    /// The action other than `action` that holds this stored chord and may not share it.
    pub fn in_the_way(&self, action: GameAction, chord: &str) -> Option<GameAction> {
        self.order().find(|a| *a != action && !a.may_share(action) && self.keys(*a).iter().any(|c| c == chord))
    }

    /// The action holding exactly this stored chord.
    pub fn holder(&self, chord: &str) -> Option<GameAction> {
        self.order().find(|a| self.keys(*a).iter().any(|c| c == chord))
    }

    /// Hotbar slot index (0-based) for a key bound alone to one.
    pub fn hotbar_slot(&self, code: &str) -> Option<usize> {
        HOTBAR.iter().position(|a| self.is(*a, code))
    }

    /// The actions in the defaults' order, then any the defaults do not list.
    fn order(&self) -> impl Iterator<Item = GameAction> + '_ {
        let listed = self.defaults.entries.iter().map(|e| e.action);
        let unlisted = GameAction::ALL.iter().copied().filter(|a| !self.defaults.entries.iter().any(|e| e.action == *a));
        listed.chain(unlisted)
    }

    /// Put `chord` in an action's primary or secondary slot. Refuses (changing nothing) when
    /// another action holds it. If this action already holds it in its other slot, it moves.
    pub fn try_bind(&mut self, action: GameAction, secondary: bool, chord: &str) -> BindOutcome {
        if chord.is_empty() {
            return BindOutcome::AlreadyBound;
        }
        if let Some(holder) = self.in_the_way(action, chord) {
            return BindOutcome::Conflict(holder);
        }
        match self.keys(action).iter().any(|c| c == chord) {
            true => {
                let at = usize::from(secondary);
                if self.keys(action).get(at).is_some_and(|c| c == chord) {
                    return BindOutcome::AlreadyBound;
                }
                self.binds.entry(action).or_default().retain(|c| c != chord);
                self.set_slot(action, secondary, chord);
                BindOutcome::AlreadyBound
            }
            false => {
                self.set_slot(action, secondary, chord);
                BindOutcome::Bound
            }
        }
    }

    /// Bind unconditionally: take `chord` from whatever action holds it and may not share it, then set it. The confirmed
    /// side of a Conflict.
    pub fn force_bind(&mut self, action: GameAction, secondary: bool, chord: &str) {
        if chord.is_empty() {
            return;
        }
        self.strip(chord, action);
        self.set_slot(action, secondary, chord);
    }

    /// Slot 0 or 1 of an action set to `chord`: replaced when the slot has a key, else added after
    /// the keys there are (an empty primary is no slot: the keys close up).
    fn set_slot(&mut self, action: GameAction, secondary: bool, chord: &str) {
        let keys = self.binds.entry(action).or_default();
        let at = usize::from(secondary);
        if at < keys.len() {
            keys[at] = chord.to_string();
        } else {
            keys.push(chord.to_string());
        }
    }

    /// Take `chord` from every action but those that may share it with `action`, its new holder.
    fn strip(&mut self, chord: &str, action: GameAction) {
        for (_, keys) in self.binds.iter_mut().filter(|(a, _)| !a.may_share(action)) {
            keys.retain(|c| c != chord);
        }
    }

    /// Clear one slot of an action (the keys after it close up).
    pub fn clear_slot(&mut self, action: GameAction, secondary: bool) {
        if let Some(keys) = self.binds.get_mut(&action) {
            let at = usize::from(secondary);
            if at < keys.len() {
                keys.remove(at);
            }
        }
    }

    /// Is this action on its defaults?
    pub fn is_default(&self, action: GameAction) -> bool {
        self.keys(action) == self.defaults.keys_of(action)
    }

    /// Put one action back on its defaults, taking its default keys back from any other action
    /// that holds them now.
    pub fn reset(&mut self, action: GameAction) {
        let keys = self.defaults.keys_of(action).to_vec();
        for k in &keys {
            self.strip(k, action);
        }
        self.binds.insert(action, keys);
    }

    /// Every action back on its defaults.
    pub fn reset_all(&mut self) {
        *self = Self::from_defaults(self.defaults.clone());
    }

    /// What differs from the defaults: the person's own keys, in the defaults' order. What their
    /// file holds (`keymap_file::person_file_text`).
    pub fn changes(&self) -> Vec<(GameAction, Vec<String>)> {
        self.order().filter(|a| !self.is_default(*a)).map(|a| (a, self.keys(a).to_vec())).collect()
    }

    /// The defaults with the person's changes over them. Each change takes its keys from whichever
    /// action the defaults gave them to (the person's file wins); a key written twice in the
    /// person's own file never gets here (`keymap_file::parse_person` refuses it).
    pub fn with_changes(defaults: Arc<Keymap>, changes: &[(GameAction, Vec<String>)]) -> Self {
        let mut kb = Self::from_defaults(defaults);
        for (action, keys) in changes {
            for k in keys {
                kb.strip(k, *action);
            }
        }
        for (action, keys) in changes {
            kb.binds.insert(*action, keys.clone());
        }
        kb
    }

    /// This map's changes laid over other defaults (the data folder's keymap was saved).
    pub fn rebased(&self, defaults: Arc<Keymap>) -> Self {
        Self::with_changes(defaults, &self.changes())
    }

    /// Every key of an action as a person reads them, joined ("Left Shift, Right Shift"), or
    /// "(none)": the F1 key list's words (`{action_id}` in data/keymaps.ron).
    pub fn all_key_words(&self, action: GameAction) -> String {
        let keys = self.keys(action);
        if keys.is_empty() {
            return pretty_key_name("");
        }
        keys.iter().map(|k| pretty_key_name(k)).collect::<Vec<_>>().join(", ")
    }

    /// Does this egui key event press one of the action's keys? For the shortcuts the app's pages
    /// read from egui (the text size, Back and Forward, the chat footer), where the window's raw keys
    /// do not reach. egui names keys by what they type and by where they sit, more coarsely than the
    /// files (the number row and the keypad's digits are both `Num0`), so a key matches when its
    /// egui name equals either; the modifiers follow [`Keybinds::matches`] (Ctrl is egui's
    /// `command`: Control, or Command on a Mac).
    #[cfg(feature = "native")]
    pub fn egui_pressed(&self, action: GameAction, event: &egui::Event) -> bool {
        let egui::Event::Key { key, physical_key, pressed: true, modifiers, .. } = event else {
            return false;
        };
        let held = Mods { ctrl: modifiers.command || modifiers.ctrl, shift: modifiers.shift, alt: modifiers.alt };
        self.keys(action).iter().any(|c| {
            let (want, code) = split_chord(c);
            let Some(k) = egui::Key::from_name(code) else { return false };
            (k == *key || Some(k) == *physical_key) && (!want.any() || want == held)
        })
    }
}

#[cfg(test)]
#[path = "bindings_tests.rs"]
mod tests;

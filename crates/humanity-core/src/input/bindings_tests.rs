// Child of input/bindings.rs (#[path]): the live keymap, its rules, and the two pins that keep
// the keys in data (2026-12-08).

use super::*;
use crate::input::keymap_file;

/// data/keybinds.toml as it is in the repo (the copy built into the exe is this file at build time).
fn repo_keymap_text() -> String {
    std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/keybinds.toml"))
        .expect("data/keybinds.toml reads")
}

/// The action ids the file writes a line for, read as plain text (not through the parser, so this
/// holds the file to the code by a second route).
fn ids_written(text: &str) -> Vec<(usize, String)> {
    text.lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let line = line.trim();
            if line.starts_with('#') || line.starts_with('[') || line.is_empty() {
                return None;
            }
            line.split_once('=').map(|(id, _)| (i + 1, id.trim().to_string()))
        })
        .collect()
}

/// EVERY ACTION THE CODE HANDLES HAS A DEFAULT IN THE DATA FILE: an action with no line would have
/// no key and no group on the Controls page, so a new action cannot ship without its default.
///
/// Seen red 2026-12-08 with the crouch line taken out of data/keybinds.toml: "crouch has no line in
/// data/keybinds.toml".
#[test]
fn every_action_the_code_handles_has_a_default_in_the_data_file() {
    let text = repo_keymap_text();
    let written: Vec<String> = ids_written(&text).into_iter().map(|(_, id)| id).collect();
    for action in GameAction::ALL {
        assert!(written.iter().any(|id| id == action.id()), "{} has no line in data/keybinds.toml", action.id());
    }
    // And the file reads, every action under a group.
    let map = keymap_file::parse_defaults(&text).unwrap_or_else(|p| panic!("data/keybinds.toml does not read: {p:?}"));
    assert_eq!(map.entries.len(), GameAction::ALL.len());
    assert_eq!(*Keymap::shipped(), map, "the exe's copy is the repo's file");
}

/// EVERY ACTION NAMED IN THE FILE EXISTS: a line for an action no code does would be a key that
/// does nothing.
///
/// Seen red 2026-12-08 with `jmup = ["J"]` added under [movement]: "data/keybinds.toml line 50
/// names jmup, an action the code does not have".
#[test]
fn every_action_named_in_the_file_exists() {
    for (line, id) in ids_written(&repo_keymap_text()) {
        assert!(GameAction::from_id(&id).is_some(), "data/keybinds.toml line {line} names {id}, an action the code does not have");
    }
}

/// String literals of a Rust source, before its tests, by a small scan (enough for this file:
/// no raw strings).
fn string_literals(src: &str) -> Vec<String> {
    let code = src.split("#[cfg(test)]").next().unwrap_or(src);
    let mut out = Vec::new();
    for line in code.lines() {
        let line = line.trim_start();
        if line.starts_with("//") {
            continue;
        }
        let mut chars = line.chars().peekable();
        let mut prev = ' ';
        while let Some(c) = chars.next() {
            if c == '"' && prev != '\'' {
                let mut lit = String::new();
                let mut esc = false;
                for d in chars.by_ref() {
                    if esc {
                        lit.push(d);
                        esc = false;
                    } else if d == '\\' {
                        esc = true;
                    } else if d == '"' {
                        break;
                    } else {
                        lit.push(d);
                    }
                }
                out.push(lit);
            }
            prev = c;
        }
    }
    out
}

/// NO KEY IS WRITTEN INTO RUST AS A DEFAULT. Replaces `the_keymap_has_one_source` (which kept the
/// keymap in code and refused a data file of keys): the keys are data now, and this fails the
/// moment a key name is written into the keymap's code again, the way the old `ACTIONS` table
/// wrote `default_primary: "KeyW"`.
///
/// Seen red 2026-12-08 run against the keymap code as it was before the move (576c4ff38's
/// bindings.rs): "a key name is written into the keymap's Rust: KeyW, KeyS, KeyA, KeyD, Space,
/// ShiftLeft, ShiftRight, KeyC, KeyE, KeyF".
#[test]
fn no_key_is_written_into_rust_as_a_default() {
    let found = key_literals(include_str!("bindings.rs"));
    assert!(found.is_empty(), "a key name is written into the keymap's Rust: {}", found.join(", "));
}

/// The literals of a source that name a key the way a keymap writes one ("KeyW", "W", "Space",
/// "Ctrl+KeyZ"), case and all: an action id ("undo") or a placeholder name ("n") is not a key,
/// though the files' own reader would take either in any case.
fn key_literals(src: &str) -> Vec<String> {
    let names_a_key = |l: &str| {
        let (_, code) = split_chord(l);
        !code.is_empty() && key_names::KEY_CODES.iter().any(|c| *c == code || key_names::file_name(c) == code)
    };
    string_literals(src).into_iter().filter(|l| names_a_key(l)).take(10).collect()
}

/// The scan finds a key name written as a default (a check that cannot fail is no check).
#[test]
fn the_key_literal_scan_finds_a_default_written_in_code() {
    let src = "pub const ACTIONS: &[X] = &[X { id: \"undo\", n: \"n\", default_primary: \"Space\" }];\n#[cfg(test)]\nmod t { \"KeyW\" }";
    assert_eq!(key_literals(src), vec!["Space".to_string()], "the default is found, the test's literal is not");
}

/// The shipped defaults resolve the keys the handler receives (key codes).
#[test]
fn defaults_resolve() {
    let kb = Keybinds::default();
    assert!(kb.is(GameAction::MoveForward, "KeyW"));
    assert!(kb.is(GameAction::Sprint, "ShiftLeft"));
    assert!(kb.is(GameAction::Sprint, "ShiftRight"), "a second key works");
    assert_eq!(kb.actions_for("KeyE", Mods::NONE, true), vec![GameAction::Interact]);
    assert!(kb.matches(GameAction::MenuBack, "Escape", Mods::NONE), "the formerly fixed keys are in the map");
    assert!(kb.matches(GameAction::PerfOverlay, "F2", Mods::NONE));
    assert_eq!(kb.hotbar_slot("Digit3"), Some(2));
    assert_eq!(kb.hotbar_slot("KeyW"), None);
}

/// A key bound alone works whatever is held (walking while sprinting); a chord needs exactly its
/// modifiers (Ctrl+Z undoes, Ctrl+Shift+Z redoes, Z alone does neither); a release matches the
/// key alone, so a held action lets go after its modifier did.
#[test]
fn chords_need_their_modifiers_and_lone_keys_do_not() {
    let kb = Keybinds::default();
    let ctrl = Mods { ctrl: true, ..Mods::NONE };
    let ctrl_shift = Mods { ctrl: true, shift: true, alt: false };
    let shift = Mods { shift: true, ..Mods::NONE };
    assert!(kb.matches(GameAction::MoveForward, "KeyW", shift), "walking while sprinting");
    assert!(kb.matches(GameAction::Undo, "KeyZ", ctrl));
    assert!(!kb.matches(GameAction::Undo, "KeyZ", ctrl_shift), "Ctrl+Shift+Z is not undo");
    assert!(kb.matches(GameAction::Redo, "KeyZ", ctrl_shift));
    assert!(!kb.matches(GameAction::Undo, "KeyZ", Mods::NONE), "Z alone is not undo");
    assert!(kb.actions_for("KeyZ", Mods::NONE, false).contains(&GameAction::Undo), "a release finds it by its key");
    assert_eq!(kb.actions_for("KeyD", ctrl, true), vec![GameAction::Duplicate], "a chord held exactly wins over D alone");
    assert_eq!(kb.actions_for("KeyD", shift, true), vec![GameAction::MoveRight], "no chord: the key alone");
}

/// THE REBIND TEST: after binding Inventory to U (a key nothing has) the map answers U and stops answering I.
#[test]
fn a_change_moves_what_the_key_does() {
    let mut kb = Keybinds::default();
    assert_eq!(kb.try_bind(GameAction::Inventory, false, "KeyU"), BindOutcome::Bound);
    assert!(kb.is(GameAction::Inventory, "KeyU"), "new bind must resolve");
    assert!(!kb.is(GameAction::Inventory, "KeyI"), "old default must stop resolving");
    assert_eq!(kb.actions_for("KeyU", Mods::NONE, true), vec![GameAction::Inventory]);
    assert!(kb.actions_for("KeyI", Mods::NONE, true).is_empty());
}

/// A key another action holds is refused and NOTHING changes; the confirmed move takes it.
#[test]
fn a_taken_key_is_refused_until_moved() {
    let mut kb = Keybinds::default();
    let before = kb.clone();
    assert_eq!(kb.try_bind(GameAction::Inventory, false, "KeyE"), BindOutcome::Conflict(GameAction::Interact));
    assert_eq!(kb, before, "a refused bind must not change the map");
    kb.force_bind(GameAction::Inventory, false, "KeyE");
    assert_eq!(kb.holder("KeyE"), Some(GameAction::Inventory));
    assert!(!kb.is(GameAction::Interact, "KeyE"));
}

/// Reset takes an action's default keys back from wherever they went; reset_all clears everything.
#[test]
fn reset_reclaims_default_keys() {
    let mut kb = Keybinds::default();
    kb.force_bind(GameAction::ToggleRoof, false, "KeyI");
    assert!(!kb.is(GameAction::Inventory, "KeyI"));
    kb.reset(GameAction::Inventory);
    assert!(kb.is(GameAction::Inventory, "KeyI"));
    assert!(!kb.is(GameAction::ToggleRoof, "KeyI"), "reset strips the key back");
    kb.reset_all();
    assert_eq!(kb, Keybinds::default());
}

/// What the Controls page writes reads back to the same map: the person's file round-trips, and it
/// holds only the changes.
#[test]
fn the_persons_file_round_trips() {
    let mut kb = Keybinds::default();
    kb.force_bind(GameAction::Inventory, false, "KeyT");
    kb.force_bind(GameAction::Sprint, true, "CapsLock"); // takes the voice key from push_to_talk
    kb.clear_slot(GameAction::ToggleRoof, false);
    kb.force_bind(GameAction::Undo, false, "Ctrl+Shift+KeyU");
    let text = keymap_file::person_file_text(&kb);
    assert!(text.contains("inventory = [\"T\"]"), "{text}");
    assert!(text.contains("toggle_roof = []"), "{text}");
    assert!(text.contains("undo = [\"Ctrl+Shift+U\"]"), "{text}");
    assert!(text.contains("# move_forward = [\"W\"]"), "an unchanged action is a note: {text}");
    let changes = keymap_file::parse_person(&text).unwrap_or_else(|p| panic!("{p:?}\n{text}"));
    let back = Keybinds::with_changes(Keymap::shipped(), &changes);
    assert_eq!(back, kb, "a restart must restore the exact same map");
}

/// A person's change wins over a default that held the same key (the default loses it).
#[test]
fn a_persons_key_wins_over_a_default() {
    let kb = Keybinds::with_changes(Keymap::shipped(), &[(GameAction::Inventory, vec!["KeyE".to_string()])]);
    assert!(kb.is(GameAction::Inventory, "KeyE"));
    assert!(!kb.is(GameAction::Interact, "KeyE"), "interact gave E up");
}

/// Keys the operating system keeps are refused with a reason; Shift, Ctrl and Alt alone are keys.
#[test]
fn os_reserved_keys_are_refused() {
    assert_eq!(parse_chord("SuperLeft"), Err(ChordProblem::Reserved("controls.reserved.super")));
    assert_eq!(parse_chord("Win+E"), Err(ChordProblem::Reserved("controls.reserved.super")));
    assert_eq!(parse_chord("Alt+F4"), Err(ChordProblem::Reserved("controls.reserved.alt_f4")));
    assert_eq!(parse_chord("alt+tab"), Err(ChordProblem::Reserved("controls.reserved.alt_tab")));
    assert_eq!(parse_chord("PrintScreen"), Err(ChordProblem::Reserved("controls.reserved.print_screen")));
    assert_eq!(parse_chord("F4"), Ok("F4".to_string()), "F4 alone is a game key");
    assert_eq!(parse_chord("ControlLeft"), Ok("ControlLeft".to_string()), "Ctrl alone may crouch");
    assert_eq!(parse_chord("shift+ctrl+z"), Ok("Ctrl+Shift+KeyZ".to_string()), "modifiers in any order and case");
    assert_eq!(parse_chord("Hyper+Z"), Err(ChordProblem::UnknownModifier("Hyper".to_string())));
}

/// Keys as a person reads them.
#[test]
fn pretty_names() {
    assert_eq!(pretty_key_name("KeyW"), "W");
    assert_eq!(pretty_key_name("Digit1"), "1");
    assert_eq!(pretty_key_name("ShiftLeft"), "Left Shift");
    assert_eq!(pretty_key_name("Space"), "Space");
    assert_eq!(pretty_key_name("Ctrl+Shift+KeyZ"), "Ctrl+Shift+Z");
    assert_eq!(pretty_key_name("Numpad0"), "Numpad 0");
    assert_eq!(pretty_key_name(""), "(none)");
}

/// A KEY OF A PLACE: F swings everywhere and chooses a home on the town square's map. One press never does both, a
/// release reaches both, and two actions of the same kind still never share a key.
#[test]
fn an_action_of_a_place_may_share_its_key_and_has_it_there() {
    use GameAction::{AttackSwing, ChooseHome, Interact};
    let mut kb = Keybinds::default();
    assert_eq!((kb.pair(AttackSwing).0, kb.pair(ChooseHome).0), ("KeyF", "KeyF"), "as shipped");
    let at = |kb: &Keybinds, down: bool, on_it: bool| kb.actions_at("KeyF", Mods::NONE, down, |a| a == ChooseHome && on_it);
    assert_eq!(at(&kb, true, true), [ChooseHome]);
    assert_eq!(at(&kb, true, false), [AttackSwing]);
    assert_eq!(at(&kb, false, false), [AttackSwing, ChooseHome], "whoever walked off lets go of it too");
    // Its key may be any key that acts everywhere, and theirs may be its; nobody loses one.
    assert_eq!(kb.try_bind(ChooseHome, false, "KeyE"), BindOutcome::Bound);
    assert_eq!(kb.try_bind(Interact, false, "KeyF"), BindOutcome::Conflict(AttackSwing));
    kb.force_bind(Interact, false, "KeyF");
    assert_eq!((kb.keys(AttackSwing).len(), kb.pair(ChooseHome).0), (0, "KeyE"));
    // The files say so as well: this one reads, and gives its action the shared key.
    let changes = super::super::keymap_file::parse_person("interact = [\"G\"]\ncreature_editor = []\nchoose_home = [\"G\"]\n").expect("may share");
    let kb = Keybinds::with_changes(Keymap::shipped(), &changes);
    assert_eq!((kb.pair(Interact).0, kb.pair(ChooseHome).0), ("KeyG", "KeyG"));
}

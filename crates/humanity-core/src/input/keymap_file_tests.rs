// Child of input/keymap_file.rs (#[path]): what a hand-edited keymap file is refused for, in words.

use super::*;

/// A HAND-EDITED FILE WITH A BAD KEY NAME OR A DOUBLED KEY IS REFUSED WITH WORDS: the line and
/// what is wrong, so a person in Notepad knows what to fix. (That the last good map stays is the
/// engine's half: src/config/keybinds_file_tests.rs.)
///
/// Seen red 2026-12-08 with `read_lines` not checking keys across actions (the doubled key read as
/// fine): "a key given to two actions is refused: Ok([(Jump, [\"Space\"]), (Crouch, [\"Space\"])]):
/// [(Jump, [\"Space\"]), (Crouch, [\"Space\"])]".
#[test]
fn a_bad_key_name_or_a_doubled_key_is_refused_with_words() {
    let bad_name = "[movement]\njump = [\"Spce\"]\n";
    let problems = parse_person(bad_name).expect_err("an unknown key name is refused");
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].line, 2);
    let shown = problems[0].to_string();
    assert!(shown.starts_with("Line 2:") && shown.contains("\"Spce\""), "the words name the line and the key: {shown}");

    let doubled = "[movement]\njump = [\"Space\"]\ncrouch = [\"Space\"]\n";
    let got = parse_person(doubled);
    let problems = got.clone().expect_err(&format!("a key given to two actions is refused: {got:?}"));
    assert_eq!(problems[0].line, 3);
    let shown = problems[0].to_string();
    assert!(shown.contains("Space") && shown.contains("jump") && shown.contains("line 2"), "{shown}");

    let unknown_action = "jmup = [\"J\"]\n";
    let shown = parse_person(unknown_action).expect_err("an unknown action is refused")[0].to_string();
    assert!(shown.contains("\"jmup\""), "{shown}");
}

/// Broken TOML names its line; a value that is not a list of quoted keys says how to write one;
/// a key the operating system keeps says so; the same action twice is refused.
///
/// Seen red 2026-12-08 on its first run, a real gap: an action above every group written without
/// its brackets was read as "\"jump\" is neither a [group] nor an action with keys." instead of
/// saying to put the keys in square brackets.
#[test]
fn other_mistakes_say_what_to_do() {
    let broken = "[movement]\njump = [\"Space\"\n";
    let p = parse_person(broken).expect_err("broken TOML");
    assert!(p[0].line >= 2, "{p:?}");
    let not_list = parse_person("jump = \"Space\"\n").expect_err("not a list");
    assert!(not_list[0].words.contains("square brackets"), "{not_list:?}");
    let reserved = parse_person("jump = [\"Alt+F4\"]\n").expect_err("Alt+F4 is Windows'");
    assert!(reserved[0].to_string().contains("Alt+F4"), "{reserved:?}");
    let twice = parse_person("[a]\njump = [\"J\"]\n[b]\njump = [\"K\"]\n").expect_err("an action twice");
    assert_eq!(twice[0].line, 4);
}

/// The defaults must give every action a line under a group.
#[test]
fn the_defaults_name_every_action_under_a_group() {
    let p = parse_defaults("[movement]\njump = [\"Space\"]\n").expect_err("most actions are missing");
    assert!(p.iter().any(|x| x.words.contains("move_forward")), "{p:?}");
    let p = parse_defaults("jump = [\"Space\"]\n").expect_err("no group");
    assert!(p.iter().any(|x| x.line == 1), "{p:?}");
}

/// A person's file may be empty, hold only comments, or put an action under any group.
#[test]
fn a_persons_file_needs_only_what_changed() {
    assert_eq!(parse_person("").map(|v| v.len()), Ok(0));
    assert_eq!(parse_person("# only a note\n").map(|v| v.len()), Ok(0));
    let got = parse_person("[camera]\njump = [\"j\", \"ctrl+k\"]\n").expect("reads");
    assert_eq!(got, vec![(GameAction::Jump, vec!["KeyJ".to_string(), "Ctrl+KeyK".to_string()])]);
}

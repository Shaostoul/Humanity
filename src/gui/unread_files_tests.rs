//! Tests of the notice for a data file the game cannot read (unread_files.rs, 2026-12-22, BUG-673).
//! Each was seen to fail before it passed; what it saw red is in its comment.

use super::*;

fn file(rel: &str, why: &str, built_in: bool) -> UnusedFile {
    UnusedFile { rel: rel.into(), why: why.into(), built_in, unreadable: true }
}

/// The toast in full for one file: which file, which line, that the game's own copy is in use, what
/// the reader said without the path again, and that a file nobody edited is a newer game's.
///
/// Seen red 2026-12-22 with the line read from the first number in the reason (the path's own folder,
/// `v0.1597.0`): "the file and its line".
#[test]
fn the_toast_names_the_file_its_line_and_the_copy_in_use() {
    let why = r"this version cannot read C:\Games\v0.1597.0 (2)\data\machines\catalog.ron: 2038:31-2038:36: Unexpected variant named `Beads` in enum `Utility`, expected one of `Power` or `Water` instead";
    let said = words(&[file("machines/catalog.ron", why, true)], false).expect("a toast");
    assert!(said.starts_with("The game could not read machines/catalog.ron, line 2038, so it is using its own copy of that file."), "the file and its line: {said}");
    assert!(said.contains("What is wrong: Unexpected variant named `Beads`") && !said.contains("C:"), "the reader's words, without the path: {said}");
    assert!(said.contains(t("home_reload.newer_data")), "a file nobody edited is a newer game's: {said}");
}

/// Several at once are one toast: the first three by name and line, the rest counted, and where to
/// read what is wrong with each. A file the game has no copy of is never said to be replaced by one.
///
/// Seen red 2026-12-22 with the words chosen by the first file alone: "a character's file has no copy".
#[test]
fn several_files_are_one_toast_and_a_file_with_no_copy_says_so() {
    let three = |built_in| -> Vec<UnusedFile> { (1..=5).map(|n| file(&format!("f{n}.ron"), &format!("data/f{n}.ron does not parse (1{n}:4: Expected comma)"), built_in)).collect() };
    let said = words(&three(true), false).unwrap();
    assert!(said.contains("5 of its data files") && said.contains("f1.ron, line 11; f2.ron, line 12; f3.ron, line 13; and 2 more"), "{said}");
    assert!(!said.contains("f4.ron") && said.contains(t("unread_files.see_settings")), "{said}");
    let alone = words(&[file("characters/clips.ron", "7:3: Expected struct", false)], false).unwrap();
    assert!(alone.contains("characters/clips.ron, line 7") && alone.contains("missing from the game") && !alone.contains("its own copy of that"), "a character's file has no copy: {alone}");
    let mut mixed = three(true);
    mixed.push(file("characters/clips.ron", "7:3: Expected struct", false));
    let mixed = words(&mixed, false).unwrap();
    assert!(mixed.contains(&tf("unread_files.more", &[("n", &3)])) && mixed.contains("each one it has"), "a character's file has no copy: {mixed}");
    assert!(words(&[], false).is_none(), "and nothing is said when nothing is wrong");
}

/// The line, and the reader's words, out of each kind of reason the loaders write.
///
/// Seen red 2026-12-22 with only RON's place read: "JSON".
#[test]
fn the_line_is_read_from_every_kind_of_fault() {
    for (kind, why, line, words) in [
        ("RON", "this version cannot read data/rooms.ron: RON parse error: 12:3: Expected comma", Some("12"), "Expected comma"),
        ("RON in brackets", "/srv/data/garden/weeds.ron does not parse (4:1-4:9: Unexpected end)", Some("4"), "Unexpected end"),
        ("JSON", "this version cannot read D:/x/quests.json: JSON parse error: trailing comma at line 31 column 5", Some("31"), "trailing comma at line 31 column 5"),
        ("the home's own check", "failed to parse: 9:2-9:8: Unexpected field named `wall`", Some("9"), "Unexpected field named `wall`"),
        ("a CSV row", "this version cannot read C:/x/items.csv: line 6 (second), column n: invalid digit", Some("6"), "line 6 (second), column n: invalid digit"),
        ("several CSV rows", "this version cannot read C:/x/items.csv: 2 of its 2 rows, the first at line 2 (a): invalid digit", Some("2"), "2 of its 2 rows, the first at line 2 (a): invalid digit"),
        ("no line", "data/ground/materials.ron could not be used (it lists no materials)", None, "it lists no materials"),
        ("a word that ends in line", "it names a pipeline 7 this version has not", None, "it names a pipeline 7 this version has not"),
    ] {
        assert_eq!(fault(why), (line, words), "{kind}");
    }
}

/// THE WHOLE WAY: a broken file read by its loader is on the screen once, and a file that is only
/// absent is not said at all.
///
/// Seen red 2026-12-22 with `tell` not looking whether the file is there: "an absent file is no fault
/// of anyone's".
#[test]
fn a_broken_file_reaches_the_screen_once_and_an_absent_one_never() {
    let dir = humanity_core::test_temp::dir("unread_told");
    std::fs::create_dir_all(dir.join("self_sufficiency")).unwrap();
    std::fs::write(dir.join("self_sufficiency/cannot_close.ron"), "(intro: \"x\",\n oops").unwrap();
    let mut gui = crate::gui::GuiState::default();
    // The list of files is the whole test program's, so another test's file may be told here too: only
    // these two are looked for.
    let mut said = String::new();
    for _ in 0..3 {
        let read = crate::gui::pages::homes::load_cannot_close(&dir);
        assert!(!read.entries.is_empty(), "the built-in copy");
        let _ = humanity_core::showroom::load_backdrops(&dir);
        tell(&mut gui, &dir, false);
        for (words, kind) in gui.shell.pending_toasts.drain(..) {
            assert!(kind == crate::gui::ToastKind::Error, "a toast that stays to be read");
            said.push_str(&words);
        }
    }
    assert_eq!(said.matches("self_sufficiency/cannot_close.ron, line 2").count(), 1, "said once: {said}");
    assert!(!said.contains("showroom/backdrops.ron"), "an absent file is no fault of anyone's: {said}");
}

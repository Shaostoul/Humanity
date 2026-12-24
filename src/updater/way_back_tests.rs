//! Tests of the way back (way_back.rs): when it is offered, what is kept first, and what stands in the
//! program's place after. The system's own window ([`ask`]) and the two short program runs are checked by
//! hand (docs/design/updater.md).

use super::*;

/// A program folder as an update from 0.1600.8 to 0.1600.9 leaves it, with its record.
fn updated(tag: &str) -> (humanity_core::test_temp::TempPath, PathBuf) {
    let dir = humanity_core::test_temp::dir(tag);
    let exe = dir.path().join(if cfg!(windows) { "HumanityOS.exe" } else { "HumanityOS" });
    std::fs::write(&exe, b"0.1600.9").unwrap();
    std::fs::write(desktop::old_exe(&exe), b"0.1600.8").unwrap();
    put_in_place(&exe, "v0.1600.9", "0.1600.8", None);
    (dir, exe)
}

/// THE THIRD START IN A ROW ASKS, and only of a version that never ended well: the first two starts of a
/// version that stops each time ask nothing, the third does, and so does each after it.
#[test]
fn the_third_start_in_a_row_that_did_not_end_well_asks() {
    let (_dir, exe) = updated("way_back_third");
    assert_eq!([(); 4].map(|()| starting(&exe, "0.1600.9")), [false, false, true, true]);
}

/// A good end, or a run that went on a while, starts the count again; after a good end nothing is offered
/// any more, on the icon either.
#[test]
fn a_version_that_works_is_never_asked_about() {
    let (_dir, exe) = updated("way_back_works");
    starting(&exe, "0.1600.9");
    starting(&exe, "0.1600.9");
    works(&exe, "0.1600.9", false);
    assert_eq!([(); 3].map(|()| starting(&exe, "0.1600.9")), [false, false, true], "a run that went on a while did not start the count again");
    assert!(can_go_back(&exe, "0.1600.9"), "nothing to offer after crashes in a row");
    works(&exe, "0.1600.9", true);
    assert_eq!([(); 4].map(|()| starting(&exe, "0.1600.9")), [false; 4], "a version that ended well is asked about");
    assert!(!can_go_back(&exe, "0.1600.9"), "the icon offers to go back from a version that ended well");
}

/// Nothing is asked, and nothing written, where no update put the version in place (a developer's build, a
/// first install), where another version runs than the record's, and where the version before is gone.
#[test]
fn without_a_version_to_go_back_to_nothing_is_asked() {
    let dir = humanity_core::test_temp::dir("way_back_none");
    let exe = dir.path().join("HumanityOS.exe");
    std::fs::write(&exe, b"0.1600.9").unwrap();
    assert_eq!([(); 4].map(|()| starting(&exe, "0.1600.9")), [false; 4], "a program no update put in place");
    works(&exe, "0.1600.9", true);
    assert!(!path_for(&exe).exists(), "a record was written with no update");

    let (_dir, exe) = updated("way_back_other");
    assert_eq!([(); 4].map(|()| starting(&exe, "0.1601.0")), [false; 4], "another version than the record's");
    std::fs::remove_file(desktop::old_exe(&exe)).unwrap();
    assert_eq!([(); 4].map(|()| starting(&exe, "0.1600.9")), [false; 4], "with the version before gone");
}

/// GOING BACK KEEPS A COPY FIRST AND PUTS THE VERSION BEFORE IN PLACE: the person's settings, identity, notes,
/// saves and messages are in the new folder as they were, and still where they are; the program before is in its
/// place; its data files' way back is marked; and the version left is remembered, with the copy's folder,
/// so it is not installed by itself again. A second time gets a folder of its own.
#[test]
fn going_back_keeps_a_copy_first_and_puts_the_version_before_in_place() {
    let (dir, exe) = updated("way_back_goes");
    let updates = dir.path().join("updates");
    std::fs::create_dir_all(&updates).unwrap();
    put_in_place(&exe, "v0.1600.9", "0.1600.8", Some(updates));
    let person = person_in(dir.path());
    let record = troubled(&exe, "0.1600.9").expect("a version to go back from");
    let copy = person.copy_folder(&record.version);
    go_back(&exe, &record, &person, &copy).unwrap();

    for (name, holds) in THEIRS {
        assert_eq!(std::fs::read_to_string(copy.join(name)).ok().as_deref(), Some(holds), "{name} is not in the copy");
    }
    assert_eq!(std::fs::read_to_string(dir.path().join("me/config.json")).unwrap(), "settings", "the person's own was moved, not copied");
    assert_eq!(std::fs::read(&exe).unwrap(), b"0.1600.8", "the version before is not in place");
    assert!(!can_go_back(&exe, "0.1600.8"), "going back is offered again at once");
    let left = went_back_from(&exe, "0.1600.8").expect("the version left is not remembered");
    assert_eq!((left.version.as_str(), left.copy.as_deref()), ("0.1600.9", Some(copy.as_path())));
    assert_eq!(went_back_from(&exe, "0.1600.9"), None, "the version left, installed again by hand, says it was left");
    assert_ne!(person.copy_folder("0.1600.9"), copy, "a second copy would go into the first");
}

/// THE VERSION BEFORE, PUT BACK BY HAND as the guide says (its file renamed), knows the version it came back from as
/// well, so it does not install that by itself again; no folder of a copy is named, since there is none.
#[test]
fn a_version_put_back_by_hand_knows_the_one_it_came_back_from() {
    let (_dir, exe) = updated("way_back_by_hand");
    std::fs::rename(desktop::old_exe(&exe), &exe).unwrap();
    let left = went_back_from(&exe, "0.1600.8").expect("the version it came back from is not known");
    assert_eq!((left.version.as_str(), left.copy), ("0.1600.9", None));
}

/// WHEN THE COPY CANNOT BE MADE, NOTHING GOES BACK: the version now in place stays, and the reason is said.
#[test]
fn when_the_copy_cannot_be_made_nothing_goes_back() {
    let (dir, exe) = updated("way_back_no_copy");
    let person = person_in(dir.path());
    let record = troubled(&exe, "0.1600.9").unwrap();
    // It stops on the way: a file stands where the copy's folder of saves would go.
    let copy = person.copy_folder(&record.version);
    std::fs::create_dir_all(&copy).unwrap();
    std::fs::write(copy.join("saves"), b"a file").unwrap();
    assert!(go_back(&exe, &record, &person, &copy).is_err(), "it went back without a copy");
    assert!(!copy.exists(), "half a copy was left");
    assert_eq!(std::fs::read(&exe).unwrap(), b"0.1600.9", "the program changed");
    assert!(can_go_back(&exe, "0.1600.9"), "it cannot be tried again");
}

const THEIRS: [(&str, &str); 5] = [
    ("config.json", "settings"),
    ("identity.json", "identity"),
    ("notes/one.md", "a note"),
    ("saves/home/world.ron", "a save"),
    ("dms/one.dmstore", "messages"),
];

/// A person's own things ([`THEIRS`]) in `dir`: the settings folder `me`, with saves and messages beside it.
fn person_in(dir: &Path) -> Person {
    let me = dir.join("me");
    for (name, holds) in THEIRS {
        let path = me.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, holds).unwrap();
    }
    Person { folders: vec![("saves", me.join("saves")), ("dms", me.join("dms"))], settings: me, backups: dir.join("backups") }
}
/// The question names both versions and the copy's folder, and what No does, in every language it is in.
#[test]
fn the_question_says_what_happens_to_the_persons_things() {
    let record = Record { version: "0.1600.9".into(), before: "0.1600.8".into(), ..Record::default() };
    let folder = Path::new("the-copy");
    let (icon, start) = (question(&record, folder, false), question(&record, folder, true));
    for said in [&icon, &start] {
        for part in ["0.1600.9", "0.1600.8", "the-copy"] {
            assert!(said.contains(part), "{part} is not in: {said}");
        }
        assert!(!said.contains("{{"), "a word left unfilled: {said}");
    }
    assert!(icon.ends_with(t("way_back.no_nothing")) && icon != start, "No is not said for what it does: {icon} / {start}");
}

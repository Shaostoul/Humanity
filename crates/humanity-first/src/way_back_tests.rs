//! Tests of the way back (way_back.rs): when it is offered, what is kept first, and what stands in the
//! program's place after, as one file and in two parts. The system's own window (ask.rs) and the start itself are
//! checked with real programs (docs/design/updater.md, "Two parts on Windows").

use super::*;
use crate::pack::joined;
use crate::place::tests::{in_two, part};
use humanity_core::test_temp::TempPath;

/// A program folder as an update from 0.1600.8 to 0.1600.9 leaves it, with its record, where HumanityOS is one file.
fn updated(tag: &str) -> (TempPath, Place) {
    let dir = humanity_core::test_temp::dir(tag);
    let exe = dir.path().join(if cfg!(windows) { "HumanityOS.exe" } else { "HumanityOS" });
    std::fs::write(&exe, b"0.1600.9").unwrap();
    std::fs::write(whole::old_exe(&exe), b"0.1600.8").unwrap();
    let place = Place::whole(&exe);
    put_in_place(&place, "v0.1600.9", "0.1600.8", None, None).unwrap();
    (dir, place)
}

/// The same in two parts: two big parts, and the record.
fn updated_in_two(tag: &str) -> (TempPath, Place) {
    let (dir, place) = in_two(tag);
    let before = part(&place, "0.1600.8", b"0.1600.8");
    place.write(&Record { version: "0.1600.8".into(), part: Some(before), ..Record::default() }).unwrap();
    let new = part(&place, "0.1600.9", b"0.1600.9");
    put_in_place(&place, "v0.1600.9", "0.1600.8", Some(new), None).unwrap();
    (dir, place)
}

/// The next `n` starts of `version`, each by a process of its own and each stopped before the next: whether each asks.
fn starts(place: &Place, version: &str, n: u32) -> Vec<bool> {
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
    (0..n).map(|_| starting_as(place, version, NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed), &|_| false)).collect()
}

/// One more start, by this process, which then says that it works.
fn a_start_that_works(place: &Place, version: &str, ended_well: bool) {
    starting_as(place, version, std::process::id(), &|_| false);
    works(place, version, ended_well);
}

fn holds(place: &Place) -> String {
    let record = place.read().unwrap_or_default();
    let file = match record.runs().1 {
        Some(part) => place.check(part, true).unwrap(),
        None => place.exe.clone(),
    };
    std::fs::read_to_string(file).unwrap()
}

/// THE THIRD START IN A ROW ASKS, and only of a version that never ended well: the first two starts of a
/// version that stops each time ask nothing, the third does, and so does each after it.
#[test]
fn the_third_start_in_a_row_that_did_not_end_well_asks() {
    for (_dir, place) in [updated("way_back_third"), updated_in_two("way_back_third_two")] {
        assert_eq!(starts(&place, "0.1600.9", 4), [false, false, true, true]);
    }
}

/// A good end, or a run that went on a while, starts the count again; after a good end nothing is offered
/// any more, on the icon either.
#[test]
fn a_version_that_works_is_never_asked_about() {
    for (_dir, place) in [updated("way_back_works"), updated_in_two("way_back_works_two")] {
        starts(&place, "0.1600.9", 2);
        a_start_that_works(&place, "0.1600.9", false);
        assert_eq!(starts(&place, "0.1600.9", 1), [false], "a run that went on a while did not start the count again");
        assert_eq!(starts(&place, "0.1600.9", 2), [false, true]);
        assert!(can_go_back(&place, "0.1600.9"), "nothing to offer after crashes in a row");
        a_start_that_works(&place, "0.1600.9", true);
        assert_eq!(starts(&place, "0.1600.9", 4), [false; 4], "a version that ended well is asked about");
        assert!(!can_go_back(&place, "0.1600.9"), "the icon offers to go back from a version that ended well");
    }
}

/// STARTS THAT STILL RUN, AND SHORT ONES THAT DID THEIR PART, ARE NO FAULT: a second launch while the game runs, any
/// number of them, never makes a start ask; the same process counted twice is one start.
#[test]
fn a_start_that_still_runs_or_did_its_part_is_not_counted_as_stopped() {
    let (_dir, mut place) = updated_in_two("way_back_running");
    let runs = |me| starting_as(&place, "0.1600.9", me, &|_| true);
    assert_eq!([1, 2, 3, 4, 5, 5].map(runs), [false; 6]);
    assert_eq!(place.read().unwrap().unfinished, 0);
    place.change(|r| r.starts = vec![std::process::id()]);
    let stopped = |place: &Place| stopped_before(place, &place.read().unwrap());
    assert!(stopped(&place), "another program that has the number now is taken for the start that is gone");
    place.exe = std::env::current_exe().unwrap();
    assert_eq!(stopped(&place), !cfg!(windows), "this process still runs");
    starts(&place, "0.1600.9", 1);
    assert!(stopped(&place), "a process that is gone is not one that stopped");
    place.change(|r| (r.starts, r.unfinished) = (Vec::new(), 0));
    for _ in 0..4 {
        assert!(!starting(&place, "0.1600.9"), "a start that only opened HumanityOS counted as one that stopped");
        handed_over(&place);
    }
}

/// Nothing is asked, and nothing written, where no update put the version in place (a developer's build, a
/// first install), where another version runs than the record's, and where the version before is gone.
#[test]
fn without_a_version_to_go_back_to_nothing_is_asked() {
    let dir = humanity_core::test_temp::dir("way_back_none");
    let place = Place::whole(&dir.path().join("HumanityOS.exe"));
    std::fs::write(&place.exe, b"0.1600.9").unwrap();
    assert_eq!(starts(&place, "0.1600.9", 4), [false; 4], "a program no update put in place");
    works(&place, "0.1600.9", true);
    assert!(place.read().is_none(), "a record was written with no update");

    let (_dir, place) = updated("way_back_other");
    assert_eq!(starts(&place, "0.1601.0", 4), [false; 4], "another version than the record's");
    std::fs::remove_file(whole::old_exe(&place.exe)).unwrap();
    assert_eq!(starts(&place, "0.1600.9", 4), [false; 4], "with the version before gone");

    let (_dir, place) = updated_in_two("way_back_other_two");
    std::fs::remove_file(place.check(&place.read().unwrap().part_before.unwrap(), true).unwrap()).unwrap();
    assert_eq!(starts(&place, "0.1600.9", 4), [false; 4], "with the big part before gone");
}

/// GOING BACK KEEPS A COPY FIRST AND PUTS THE VERSION BEFORE IN PLACE: the person's settings, identity, notes,
/// saves and messages are in the new folder as they were, and still where they are; the program before is in its
/// place; its data files' way back is marked; and the version left is remembered, with the copy's folder,
/// so it is not installed by itself again. A second time gets a folder of its own.
#[test]
fn going_back_keeps_a_copy_first_and_puts_the_version_before_in_place() {
    for (dir, place) in [updated("way_back_goes"), updated_in_two("way_back_goes_two")] {
        let updates = dir.path().join("updates");
        files_go_in(&place, "0.1600.9", &updates);
        let person = person_in(dir.path());
        let record = troubled(&place, "0.1600.9").expect("a version to go back from");
        let copy = person.copy_folder(&record.version);
        assert_eq!(holds(&place), "0.1600.9");
        go_back(&place, &record, &person, &copy).unwrap();

        for (name, holds) in THEIRS {
            assert_eq!(std::fs::read_to_string(copy.join(name)).ok().as_deref(), Some(holds), "{name} is not in the copy");
        }
        assert_eq!(std::fs::read_to_string(dir.path().join("me/config.json")).unwrap(), "settings", "the person's own was moved, not copied");
        let runs = if place.parts().is_some() { holds(&place) } else { std::fs::read_to_string(&place.exe).unwrap() };
        assert_eq!(runs, "0.1600.8", "the version before is not in place");
        assert!(std::fs::read_to_string(updates.join(PUT_BACK_NAME)).unwrap().contains("0.1600.9"), "its data files stay");
        assert!(!can_go_back(&place, "0.1600.8"), "going back is offered again at once");
        let left = went_back_from(&place, "0.1600.8").expect("the version left is not remembered");
        assert_eq!((left.version.as_str(), left.copy.as_deref()), ("0.1600.9", Some(copy.as_path())));
        assert_eq!(went_back_from(&place, "0.1600.9"), None, "the version left, installed again by hand, says it was left");
        assert_ne!(person.copy_folder("0.1600.9"), copy, "a second copy would go into the first");
    }
}

/// THE FIRST UPDATE TO TWO PARTS, AND BACK: the version before is one file, kept beside the exe. Going back puts that
/// file in the exe's place, takes the big parts away, and leaves the record where that version looks for it.
#[test]
fn going_back_to_the_version_that_was_one_file() {
    let (dir, place) = in_two("way_back_to_one");
    std::fs::write(whole::old_exe(&place.exe), b"0.1600.8").unwrap();
    let new = part(&place, "0.1600.9", b"0.1600.9");
    place.write(&Record { version: "0.1600.9".into(), before: "0.1600.8".into(), part: Some(new), ..Record::default() }).unwrap();
    assert_eq!(starts(&place, "0.1600.9", 3), [false, false, true]);
    let person = person_in(dir.path());
    let record = troubled(&place, "0.1600.9").unwrap();
    let copy = person.copy_folder(&record.version);
    go_back(&place, &record, &person, &copy).unwrap();
    assert_eq!(std::fs::read(&place.exe).unwrap(), b"0.1600.8");
    assert!(place.read().is_none_or(|r| r.version.is_empty()) && place.found().is_none(), "a big part would still be started");
    let left = went_back_from(&Place::whole(&place.exe), "0.1600.8").expect("the version left is not remembered");
    assert_eq!((left.version.as_str(), left.copy.as_deref()), ("0.1600.9", Some(copy.as_path())));
    assert!(!asks_first(&person), "a version that knows what was left needs no other setting");
}

fn asks_first(person: &Person) -> bool {
    let config = std::fs::read(person.settings.join("config.json")).unwrap();
    let config = serde_json::from_slice::<serde_json::Value>(&config).unwrap_or_default();
    assert!(config.is_null() || config["name"] == "me", "the other settings are gone: {config}");
    config["update_install"] == "AskFirst"
}

/// A VERSION OF 2026-12 OR OLDER WROTE NOTHING DOWN and would install the version that was left by itself again: it is
/// set to ask first, with every other setting as it was, and in the copy as it was too. When the program cannot go
/// back, the setting stays the person's.
#[test]
fn a_version_that_knows_nothing_of_it_is_set_to_ask_first() {
    for there in [true, false] {
        let (dir, place) = in_two(&format!("way_back_asks_{there}"));
        std::fs::write(whole::old_exe(&place.exe), b"0.1598.0").unwrap();
        let new = part(&place, "0.1600.0", b"0.1600.0");
        place.write(&Record { version: "0.1600.0".into(), part: Some(new), ..Record::default() }).unwrap();
        let person = person_in(dir.path());
        std::fs::write(person.settings.join("config.json"), r#"{ "name": "me", "update_install": "ByItself", "volume": 0.3 }"#).unwrap();
        let record = place.read().unwrap();
        let copy = person.copy_folder("0.1600.0");
        if !there {
            std::fs::remove_file(whole::old_exe(&place.exe)).unwrap();
        }
        assert_eq!(go_back(&place, &record, &person, &copy).is_ok(), there);
        assert_eq!(asks_first(&person), there);
        assert!(std::fs::read_to_string(copy.join("config.json")).unwrap().contains("ByItself"));
    }
}

/// With the version before gone too, the one the exe was downloaded with is what is left to go back to.
#[test]
fn the_version_packed_in_the_exe_is_the_last_resort() {
    let (dir, place) = updated_in_two("way_back_packed");
    let mut record = place.read().unwrap();
    std::fs::remove_file(place.check(record.part_before.as_ref().unwrap(), true).unwrap()).unwrap();
    assert!(kept(&place, &record, true).is_none());
    std::fs::write(&place.exe, joined("0.1599.0", b"0.1599.0")).unwrap();
    record.unfinished = 5;
    let person = person_in(dir.path());
    go_back(&place, &record, &person, &person.copy_folder("0.1600.9")).unwrap();
    assert_eq!((holds(&place).as_str(), place.read().unwrap().runs().0), ("0.1599.0", "0.1599.0"));
    assert!(went_back_from(&place, "0.1599.0").is_some());
}

/// A hold takes the version back without a question, whether it ran or was only put in place, and is not the
/// person's going back a second time.
#[test]
fn a_hold_puts_the_version_before_in_place() {
    for started in [false, true] {
        let (_dir, place) = updated_in_two(&format!("way_back_hold_{started}"));
        hold(&place, started).unwrap();
        assert_eq!(holds(&place), "0.1600.8");
        assert!(hold(&place, started).is_err(), "there is nothing before the version before");
        assert_eq!(holds(&place), "0.1600.8");
    }
}

/// Another version put in place while the one before it never started: the way back is to the one that ran.
#[test]
fn a_version_that_never_started_is_not_what_going_back_goes_to() {
    let (_dir, place) = updated_in_two("way_back_skipped");
    let ten = part(&place, "0.1601.0", b"0.1601.0");
    put_in_place(&place, "0.1601.0", "0.1600.8", Some(ten), None).unwrap();
    assert_eq!(holds(&place), "0.1601.0");
    hold(&place, false).unwrap();
    assert_eq!(holds(&place), "0.1600.8");
}

/// After going back, the next update goes on from the version that runs.
#[test]
fn an_update_after_going_back_goes_on_from_the_version_that_runs() {
    let (_dir, place) = updated_in_two("way_back_then_on");
    hold(&place, true).unwrap();
    let ten = part(&place, "0.1601.0", b"0.1601.0");
    put_in_place(&place, "0.1601.0", "0.1600.8", Some(ten), None).unwrap();
    let record = place.read().unwrap();
    assert_eq!((holds(&place).as_str(), record.before.as_str(), record.back), ("0.1601.0", "0.1600.8", false));
    assert!(place.check(record.part_before.as_ref().unwrap(), true).unwrap().to_string_lossy().contains("0.1600.8"));
}

/// THE VERSION BEFORE, PUT BACK BY HAND as the guide says (its file renamed), knows the version it came back from as
/// well, so it does not install that by itself again; no folder of a copy is named, since there is none.
#[test]
fn a_version_put_back_by_hand_knows_the_one_it_came_back_from() {
    let (_dir, place) = updated("way_back_by_hand");
    std::fs::rename(whole::old_exe(&place.exe), &place.exe).unwrap();
    let left = went_back_from(&place, "0.1600.8").expect("the version it came back from is not known");
    assert_eq!((left.version.as_str(), left.copy), ("0.1600.9", None));
}

/// WHEN THE COPY CANNOT BE MADE, NOTHING GOES BACK: the version now in place stays, and the reason is said.
#[test]
fn when_the_copy_cannot_be_made_nothing_goes_back() {
    let (dir, place) = updated("way_back_no_copy");
    let person = person_in(dir.path());
    let record = troubled(&place, "0.1600.9").unwrap();
    // It stops on the way: a file stands where the copy's folder of saves would go.
    let copy = person.copy_folder(&record.version);
    std::fs::create_dir_all(&copy).unwrap();
    std::fs::write(copy.join("saves"), b"a file").unwrap();
    assert!(go_back(&place, &record, &person, &copy).is_err(), "it went back without a copy");
    assert!(!copy.exists(), "half a copy was left");
    assert_eq!(std::fs::read(&place.exe).unwrap(), b"0.1600.9", "the program changed");
    assert!(can_go_back(&place, "0.1600.9"), "it cannot be tried again");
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

/// The question names the version and the one before it, says why it is asked, and holds no folder's path, which broke it
/// up on a real screen (the operator's, 2026-12-24); each button says which version it leaves in place.
#[test]
fn the_question_says_what_happens_to_the_persons_things() {
    let record = Record { version: "0.1600.9".into(), before: "0.1600.8".into(), ..Record::default() };
    let damaged = Because::Broken(fault_words(Fault::Damaged));
    let (crashed, broken) = (question(&record, &Because::Stopped), question(&record, &damaged));
    for said in [&crashed, &broken] {
        for part in ["0.1600.9", "0.1600.8", "Settings > Updates"] {
            assert!(said.contains(part), "{part} is not in: {said}");
        }
        assert!(!said.contains("{{"), "a word left unfilled: {said}");
        assert!(!said.contains(['/', '\\']), "a path in the question: {said}");
    }
    assert!(broken.contains(t("way_back.damaged")), "{broken}");
    let named = |yes: &str, no: &str| (yes.to_string(), no.to_string());
    assert_eq!(buttons(&record, &Because::Stopped), named("Go back to 0.1600.8", "Keep 0.1600.9"));
    assert_eq!(buttons(&record, &damaged), named("Go back to 0.1600.8", "Not now"), "one that cannot start is not kept");
    // An update from a version that wrote nothing down: its number is not known, and the question does not leave a gap.
    let record = Record { before: String::new(), ..record };
    let unknown = question(&record, &Because::Stopped);
    assert_eq!(buttons(&record, &Because::Stopped), named("Go back", "Keep 0.1600.9"));
    for part in [t("way_back.back_unknown"), t("way_back.again_asks")] {
        assert!(unknown.contains(part) && !unknown.contains("{{"), "{unknown}");
    }
}

//! Tests of where the program is and which version runs (place.rs).

use super::*;
use humanity_core::test_temp::{dir, TempPath};

/// Put a big part of `version` that holds `holds` in `place`'s folder.
pub(crate) fn part(place: &Place, version: &str, holds: &[u8]) -> Part {
    let folder = place.parts().unwrap();
    std::fs::create_dir_all(folder).unwrap();
    let new = folder.join("new");
    std::fs::write(&new, holds).unwrap();
    let (sha256, size) = pack::hash_and_size(&new).unwrap();
    let file = part_name(version, &sha256).unwrap();
    std::fs::rename(new, folder.join(&file)).unwrap();
    Part { file, size, sha256 }
}

/// A program in two parts in a folder of its own.
pub(crate) fn in_two(tag: &str) -> (TempPath, Place) {
    let dir = dir(tag);
    let place = Place::in_two(&dir.path().join("HumanityOS.exe"), &dir.path().join("program"));
    std::fs::write(&place.exe, b"MZ").unwrap();
    (dir, place)
}

/// What is asked for by name is a big part in the folder, never a path out of it.
#[test]
fn only_a_big_parts_name_is_one() {
    let (_dir, place) = in_two("place_names");
    assert!(place.part_path("HumanityOS-0.1600.0-1a2b3c4d.dll").is_some());
    for name in ["", "evil.dll", "HumanityOS-..\\evil.dll", "HumanityOS-../evil.dll", "C:\\HumanityOS-0.1600.0-1a2b3c4d.dll", "HumanityOS-0.1600.0-1a2b3c4d.exe"] {
        assert!(place.part_path(name).is_none(), "{name:?}");
    }
    assert!(Place::whole(&place.exe).part_path("HumanityOS-0.1600.0-1a2b3c4d.dll").is_none(), "one file has no parts");
}

/// Missing, cut short, and of the right length with a byte changed: the last only when every byte is looked at.
#[test]
fn a_part_is_checked_by_size_and_by_every_byte() {
    let (_dir, place) = in_two("place_check");
    let part = part(&place, "0.1600.0", b"the big part");
    let path = place.check(&part, true).unwrap();
    std::fs::write(&path, b"the bag part").unwrap();
    assert!(place.check(&part, false).is_ok());
    assert_eq!(place.check(&part, true), Err(Fault::Damaged));
    std::fs::write(&path, b"the big").unwrap();
    assert_eq!(place.check(&part, false), Err(Fault::Damaged));
    std::fs::remove_file(&path).unwrap();
    assert_eq!(place.check(&part, false), Err(Fault::Missing));
}

/// With the record lost, the newest part that is whole is the one: 0.1600.10 is newer than 0.1600.9, and a newer one
/// that is damaged is passed over.
#[test]
fn a_lost_record_is_found_again_from_the_parts() {
    let (_dir, place) = in_two("place_found");
    assert_eq!(place.found(), None);
    part(&place, "0.1600.9", b"nine");
    let ten = part(&place, "0.1600.10", b"ten");
    let eleven = part(&place, "0.1600.11", b"eleven");
    std::fs::write(place.part_path(&eleven.file).unwrap(), b"cut").unwrap();
    let found = place.found().unwrap();
    assert_eq!((found.version.as_str(), found.part), ("0.1600.10", Some(ten)));
}

/// The two versions the record names stay, with every file that is no big part; the rest goes. The whole program from
/// before there were two parts goes once two versions of the big part are there, and not before.
#[test]
fn what_no_record_needs_goes() {
    let (dir, place) = in_two("place_clean");
    let [one, two, three] = [("0.1600.1", b"1"), ("0.1600.2", b"2"), ("0.1600.3", b"3")].map(|(v, holds)| part(&place, v, holds));
    let path = |p: &Part| place.part_path(&p.file).unwrap();
    std::fs::write(path(&one).with_extension("dll.new"), b"half").unwrap();
    std::fs::write(dir.path().join("program/turn.lock"), b"").unwrap();
    let old = crate::whole::old_exe(&place.exe);
    std::fs::write(&old, b"the whole program before").unwrap();

    place.clean_up(&Record { version: "0.1600.3".into(), part: Some(three.clone()), ..Record::default() });
    assert!(old.exists(), "the only version to go back to went");
    assert!(!path(&one).exists() && !path(&two).exists() && path(&three).exists());

    let two = part(&place, "0.1600.2", b"2");
    place.clean_up(&Record { version: "0.1600.3".into(), before: "0.1600.2".into(), part: Some(three.clone()), part_before: Some(two.clone()), ..Record::default() });
    assert!(path(&two).exists() && path(&three).exists() && !old.exists());
    let left = std::fs::read_dir(dir.path().join("program")).unwrap().count();
    assert_eq!(left, 3, "the two parts and the lock");
}

/// The record that v0.1599.0 and later one-file versions write is read as it is.
#[test]
fn the_record_of_a_version_that_is_one_file_is_read() {
    let dir = dir("place_told");
    let exe = dir.path().join("HumanityOS.exe");
    let told = br#"{ "version": "0.1600.0", "before": "0.1599.0", "updates": "C:\\u", "unfinished": 1, "ended_well": false, "copy": null }"#;
    std::fs::write(dir.path().join("HumanityOS.exe.last-update.json"), told).unwrap();
    let record = Place::whole(&exe).read().expect("it cannot be read");
    assert_eq!((record.version.as_str(), record.before.as_str(), record.unfinished), ("0.1600.0", "0.1599.0", 1));
}

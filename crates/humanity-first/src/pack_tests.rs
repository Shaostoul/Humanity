//! Tests of the pack behind the small program (pack.rs): what is taken out is what went in, and a file cut short or
//! changed gives nothing.

use super::*;
use humanity_core::test_temp::dir;

fn big() -> Vec<u8> {
    (0..300_000u32).flat_map(|n| (n / 7).to_le_bytes()).collect()
}

/// The big part comes out as it went in, under a name that says what it is, and with no half of one left beside it; one
/// that is there already is used, and one that was damaged is put right.
#[test]
fn the_big_part_comes_out_as_it_went_in() {
    let dir = dir("pack_out");
    let (file, folder) = (dir.path().join("HumanityOS.exe"), dir.path().join("program"));
    std::fs::write(&file, joined("0.1600.0", &big())).unwrap();
    let pack = of(&file).unwrap().expect("nothing is packed in it");
    assert_eq!((pack.version.as_str(), pack.size), ("0.1600.0", 1_200_000));
    let part = take_out(&file, &pack, &folder).unwrap();
    assert_eq!(part.file, format!("HumanityOS-0.1600.0-{}.dll", &humanity_core::text::prefix(&pack.sha256, 8)));
    let path = folder.join(&part.file);
    assert!(std::fs::read(&path).unwrap() == big(), "what came out is not what went in");
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "something was left beside it");

    std::fs::write(&path, b"damaged").unwrap();
    assert_eq!(take_out(&file, &pack, &folder).unwrap(), part);
    assert!(std::fs::read(&path).unwrap() == big(), "the damaged one was kept");
}

/// A file with nothing behind the program, and one cut anywhere, has no big part: nothing is taken out, and nothing panics.
#[test]
fn a_file_cut_short_has_no_big_part() {
    let dir = dir("pack_cut");
    let file = dir.path().join("HumanityOS.exe");
    let whole = joined("0.1600.0", &big());
    for len in [0, 3, 19, 20, 40, whole.len() / 2, whole.len() - 1] {
        std::fs::write(&file, &whole[..len]).unwrap();
        assert_eq!(of(&file).unwrap(), None, "cut at {len}");
    }
    // The end is there, and the front is not: the pack would start before the file does.
    std::fs::write(&file, &whole[whole.len() - 400..]).unwrap();
    assert_eq!(of(&file).unwrap(), None);
}

/// One byte changed in what is packed: an error that says so, and nothing in the folder.
#[test]
fn a_changed_byte_is_found() {
    let dir = dir("pack_changed");
    let (file, folder) = (dir.path().join("HumanityOS.exe"), dir.path().join("program"));
    let mut whole = joined("0.1600.0", &big());
    let middle = whole.len() / 2;
    whole[middle] ^= 0x40;
    std::fs::write(&file, &whole).unwrap();
    let pack = of(&file).unwrap().unwrap();
    let said = take_out(&file, &pack, &folder).unwrap_err();
    assert!(said.contains("HumanityOS.exe"), "{said}");
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0, "a damaged part was left");
}

/// A version that is no version (a path) is refused before anything is written.
#[test]
fn a_version_that_is_a_path_is_refused() {
    let dir = dir("pack_path");
    let (file, folder) = (dir.path().join("HumanityOS.exe"), dir.path().join("program"));
    for version in ["../../evil", "", "0.1600.0-x", "0..1"] {
        std::fs::write(&file, joined(version, b"big")).unwrap();
        let pack = of(&file).unwrap().unwrap();
        assert!(take_out(&file, &pack, &folder).is_err(), "{version:?} was taken out");
        assert!(!folder.exists());
    }
}

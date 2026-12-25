//! Tests of which version a start settles on (first.rs `ready`), with small stand-ins for the big part. Loading one, the
//! windows and the ends of a start are tried with real programs (docs/design/updater.md, "Two parts on Windows").

use super::*;
use crate::pack::joined;
use crate::place::tests::in_two;
use crate::whole;

/// `place`'s exe becomes the download of `version`, as an older updater's swap or the person's own hand puts it there.
fn download(place: &Place, version: &str) {
    std::fs::write(&place.exe, joined(version, version.as_bytes())).unwrap();
}

/// A start: the version that runs, read out of its part.
fn runs(place: &Place) -> String {
    match ready(place, false, false) {
        Ok((record, path)) => {
            let holds = std::fs::read_to_string(path).unwrap();
            assert_eq!(record.runs().0, holds, "the record names another version than the one that runs");
            holds
        }
        Err(Trouble::NotWhole) => "not whole".into(),
        Err(Trouble::NotTakenOut(why)) => format!("not taken out: {why}"),
        Err(Trouble::Broken(_, why)) => why,
    }
}

/// THE FIRST START takes the big part out and writes down which one it is; the next starts write nothing.
#[test]
fn the_first_start_takes_the_big_part_out_once() {
    let (dir, place) = in_two("first_start");
    download(&place, "0.1600.0");
    assert_eq!(runs(&place), "0.1600.0");
    let record = place.read().unwrap();
    assert_eq!((record.before.as_str(), &record.part_before), ("", &None), "a first install has nothing to go back to");
    // The exe is no longer looked at: a start reads only the record and the part.
    let written = std::fs::metadata(dir.path().join("program/program.json")).unwrap().modified().unwrap();
    assert_eq!(runs(&place), "0.1600.0");
    assert_eq!(std::fs::metadata(dir.path().join("program/program.json")).unwrap().modified().unwrap(), written);
}

/// THE UPDATE FROM A VERSION THAT WAS ONE FILE, which happens to everybody once: that version renames itself aside and
/// puts the download in its place. One from 2026-12-23 or later wrote its own name down; an older one did not, and
/// can be gone back to all the same. The newer ones also try the download first, which takes its big part out.
#[test]
fn the_update_from_a_version_that_was_one_file() {
    for (told, tried) in [(true, true), (true, false), (false, false)] {
        let (_dir, place) = in_two(&format!("first_from_one_{told}_{tried}"));
        std::fs::write(whole::old_exe(&place.exe), b"the whole version before").unwrap();
        download(&place, "0.1600.0");
        if tried {
            pack::take_out(&place.exe, &pack::of(&place.exe).unwrap().unwrap(), place.parts().unwrap()).unwrap();
        }
        if told {
            way_back::put_in_place(&Place::whole(&place.exe), "v0.1600.0", "0.1599.0", None, Some(PathBuf::from("the-updates"))).unwrap();
        }
        assert_eq!(runs(&place), "0.1600.0");
        let record = place.read().unwrap();
        assert_eq!(record.before, if told { "0.1599.0" } else { "" }, "tried: {tried}");
        assert_eq!(record.updates, told.then(|| PathBuf::from("the-updates")));
        assert!(way_back::can_go_back(&place, "0.1600.0"), "the version before cannot be gone back to (told: {told}, tried: {tried})");
    }
}

/// An update changes only the record: the exe stays the download it was, and is not taken out over it.
#[test]
fn an_update_is_what_runs_whatever_the_exe_was_downloaded_as() {
    let (_dir, place) = in_two("first_update");
    download(&place, "0.1600.0");
    runs(&place);
    let new = crate::place::tests::part(&place, "0.1601.0", b"0.1601.0");
    way_back::put_in_place(&place, "0.1601.0", "0.1600.0", Some(new), None).unwrap();
    assert_eq!([runs(&place), runs(&place)], ["0.1601.0", "0.1601.0"]);
    // The exe moved, renamed or on a stick: the same version runs.
    let moved = place.exe.with_file_name("Humanity.exe");
    std::fs::rename(&place.exe, &moved).unwrap();
    assert_eq!(runs(&Place::in_two(&moved, place.parts().unwrap())), "0.1601.0");
}

/// A DOWNLOAD PUT IN THE EXE'S PLACE BY HAND is what the person wants to run: a newer one is an update, an older one is
/// going back, so the newer is not installed by itself again. Each is taken out once, so an older exe
/// kept somewhere never takes the version back twice.
#[test]
fn a_download_started_by_hand_is_the_version_that_runs() {
    let (_dir, place) = in_two("first_by_hand");
    download(&place, "0.1601.0");
    runs(&place);
    download(&place, "0.1602.0");
    assert_eq!(runs(&place), "0.1602.0");
    assert_eq!(place.read().unwrap().before, "0.1601.0");

    download(&place, "0.1600.0");
    assert_eq!([runs(&place), runs(&place)], ["0.1600.0", "0.1600.0"]);
    let left = way_back::went_back_from(&place, "0.1600.0").expect("the newer version would be installed by itself again");
    assert_eq!(left.version, "0.1602.0");

    download(&place, "0.1601.0");
    assert_eq!(runs(&place), "0.1600.0", "a download that was started before took the version's place again");
}

/// THE VERSION THEY HAD, DOWNLOADED ONCE MORE, as the guide says to when an update does not open: it runs, also when it
/// is the very file this computer was set up with. The first exe itself, and one that was only moved while the update
/// works, start the update.
#[test]
fn the_version_before_downloaded_once_more_runs() {
    let (dir, place) = in_two("first_fetched_again");
    download(&place, "0.1600.0");
    runs(&place);
    let new = crate::place::tests::part(&place, "0.1601.0", b"0.1601.0");
    way_back::put_in_place(&place, "0.1601.0", "0.1600.0", Some(new), Some(dir.path().join("updates"))).unwrap();
    let elsewhere = Place::in_two(&dir.path().join("a new folder.exe"), place.parts().unwrap());
    download(&elsewhere, "0.1600.0");
    assert_eq!(runs(&elsewhere), "0.1601.0", "an update that never stopped");
    assert_eq!(runs(&place), "0.1601.0");
    // The update stops once (a process that is gone).
    place.change(|r| r.starts = vec![u32::MAX]).unwrap().unwrap();
    assert_eq!(runs(&place), "0.1601.0", "the exe it always starts from asks at the third start, and not before");
    assert_eq!([runs(&elsewhere), runs(&elsewhere), runs(&place)], ["0.1600.0"; 3]);
    assert!(way_back::went_back_from(&place, "0.1600.0").is_some(), "the update would be installed by itself again");
    assert!(dir.path().join("updates").join(way_back::PUT_BACK_NAME).exists(), "the update's data files stay");
}

/// ONE FILE PUT OVER THE TWO PARTS (a developer's build), which then updates itself: the version before is that one, not
/// the big part that ran before it.
#[test]
fn an_update_from_one_file_over_an_older_two() {
    let (_dir, place) = in_two("first_over_two");
    download(&place, "0.1600.0");
    runs(&place);
    std::fs::write(whole::old_exe(&place.exe), b"one file, 0.1601.0").unwrap();
    download(&place, "0.1602.0");
    way_back::put_in_place(&Place::whole(&place.exe), "0.1602.0", "0.1601.0", None, None).unwrap();
    assert_eq!(runs(&place), "0.1602.0");
    let record = place.read().unwrap();
    assert_eq!((record.before.as_str(), &record.part_before), ("0.1601.0", &None));
    assert!(way_back::can_go_back(&place, "0.1602.0"));
}

/// THE SAME VERSION, BUILT AGAIN: its new big part runs, and the version before it stays the one before.
#[test]
fn the_same_version_built_again_keeps_the_way_back() {
    let (_dir, place) = in_two("first_again");
    download(&place, "0.1600.0");
    runs(&place);
    download(&place, "0.1601.0");
    runs(&place);
    std::fs::write(&place.exe, joined("0.1601.0", b"0.1601.0 again")).unwrap();
    let (record, path) = ready(&place, false, false).ok().unwrap();
    assert_eq!(std::fs::read(path).unwrap(), b"0.1601.0 again");
    assert_eq!((record.version.as_str(), record.before.as_str()), ("0.1601.0", "0.1600.0"));
}

/// MISSING OR DAMAGED: taken out again when the exe holds the very same one, else a fault with its name, and the version
/// before is still there to go back to. A changed byte is found once a start did not end well.
#[test]
fn a_part_that_is_missing_or_damaged() {
    let (_dir, place) = in_two("first_damaged");
    download(&place, "0.1600.0");
    runs(&place);
    let path = |place: &Place| place.part_path(&place.read().unwrap().part.unwrap().file).unwrap();
    std::fs::remove_file(path(&place)).unwrap();
    assert_eq!(runs(&place), "0.1600.0", "missing");
    std::fs::write(path(&place), b"cut").unwrap();
    assert_eq!(runs(&place), "0.1600.0", "cut short");
    std::fs::write(path(&place), b"0.1666.0").unwrap();
    let (_, path_now) = ready(&place, true, false).ok().unwrap();
    assert_eq!(std::fs::read(path_now).unwrap(), b"0.1600.0", "a changed byte, once every byte is looked at");

    let new = crate::place::tests::part(&place, "0.1601.0", b"0.1601.0");
    way_back::put_in_place(&place, "0.1601.0", "0.1600.0", Some(new), None).unwrap();
    std::fs::write(path(&place), b"cut").unwrap();
    assert_eq!(runs(&place), t("way_back.damaged"));
    std::fs::remove_file(path(&place)).unwrap();
    assert_eq!(runs(&place), t("way_back.missing"));
    assert!(way_back::can_go_back(&place, "0.1601.0"));
}

/// The record lost or cut short: the newest part that is whole runs. All of the folder lost: the exe's own.
#[test]
fn a_lost_record_and_a_lost_folder() {
    let (dir, place) = in_two("first_lost");
    download(&place, "0.1600.0");
    runs(&place);
    let new = crate::place::tests::part(&place, "0.1601.0", b"0.1601.0");
    way_back::put_in_place(&place, "0.1601.0", "0.1600.0", Some(new), None).unwrap();
    for cut in [&b""[..], b"{ \"version\": \"0.16", b"[1]"] {
        std::fs::write(dir.path().join("program/program.json"), cut).unwrap();
        assert_eq!(runs(&place), "0.1601.0");
    }
    std::fs::remove_dir_all(dir.path().join("program")).unwrap();
    assert_eq!(runs(&place), "0.1600.0");
}

/// An exe that was cut short, with nothing taken out before, says so; with a version there already, that one runs.
#[test]
fn an_exe_cut_short() {
    let (_dir, place) = in_two("first_cut");
    std::fs::write(&place.exe, b"MZ and no more").unwrap();
    assert_eq!(runs(&place), "not whole");
    download(&place, "0.1600.0");
    runs(&place);
    std::fs::write(&place.exe, b"MZ and no more").unwrap();
    assert_eq!(runs(&place), "0.1600.0");
}

/// A folder that cannot be written in is named.
#[test]
fn a_folder_that_cannot_be_written_in_is_named() {
    let (dir, place) = in_two("first_no_folder");
    download(&place, "0.1600.0");
    std::fs::write(dir.path().join("program"), b"a file stands there").unwrap();
    let said = runs(&place);
    assert!(said.starts_with("not taken out") && said.contains("program"), "{said}");
}

/// A process knows itself, and the program it runs.
#[test]
fn the_programs_running() {
    let me = std::env::current_exe().unwrap();
    assert!(processes::of_program(&me).contains(&std::process::id()));
    assert!(processes::program_of(std::process::id()).is_some_and(|p| processes::same(&p, &me)));
}

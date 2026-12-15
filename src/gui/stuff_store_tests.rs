// Child of gui/stuff_store.rs (#[path]): your stuff kept on this device. Every test works in a folder
// of its own under the temp directory, never the person's data folder.

use super::*;

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let d = std::env::temp_dir().join(format!("hum-stuff-{tag}-{nanos}"));
    std::fs::create_dir_all(&d).expect("a test folder");
    d
}

fn unlocked(seed: u8, key: &str) -> GuiState {
    let mut s = GuiState::default();
    s.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&vec![seed; 32]);
    s.profile.profile_public_key = key.to_string();
    s
}

/// WHAT IS ADDED COMES BACK AFTER A RESTART, and the file holds none of it in plain sight.
#[test]
fn what_is_added_comes_back_after_a_restart() {
    let dir = temp_dir("roundtrip");
    let mut a = unlocked(7, "abc123");
    sync_at(&mut a, &dir);
    assert!(ready(&a), "ready once the file is read");
    let mut drill = Item::new("Cordless drill", 100);
    drill.place = "Garage, shelf 3".into();
    drill.lent_to = "Marcus".into();
    let mut rice = Item::new("Rice (kg)", 101);
    rice.count = 12;
    rice.runs_out = true;
    a.tools.stuff.items = vec![drill.clone(), rice.clone()];
    assert_eq!(save_if_changed_at(&mut a, &dir), Save::Written);
    assert_eq!(save_if_changed_at(&mut a, &dir), Save::Nothing, "an unchanged list writes nothing");

    let raw = std::fs::read(path_in(&dir, "abc123")).expect("the file was written");
    let shown = String::from_utf8_lossy(&raw);
    assert!(!shown.contains("drill") && !shown.contains("Garage") && !shown.contains("Marcus"), "the file is encrypted");

    let mut b = unlocked(7, "abc123");
    sync_at(&mut b, &dir);
    assert_eq!(b.tools.stuff.items, vec![drill, rice], "every field comes back, in order");
    assert_eq!(b.tools.stuff.problem, None);
    let _ = std::fs::remove_dir_all(&dir);
}

/// LOCKED, NOTHING IS READ OR WRITTEN; a file another seed sealed is set aside, never written over.
#[test]
fn locked_nothing_moves_and_a_file_that_does_not_open_is_kept_aside() {
    let dir = temp_dir("aside");
    let mut locked = GuiState::default();
    locked.profile.profile_public_key = "abc123".into();
    locked.tools.stuff.items = vec![Item::new("typed while locked", 1)];
    sync_at(&mut locked, &dir);
    assert_eq!(save_if_changed_at(&mut locked, &dir), Save::Nothing);
    assert!(!ready(&locked), "locked is never ready");
    assert!(!path_in(&dir, "abc123").exists(), "nothing written while locked");

    let mut a = unlocked(1, "abc123");
    sync_at(&mut a, &dir);
    a.tools.stuff.items = vec![Item::new("Mine", 2)];
    save_if_changed_at(&mut a, &dir);
    let mut other = unlocked(2, "abc123");
    sync_at(&mut other, &dir);
    let Some(Problem::KeptAside(aside)) = other.tools.stuff.problem.clone() else { panic!("set aside: {:?}", other.tools.stuff.problem) };
    assert!(aside.exists() && !path_in(&dir, "abc123").exists(), "renamed aside, never written over");
    assert!(other.tools.stuff.items.is_empty(), "the list starts empty");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A restored recovery phrase is someone else: the list is read again for the new identity.
#[test]
fn another_identity_reads_its_own_file() {
    let dir = temp_dir("switch");
    let mut s = unlocked(3, "aaa");
    sync_at(&mut s, &dir);
    s.tools.stuff.items = vec![Item::new("Ann's bike", 5)];
    save_if_changed_at(&mut s, &dir);
    s.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[4u8; 32]);
    s.profile.profile_public_key = "bbb".into();
    assert!(!ready(&s), "not ready for the new identity until its file is read");
    sync_at(&mut s, &dir);
    assert!(s.tools.stuff.items.is_empty(), "Bob does not see Ann's stuff");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A WRITE THAT FAILS IS TRIED ONCE PER CHANGE AND KEPT FOR THE PAGE.
#[test]
fn a_write_that_fails_is_tried_once_per_change() {
    let base = temp_dir("fails");
    let blocked = base.join("stuff");
    std::fs::write(&blocked, b"a file where the folder would be").expect("the blocking file");
    let mut s = unlocked(5, "ccc");
    sync_at(&mut s, &blocked);
    s.tools.stuff.items = vec![Item::new("Ladder", 9)];
    assert_eq!(save_if_changed_at(&mut s, &blocked), Save::Failed, "the folder cannot be made");
    assert!(s.tools.stuff.failed.is_some(), "the reason is kept for the page");
    assert_eq!(save_if_changed_at(&mut s, &blocked), Save::Nothing, "the same list is not tried again");
    std::fs::remove_file(&blocked).expect("unblocked");
    s.tools.stuff.items[0].count = 2;
    assert_eq!(save_if_changed_at(&mut s, &blocked), Save::Written);
    assert!(s.tools.stuff.failed.is_none(), "a write that succeeds clears it");
    let _ = std::fs::remove_dir_all(&base);
}

/// Words are clamped and an item without a proper id is dropped when read.
#[test]
fn items_are_clamped_and_bad_ids_dropped() {
    let mut long = Item::new(&"x".repeat(500), 1);
    long.place = "p\u{7}lace".into();
    long.count = u32::MAX;
    long.notes = "line one\nline two".into();
    let kept = long.clone().clamped().expect("a proper id");
    assert_eq!(kept.name.chars().count(), NAME_MAX);
    assert_eq!(kept.place, "place", "control characters go");
    assert_eq!(kept.count, COUNT_MAX);
    assert_eq!(kept.notes, "line one\nline two", "notes keep their lines");
    long.id = "not-an-id".into();
    assert!(long.clamped().is_none());
}

/// The quick picks are each place once, as first written, empty ones left out.
#[test]
fn places_are_listed_once() {
    let mut a = Item::new("a", 1);
    a.place = "Garage".into();
    let mut b = Item::new("b", 2);
    b.place = "garage".into();
    let mut c = Item::new("c", 3);
    c.place = "Kitchen".into();
    let d = Item::new("d", 4);
    let keep = Keep::in_memory_for("abc", vec![a, b, c, d]);
    assert_eq!(keep.places(), vec!["Garage".to_string(), "Kitchen".to_string()]);
}

/// THE SAME BYTES AS THE WEBSITE (the review of rung 1): the desktop wrote `"count":1` where the
/// website leaves it out, and each file's comment said it wrote exactly as the other. Both apps
/// are now held to scripts/tests/fixtures/stuff-record-v1.json (stuff-web.test.js reads it too).
/// Seen red before `skip_serializing_if = "is_one"`: the drill's line carried `"count":1`.
#[test]
fn the_record_is_the_same_bytes_the_website_writes() {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/stuff-record-v1.json");
    let fixture: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).expect("the fixture is there")).expect("the fixture is JSON");
    let items: Vec<Item> = serde_json::from_value(fixture["items"].clone()).expect("the fixture's items are items");
    let written = fixture["written"].as_str().expect("the fixture's written text");
    assert_eq!(record_text(&items), written, "the desktop writes the fixture's bytes");
    let back: Record = serde_json::from_str(written).expect("the written text reads back");
    assert_eq!(back.items, items, "and reads them back whole");
}

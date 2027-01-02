// Child of gui/earnings_store.rs (#[path]): your earnings kept on this device. Every test works in a folder of its own
// under the temp directory, never the person's data folder.

use super::*;

const SAVED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/earnings-v1.json"));

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let d = std::env::temp_dir().join(format!("hum-earnings-{tag}-{nanos}"));
    std::fs::create_dir_all(&d).expect("a test folder");
    d
}

fn unlocked(seed: u8, key: &str) -> GuiState {
    let mut s = GuiState::default();
    s.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&vec![seed; 32]);
    s.profile.profile_public_key = key.to_string();
    s
}

/// What is added comes back after a restart, and the file holds none of it in plain sight.
#[test]
fn what_is_added_comes_back_and_the_file_is_sealed() {
    let saved: serde_json::Value = serde_json::from_str(SAVED).unwrap();
    let items: Vec<Entry> = serde_json::from_value(saved["items"].clone()).unwrap();
    assert_eq!(record_text(&items), saved["written"].as_str().unwrap(), "the website's bytes");
    let dir = temp_dir("roundtrip");
    let mut a = unlocked(7, "abc123");
    sync_at(&mut a, &dir);
    a.tools.earnings.items = items.clone();
    assert!(save_if_changed_at(&mut a, &dir));
    assert!(!save_if_changed_at(&mut a, &dir), "an unchanged list writes nothing");
    let raw = std::fs::read(path_in(&dir, "abc123")).expect("the file was written");
    assert!(!String::from_utf8_lossy(&raw).contains("Example"), "sealed");
    let mut b = unlocked(7, "abc123");
    sync_at(&mut b, &dir);
    assert_eq!((b.tools.earnings.items, b.tools.earnings.problem), (items, None));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A kept file comes back whole, lies there sealed, and opens under its own id only; one too large is not kept.
#[test]
fn a_kept_file_is_sealed_and_opens_under_its_own_id_only() {
    let dir = temp_dir("proofs");
    let a = unlocked(7, "abc123");
    let proofs = proofs_in(&a, &dir).unwrap();
    let from = dir.join("Statement of January.pdf");
    std::fs::write(&from, b"Example Members paid 120").unwrap();
    let one = proofs.keep(&from).unwrap();
    std::fs::write(&from, b"another").unwrap();
    let two = proofs.keep(&from).unwrap();
    assert_eq!((one.name.as_str(), proofs.open(&one.id).as_deref()), ("Statement of January.pdf", Some(&b"Example Members paid 120"[..])));
    assert!(!String::from_utf8_lossy(&std::fs::read(proofs.at(&one.id)).unwrap()).contains("Example"), "sealed");
    std::fs::copy(proofs.at(&one.id), proofs.at(&two.id)).unwrap();
    assert_eq!(proofs.open(&two.id), None, "a file put in another's place does not open");
    assert_eq!(proofs_in(&unlocked(8, "abc123"), &dir).unwrap().open(&one.id), None, "nor under another key");
    std::fs::File::create(&from).unwrap().set_len(FILE_BYTES_MAX + 1).unwrap();
    assert_eq!(proofs.keep(&from), Err(NotKept::TooBig));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A kept file is deleted with its entry, but not before the list was written without it.
#[test]
fn a_kept_file_goes_only_once_the_list_was_written_without_it() {
    let dir = temp_dir("gone");
    let mut a = unlocked(7, "abc123");
    sync_at(&mut a, &dir);
    let proofs = proofs_in(&a, &dir).unwrap();
    let from = dir.join("bill.pdf");
    std::fs::write(&from, b"bill").unwrap();
    let (stays, goes) = (proofs.keep(&from).unwrap(), proofs.keep(&from).unwrap());
    let with = |file: &Proof| Entry { files: vec![file.clone()], ..new_entry(Kind::Cost, "2027-01-01".into(), 0, 1) };
    a.tools.earnings.items = vec![with(&stays), with(&goes)];
    assert!(save_if_changed_at(&mut a, &dir));
    a.tools.earnings.items.pop();
    assert!(proofs.open(&goes.id).is_some(), "not before the list was written");
    assert!(save_if_changed_at(&mut a, &dir));
    assert_eq!((proofs.open(&goes.id), proofs.open(&stays.id).as_deref()), (None, Some(&b"bill"[..])));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Locked, nothing moves; a file another seed sealed is set aside, never written over.
#[test]
fn locked_nothing_moves_and_a_file_that_does_not_open_is_kept_aside() {
    let entry = || new_entry(Kind::In, "2027-01-01".into(), 0, 1);
    let dir = temp_dir("aside");
    let mut locked = GuiState::default();
    locked.profile.profile_public_key = "abc123".into();
    locked.tools.earnings.items = vec![entry()];
    sync_at(&mut locked, &dir);
    assert!(!save_if_changed_at(&mut locked, &dir) && !ready(&locked) && !path_in(&dir, "abc123").exists());

    let mut a = unlocked(1, "abc123");
    sync_at(&mut a, &dir);
    a.tools.earnings.items = vec![entry()];
    assert!(save_if_changed_at(&mut a, &dir));
    let was = std::fs::read(path_in(&dir, "abc123")).unwrap();
    let mut other = unlocked(2, "abc123");
    sync_at(&mut other, &dir);
    let Some(Problem::KeptAside(aside)) = other.tools.earnings.problem.clone() else { panic!("set aside: {:?}", other.tools.earnings.problem) };
    assert_eq!(std::fs::read(aside).unwrap(), was, "whole");
    let _ = std::fs::remove_dir_all(&dir);
}

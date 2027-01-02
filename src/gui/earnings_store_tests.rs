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

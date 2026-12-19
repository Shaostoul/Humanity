// Child of gui/notes_store.rs (#[path]): your notes kept on this device. Every test works in a folder
// of its own under the temp directory, never the person's data folder.

use super::*;

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let d = std::env::temp_dir().join(format!("hum-notes-{tag}-{nanos}"));
    std::fs::create_dir_all(&d).expect("a test folder");
    d
}

fn unlocked(seed: u8, key: &str) -> GuiState {
    let mut s = GuiState::default();
    s.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&vec![seed; 32]);
    s.profile.profile_public_key = key.to_string();
    s
}

/// A note as plain fields, to compare.
fn fields(notes: &[GuiNote]) -> Vec<(u64, String, String, u64)> {
    notes.iter().map(|n| (n.id, n.title.clone(), n.content.clone(), n.modified)).collect()
}

fn note(id: u64, title: &str, content: &str) -> GuiNote {
    GuiNote { id, title: title.into(), content: content.into(), modified: 1_761_300_000 + id }
}

/// WHAT IS WRITTEN COMES BACK AFTER A RESTART, and the file holds none of it in plain sight (BUG-533:
/// personal.json kept every note in plain text). Seen red 2026-12-17 with `sealed_file::write`
/// swapped for a plain write of the text: "the file is encrypted".
#[test]
fn notes_come_back_after_a_restart_and_the_file_is_encrypted() {
    let dir = temp_dir("roundtrip");
    let mut a = unlocked(7, "abc123");
    sync_at(&mut a, &dir);
    assert!(ready(&a), "ready once the file is read");
    a.tools.notes = vec![note(7, "Seeds", "Order tomato seed by March."), note(9, "Doctor", "Tuesday 9 am, bring the letter.")];
    assert_eq!(save_if_changed_at(&mut a, &dir), Save::Written);
    assert_eq!(save_if_changed_at(&mut a, &dir), Save::Nothing, "unchanged notes write nothing");

    let raw = std::fs::read(path_in(&dir, "abc123")).expect("the file was written");
    let shown = String::from_utf8_lossy(&raw);
    assert!(!shown.contains("tomato") && !shown.contains("Seeds") && !shown.contains("Doctor"), "the file is encrypted");
    assert!(!dir.join("personal.json").exists() && !dir.with_file_name("personal.json").exists(), "nothing plain beside it");

    let mut b = unlocked(7, "abc123");
    sync_at(&mut b, &dir);
    assert_eq!(fields(&b.tools.notes), fields(&a.tools.notes), "every field comes back, in order");
    assert_eq!(b.tools.notes_file.problem, None);
    let _ = std::fs::remove_dir_all(&dir);
}

/// After a restart a new note never takes the id of a note read from the file (BUG-532): ids were
/// counted from 1 every start, so the first new note shared id 1 with a kept one, the page opened
/// and edited the kept note in its place, and Delete (`retain(id != ...)`) removed both.
#[test]
fn a_new_note_after_a_restart_never_takes_a_kept_notes_id() {
    let dir = temp_dir("ids");
    let mut a = unlocked(7, "abc123");
    sync_at(&mut a, &dir);
    a.tools.notes = vec![note(1, "one", ""), note(2, "two", ""), note(5, "five", "")];
    save_if_changed_at(&mut a, &dir);
    let mut b = unlocked(7, "abc123");
    sync_at(&mut b, &dir);
    assert!(b.tools.notes_next_id > 5, "the next new note would take id {}, which a kept note already has or could have", b.tools.notes_next_id);
    let _ = std::fs::remove_dir_all(&dir);
}

/// LOCKED, NOTHING IS READ OR WRITTEN; a file another seed sealed is set aside, never written over.
#[test]
fn locked_nothing_moves_and_a_file_that_does_not_open_is_kept_aside() {
    let dir = temp_dir("aside");
    let mut locked = GuiState::default();
    locked.profile.profile_public_key = "abc123".into();
    locked.tools.notes = vec![note(1, "typed while locked", "")];
    sync_at(&mut locked, &dir);
    assert_eq!(save_if_changed_at(&mut locked, &dir), Save::Nothing);
    assert!(!ready(&locked), "locked is never ready");
    assert!(!path_in(&dir, "abc123").exists(), "nothing written while locked");

    let mut a = unlocked(1, "abc123");
    sync_at(&mut a, &dir);
    a.tools.notes = vec![note(1, "Mine", "")];
    save_if_changed_at(&mut a, &dir);
    let mut other = unlocked(2, "abc123");
    sync_at(&mut other, &dir);
    let Some(Problem::KeptAside(aside)) = other.tools.notes_file.problem.clone() else { panic!("set aside: {:?}", other.tools.notes_file.problem) };
    assert!(aside.exists() && !path_in(&dir, "abc123").exists(), "renamed aside, never written over");
    assert!(other.tools.notes.is_empty(), "the notes start empty");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A restored recovery phrase is someone else: the notes are read again for the new identity, and
/// the note that was open is closed (its id may be one of theirs).
#[test]
fn another_identity_reads_its_own_file() {
    let dir = temp_dir("switch");
    let mut s = unlocked(3, "aaa");
    sync_at(&mut s, &dir);
    s.tools.notes = vec![note(1, "Ann's list", "")];
    s.tools.notes_selected = Some(1);
    save_if_changed_at(&mut s, &dir);
    s.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[4u8; 32]);
    s.profile.profile_public_key = "bbb".into();
    assert!(!ready(&s), "not ready until the new identity's file is read");
    sync_at(&mut s, &dir);
    assert!(ready(&s));
    assert!(s.tools.notes.is_empty(), "Bo starts with Bo's own notes, none of Ann's");
    assert_eq!(s.tools.notes_selected, None, "Ann's open note is closed");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A write that fails is tried once per change, not every frame, and the page is told why.
#[test]
fn a_failed_write_is_tried_once_per_change() {
    let dir = temp_dir("fail");
    // A file where the folder would be: the folder cannot be made, so every write fails.
    let blocked = dir.join("notes");
    std::fs::write(&blocked, b"not a folder").expect("a file in the way");
    let mut s = unlocked(5, "ccc");
    sync_at(&mut s, &blocked);
    assert!(ready(&s), "nothing there to read is an empty start");
    s.tools.notes = vec![note(1, "Kept nowhere", "")];
    assert_eq!(save_if_changed_at(&mut s, &blocked), Save::Failed);
    assert!(s.tools.notes_file.failed.is_some(), "the page is told why");
    assert_eq!(save_if_changed_at(&mut s, &blocked), Save::Nothing, "the same text is not tried again");
    s.tools.notes[0].content = "a change".into();
    assert_eq!(save_if_changed_at(&mut s, &blocked), Save::Failed, "a change is tried again");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The file's name is the one sealed_file gives for the tag "notes", so the website (when it keeps
/// its notes the same way) and the two apps agree on whose file is whose.
#[test]
fn the_file_is_named_by_a_hash_of_the_identity() {
    let p = path_in(Path::new("x"), "abc123");
    let name = p.file_name().unwrap().to_string_lossy().into_owned();
    assert!(name.ends_with(".notes") && name.len() == 24 + ".notes".len(), "24 hex and the ending: {name}");
    assert!(!name.contains("abc123"), "the key is not in the name");
    assert_eq!(p, sealed_file::path_in(Path::new("x"), "notes", "abc123", "notes"));
}

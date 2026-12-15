// Child of engine/synced_folders.rs (#[path]): reading a real folder and writing into one, in a
// scratch folder under the temp directory (never the person's own). Each test's comment names the
// mistake it catches.

use super::*;

fn scratch(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hum-synced-{tag}-{nanos}"));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A time well after every file in the folder was written, so none counts as busy.
fn later() -> u64 {
    now_ms() + 60_000
}

// Catches: a reading that hashed half-written files, carried temporary names, or judged a file over
// the limits as deleted.
#[test]
fn a_reading_lists_what_is_carried_and_leaves_the_rest_unjudged() {
    let root = scratch("read");
    std::fs::create_dir_all(root.join("sub")).unwrap();
    std::fs::write(root.join("MEMORY.md"), b"index").unwrap();
    std::fs::write(root.join("sub").join("a.md"), b"aaa").unwrap();
    std::fs::write(root.join("half.tmp"), b"x").unwrap();
    std::fs::write(root.join(".hum-sync-x"), b"x").unwrap();
    std::fs::write(root.join("big.bin"), vec![0u8; 50]).unwrap();
    let limits = Limits { file_max_bytes: 10, ..Limits::default() };
    let Read { listed, not_carried, unreadable } = read_folder(&root, limits, later()).unwrap();
    assert!(unreadable.is_empty());
    let paths: Vec<&str> = listed.iter().map(|l| l.path.as_str()).collect();
    assert_eq!(paths, vec!["MEMORY.md", "big.bin", "sub/a.md"]);
    assert_eq!(not_carried, vec!["big.bin".to_string()]);
    assert!(listed[1].content.is_none(), "a file over the limits is listed but not judged");
    assert_eq!(listed[0].content.as_ref().map(|(h, s)| (h.clone(), *s)), Some((sf::hash_of(b"index"), 5)));
    // Just written: not judged this time.
    let busy = read_folder(&root, limits, now_ms()).unwrap();
    assert!(busy.listed.iter().all(|l| l.content.is_none()));
    // Not there: an error, so nothing is judged deleted.
    assert!(read_folder(&root.join("missing"), limits, later()).is_err());
    let _ = std::fs::remove_dir_all(&root);
}

/// Every file under `dir`, its bytes.
fn files_under(dir: &Path) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            if e.path().is_dir() {
                stack.push(e.path());
            } else {
                out.push(std::fs::read(e.path()).unwrap());
            }
        }
    }
    out.sort();
    out
}

/// A folder on disk in a scratch place, its kept copies in another.
fn scratch_disk(tag: &str) -> (PathBuf, FolderDisk) {
    let root = scratch(tag);
    let kept = scratch(&format!("{tag}-kept"));
    let ignores_case = ignores_case_at(&root);
    (root.clone(), FolderDisk { root, kept, ignores_case })
}

// Catches: a write that replaced a file without keeping a copy (or kept two copies of one path in
// one millisecond over each other), or that followed a path out of the folder.
#[test]
fn writing_into_a_folder_keeps_what_it_replaces_and_stays_inside() {
    let (root, mut disk) = scratch_disk("write");
    disk.write("notes/a.md", b"one").unwrap();
    assert_eq!(std::fs::read(root.join("notes").join("a.md")).unwrap(), b"one");
    disk.write("notes/a.md", b"two").unwrap();
    assert_eq!(disk.read("notes/a.md").unwrap().as_deref(), Some(&b"two"[..]));
    assert_eq!(files_under(&disk.kept), vec![b"one".to_vec()], "the replaced version is kept");
    disk.remove("notes/a.md").unwrap();
    assert!(!root.join("notes").join("a.md").exists());
    assert_eq!(files_under(&disk.kept), vec![b"one".to_vec(), b"two".to_vec()], "the removed version is kept too");
    assert!(disk.write("../escape.md", b"x").is_err());
    assert!(!root.parent().unwrap().join("escape.md").exists());
    disk.remove("never-there.md").unwrap();
    // A name as long as a name may be is kept under its own name.
    let long = format!("{}.md", "n".repeat(sf::NAME_PART_MAX - 3));
    disk.write(&long, b"long one").unwrap();
    disk.write(&long, b"long two").unwrap();
    assert!(files_under(&disk.kept).contains(&b"long one".to_vec()));
    let _ = std::fs::remove_dir_all(&disk.kept);
    let _ = std::fs::remove_dir_all(&root);
}

// Catches: a write going ahead when its copy could not be kept (the old bytes were then gone for
// good), and a folder that is not there read as empty (its files then judged deleted).
#[test]
fn nothing_is_replaced_without_its_copy_and_a_missing_folder_is_no_answer() {
    let (root, mut disk) = scratch_disk("nokeep");
    disk.write("a.md", b"precious").unwrap();
    let _ = std::fs::remove_dir_all(&disk.kept);
    std::fs::write(&disk.kept, b"a file where the kept folder goes").unwrap();
    assert!(disk.write("a.md", b"other").is_err());
    assert!(disk.remove("a.md").is_err());
    assert_eq!(std::fs::read(root.join("a.md")).unwrap(), b"precious");
    let _ = std::fs::remove_file(&disk.kept);
    let gone = FolderDisk { root: root.join("not-there"), kept: disk.kept.clone(), ignores_case: false };
    assert!(gone.read("a.md").is_err(), "not None: that would read as deleted");
    let _ = std::fs::remove_dir_all(&root);
}

// Catches: a disk that ignores case reading, writing over or removing `notes.md` for `Notes.md`
// (a rename by letter case alone then deleted the file on both devices).
#[test]
fn a_path_names_only_the_file_whose_name_matches_it_exactly() {
    let (root, mut disk) = scratch_disk("case");
    disk.write("notes.md", b"lower").unwrap();
    assert_eq!(disk.read("Notes.md").unwrap(), None);
    if disk.ignores_case() {
        assert!(disk.write("Notes.md", b"upper").is_err(), "not written over notes.md");
        disk.remove("Notes.md").unwrap();
        assert_eq!(std::fs::read(root.join("notes.md")).unwrap(), b"lower", "not removed for Notes.md");
        assert!(disk.write("NOTES/x.md", b"x").is_ok(), "a new folder is fine");
        assert!(disk.write("notes/x.md", b"x").is_err(), "but not into it by another case");
    }
    assert_eq!(disk.read("notes.md").unwrap().as_deref(), Some(&b"lower"[..]));
    let _ = std::fs::remove_dir_all(&disk.kept);
    let _ = std::fs::remove_dir_all(&root);
}

// Catches: a folder path typed relative, or naming a file, accepted as the folder.
#[test]
fn a_typed_folder_must_be_absolute_and_a_folder() {
    let root = scratch("typed");
    std::fs::write(root.join("file.txt"), b"x").unwrap();
    assert_eq!(checked_root("relative/path"), Err("not_absolute".into()));
    assert_eq!(checked_root(&root.join("file.txt").to_string_lossy()), Err("not_folder".into()));
    let made = root.join("new").join("folder");
    assert_eq!(checked_root(&format!("\"{}\"", made.display())), Ok(made.to_string_lossy().into_owned()));
    assert!(made.is_dir(), "a folder that is not there yet is made");
    assert_eq!(checked_root("  "), Err(String::new()));
    let _ = std::fs::remove_dir_all(&root);
}

// Catches: a reading started before a change from my other device was written being taken in
// afterwards: it saw the old words and would have sent them back as an edit made here.
#[test]
fn a_reading_that_raced_a_change_from_another_device_is_thrown_away() {
    let mut gs = GuiState::default();
    let mut state = Synced::in_memory("me");
    let id = state.add("Notes", "/somewhere");
    gs.tools.synced_folders.state = Some(state);
    let listed = vec![Listed { path: "a.md".into(), content: Some((sf::hash_of(b"old"), 3)), at: 1 }];
    let result = || vec![(id.clone(), PathBuf::from("/somewhere"), Ok(Read { listed: listed.clone(), ..Read::default() }))];
    // Started at 0 arrivals; one arrived meanwhile: thrown away, and a new reading is due at once.
    let (tx, rx) = mpsc::channel();
    tx.send((0, result())).unwrap();
    gs.tools.synced_folders.scan = Some(rx);
    gs.tools.synced_folders.arrivals = 1;
    gs.tools.synced_folders.last_scan = Some(Instant::now());
    collect_scan(&mut gs);
    let f = gs.tools.synced_folders.state.as_ref().unwrap().folder(&id).unwrap();
    assert!(!f.scanned && f.files.is_empty(), "nothing taken from the stale reading");
    assert!(gs.tools.synced_folders.last_scan.is_none() && gs.tools.synced_folders.scan.is_none());
    // The same reading started after the arrival is taken in.
    let (tx, rx) = mpsc::channel();
    tx.send((1, result())).unwrap();
    gs.tools.synced_folders.scan = Some(rx);
    collect_scan(&mut gs);
    let f = gs.tools.synced_folders.state.as_ref().unwrap().folder(&id).unwrap();
    assert!(f.scanned && f.files.contains_key("a.md"));
    // A reading of the folder's old place, after it moved, is not its reading.
    let (tx, rx) = mpsc::channel();
    tx.send((1, vec![(id.clone(), PathBuf::from("/elsewhere"), Ok(Read::default()))])).unwrap();
    gs.tools.synced_folders.scan = Some(rx);
    collect_scan(&mut gs);
    let f = gs.tools.synced_folders.state.as_ref().unwrap().folder(&id).unwrap();
    assert!(!f.files["a.md"].deleted, "an empty reading of another place deletes nothing");
}

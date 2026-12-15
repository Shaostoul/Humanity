// Child of net/synced_folders.rs (#[path]): the rules of synced folders that need no socket and
// no real folder (docs/design/synced-folders.md). Two simulated devices trade notes through a
// list standing for the mailbox, each with a map standing for its folder, so the merge is proved
// end to end. Each test's comment names the mistake it catches.

use super::*;
use std::collections::BTreeMap;

/// A folder on a simulated disk: path to bytes. With `ignores_case` it keeps the disk's contract
/// the way the engine's folder does on Windows: a path names only a file whose name matches it
/// exactly, and nothing is written where a name differing only in case is. `broken` stands for a
/// folder that cannot be read (a drive not plugged in).
#[derive(Default, Clone)]
struct MemDisk {
    files: BTreeMap<String, Vec<u8>>,
    ignores_case: bool,
    broken: bool,
}

impl Disk for MemDisk {
    fn read(&self, path: &str) -> Result<Option<Vec<u8>>, String> {
        if self.broken {
            return Err("the folder is not there".into());
        }
        Ok(self.files.get(path).cloned())
    }
    fn write(&mut self, path: &str, bytes: &[u8]) -> Result<(), String> {
        if self.broken {
            return Err("the folder is not there".into());
        }
        if self.ignores_case && self.files.keys().any(|p| same_ignoring_case(p, path)) {
            return Err(format!("a file differing from {path} only in case is there"));
        }
        self.files.insert(path.to_string(), bytes.to_vec());
        Ok(())
    }
    fn remove(&mut self, path: &str) -> Result<(), String> {
        if self.broken {
            return Err("the folder is not there".into());
        }
        self.files.remove(path);
        Ok(())
    }
    fn ignores_case(&self) -> bool {
        self.ignores_case
    }
}

/// One simulated device: its state (one folder) and its disk.
struct Device {
    s: Synced,
    disk: MemDisk,
    folder: String,
}

impl Device {
    /// A device holding folder `id` placed, with these files on its disk, read once.
    fn new(id: &str, files: &[(&str, &str)], at: u64) -> Device {
        let mut s = Synced::in_memory("me");
        s.folders.push(Folder { id: id.to_string(), name: "Notes".into(), path: "/x".into(), ..Folder::default() });
        let mut d = Device { s, disk: MemDisk::default(), folder: id.to_string() };
        for (p, text) in files {
            d.disk.files.insert(p.to_string(), text.as_bytes().to_vec());
        }
        d.scan(at);
        d
    }

    fn f(&self) -> &Folder {
        self.s.folder(&self.folder).unwrap()
    }

    /// Read the disk as the engine's worker would, and take the reading in.
    fn scan(&mut self, at: u64) {
        let listed: Vec<Listed> = self
            .disk
            .files
            .iter()
            .filter(|(p, _)| path_ok(p))
            .map(|(p, b)| Listed { path: p.clone(), content: Some((hash_of(b), b.len() as u64)), at })
            .collect();
        let dev = self.s.dev.clone();
        let folder = self.s.folder_mut(&self.folder.clone()).unwrap();
        take_scan(folder, &listed, &[], at, &dev);
    }

    fn edit(&mut self, path: &str, text: &str, at: u64) {
        self.disk.files.insert(path.into(), text.as_bytes().to_vec());
        self.scan(at);
    }

    fn delete(&mut self, path: &str, at: u64) {
        self.disk.files.remove(path);
        self.scan(at);
    }

    /// The notes for everything waiting to go (the outbox emptied, as sending does).
    fn outgoing(&mut self) -> Vec<String> {
        let id = self.folder.clone();
        let folder = self.s.folder(&id).unwrap().clone();
        let mut parts = Vec::new();
        for p in &folder.outbox {
            parts.extend(current_parts(&folder, p, &self.disk).ok().flatten().unwrap_or_default());
        }
        self.s.folder_mut(&id).unwrap().outbox.clear();
        version_notes(&id, &folder.name, parts)
    }

    fn manifest(&self) -> Vec<String> {
        let f = self.f();
        manifest_notes(&f.id, &f.name, &self.s.dev, &haves_of(f))
    }

    /// Take in notes; what each did.
    fn arrivals(&mut self, notes: &[String], now: u64) -> Vec<Arrival> {
        let mut out = Vec::new();
        for n in notes {
            let note = parse_note(n).expect("a note reads");
            let mut disk = std::mem::take(&mut self.disk);
            out.push(take_note(&mut self.s, note, &mut disk, now));
            self.disk = disk;
        }
        out
    }

    /// Take in notes; returns whether any asked for this device's manifest back.
    fn receive(&mut self, notes: &[String], now: u64) -> bool {
        self.arrivals(notes, now).iter().any(|a| a.send_manifest || a.ask_now)
    }

    fn text(&self, path: &str) -> Option<String> {
        self.disk.files.get(path).map(|b| String::from_utf8_lossy(b).into_owned())
    }

    fn copies(&self) -> Vec<String> {
        self.disk.files.keys().filter(|p| p.contains(".conflict-")).cloned().collect()
    }
}

/// One exchange: each sends what waits and (when asked) its manifest, and takes in the other's.
/// Returns (a's manifest wanted, b's manifest wanted, anything sent).
fn exchange(a: &mut Device, b: &mut Device, a_manifest: bool, b_manifest: bool, now: u64) -> (bool, bool, bool) {
    let mut from_a = a.outgoing();
    if a_manifest {
        from_a.extend(a.manifest());
    }
    let mut from_b = b.outgoing();
    if b_manifest {
        from_b.extend(b.manifest());
    }
    let sent = !(from_a.is_empty() && from_b.is_empty());
    let b_back = b.receive(&from_a, now);
    let a_back = a.receive(&from_b, now);
    (a_back, b_back, sent)
}

/// Run the catching-up exchange between two devices until neither has anything to send. Returns
/// the rounds it took.
fn settle(a: &mut Device, b: &mut Device, now: u64) -> usize {
    let (mut am, mut bm) = (true, true);
    for round in 1..=10 {
        let (a_back, b_back, sent) = exchange(a, b, am, bm, now);
        if !sent {
            return round;
        }
        (am, bm) = (a_back, b_back);
    }
    panic!("the two devices did not settle in 10 rounds");
}

fn same_folders(a: &Device, b: &Device) {
    assert_eq!(a.disk.files, b.disk.files, "both disks hold the same files");
    let cur = |d: &Device| d.f().files.iter().map(|(p, v)| (p.clone(), v.vid.clone())).collect::<BTreeMap<_, _>>();
    assert_eq!(cur(a), cur(b), "both devices end on the same version of every file");
}

fn vv(pairs: &[(&str, u64)]) -> Vv {
    pairs.iter().map(|(k, n)| (format!("{k:0>16}"), *n)).collect()
}

const ID: &str = "0123456789abcdef0123456789abcdef";

// Catches: letting `..` through (the parent check removed): the test failed on "../x".
#[test]
fn paths_that_could_reach_outside_or_cannot_exist_are_refused() {
    for good in ["MEMORY.md", "notes/a b.md", ".bashrc", "deep/er/file.txt", "naïve.md"] {
        assert!(path_ok(good), "{good} is a path a folder may hold");
    }
    for bad in ["", "../x", "a/../b", "/abs", "a//b", "C:/x", "a\\b", "con.txt", "COM1", "lpt9.md", "x.", "x ", "a\u{7}b", "q?.md", "x.tmp", "x~", ".hum-sync-1", "a/.hum-sync-kept/b.md", "NUL .txt"] {
        assert!(!path_ok(bad), "{bad:?} is refused");
    }
    assert!(!path_ok(&"a".repeat(NAME_PART_MAX + 1)));
    assert!(!path_ok(&format!("{}/x", "a/".repeat(PATH_MAX / 2))));
    assert!(path_ok(&format!("{}x", "a/".repeat(DEPTH_MAX - 1))));
    assert!(!path_ok(&format!("{}x", "a/".repeat(DEPTH_MAX))), "deeper than a reading goes");
    assert_eq!(file_under(Path::new("root"), "a/b.md"), Path::new("root").join("a").join("b.md"));
}

// Catches: naming the copy from the winner's id (the two devices then named it differently), and a
// long name made too long by the tag (the copy then could not be held, and was lost).
#[test]
fn a_conflict_copy_is_named_from_the_version_it_keeps_and_always_fits() {
    let vid = "1a2b3c4d5e6f7a8b";
    assert_eq!(conflict_path("notes/MEMORY.md", vid), "notes/MEMORY.conflict-1a2b3c4d.md");
    assert_eq!(conflict_path("Makefile", vid), "Makefile.conflict-1a2b3c4d");
    assert_eq!(conflict_path(".bashrc", vid), ".bashrc.conflict-1a2b3c4d");
    assert!(path_ok(&conflict_path("a/b.tar.gz", vid)));
    for len in [230, 237, 250, 255] {
        let name = format!("{}.md", "é".repeat((len - 3) / 2));
        let copy = conflict_path(&format!("dir/{name}"), vid);
        assert!(path_ok(&copy), "the copy of a {}-byte name fits: {} bytes", name.len(), copy.len());
        assert!(copy.ends_with(".conflict-1a2b3c4d.md"));
    }
}

// Catches: leaving `at` or the vector out of the id: a file deleted and made again with the same
// bytes kept its old id, and the other device ignored it as already held.
#[test]
fn a_version_id_names_the_path_bytes_time_deletion_and_vector() {
    let h = hash_of(b"x");
    let v = Version::new("a.md", Some((&h, 1)), 10, vv(&[("a", 1)]));
    assert!(v.valid());
    assert_ne!(v.vid, Version::new("a.md", Some((&h, 1)), 11, vv(&[("a", 1)])).vid);
    assert_ne!(v.vid, Version::new("b.md", Some((&h, 1)), 10, vv(&[("a", 1)])).vid);
    assert_ne!(v.vid, Version::new("a.md", Some((&h, 1)), 10, vv(&[("a", 2)])).vid);
    let gone = Version::new("a.md", None, 10, Vv::new());
    assert!(gone.valid() && gone.deleted && gone.hash.is_empty());
    let mut forged = v.clone();
    forged.hash = hash_of(b"y");
    assert!(!forged.valid(), "an id that does not match its fields does not read");
    let mut forged = v.clone();
    forged.vv.insert("b".repeat(16), 9);
    assert!(!forged.valid(), "nor one whose vector was changed");
}

// Catches: `at` not bumped past the version it follows (a clock set back made the new edit rank
// older), or the device's counter not raised (the new edit read as the same age as the old).
#[test]
fn a_change_made_here_follows_what_is_held() {
    let dev = "d".repeat(32);
    let v1 = Version::new("a.md", Some((&hash_of(b"1"), 1)), 100, vv(&[("a", 5)]));
    assert_eq!(local_change(Some(&v1), "a.md", Some((&hash_of(b"1"), 1)), 200, &dev), None, "unchanged bytes are no change");
    let v2 = local_change(Some(&v1), "a.md", Some((&hash_of(b"2"), 1)), 50, &dev).unwrap();
    assert!(v2.at > v1.at, "a clock set back still makes it the later one");
    assert!(covers(&v2.vv, &v1.vv) && !covers(&v1.vv, &v2.vv), "its vector is newer than the one it follows");
    assert!(v2.vv[&vv_key(&dev)] >= v2.at, "the counter is at least the time, so a state put back from a copy still counts up");
    assert_eq!(decide(Some(&v1), &v2), Take::Replace);
    assert_eq!(decide(Some(&v2), &v1), Take::Nothing, "the older version arriving late changes nothing");
    let gone = local_change(Some(&v1), "a.md", None, 300, &dev).unwrap();
    assert!(gone.deleted);
    assert_eq!(local_change(None, "a.md", None, 300, &dev), None);
}

// Catches: a wrong comparison of vectors (two made apart taken as one newer, so one edit was simply
// overwritten), and a cap that dropped a large counter (a newer version then read as older). Seen red
// 2026-12-10 twice: the copy's side flag flipped, and the copy named by version id.
#[test]
fn version_vectors_tell_newer_older_and_made_apart() {
    let h = |s: &[u8]| hash_of(s);
    let base = Version::new("a.md", Some((&h(b"0"), 1)), 1, vv(&[("a", 1)]));
    let on_a = Version::new("a.md", Some((&h(b"a"), 1)), 2, vv(&[("a", 2)]));
    let on_b = Version::new("a.md", Some((&h(b"b"), 1)), 3, vv(&[("a", 1), ("b", 1)]));
    assert_eq!(decide(Some(&base), &on_a), Take::Replace);
    assert_eq!(decide(Some(&on_a), &base), Take::Nothing);
    match decide(Some(&on_a), &on_b) {
        Take::Settle { settled, write, copy } => {
            assert!(write, "the later edit wins the name");
            assert_eq!(copy, Some((conflict_path("a.md", &on_a.hash), true)), "what was held is kept beside it");
            assert!(covers(&settled.vv, &on_a.vv) && covers(&settled.vv, &on_b.vv));
            assert_eq!(settled.hash, on_b.hash);
            // The other device settles it the same way, into the same version.
            let Take::Settle { settled: there, write: there_write, copy: there_copy } = decide(Some(&on_b), &on_a) else { panic!() };
            assert_eq!((there.vid, there_write, there_copy), (settled.vid.clone(), false, Some((conflict_path("a.md", &on_a.hash), false))));
            assert_eq!(decide(Some(&settled), &on_a), Take::Nothing);
            assert_eq!(decide(Some(&settled), &on_b), Take::Nothing);
        }
        other => panic!("made apart, settled: {other:?}"),
    }
    let mut big: Vv = (0..VV_MAX as u64 + 3).map(|i| (format!("{i:016x}"), 100 + i)).collect();
    big.insert("f".repeat(16), 1);
    let capped = cap(big);
    assert_eq!(capped.len(), VV_MAX);
    assert!(!capped.contains_key(&"f".repeat(16)) && capped.contains_key(&format!("{:016x}", VV_MAX as u64 + 2)), "the smallest counters go");
}

// Catches: the order of notes deciding: an older version arriving after a newer one was taken as a
// conflict, or written over it.
#[test]
fn order_of_arrival_does_not_matter() {
    let mut a = Device::new(ID, &[("a.md", "one")], 10);
    let mut b = Device::new(ID, &[], 10);
    settle(&mut a, &mut b, 20);
    a.edit("a.md", "two", 30);
    let v2 = a.outgoing();
    a.edit("a.md", "three", 40);
    let v3 = a.outgoing();
    b.receive(&v3, 50);
    b.receive(&v2, 50);
    assert_eq!(b.text("a.md").as_deref(), Some("three"));
    assert_eq!(b.f().status.conflicts, 0, "an older version arriving late is no conflict");
    same_folders(&a, &b);
}

// Catches: a device that never held a file taking its deletion and then its creation as two
// versions made apart (the creation was written back, and the two devices then sent the file to
// each other at every exchange, forever). Seen with the window of earlier ids this replaced.
#[test]
fn a_deletion_arriving_before_the_creation_settles() {
    let mut a = Device::new(ID, &[], 10);
    let mut b = Device::new(ID, &[], 10);
    a.edit("new.md", "brief", 20);
    let made = a.outgoing();
    a.delete("new.md", 30);
    let gone = a.outgoing();
    b.receive(&gone, 40);
    b.receive(&made, 40);
    assert_eq!(b.text("new.md"), None);
    assert_eq!(b.f().status.conflicts, 0);
    assert!(settle(&mut a, &mut b, 50) <= 2, "nothing left to send but the manifests");
    same_folders(&a, &b);
}

// Catches: a bounded window of earlier ids: seventeen changes made while the other device was
// away (or their notes arriving backwards) made the untouched old version a conflict copy, and the
// copy's stale words were merged back in.
#[test]
fn many_changes_made_while_the_other_was_away_are_no_conflict() {
    let mut a = Device::new(ID, &[("MEMORY.md", "v0")], 10);
    let mut b = Device::new(ID, &[], 10);
    settle(&mut a, &mut b, 20);
    let mut notes = Vec::new();
    for i in 1..=40u64 {
        a.edit("MEMORY.md", &format!("v{i}"), 100 + i);
        notes.push(a.outgoing());
    }
    notes.reverse();
    for n in &notes {
        b.receive(n, 200);
    }
    assert_eq!(b.text("MEMORY.md").as_deref(), Some("v40"));
    assert!(b.copies().is_empty(), "no conflict copy: {:?}", b.copies());
    // The same with only the last note (the earlier ones expired from the mailbox).
    let mut c = Device::new(ID, &[], 10);
    let mut a2 = Device::new(ID, &[("MEMORY.md", "v0")], 10);
    settle(&mut a2, &mut c, 20);
    for i in 1..=40u64 {
        a2.edit("MEMORY.md", &format!("v{i}"), 100 + i);
    }
    settle(&mut a2, &mut c, 200);
    assert_eq!(c.text("MEMORY.md").as_deref(), Some("v40"));
    assert!(c.copies().is_empty());
}

// Catches: writing whichever version arrived: device B kept its own edit and A kept B's, so
// the two disagreed.
#[test]
fn two_edits_made_apart_keep_both_and_agree_on_which_keeps_the_name() {
    let mut a = Device::new(ID, &[("MEMORY.md", "base")], 10);
    let mut b = Device::new(ID, &[], 10);
    settle(&mut a, &mut b, 20);
    a.edit("MEMORY.md", "base + line from the PC", 100);
    b.edit("MEMORY.md", "base + line from the laptop", 200);
    settle(&mut a, &mut b, 300);
    same_folders(&a, &b);
    assert_eq!(a.text("MEMORY.md").as_deref(), Some("base + line from the laptop"), "the later edit keeps the name");
    let copies = a.copies();
    assert_eq!(copies.len(), 1, "one conflict copy, the same on both");
    assert_eq!(a.text(&copies[0]).as_deref(), Some("base + line from the PC"), "the other edit is kept, not lost");
}

// Seen red 2026-12-10 with exactly this break. Catches: the times alone deciding: a deletion made
// later removed an edit for good.
#[test]
fn an_edit_beats_a_deletion_made_apart() {
    let mut a = Device::new(ID, &[("a.md", "one")], 10);
    let mut b = Device::new(ID, &[], 10);
    settle(&mut a, &mut b, 20);
    a.edit("a.md", "edited", 100);
    b.delete("a.md", 200);
    settle(&mut a, &mut b, 300);
    same_folders(&a, &b);
    assert_eq!(b.text("a.md").as_deref(), Some("edited"));
}

// Seen red 2026-12-10 with exactly this break (as Merge never adopting). Catches: two devices
// holding the same bytes each keeping their own version, so every manifest exchange sent the file
// again.
#[test]
fn the_same_file_on_both_devices_settles_without_sending_it_forever() {
    let mut a = Device::new(ID, &[("a.md", "same"), ("b.md", "only on a")], 10);
    let mut b = Device::new(ID, &[("a.md", "same"), ("c.md", "only on b")], 20);
    settle(&mut a, &mut b, 30);
    same_folders(&a, &b);
    assert_eq!(a.disk.files.len(), 3, "each side's own file reached the other, no copy made");
    assert!(a.copies().is_empty());
    // Settled: another exchange sends nothing but the two manifests.
    assert_eq!(settle(&mut a, &mut b, 40), 2);
}

// Catches: an old note arriving again after a deletion bringing the file back.
#[test]
fn deletions_reach_the_other_device_and_are_not_undone_by_an_old_note() {
    let mut a = Device::new(ID, &[("a.md", "one"), ("b.md", "two")], 10);
    let mut b = Device::new(ID, &[], 10);
    settle(&mut a, &mut b, 20);
    a.edit("a.md", "one, edited", 25);
    let old = a.outgoing();
    a.delete("a.md", 30);
    settle(&mut a, &mut b, 40);
    assert_eq!(b.text("a.md"), None);
    b.receive(&old, 50);
    assert_eq!(b.text("a.md"), None, "an old note arriving again does not bring it back");
    same_folders(&a, &b);
}

// Catches: the parts joined without the hash check: a damaged part was written to the file.
#[test]
fn a_big_file_travels_in_parts_that_join_in_any_order() {
    let big: String = (0..(PART_BYTES * 3 / 10)).map(|i| format!("{:09}\n", i)).collect();
    assert!(big.len() > PART_BYTES * 2);
    let mut a = Device::new(ID, &[("big.txt", &big)], 10);
    let mut b = Device::new(ID, &[], 10);
    a.receive(&b.manifest(), 15);
    let mut notes = a.outgoing();
    assert!(notes.len() >= 3, "{} notes", notes.len());
    assert!(notes.iter().all(|n| escaped_len(n) <= NOTE_TEXT_MAX), "every note fits the largest padding bucket");
    notes.reverse();
    b.receive(&notes, 20);
    assert_eq!(b.text("big.txt").as_deref(), Some(big.as_str()));
    // A damaged part: the set is dropped, nothing written.
    let mut c = Device::new(ID, &[], 10);
    let mut bad = parse_note(&notes[0]).unwrap();
    bad.files[0].data = B64.encode(b"not the bytes");
    let bad_text = format!("{CTL_FILES}{}", serde_json::to_string(&bad).unwrap());
    let mut rest = notes[1..].to_vec();
    rest.push(bad_text);
    c.receive(&rest, 20);
    assert_eq!(c.text("big.txt"), None);
}

// Catches: a note measured before the inner payload escapes it: a manifest is mostly quotes, and
// 1,500 files made one past the largest padding bucket (its size then told it apart).
#[test]
fn every_note_fits_once_escaped_even_at_the_limits() {
    let long = |i: usize| format!("{}/{i:05}-{}.md", "folder".repeat(30), "n".repeat(150));
    let haves: Vec<Have> = (0..2_000).map(|i| Have { p: long(i), v: "0123456789abcdef".into() }).collect();
    let name: String = "名".repeat(FOLDER_NAME_MAX);
    for n in manifest_notes(ID, &name, &"d".repeat(32), &haves) {
        assert!(escaped_len(&n) <= NOTE_TEXT_MAX, "a manifest note of {} escaped bytes", escaped_len(&n));
    }
    // The largest version note: a whole part, the longest path, the fullest vector.
    let p = "p".repeat(NAME_PART_MAX);
    let path = format!("{p}/{p}/{p}/{}.md", "q".repeat(NAME_PART_MAX - 3));
    assert!(path_ok(&path));
    let full: Vv = (0..VV_MAX as u64).map(|i| (format!("{i:016x}"), u64::MAX - i)).collect();
    let bytes = vec![0xffu8; PART_BYTES];
    let v = Version::new(&path, Some((&hash_of(&bytes), bytes.len() as u64)), u64::MAX, full);
    let notes = version_notes(ID, &name, parts_of(&v, &bytes));
    assert_eq!(notes.len(), 1);
    assert!(escaped_len(&notes[0]) <= NOTE_TEXT_MAX, "a version note of {} escaped bytes", escaped_len(&notes[0]));
    assert_eq!(escaped_len("a\"b\\c\n"), 13, "a quote and a backslash take two, a control character six");
}

// Catches: each manifest part covering only its own lines: a device read a file missing from
// one part as "it holds none" and sent it needlessly.
#[test]
fn a_long_manifest_is_split_into_parts_each_read_on_its_own() {
    let haves: Vec<Have> = (0..3_000).map(|i| Have { p: format!("dir/{i:05}-{}.md", "n".repeat(20)), v: "0123456789abcdef".into() }).collect();
    let notes = manifest_notes(ID, "Notes", &"d".repeat(32), &haves);
    assert!(notes.len() > 1);
    let mut back = 0;
    let mut covered = 0;
    for n in &notes {
        let note = parse_note(n).unwrap();
        let have = note.have.as_ref().unwrap();
        covered += have.len();
        for h in have {
            assert!(in_bounds(&h.p, note.from.as_deref(), note.to.as_deref()));
        }
        // Every path lies in exactly one part's bounds.
        back += haves.iter().filter(|h| in_bounds(&h.p, note.from.as_deref(), note.to.as_deref())).count();
    }
    assert_eq!((covered, back), (haves.len(), haves.len()));
    let empty = manifest_notes(ID, "Notes", "", &[]);
    assert_eq!(empty.len(), 1, "no files still says so");
}

// Catches: no device id: a device answered its own manifest coming back.
#[test]
fn a_devices_own_manifest_coming_back_is_ignored() {
    let mut a = Device::new(ID, &[("a.md", "x")], 10);
    let mine = a.manifest();
    assert!(!a.receive(&mine, 20));
    assert!(a.f().outbox.is_empty());
}

// Catches: notes taken in before the first reading: an offered folder placed over a folder
// that already held the files had them written over.
#[test]
fn a_folder_first_heard_of_is_offered_and_waits_until_placed_and_read() {
    let mut a = Device::new(ID, &[("a.md", "from a")], 10);
    let mut s = Synced::in_memory("me");
    let mut disk = MemDisk::default();
    disk.files.insert("a.md".into(), b"already here".to_vec());
    let arrival = take_note(&mut s, parse_note(&a.manifest()[0]).unwrap(), &mut disk, 20);
    assert!(arrival.offered);
    let f = s.folder(ID).unwrap();
    assert!(f.offered() && f.name == "Notes");
    // Not placed: notes are ignored.
    assert_eq!(take_note(&mut s, parse_note(&a.manifest()[0]).unwrap(), &mut disk, 21), Arrival::default());
    // Placed, not read yet: still ignored.
    assert!(s.place(ID, "/y"));
    assert_eq!(take_note(&mut s, parse_note(&a.manifest()[0]).unwrap(), &mut disk, 22), Arrival::default());
    let mut b = Device { s, disk, folder: ID.into() };
    b.scan(30);
    settle(&mut a, &mut b, 40);
    same_folders(&a, &b);
    assert!(!b.copies().is_empty(), "neither version is lost: the one that did not keep the name is a copy");
    // Declined: its notes are ignored from then on, the files stay.
    assert!(b.s.decline(ID));
    let before = b.disk.files.clone();
    a.edit("a.md", "newer", 50);
    let notes = a.outgoing();
    b.receive(&notes, 60);
    assert_eq!(b.disk.files, before);
    assert!(b.s.folder(ID).unwrap().declined);
}

// Catches: no case check: on a disk that ignores case, "Notes.md" from the laptop was written over
// "notes.md". A file that cannot be held there is not taken in, so it is never sent back as gone.
#[test]
fn a_name_differing_only_in_case_is_not_written_where_case_is_ignored() {
    let mut a = Device::new(ID, &[("notes.md", "lower")], 10);
    let mut b = Device::new(ID, &[], 10);
    b.disk.ignores_case = true;
    settle(&mut a, &mut b, 20);
    a.edit("NOTES.md", "upper", 30);
    for _ in 0..3 {
        exchange(&mut a, &mut b, true, true, 40);
    }
    assert_eq!(b.text("notes.md").as_deref(), Some("lower"));
    assert_eq!(b.f().status.clashes, vec!["NOTES.md".to_string()]);
    assert_eq!(a.text("NOTES.md").as_deref(), Some("upper"), "the file that could not be held there is not deleted where it can");
    assert!(!a.f().files["NOTES.md"].deleted);
}

// Catches: a file renamed only in letter case deleted on both devices (the disk that ignores case
// read the old file's bytes for the new name, then removed the one real file, and sent that back).
#[test]
fn a_file_renamed_only_in_letter_case_survives_on_both_devices() {
    let mut a = Device::new(ID, &[("notes.md", "keep me")], 10);
    let mut b = Device::new(ID, &[], 10);
    b.disk.ignores_case = true;
    settle(&mut a, &mut b, 20);
    a.disk.files.remove("notes.md");
    a.edit("Notes.md", "keep me", 30);
    let notes = a.outgoing();
    assert!(b.arrivals(&notes, 35).iter().any(|r| r.ask_now), "the removal that cleared the clash asks again at once");
    assert_eq!(b.text("notes.md"), None);
    settle(&mut a, &mut b, 40);
    assert_eq!(a.text("Notes.md").as_deref(), Some("keep me"));
    assert_eq!(b.text("Notes.md").as_deref(), Some("keep me"));
    same_folders(&a, &b);
}

// Catches: a conflict copy that could not be named (the path was already as long as a path may be)
// skipped while the version that won was written anyway: the other edit was lost, conflicts = 0.
#[test]
fn a_conflict_whose_copy_cannot_be_made_replaces_nothing() {
    let dir = format!("{}/{}/{}/{}/dddddd", "d".repeat(250), "d".repeat(250), "d".repeat(250), "d".repeat(250));
    let path = format!("{dir}/a.md");
    assert!(path_ok(&path) && !path_ok(&conflict_path(&path, &"1".repeat(16))));
    let mut a = Device::new(ID, &[(&path, "base")], 10);
    let mut b = Device::new(ID, &[], 10);
    settle(&mut a, &mut b, 20);
    a.edit(&path, "from a", 100);
    b.edit(&path, "from b", 200);
    for _ in 0..3 {
        exchange(&mut a, &mut b, true, true, 300);
    }
    assert_eq!(a.text(&path).as_deref(), Some("from a"), "nothing replaced where the copy could not be made");
    assert_eq!(b.text(&path).as_deref(), Some("from b"));
    assert_eq!(a.f().status.not_taken, vec![path.clone()]);
}

// Catches: a folder that could not be read taken as empty when a note arrived: its file was judged
// deleted here and that deletion sent to my other devices.
#[test]
fn a_folder_that_cannot_be_read_takes_nothing_in() {
    let mut a = Device::new(ID, &[("a.md", "one")], 10);
    let mut b = Device::new(ID, &[], 10);
    settle(&mut a, &mut b, 20);
    b.disk.broken = true;
    a.edit("a.md", "two", 30);
    let notes = a.outgoing();
    b.receive(&notes, 40);
    assert!(!b.f().files["a.md"].deleted, "no deletion made up");
    assert!(b.f().outbox.is_empty(), "nothing sent back");
    b.disk.broken = false;
    settle(&mut a, &mut b, 50);
    assert_eq!(b.text("a.md").as_deref(), Some("two"), "the manifest exchange brings it once the folder is back");
}

// Catches: parse_note keeping every part: a "../" path reached take_in.
#[test]
fn a_note_is_checked_before_anything_in_it_is_used() {
    assert!(parse_note("hello").is_none());
    assert!(parse_note(&format!("{CTL_FILES}{{\"folder\":\"nope\"}}")).is_none());
    let v = Version { path: "../x".into(), ..Version::new("x", Some((&hash_of(b"a"), 1)), 1, Vv::new()) };
    let note = Note { folder: ID.into(), files: vec![Part { version: v, part: 0, parts: 1, data: B64.encode(b"a") }], ..Note::default() };
    let parsed = parse_note(&format!("{CTL_FILES}{}", serde_json::to_string(&note).unwrap())).unwrap();
    assert!(parsed.files.is_empty());
    assert!(is_note(&format!("{CTL_FILES}junk")));
}

// Catches: the wrong key opening silently to an empty list that was then saved over the file.
#[test]
fn the_state_file_round_trips_and_one_that_does_not_open_is_kept_aside() {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let path = std::env::temp_dir().join(format!("hum-synced-test-{nanos}.state"));
    let mut s = Synced::load_at(&crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]).unwrap(), "me", Some(path.clone()));
    let id = s.add("Claude memory", "/home/me/.claude/projects/-home-me-Humanity/memory");
    s.folder_mut(&id).unwrap().files.insert("a.md".into(), Version::new("a.md", Some((&hash_of(b"x"), 1)), 5, vv(&[("a", 5)])));
    s.save();
    let again = Synced::load_at(&crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]).unwrap(), "me", Some(path.clone()));
    assert_eq!(again.folders, s.folders);
    assert_eq!(again.dev, s.dev, "the device keeps its id");
    let other = Synced::load_at(&crate::net::keys::IdentityKeys::from_seed(&[8u8; 32]).unwrap(), "me", Some(path.clone()));
    assert!(matches!(other.problem(), Some(Problem::KeptAside(_))));
    assert!(other.folders.is_empty());
    if let Some(Problem::KeptAside(aside)) = other.problem() {
        assert!(aside.exists() && !path.exists(), "renamed aside, never written over");
        let _ = std::fs::remove_file(aside);
    }
}

// Catches: the state file's name moving (2026-12-10, the move onto humanity_core::sealed_file), so
// a device's synced folders would be lost from where every earlier version put them. The name was
// worked out by web/shared/blake3.js from `synced-folders\n<identity>`, not by this crate, so any
// change to the tag, the hash or the length shows here.
#[test]
fn the_state_file_keeps_its_name() {
    let path = path_in(std::path::Path::new("synced"), &"ab".repeat(32));
    assert_eq!(path.file_name().and_then(|n| n.to_str()), Some("728a9d87a60cb661935aa375.state"));
}

// Catches: the limits read unclamped: scan_seconds = 0 made the worker spin.
#[test]
fn the_limits_file_is_read_and_held_in_range() {
    assert_eq!(Limits::parse(""), Limits::default());
    assert_eq!(Limits::parse("not toml at all ["), Limits::default());
    let l = Limits::parse("scan_seconds = 0\nfile_max_bytes = 999999999999\nfolder_max_files = 10");
    assert_eq!((l.scan_seconds, l.file_max_bytes, l.folder_max_files), (1, 8 << 20, 10));
    let shipped = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/synced_folders.toml")).unwrap();
    assert_eq!(Limits::parse(&shipped), Limits::default(), "the shipped file says the defaults");
}

// Catches: a scan that found nothing treated as every file deleted while the folder could not
// be read: the engine never calls take_scan then (error set), and a file not judged (None) is kept.
#[test]
fn a_file_not_judged_this_reading_is_not_a_deletion() {
    let mut a = Device::new(ID, &[("a.md", "x"), ("big.bin", "pretend big")], 10);
    let listed = vec![
        Listed { path: "a.md".into(), content: Some((hash_of(b"x"), 1)), at: 20 },
        Listed { path: "big.bin".into(), content: None, at: 20 },
    ];
    let dev = a.s.dev.clone();
    let f = a.s.folder_mut(ID).unwrap();
    assert!(!take_scan(f, &listed, &[], 20, &dev));
    assert!(!a.f().files["big.bin"].deleted);
}

// Catches: a folder inside that could not be listed (at a drive's root, the system's own) read as
// empty: its files were judged deleted and the deletions sent. Seen in a review's run, 2026-12-10,
// as the whole folder's reading failing for good instead.
#[test]
fn files_in_a_folder_that_could_not_be_read_are_left_as_they_are() {
    let mut a = Device::new(ID, &[("a.md", "x"), ("sys/inside.md", "y"), ("system.md", "z")], 10);
    let listed = vec![Listed { path: "a.md".into(), content: Some((hash_of(b"x"), 1)), at: 20 }];
    let dev = a.s.dev.clone();
    let f = a.s.folder_mut(ID).unwrap();
    take_scan(f, &listed, &["sys".to_string()], 20, &dev);
    let f = a.f();
    assert!(!f.files["sys/inside.md"].deleted, "inside the folder that could not be read: left as it is");
    assert!(f.files["system.md"].deleted, "a name that only starts the same is judged as usual");
}

// Catches: three devices settling the same conflicts into differently named copies of the same
// bytes (the copy was named after the version carrying the bytes, which differs once one device has
// settled). Seen in a review's three-device run, 2026-12-10: two copies, both holding "B"; seen red
// here the same day with exactly that break.
#[test]
fn three_devices_settle_to_one_copy_of_each_edit_that_lost() {
    let mut d = [Device::new(ID, &[("M.md", "base")], 10), Device::new(ID, &[], 10), Device::new(ID, &[], 10)];
    for _ in 0..3 {
        three_way(&mut d, 20);
    }
    d[0].edit("M.md", "A", 100);
    d[1].edit("M.md", "B", 200);
    d[2].edit("M.md", "C", 300);
    for _ in 0..6 {
        three_way(&mut d, 400);
    }
    for i in 1..3 {
        assert_eq!(d[0].disk.files, d[i].disk.files, "device {i} holds what device 0 holds");
    }
    assert_eq!(d[0].text("M.md").as_deref(), Some("C"), "the latest edit keeps the name");
    let mut kept: Vec<String> = d[0].copies().iter().map(|p| d[0].text(p).unwrap()).collect();
    kept.sort();
    assert_eq!(kept, vec!["A".to_string(), "B".to_string()], "each edit that lost is kept once");
}

/// One exchange among three devices: each sends what waits and its manifest, and each takes in the
/// other two's in its own order (device i hears i+1 first, then i+2).
fn three_way(d: &mut [Device; 3], now: u64) {
    let sent: Vec<Vec<String>> = d.iter_mut().map(|dev| {
        let mut n = dev.outgoing();
        n.extend(dev.manifest());
        n
    }).collect();
    for i in 0..3 {
        for k in 1..3 {
            d[i].receive(&sent[(i + k) % 3], now);
        }
    }
}

// Catches: a state file copied to another computer keeping its device id: the two then counted under
// one id, and one computer's edit was taken for an older version of the other's and written over.
// Seen red 2026-12-10 with the place check removed.
#[test]
fn a_state_file_copied_to_another_place_takes_a_new_device_id() {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let here = std::env::temp_dir().join(format!("hum-synced-copy-{nanos}.state"));
    let there = std::env::temp_dir().join(format!("hum-synced-copy-{nanos}-elsewhere.state"));
    let mut s = Synced::load_at(&crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]).unwrap(), "me", Some(here.clone()));
    s.add("Notes", "/x");
    s.save();
    std::fs::copy(&here, &there).unwrap();
    let again = Synced::load_at(&crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]).unwrap(), "me", Some(here.clone()));
    let copied = Synced::load_at(&crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]).unwrap(), "me", Some(there.clone()));
    assert_eq!(again.dev, s.dev, "the same file at the same place keeps its id");
    assert_ne!(copied.dev, s.dev, "a copy elsewhere is another device");
    assert_eq!(copied.folders, s.folders, "and keeps the folders");
    let _ = std::fs::remove_file(&here);
    let _ = std::fs::remove_file(&there);
}

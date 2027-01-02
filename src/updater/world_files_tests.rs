//! The game's world arriving after a small first download (world_files.rs): out of a small package made here,
//! from the loopback server that answers ranges the way GitHub's release host does.

use std::cell::Cell;
use std::io::Write;
use std::path::PathBuf;

use super::*;
use crate::updater::test_server::{sample, serve, sha256_hex, Mode, Server};

/// A package like the release's whole one: each (path, bytes, deflated), in this order, under `HumanityOS/`.
fn package(files: &[(&str, &[u8], bool)]) -> Vec<u8> {
    let (mut out, mut list) = (Vec::new(), Vec::new());
    for (path, bytes, deflated) in files {
        let name = format!("HumanityOS/{path}");
        let data = if *deflated {
            let mut z = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
            z.write_all(bytes).unwrap();
            z.finish().unwrap()
        } else {
            bytes.to_vec()
        };
        let at = out.len() as u32;
        let (method, packed, size, name_len) = (if *deflated { 8u16 } else { 0 }, data.len() as u32, bytes.len() as u32, name.len() as u16);
        // The file's own header, with an extra field of 4 bytes its entry in the list does not have.
        out.extend_from_slice(b"PK\x03\x04\x14\x00\x00\x00");
        out.extend_from_slice(&method.to_le_bytes());
        out.extend_from_slice(&[0; 8]);
        out.extend_from_slice(&packed.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&4u16.to_le_bytes());
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(&[9; 4]);
        out.extend_from_slice(&data);
        list.extend_from_slice(b"PK\x01\x02\x14\x00\x14\x00\x00\x00");
        list.extend_from_slice(&method.to_le_bytes());
        list.extend_from_slice(&[0; 8]);
        list.extend_from_slice(&packed.to_le_bytes());
        list.extend_from_slice(&size.to_le_bytes());
        list.extend_from_slice(&name_len.to_le_bytes());
        list.extend_from_slice(&[0; 12]);
        list.extend_from_slice(&at.to_le_bytes());
        list.extend_from_slice(name.as_bytes());
    }
    let (at, count) = (out.len() as u32, files.len() as u16);
    out.extend_from_slice(&list);
    out.extend_from_slice(b"PK\x05\x06\x00\x00\x00\x00");
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&(list.len() as u32).to_le_bytes());
    out.extend_from_slice(&at.to_le_bytes());
    out.extend_from_slice(&[0, 0]);
    out
}

fn listed(path: &str, bytes: &[u8]) -> DataFile {
    DataFile { path: path.into(), size: bytes.len() as u64, sha256: sha256_hex(bytes), world: path.starts_with("assets/"), compiled_in: false, optional: false }
}

const PINE: &str = "assets/models/pine.bin";
const ROCK: &str = "assets/textures/rock.png";
const TOOL: &str = "data/tool.json";

struct Computer {
    _dir: humanity_core::test_temp::TempPath,
    root: PathBuf,
    updates: PathBuf,
}

/// A computer with the small first download of v0.1600.8: one of the tools' files, the list of all of them,
/// and the note of what is not here.
fn computer(name: &str, all: &[(&str, &[u8])]) -> Computer {
    let dir = humanity_core::test_temp::dir(name);
    let root = dir.path().join("HumanityOS");
    let updates = root.join("updates");
    std::fs::create_dir_all(root.join("data")).unwrap();
    std::fs::create_dir_all(&updates).unwrap();
    std::fs::write(root.join(TOOL), b"a tool").unwrap();
    let files: Vec<DataFile> = all.iter().map(|(p, b)| listed(p, b)).collect();
    let list = serde_json::json!({ "version": "v0.1600.8", "files": files });
    std::fs::write(updates.join("data-manifest-v0.1600.8.json"), serde_json::to_vec(&list).unwrap()).unwrap();
    std::fs::write(updates.join(desktop::LEFT_OUT_NAME), br#"{"version":"0.1600.8","files":2,"bytes":90000}"#).unwrap();
    Computer { _dir: dir, root, updates }
}

fn job(c: &Computer, packages: Vec<String>) -> Job {
    Job {
        files: desktop::Job {
            tag: "v0.1600.8".into(),
            running: "0.1600.8".into(),
            data_manifest_url: None,
            releases: "http://127.0.0.1:9".into(),
            archive_urls: Vec::new(),
            archive_size: 0,
            root: c.root.clone(),
            updates: c.updates.clone(),
            sources: Vec::new(),
            never_had_up_to: 0,
        },
        packages,
        signed_list: Box::new(|| Err("no signed list in this test".into())),
        metered: || None,
        free: |_| None,
        keep_free: 0,
        busy_share: 0.25,
        busy_start: 1e9,
        first: vec!["data/fonts/".into()],
    }
}

fn whole(s: &Server) -> String {
    format!("{}/whole.zip", s.base)
}

fn bring_all(job: &Job) -> End {
    arrive(job, &Told::default(), &|| {})
}

/// The pine, a tool's file the computer has, and the rock: so the two that are missing lie in two stretches.
fn three<'a>(pine: &'a [u8], rock: &'a [u8]) -> (Vec<(&'a str, &'a [u8])>, Vec<u8>) {
    (vec![(PINE, pine), (TOOL, b"a tool"), (ROCK, rock)], package(&[("assets/", b"", false), (PINE, pine, true), (TOOL, b"a tool", true), (ROCK, rock, false)]))
}

/// THE WORLD COMES BY ITSELF, PACKED, AND ONLY WHAT IS MISSING: both files stand in their places as the list
/// names them, the note and what was used are gone, and the host was never asked for the whole package.
#[test]
fn what_is_missing_comes_out_of_the_whole_package() {
    let (pine, rock) = (vec![7u8; 60_000], sample(30_000));
    let (all, zip) = three(&pine, &rock);
    let size = zip.len() as u64;
    let s = serve(vec![("/whole.zip", zip)], Mode::Ranges);
    let c = computer("world_arrives", &all);
    let (told, woken) = (Told::default(), Cell::new(0));
    assert_eq!(arrive(&job(&c, vec![whole(&s)]), &told, &|| woken.set(woken.get() + 1)), End::Whole);
    assert_eq!(std::fs::read(c.root.join(PINE)).unwrap(), pine);
    assert_eq!(std::fs::read(c.root.join(ROCK)).unwrap(), rock);
    assert_eq!(desktop::left_out_of(&c.updates), None, "the note of what is missing stayed");
    assert!(!c.updates.join(FOLDER).exists(), "what was used to bring them stayed");
    assert!(woken.get() >= 2 && told.left.load(Ordering::Relaxed) == 0, "the line was not told how far it is");
    let asked = s.ranges_for("/whole.zip");
    assert!(asked.iter().all(Option::is_some), "the whole package was asked for: {asked:?}");
    // The list is read from the end of a package this small in one piece with everything else, so the
    // stretches are looked at by themselves: two, and the pine's is packed.
    let dir = directory(&fetch::agent(), &whole(&s)).unwrap();
    let list = data_sync::list_beside(&c.updates, "0.1600.8").unwrap();
    std::fs::remove_file(c.root.join(PINE)).unwrap();
    std::fs::remove_file(c.root.join(ROCK)).unwrap();
    let gone = missing(&list, &Held::default(), &c.root);
    let parts = stretches(&dir, &gone, &[]).unwrap();
    assert_eq!(parts.iter().map(|p| p.files.len()).collect::<Vec<_>>(), vec![1, 1], "the tool's file between them came along");
    assert!(parts[0].len < 2_000, "the pine came unpacked: {} bytes of {size}", parts[0].len);
}

/// Files that lie side by side come in one stretch, up to its length.
#[test]
fn neighbours_come_in_one_stretch() {
    let e = |path: &str, at: u64, packed: u64| Entry { path: path.into(), at, packed, size: 5, method: 8 };
    let big = STRETCH_BYTES - 1_000;
    let dir = Directory { entries: vec![e("a", 0, 100), e("b", 200, big), e("c", 200 + big + 50, 100), e("d", 400 + big, 10)], end: 500 + big };
    let files: Vec<DataFile> = ["a", "b", "c", "d"].iter().map(|p| listed(p, b"12345")).collect();
    let wanted: Vec<Missing> = files.iter().map(|file| Missing { file, replace: false }).collect();
    let got: Vec<(u64, u64, usize)> = stretches(&dir, &wanted, &[]).unwrap().iter().map(|s| (s.start, s.len, s.files.len())).collect();
    assert_eq!(got, vec![(0, 500 + big, 4)]);
    let dir = Directory { entries: vec![e("a", 0, 100), e("b", 2_000, big), e("c", 2_050 + big, 100), e("d", 2_250 + big, 10)], end: 2_300 + big };
    let got: Vec<(u64, usize)> = stretches(&dir, &wanted, &[]).unwrap().iter().map(|s| (s.start, s.files.len())).collect();
    assert_eq!(got, vec![(0, 1), (2_000, 3)], "a stretch grew past its length");
    assert!(stretches(&dir, &[Missing { file: &listed("e", b"12345"), replace: false }], &[]).is_err(), "a file the package lacks was let go");
}

/// THE LETTERS COME FIRST, wherever they lie in the package, and never in one stretch with something else:
/// words in boxes are worse than a world a minute later. The app hears of it once.
#[test]
fn letters_come_before_the_world() {
    const KANJI: &str = "data/fonts/noto-cjk/NotoSansCJK-Regular.ttc";
    let (pine, kanji) = (vec![7u8; 60_000], sample(20_000));
    let all: Vec<(&str, &[u8])> = vec![(PINE, &pine), (KANJI, &kanji), (ROCK, b"rock")];
    let s = serve(vec![("/whole.zip", package(&[(PINE, &pine, true), (KANJI, &kanji, true), (ROCK, b"rock", true)]))], Mode::Ranges);
    let c = computer("letters_first", &all);
    let dir = directory(&fetch::agent(), &whole(&s)).unwrap();
    let list = data_sync::list_beside(&c.updates, "0.1600.8").unwrap();
    let gone = missing(&list, &Held::default(), &c.root);
    let order = |first: &[String]| stretches(&dir, &gone, first).unwrap().iter().map(|p| p.files.iter().map(|(m, _)| m.file.path.clone()).collect::<Vec<_>>()).collect::<Vec<_>>();
    assert_eq!(order(&["data/fonts/".into()]), vec![vec![KANJI], vec![PINE], vec![ROCK]]);
    assert_eq!(order(&[]), vec![vec![PINE, KANJI, ROCK]], "nothing named first: as they lie there");
    let told = Told::default();
    assert_eq!(arrive(&job(&c, vec![whole(&s)]), &told, &|| {}), End::Whole);
    assert!(told.letters.load(Ordering::Relaxed), "the app was not told of the letters");
    assert_eq!(std::fs::read(c.root.join(KANJI)).unwrap(), kanji);
}

/// IT GOES ON WHERE IT STOPPED: half a stretch held from before is not asked for again, and the file is whole.
#[test]
fn it_goes_on_where_it_stopped() {
    let (pine, rock) = (vec![7u8; 60_000], sample(30_000));
    let (all, zip) = three(&pine, &rock);
    let s = serve(vec![("/whole.zip", zip.clone())], Mode::Ranges);
    let c = computer("world_goes_on", &all);
    let dir = directory(&fetch::agent(), &whole(&s)).unwrap();
    let list = data_sync::list_beside(&c.updates, "0.1600.8").unwrap();
    let gone = missing(&list, &Held::default(), &c.root);
    let rocks = stretches(&dir, &gone, &[]).unwrap().pop().unwrap();
    let folder = c.updates.join(FOLDER);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(part_name("0.1600.8", &rocks)), &zip[rocks.start as usize..rocks.start as usize + 10_000]).unwrap();
    std::fs::write(folder.join("0.1600.7-0-5.part"), b"older").unwrap();
    assert_eq!(bring_all(&job(&c, vec![whole(&s)])), End::Whole);
    assert_eq!(std::fs::read(c.root.join(ROCK)).unwrap(), rock);
    let rest = format!("bytes={}-{}", rocks.start + 10_000, rocks.start + rocks.len - 1);
    assert!(s.ranges_for("/whole.zip").contains(&Some(rest.clone())), "not asked for the rest alone ({rest}): {:?}", s.ranges_for("/whole.zip"));
}

/// A FILE THAT IS NOT THE LIST'S IS NEVER USED, and the next address is asked: the first host's rock holds
/// other bytes, so nothing of it stands in the app's folder until the second host's does.
#[test]
fn a_file_that_is_not_the_lists_is_never_used() {
    let (pine, rock, other) = (vec![7u8; 60_000], sample(30_000), vec![1u8; 30_000]);
    let (all, good) = three(&pine, &rock);
    let (_, bad) = three(&pine, &other);
    let (bad, good) = (serve(vec![("/whole.zip", bad)], Mode::Ranges), serve(vec![("/whole.zip", good)], Mode::Ranges));
    let c = computer("world_bad_bytes", &all);
    assert!(matches!(bring_all(&job(&c, vec![whole(&bad)])), End::Failed(_)), "other bytes were taken");
    assert!(!c.root.join(ROCK).exists(), "a file that is not the list's stands in the app's folder");
    assert!(desktop::left_out_of(&c.updates).is_some(), "the note went although a file is missing");
    assert_eq!(bring_all(&job(&c, vec![whole(&bad), whole(&good)])), End::Whole);
    assert_eq!(std::fs::read(c.root.join(ROCK)).unwrap(), rock);
}

/// A host that sends whole files only is not read for hundreds of megabytes: it failed, and the next is asked.
#[test]
fn a_host_that_sends_whole_files_only_is_not_read() {
    let (pine, rock) = (vec![7u8; 60_000], sample(30_000));
    let (all, zip) = three(&pine, &rock);
    let s = serve(vec![("/whole.zip", zip)], Mode::IgnoreRanges);
    let c = computer("world_no_ranges", &all);
    assert!(matches!(bring_all(&job(&c, vec![whole(&s)])), End::Failed(_)));
    let part = c.root.join("part");
    assert!(fetch::slice_to_part(&fetch::agent(), &whole(&s), &part, 5, 20, &mut |_| true).is_err());
    assert!(!part.exists(), "the whole file was read for a stretch of it");
}

/// A CONNECTION PAID BY THE AMOUNT IS ASKED ABOUT FIRST: nothing goes over it, and a yes brings everything.
#[test]
fn a_connection_paid_by_the_amount_is_asked_about_first() {
    let (pine, rock) = (vec![7u8; 60_000], sample(30_000));
    let (all, zip) = three(&pine, &rock);
    let s = serve(vec![("/whole.zip", zip)], Mode::Ranges);
    let c = computer("world_metered", &all);
    let mut j = job(&c, vec![whole(&s)]);
    j.metered = || Some(true);
    assert_eq!(bring_all(&j), End::Metered);
    assert!(s.seen.lock().unwrap().is_empty(), "a paid connection was used unasked");
    let told = Told::default();
    told.any_line.store(true, Ordering::Relaxed);
    assert_eq!(arrive(&j, &told, &|| {}), End::Whole);
}

/// A FULL DISK SAYS HOW MUCH IT LACKS BEFORE THE FIRST BYTE: the files, the stretch beside them and what is to
/// stay free; no address is asked and nothing is written.
#[test]
fn a_full_disk_says_how_much_it_lacks_before_the_first_byte() {
    let (pine, rock) = (vec![7u8; 60_000], sample(30_000));
    let (all, zip) = three(&pine, &rock);
    let s = serve(vec![("/whole.zip", zip)], Mode::Ranges);
    let c = computer("world_full_disk", &all);
    let mut j = job(&c, vec![whole(&s)]);
    j.free = |_| Some(50_000);
    j.keep_free = 1_000_000;
    assert_eq!(bring_all(&j), End::NoRoom(90_000 + 90_000 + 1_000_000 - 50_000));
    assert!(s.seen.lock().unwrap().is_empty(), "something was asked for with no room for it");
    assert!(!c.root.join(PINE).exists() && !c.updates.join(FOLDER).exists());
    j.free = |_| Some(1_180_000);
    assert_eq!(bring_all(&j), End::Whole, "just enough room, and it did not come");
}

/// A FOLDER THE APP MAY NOT WRITE TO GETS A PLAIN ANSWER with the folder's name, before anything is asked for.
#[cfg(unix)]
#[test]
fn a_folder_it_may_not_write_to_is_named() {
    use std::os::unix::fs::PermissionsExt;
    let (pine, rock) = (vec![7u8; 60_000], sample(30_000));
    let (all, zip) = three(&pine, &rock);
    let s = serve(vec![("/whole.zip", zip)], Mode::Ranges);
    let c = computer("world_no_write", &all);
    let may = |mode: u32| std::fs::set_permissions(&c.root, std::fs::Permissions::from_mode(mode)).unwrap();
    may(0o555);
    // Whoever may do everything (root, in a container) may write here too: nothing to see then.
    let everything = std::fs::write(c.root.join("x"), b"").is_ok();
    let end = bring_all(&job(&c, vec![whole(&s)]));
    may(0o755);
    if !everything {
        assert_eq!(end, End::NoWrite(c.root.display().to_string()));
        assert!(s.seen.lock().unwrap().is_empty());
    }
    assert!(!c.root.join(".may-write").exists(), "the try left a file");
}

/// HALF A FILE NEVER COUNTS: the power went while a stretch was written (its part is as long as it should be and
/// holds zeros, as a disk leaves it) and while a file was unpacked (half of it lies beside). Nothing of either
/// stands in the app's folder, the stretch comes whole once more, and every file is the list's.
#[test]
fn half_a_file_never_counts() {
    let (pine, rock) = (vec![7u8; 60_000], sample(30_000));
    let (all, zip) = three(&pine, &rock);
    let s = serve(vec![("/whole.zip", zip)], Mode::Ranges);
    let c = computer("world_power_cut", &all);
    let dir = directory(&fetch::agent(), &whole(&s)).unwrap();
    let list = data_sync::list_beside(&c.updates, "0.1600.8").unwrap();
    let gone = missing(&list, &Held::default(), &c.root);
    let folder = c.updates.join(FOLDER);
    std::fs::create_dir_all(&folder).unwrap();
    for part in stretches(&dir, &gone, &[]).unwrap() {
        std::fs::write(folder.join(part_name("0.1600.8", &part)), vec![0u8; part.len as usize]).unwrap();
    }
    std::fs::write(folder.join("file"), &rock[..9_000]).unwrap();
    // Whenever it looks, what stands there is whole.
    let whole_or_nothing = || {
        for (path, bytes) in [(PINE, &pine), (ROCK, &rock)] {
            assert!(std::fs::read(c.root.join(path)).map_or(true, |now| now == **bytes), "{path} stands there and is not whole");
        }
    };
    assert_eq!(arrive(&job(&c, vec![whole(&s)]), &Told::default(), &whole_or_nothing), End::Whole);
    whole_or_nothing();
    assert!(c.root.join(PINE).exists() && c.root.join(ROCK).exists());
}

/// WHILE SOMEBODY PLAYS OR TALKS IT TAKES A SHARE: a quarter of the speed the line gave before, and no burst
/// afterwards for what it did not take; before that speed is known, the fixed start.
#[test]
fn while_somebody_plays_it_takes_a_share_of_the_line() {
    let t0 = Instant::now();
    let at = |ms: u64| t0 + Duration::from_millis(ms);
    let mut p = Pace::new(0.25, 250_000.0);
    assert_eq!(p.came(0, false, at(0)), Duration::ZERO);
    for n in 1..=4 {
        assert_eq!(p.came(1_000_000, false, at(n * 250)), Duration::ZERO, "nobody needs the line, and it waits");
    }
    // 4 MB in that second. Now a call: 1 MB a second.
    assert_eq!(p.came(500_000, true, at(1_000)), Duration::from_millis(500));
    assert_eq!(p.came(500_000, true, at(1_500)), Duration::from_millis(500));
    // The line itself was slow for ten seconds: what was not taken is not taken back at once.
    assert_eq!(p.came(500_000, true, at(11_500)), Duration::ZERO);
    assert_eq!(p.came(500_000, true, at(11_500)), Duration::from_millis(500));
    assert_eq!(p.came(9_000_000, false, at(12_000)), Duration::ZERO, "the call is over, and it still waits");
    assert_eq!(Pace::new(0.25, 250_000.0).came(250_000, true, at(0)), Duration::from_secs(1), "in a call from the start");
    assert_eq!(p.rest(Duration::from_millis(100)), Duration::from_millis(300), "the disk rests three times as long as it works");
}

/// The same from end to end: 30 KB at 60 KB a second while somebody plays, and a Pause is heard meanwhile.
#[test]
fn it_gives_way_while_it_comes() {
    let rock = sample(30_000);
    let all = vec![(ROCK, &rock[..])];
    let s = serve(vec![("/whole.zip", package(&[(ROCK, &rock, false)]))], Mode::Ranges);
    let c = computer("world_gives_way", &all);
    let mut j = job(&c, vec![whole(&s)]);
    j.busy_start = 60_000.0;
    let told = Told::default();
    told.busy.store(true, Ordering::Relaxed);
    let t0 = Instant::now();
    assert_eq!(arrive(&j, &told, &|| {}), End::Whole);
    assert!(t0.elapsed() >= Duration::from_millis(450), "it took the whole line: {:?}", t0.elapsed());
    std::fs::remove_file(c.root.join(ROCK)).unwrap();
    std::fs::write(c.updates.join(desktop::LEFT_OUT_NAME), br#"{"version":"0.1600.8","files":1,"bytes":30000}"#).unwrap();
    j.busy_start = 1_000.0;
    let told = Arc::new(Told::default());
    told.busy.store(true, Ordering::Relaxed);
    let (stop, t0) = (told.clone(), Instant::now());
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        stop.stop.store(true, Ordering::Relaxed);
    });
    assert_eq!(arrive(&j, &told, &|| {}), End::Stopped);
    assert!(t0.elapsed() < Duration::from_secs(10), "the Pause waited for the whole stretch");
}

/// Pause stops it and keeps what came; the next try brings the rest.
#[test]
fn a_pause_keeps_what_came() {
    let (pine, rock) = (vec![7u8; 60_000], sample(30_000));
    let (all, zip) = three(&pine, &rock);
    let s = serve(vec![("/whole.zip", zip)], Mode::Ranges);
    let c = computer("world_pause", &all);
    let (told, woken) = (Told::default(), Cell::new(0));
    // The second call comes after the first stretch.
    let ended = arrive(&job(&c, vec![whole(&s)]), &told, &|| {
        woken.set(woken.get() + 1);
        told.stop.store(woken.get() == 2, Ordering::Relaxed);
    });
    assert_eq!(ended, End::Stopped);
    assert!(c.root.join(PINE).exists() && !c.root.join(ROCK).exists(), "the pause did not fall between the two");
    assert_eq!(bring_all(&job(&c, vec![whole(&s)])), End::Whole);
}

/// WHAT THE PERSON HAS IS NEVER TOUCHED, A FILE THAT CAME FOR AN EARLIER VERSION IS BROUGHT UP TO DATE, AND
/// ONE THE PERSON REMOVED STAYS REMOVED: the record of what the folder holds tells them apart, and names the
/// new file afterwards, so the next update does not take it for the person's own.
#[test]
fn the_persons_files_are_never_touched() {
    let (older, pine, rock) = (vec![3u8; 10_000], vec![7u8; 60_000], sample(30_000));
    let (all, zip) = three(&pine, &rock);
    let s = serve(vec![("/whole.zip", zip)], Mode::Ranges);
    let c = computer("world_persons_own", &all);
    std::fs::create_dir_all(c.root.join("assets/models")).unwrap();
    std::fs::create_dir_all(c.root.join("assets/textures")).unwrap();
    std::fs::write(c.root.join(PINE), &older).unwrap();
    std::fs::write(c.root.join(ROCK), b"the person's own rock").unwrap();
    let base = [(PINE, sha256_hex(&older)), (ROCK, sha256_hex(b"an earlier rock"))];
    let held = Held { base: None, base_files: base.into_iter().map(|(p, h)| (p.to_string(), h)).collect(), files: Default::default() };
    data_sync::write_held(&c.updates, &held).unwrap();
    assert_eq!(bring_all(&job(&c, vec![whole(&s)])), End::Whole);
    assert_eq!(std::fs::read(c.root.join(PINE)).unwrap(), pine, "a file of an earlier version stayed");
    assert_eq!(std::fs::read(c.root.join(ROCK)).unwrap(), b"the person's own rock");
    let held = data_sync::held_of(&c.updates).unwrap();
    assert_eq!(held.expected(PINE), Some(&sha256_hex(&pine)), "the next update would take it for the person's own");
    std::fs::remove_file(c.root.join(PINE)).unwrap();
    let removed = Held { files: [(PINE.to_string(), sha256_hex(&pine))].into(), ..Default::default() };
    let list = data_sync::list_beside(&c.updates, "0.1600.8").unwrap();
    assert!(missing(&list, &removed, &c.root).is_empty(), "what the person removed would come back");
}

/// THE APP'S SIDE: it starts by itself while something is missing, says how much is left and about how long,
/// stops at Pause and stays stopped, and after the last file there is nothing to wait for.
#[test]
fn the_app_follows_it() {
    let t0 = Instant::now();
    let s = |n: u64| t0 + Duration::from_secs(n);
    let mut w = World::default();
    assert!(!w.waiting() && !w.due(t0) && !w.on_line(), "nothing is missing, and yet it would come");
    w.note = Some(LeftOut { version: "0.1600.8".into(), files: 936, bytes: 637_000_000 });
    assert!(w.due(t0) && w.on_line());
    assert_eq!(w.left(), Some(Left { bytes: 637_000_000, seconds: None }));
    let told = Arc::new(Told::default());
    w.told = Some(told.clone());
    assert!(!w.due(t0), "a second thread would start");
    told.coming.store(true, Ordering::Relaxed);
    for n in 0..=10 {
        told.left.store(600_000_000 - n * 2_000_000, Ordering::Relaxed);
        assert!(!w.follow(s(n)));
    }
    // 580 MB left at 2 MB a second.
    assert_eq!(w.left(), Some(Left { bytes: 580_000_000, seconds: Some(290) }));
    assert_eq!(w.step(), Step::Arriving);
    w.pause();
    assert!(told.stop.load(Ordering::Relaxed) && w.step() == Step::Paused);
    *told.end.lock().unwrap() = Some(End::Stopped);
    w.follow(s(11));
    assert!(!w.due(s(9_999)), "paused, and it went on by itself");
    assert_eq!(Choice::of(w.choice.key()), Choice::Paused, "the pause is not kept with the settings");
    w.go_on(false);
    assert!(w.due(s(12)));
    // A try that breaks off is tried again by itself, later each time nothing came.
    for (from, wait) in [(100, 30), (200, 120), (400, 600), (1_100, 600)] {
        w.told = Some(Arc::new(Told { end: Mutex::new(Some(End::Failed("no line".into()))), ..Default::default() }));
        w.follow(s(from));
        assert!(!w.due(s(from + wait - 1)) && w.due(s(from + wait)), "after {from} s not tried again in {wait} s");
        assert_eq!(w.step(), Step::Failed("no line".into()));
    }
    assert_eq!(w.tries(), 4, "our own server is asked after a few tries that brought nothing");
    w.told = Some(Arc::new(Told { end: Mutex::new(Some(End::NoWrite("/opt/HumanityOS".into()))), ..Default::default() }));
    w.follow(s(2_000));
    assert_eq!(w.step(), Step::NoWrite("/opt/HumanityOS".into()));
    // Somebody plays: the thread under way is told, and so is the next one.
    let told = Arc::new(Told::default());
    w.told = Some(told.clone());
    w.give_way(true);
    assert!(told.busy.load(Ordering::Relaxed) && w.busy);
    w.told = Some(Arc::new(Told { end: Mutex::new(Some(End::Whole)), ..Default::default() }));
    assert!(w.follow(s(5_000)), "the frame the last file came is not told");
    assert!(!w.waiting() && w.just_came && w.on_line() && w.left().is_none());
}

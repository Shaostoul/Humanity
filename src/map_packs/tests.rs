//! The map packs fetched when the Maps page first needs them (2026-12-09, docs/design/platforms.md S8):
//! a pack is kept only as the catalog lists it, a dropped or stopped download goes on from where it
//! stopped, and the frame step's rules for mobile data and for starting by itself. Every test works in
//! a scratch folder (humanity_core::test_temp), never the app's own data folder, against a loopback
//! server (crate::updater::test_server).

use std::time::{Duration, Instant};

use super::catalog::{on_disk, part_path, plain_pack_name, MapPack, MapPackCatalog, OnDisk};
use super::fetch::{fetch_all, fetch_pack, is_listed_pack, remove_all, Refusal};
use super::ui::{auto_start, auto_wait, metered_due, survey_due, MapPacksUi};
use crate::updater::test_server::{sample, serve, sha256_hex, Mode};

fn pack(file: &str, bytes: &[u8]) -> MapPack {
    MapPack { file: file.into(), bytes: bytes.len() as u64, sha256: sha256_hex(bytes) }
}

fn go_on(_: u64) -> bool {
    true
}

/// A PACK WHOSE BYTES ARE NOT THE CATALOG'S IS REFUSED, AND NOTHING IS PLACED: a server (or a mirror,
/// or a connection tampered with) that serves other bytes of the listed size leaves neither the pack
/// nor its part behind, and says which pack. The same check refuses such a pack when the Maps page
/// loads one already on the device (`is_listed_pack`).
///
/// Seen red 2026-12-09 with fetch_pack renaming the part without comparing its SHA-256: "a pack with
/// the wrong hash was kept: Ok(())".
#[test]
fn a_pack_with_a_wrong_hash_is_refused() {
    let dir = humanity_core::test_temp::dir("map_packs_wrong_hash");
    let listed = sample(4000);
    let mut served = listed.clone();
    served[1234] ^= 0x5a; // the same size, one byte other
    let server = serve(vec![("/f00-000001.hmpack", served.clone())], Mode::Ranges);
    let p = pack("f00-000001.hmpack", &listed);
    let got = fetch_pack(&p, &[format!("{}/f00-000001.hmpack", server.base)], dir.path(), &mut go_on);
    assert_eq!(got, Err(Refusal::NotTheListedPack("f00-000001.hmpack".into())), "a pack with the wrong hash was kept: {got:?}");
    assert!(!dir.path().join("f00-000001.hmpack").exists(), "the refused bytes were put in the pack's place");
    assert!(!part_path(dir.path(), &p).exists(), "the refused bytes were left as a part to continue");
    assert!(!is_listed_pack(&served, &p), "the Maps page's load check took other bytes for the pack");
    assert!(is_listed_pack(&listed, &p));

    // Bytes an earlier try left that are not the pack's: the continued download mismatches, so the
    // pack is fetched whole once, and the whole one is kept (the updater's rule).
    let server = serve(vec![("/f00-000002.hmpack", listed.clone())], Mode::Ranges);
    let p2 = pack("f00-000002.hmpack", &listed);
    std::fs::write(part_path(dir.path(), &p2), vec![0u8; 1500]).unwrap();
    let got = fetch_pack(&p2, &[format!("{}/f00-000002.hmpack", server.base)], dir.path(), &mut go_on);
    assert_eq!(got, Ok(()), "a bad part was not fetched again whole");
    assert_eq!(std::fs::read(dir.path().join("f00-000002.hmpack")).unwrap(), listed);
    assert_eq!(server.ranges_for("/f00-000002.hmpack"), vec![Some("bytes=1500-".to_string()), None], "continued once, then fetched whole once");
}

/// A DROPPED DOWNLOAD GOES ON FROM WHERE IT STOPPED: a connection that drops half way is asked again
/// with a Range from the bytes held, and the pack arrives whole and checked. A download the person
/// stops (or a move onto mobile data) keeps its part, which the next download continues.
///
/// Seen red 2026-12-09 with fetch_pack deleting the part an earlier try left before each download:
/// "the next download did not continue the stopped one's part" (a drop inside one download is ridden
/// out by the updater's own retries, crate::updater::fetch, so the first half passed).
#[test]
fn a_dropped_download_resumes() {
    let dir = humanity_core::test_temp::dir("map_packs_resume");
    let bytes = sample(10_000);
    let server = serve(vec![("/f00-000003.hmpack", bytes.clone())], Mode::DropFirst);
    let p = pack("f00-000003.hmpack", &bytes);
    let mut seen = 0u64;
    let got = fetch_pack(&p, &[format!("{}/f00-000003.hmpack", server.base)], dir.path(), &mut |held| {
        seen = seen.max(held);
        true
    });
    assert_eq!(got, Ok(()), "the dropped download did not arrive");
    let asked = server.ranges_for("/f00-000003.hmpack");
    assert_eq!(asked, vec![None, Some("bytes=5000-".to_string())], "the dropped download did not go on from where it stopped: {asked:?}");
    assert_eq!(std::fs::read(dir.path().join("f00-000003.hmpack")).unwrap(), bytes, "the pack in place is not the listed one");
    assert!(!part_path(dir.path(), &p).exists(), "the part was left beside the pack");
    assert_eq!(seen, bytes.len() as u64, "the progress did not reach the whole pack");
    assert_eq!(on_disk(dir.path(), &p), OnDisk::Present);

    // Stopped part way: the part is kept, said as held, and the next download continues it.
    let server = serve(vec![("/f00-000004.hmpack", bytes.clone())], Mode::DropFirst);
    let p4 = pack("f00-000004.hmpack", &bytes);
    let url = vec![format!("{}/f00-000004.hmpack", server.base)];
    let got = fetch_pack(&p4, &url, dir.path(), &mut |held| held < 3000);
    assert_eq!(got, Err(Refusal::Stopped), "a stop was not a stop");
    let OnDisk::Partial(held) = on_disk(dir.path(), &p4) else { panic!("a stopped download kept no part: {:?}", on_disk(dir.path(), &p4)) };
    assert!(held > 0 && held < bytes.len() as u64);
    assert_eq!(fetch_pack(&p4, &url, dir.path(), &mut go_on), Ok(()));
    assert_eq!(server.ranges_for("/f00-000004.hmpack").last().cloned().flatten(), Some(format!("bytes={held}-")), "the next download did not continue the stopped one's part");
    assert_eq!(std::fs::read(dir.path().join("f00-000004.hmpack")).unwrap(), bytes);
}

/// EVERY PACK IN TURN, FROM THE FIRST SOURCE THAT HAS IT, AND REMOVED AGAIN: the release's own address
/// first (here one that answers 404, a release cut before the packs were uploaded), then the raw host;
/// the progress counts all the packs' bytes; Remove frees both packs and a part, and leaves only the
/// mark that the person removed them (`data_sync::REMOVED_MARK`, so a desktop's update does not fetch
/// them again: BUG-482).
#[test]
fn every_pack_comes_from_the_first_source_that_has_it_and_is_removed_again() {
    let dir = humanity_core::test_temp::dir("map_packs_all");
    let (a, b) = (sample(3000), sample(5000));
    let server = serve(vec![("/raw/v0.1.0/f00-00000a.hmpack", a.clone()), ("/raw/v0.1.0/f00-00000b.hmpack", b.clone())], Mode::Ranges);
    let sources = vec![format!("{}/release/{{tag}}/{{file}}", server.base), format!("{}/raw/{{tag}}/{{file}}", server.base)];
    let packs = vec![pack("f00-00000a.hmpack", &a), pack("f00-00000b.hmpack", &b)];
    let mut last = 0;
    assert_eq!(fetch_all(&packs, &sources, "v0.1.0", dir.path(), &mut |done| {
        last = done;
        true
    }), Ok(()));
    assert_eq!(last, 8000, "the progress did not count both packs");
    assert_eq!(server.ranges_for("/release/v0.1.0/f00-00000a.hmpack").len(), 1, "the release's address was not asked first");
    std::fs::write(dir.path().join("f00-00000c.hmpack.part"), b"half").unwrap();
    let mut with_c = packs.clone();
    with_c.push(MapPack { file: "f00-00000c.hmpack".into(), bytes: 10, sha256: "0".repeat(64) });
    assert_eq!(remove_all(&with_c, dir.path()), Ok(8004));
    let left: Vec<String> = std::fs::read_dir(dir.path()).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
    assert_eq!(left, vec![crate::updater::data_sync::REMOVED_MARK.to_string()], "Remove left a file, or no mark that the person removed them");
}

/// THE CATALOG NAMES ONLY PLAIN PACK FILES: a name that leaves the packs folder, or a hash that is not
/// one, refuses the whole catalog, so a hand-edited one cannot point a download elsewhere on the device.
/// The shipped catalog reads (from the repository's data, read only).
#[test]
fn the_catalog_names_only_plain_pack_files() {
    assert!(plain_pack_name("f00-320212.hmpack"));
    for bad in ["../f00.hmpack", "a/b.hmpack", "f00.glb", ".hmpack", "f00..hmpack"] {
        assert!(!plain_pack_name(bad), "{bad} passed as a plain pack name");
    }
    let hash = "a".repeat(64);
    let ok = format!(r#"{{"sources":["x/{{file}}"],"packs":[{{"file":"f00-1.hmpack","bytes":3,"sha256":"{hash}"}}]}}"#);
    assert_eq!(MapPackCatalog::parse(&ok).unwrap().total_bytes(), 3);
    let escape = ok.replace("f00-1.hmpack", "../../identity.json");
    assert!(MapPackCatalog::parse(&escape).is_err(), "a catalog naming a file outside the packs folder was read");
    assert!(MapPackCatalog::parse(&ok.replace(&hash, "abc")).is_err(), "a catalog with a short hash was read");
    let shipped = MapPackCatalog::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("data/maps/packs.json reads");
    assert!(!shipped.packs.is_empty() && shipped.sources.len() >= 2, "the shipped catalog lists the packs and two sources");
    assert_eq!(shipped.packs[0].urls(&shipped.sources, "v1.2.3")[0], format!("https://github.com/Shaostoul/Humanity/releases/download/v1.2.3/{}", shipped.packs[0].file));
}

/// WHAT THE DEVICE LACKS: a pack not held, held at another size, a part, or held and refused by the
/// Maps page is needed; a pack held whole is not, and its bytes count as on the device.
#[test]
fn the_packs_a_device_lacks_are_the_ones_offered() {
    let dir = humanity_core::test_temp::dir("map_packs_survey");
    let data = dir.path();
    let (a, b) = (sample(300), sample(500));
    let hash = |x: &[u8]| sha256_hex(x);
    std::fs::create_dir_all(data.join("maps/packs")).unwrap();
    std::fs::write(
        data.join("maps/packs.json"),
        format!(r#"{{"sources":[],"packs":[{{"file":"f00-a.hmpack","bytes":300,"sha256":"{}"}},{{"file":"f00-b.hmpack","bytes":500,"sha256":"{}"}}]}}"#, hash(&a), hash(&b)),
    )
    .unwrap();
    std::fs::write(data.join("maps/packs/f00-a.hmpack"), &a).unwrap();
    std::fs::write(data.join("maps/packs/f00-b.hmpack.part"), &b[..120]).unwrap();
    let mut ui = MapPacksUi::default();
    ui.survey(data, Instant::now());
    assert_eq!(ui.held, vec![OnDisk::Present, OnDisk::Partial(120)]);
    assert_eq!(ui.needed().iter().map(|p| p.file.as_str()).collect::<Vec<_>>(), vec!["f00-b.hmpack"]);
    assert_eq!((ui.needed_bytes(), ui.held_whole(), ui.bytes_on_device()), (500, (1, 300), 420));
    ui.refused.insert("f00-a.hmpack".into());
    assert_eq!(ui.needed_bytes(), 800, "a pack the Maps page refused was not offered again");
    assert_eq!(ui.held_whole(), (0, 0));
}

/// "REMOVE" STICKS UNTIL THE PERSON WANTS THE PACKS AGAIN (BUG-482, the seam review, 2026-12-09): the
/// frame step's removal leaves the mark a desktop's update reads (`data_sync::removed_by_person`), and
/// a download the person asks for takes it away, so the packs are kept current again.
///
/// Seen red 2026-12-09 with the frame step not taking the mark away: "a download the person asked for
/// left the mark that they removed the packs".
#[test]
fn a_removal_leaves_its_mark_and_a_download_asked_for_takes_it_away() {
    let dir = humanity_core::test_temp::dir("map_packs_removed_mark");
    let data = dir.path();
    let a = sample(300);
    std::fs::create_dir_all(data.join("maps/packs")).unwrap();
    std::fs::write(data.join("maps/packs.json"), format!(r#"{{"sources":[],"packs":[{{"file":"f00-a.hmpack","bytes":300,"sha256":"{}"}}]}}"#, sha256_hex(&a))).unwrap();
    std::fs::write(data.join("maps/packs/f00-a.hmpack"), &a).unwrap();
    let mark = data.join("maps/packs").join(crate::updater::data_sync::REMOVED_MARK);
    let mut ui = MapPacksUi::default();
    ui.request_remove = true;
    super::ui::tick(&mut ui, data, false);
    assert!(!data.join("maps/packs/f00-a.hmpack").exists(), "the pack was not removed");
    assert!(mark.is_file(), "the removal left no mark that the person removed the packs");
    // The pack back (as a finished download leaves it), and the person asks for the packs: the mark goes.
    std::fs::write(data.join("maps/packs/f00-a.hmpack"), &a).unwrap();
    ui.surveyed = None;
    ui.request_download = true;
    super::ui::tick(&mut ui, data, false);
    assert!(!mark.exists(), "a download the person asked for left the mark that they removed the packs");
    assert!(ui.download.is_none(), "a download started for a pack the folder holds");
}

/// THE FRAME STEP'S RULES: nothing starts by itself without the Wi-Fi setting, on mobile data, while
/// a download runs, or before the back-off after a failure ends (a minute, doubling, at most an hour);
/// the survey and the metered answer are asked again on their schedule, every frame with reuse off.
#[test]
fn a_download_starts_by_itself_only_on_wifi_with_the_setting_on() {
    let now = Instant::now();
    assert!(auto_start(true, true, false, false, None, now));
    assert!(!auto_start(false, true, false, false, None, now), "it started without the Wi-Fi setting");
    assert!(!auto_start(true, true, true, false, None, now), "it started on mobile data");
    assert!(!auto_start(true, false, false, false, None, now), "it started with no page wanting the packs");
    assert!(!auto_start(true, true, false, true, None, now), "it started a second download");
    assert!(!auto_start(true, true, false, false, Some(now + Duration::from_secs(5)), now), "it started inside the back-off");
    assert_eq!((auto_wait(1), auto_wait(2), auto_wait(30)), (Duration::from_secs(60), Duration::from_secs(120), Duration::from_secs(3600)));

    let dir = std::path::PathBuf::from("scratch");
    let fresh = Some((now, dir.clone()));
    assert!(survey_due(None, &dir, false, true, now), "never surveyed");
    assert!(survey_due(Some(&(now, std::path::PathBuf::from("other"))), &dir, false, true, now), "another data folder");
    assert!(!survey_due(fresh.as_ref(), &dir, true, true, now), "surveyed again at once with reuse on");
    assert!(survey_due(fresh.as_ref(), &dir, true, false, now), "with reuse off, every frame shown");
    assert!(!survey_due(fresh.as_ref(), &dir, false, false, now), "surveyed again while no page shows it");
    assert!(metered_due(None, true, true, now));
    assert!(!metered_due(Some((now, false)), true, true, now));
    assert!(metered_due(Some((now, false)), true, false, now), "with reuse off, asked every frame it matters");
    assert!(!metered_due(None, false, false, now), "asked while nothing needs it");
}

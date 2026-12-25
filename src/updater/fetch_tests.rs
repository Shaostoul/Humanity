//! Downloads that continue where they stopped (src/updater/fetch.rs, 2026-11-28).

use super::*;
use crate::updater::test_server::{sample, serve, sha256_hex, Mode};

/// A DROPPED CONNECTION CONTINUES WHERE IT STOPPED: the first answer closes after half the file (its
/// full length promised), and the fetch asks for the rest with a Range request from exactly the bytes
/// it holds, appends it, and hashes the whole file.
///
/// Seen red 2026-11-28 with the Range header left off the next attempt: the server was asked for
/// the whole file twice, "the second attempt did not ask for the rest: [None, None]".
#[test]
fn a_dropped_connection_continues_where_it_stopped() {
    let body = sample(300_000);
    let server = serve(vec![("/f", body.clone())], Mode::DropFirst);
    let dir = humanity_core::test_temp::dir("fetch_dropped");
    let part = dir.path().join("f.part");
    let got = to_part(&format!("{}/f", server.base), &part, 0, &mut |_| true).expect("the fetch finishes after the drop");
    assert_eq!(server.ranges_for("/f"), vec![None, Some("bytes=150000-".to_string())], "the second attempt did not ask for the rest: {:?}", server.ranges_for("/f"));
    assert_eq!(got.sha256, sha256_hex(&body), "the hash covers the whole file, the bytes from both attempts");
    assert!(got.resumed, "the bytes of the first attempt took part");
    assert_eq!(std::fs::read(&part).expect("the part"), body, "the part holds the whole file, in order");
}

/// A PART LEFT BY AN EARLIER RUN IS CONTINUED (a restart of the app, a stop for mobile data): only
/// the bytes it does not hold are asked for, and the hash still covers the whole file.
///
/// Seen red 2026-11-28 with the part truncated before each attempt (the old stream_to_file's
/// File::create): "the part's 100000 bytes were fetched again: [None]".
#[test]
fn a_part_left_by_an_earlier_run_is_continued() {
    let body = sample(250_000);
    let server = serve(vec![("/f", body.clone())], Mode::Ranges);
    let dir = humanity_core::test_temp::dir("fetch_part_left");
    let part = dir.path().join("f.part");
    std::fs::write(&part, &body[..100_000]).expect("plant the part");
    let mut last = 0.0f32;
    let got = to_part(&format!("{}/f", server.base), &part, body.len() as u64, &mut |p| {
        last = p;
        true
    })
    .expect("the part is continued");
    assert_eq!(server.ranges_for("/f"), vec![Some("bytes=100000-".to_string())], "the part's 100000 bytes were fetched again: {:?}", server.ranges_for("/f"));
    assert_eq!(got, Fetched { sha256: sha256_hex(&body), resumed: true, size: body.len() as u64 });
    assert!((last - 1.0).abs() < 1e-6, "the progress counts the bytes already held and reaches the end: {last}");
}

/// A SERVER THAT IGNORES THE RANGE STARTS THE PART OVER: it answers 200 with the whole file, which
/// replaces the part (never appended to it), and the fetch says no old bytes took part.
#[test]
fn a_server_that_ignores_the_range_starts_the_part_over() {
    let body = sample(120_000);
    let server = serve(vec![("/f", body.clone())], Mode::IgnoreRanges);
    let dir = humanity_core::test_temp::dir("fetch_ignored_range");
    let part = dir.path().join("f.part");
    std::fs::write(&part, b"bytes of some other file").expect("plant the part");
    let got = to_part(&format!("{}/f", server.base), &part, 0, &mut |_| true).expect("the whole file arrives");
    assert_eq!(got, Fetched { sha256: sha256_hex(&body), resumed: false, size: body.len() as u64 }, "the whole answer replaced the part");
    assert_eq!(std::fs::read(&part).expect("the part"), body);
}

/// A STOP KEEPS THE PART (a download by itself the phone moved onto mobile data): the fetch answers
/// [`STOPPED`] and leaves what arrived, for the next attempt to continue.
///
/// Seen red 2026-11-28 with the part deleted on a stop, as the phone's download_apk did: "the stop
/// left no part to continue".
#[test]
fn a_stop_keeps_the_part() {
    let body = sample(400_000);
    let server = serve(vec![("/f", body)], Mode::Ranges);
    let dir = humanity_core::test_temp::dir("fetch_stop");
    let part = dir.path().join("f.part");
    let got = to_part(&format!("{}/f", server.base), &part, 0, &mut |_| false);
    assert_eq!(got, Err(STOPPED.to_string()));
    let kept = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    assert!(kept > 0, "the stop left no part to continue");
}

/// A PART AS LONG AS THE FILE IS NOT ASKED FOR MORE (the app ended after the last byte and before the
/// rename): it is judged by its hash as it is, with no request made; and a part longer than the file
/// the server has (416, nothing past the end) is judged the same way, for its hash to refuse.
#[test]
fn a_whole_part_is_judged_as_it_is() {
    let body = sample(50_000);
    let server = serve(vec![("/f", body.clone())], Mode::Ranges);
    let dir = humanity_core::test_temp::dir("fetch_whole_part");
    let part = dir.path().join("f.part");
    std::fs::write(&part, &body).expect("plant the whole part");
    let got = to_part(&format!("{}/f", server.base), &part, body.len() as u64, &mut |_| true).expect("judged as it is");
    assert_eq!(got.sha256, sha256_hex(&body));
    assert!(server.ranges_for("/f").is_empty(), "a whole part was asked for more: {:?}", server.ranges_for("/f"));
    let mut longer = body.clone();
    longer.extend_from_slice(b"more");
    std::fs::write(&part, &longer).expect("plant a longer part");
    let got = to_part(&format!("{}/f", server.base), &part, 0, &mut |_| true).expect("416 is judged as it is");
    assert_eq!(got, Fetched { sha256: sha256_hex(&longer), resumed: true, size: longer.len() as u64 }, "the caller's hash refuses it");
}

/// A 404 IS NOT A DROP: it is answered at once, never tried again.
#[test]
fn a_missing_file_is_not_tried_again() {
    let server = serve(vec![], Mode::Ranges);
    let dir = humanity_core::test_temp::dir("fetch_missing");
    let got = to_part(&format!("{}/nothing", server.base), &dir.path().join("x.part"), 0, &mut |_| true);
    assert!(matches!(&got, Err(e) if e.contains("404")), "{got:?}");
    assert_eq!(server.ranges_for("/nothing").len(), 1, "a 404 was tried again");
}

/// Content-Range reads as servers write it, and a part file's version reads from its name.
#[test]
fn content_range_and_part_names_read_as_written() {
    assert_eq!(content_range("bytes 169000000-169035978/169035979"), Some((169_000_000, 169_035_979)));
    assert_eq!(content_range("bytes 5-9/*"), Some((5, 0)));
    assert_eq!(content_range("items 5-9/10"), None);
    assert_eq!(part_version("HumanityOS-0.1580.0.apk.part", "HumanityOS-", ".apk"), Some("0.1580.0"));
    assert_eq!(part_version("HumanityOS-0.1580.0.apk", "HumanityOS-", ".apk"), None, "not a part");
    assert_eq!(part_version("HumanityOS.exe.update-0.1580.0.part", "HumanityOS.exe.update-", ""), Some("0.1580.0"));
}

/// A SERVER THAT SENDS MORE THAN THE FILE HAS IS STOPPED (2026-11-29, the critic's third look: the
/// project's server, or one edited into mirrors.json, was trusted to send no more than it should): past
/// the size the signed record names, nothing more is taken and the part is dropped.
///
/// Seen red 2026-11-29 with no cap: "a server sent 200000 bytes of a 100000-byte file and they were
/// taken".
#[test]
fn a_server_that_sends_more_than_the_file_has_is_stopped() {
    let body = sample(200_000);
    let server = serve(vec![("/f", body)], Mode::Ranges);
    let dir = humanity_core::test_temp::dir("fetch_over");
    let part = dir.path().join("f.part");
    let got = to_part(&format!("{}/f", server.base), &part, 100_000, &mut |_| true);
    assert!(matches!(&got, Err(e) if e.contains("more than")), "a server sent 200000 bytes of a 100000-byte file and they were taken: {got:?}");
    assert!(!part.exists(), "the part of a server that sent too much was kept");
}

/// A SERVER SLOW TO ANSWER IS WAITED FOR IN A TEST AS IT IS IN THE APP (BUG-561, 2026-12-19): the
/// read limit under test was 400 ms, so a test server's thread that a busy machine left waiting
/// longer failed a download that was meant to succeed ("Could not fetch the release manifest: HTTP
/// error: timeout: per read", the flaky-test log, 2026-12-18). Tests take the app's own limit now.
///
/// Seen red 2026-12-19 with the 400 ms limit back: "a server that answered after 1.5 s was given up
/// on".
#[test]
fn a_server_slow_to_answer_is_waited_for() {
    let body = sample(1000);
    let server = serve(vec![("/f", body.clone())], Mode::Slow);
    let dir = humanity_core::test_temp::dir("fetch_slow");
    let part = dir.path().join("f.part");
    let got = to_part(&format!("{}/f", server.base), &part, 1000, &mut |_| true);
    assert!(got.is_ok(), "a server that answered after {:?} was given up on: {got:?}", crate::updater::test_server::SLOW_ANSWER);
    assert_eq!(server.ranges_for("/f"), vec![None], "one request, answered late, was enough");
}

/// A SERVER GONE SILENT FAILS THE ATTEMPT INSTEAD OF HOLDING THE DOWNLOAD FOREVER (2026-11-29, the
/// critic's third look: ureq has no read timeout of its own): the app's agent carries a read limit,
/// and with one a fetch from a server that answers nothing gives up after the limit and its tries,
/// well within the wait here. The limit is a minute (READ_TIMEOUT), so this fetch uses an agent of
/// its own with a short one (BUG-561: the short limit was every test's until 2026-12-19).
///
/// Seen red 2026-11-29 with the agent's read timeout left off: "the fetch from a silent server never
/// ended"; and 2026-12-19 with it left off `agent`: "the app's agent has no read limit".
#[test]
fn a_server_gone_silent_fails_the_attempt() {
    assert_eq!(agent().config().timeout_per_read(), Some(READ_TIMEOUT), "the app's agent has no read limit");
    let server = serve(vec![("/f", sample(1000))], Mode::Silent);
    let dir = humanity_core::test_temp::dir("fetch_silent");
    let part = dir.path().join("f.part");
    let url = format!("{}/f", server.base);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let quick = crate::net::http::idle_agent(CONNECT_TIMEOUT, std::time::Duration::from_millis(400));
        let _ = tx.send(to_part_with(&quick, &url, &part, 1000, &mut |_| true));
    });
    let got = rx.recv_timeout(std::time::Duration::from_secs(30)).expect("the fetch from a silent server never ended");
    assert!(got.is_err(), "a silent server's fetch succeeded: {got:?}");
}

/// WHAT IS JUDGED IS THE FINISHED FILE, READ BACK FROM THE DISK (BUG-715), whichever way it came: in one
/// go, or carried on from a part; here something else writes into it while the last bytes arrive.
///
/// Seen red 2026-12-23 with the bytes hashed as they arrived: "in one go: the hash is not the file's".
#[test]
fn the_hash_is_the_finished_files_own() {
    let body = sample(300_000);
    let dir = humanity_core::test_temp::dir("fetch_finished");
    for (way, there) in [("in one go", 0), ("carried on", 120_000)] {
        let server = serve(vec![("/f", body.clone())], Mode::Ranges);
        let part = dir.path().join(format!("{there}.part"));
        if there > 0 {
            std::fs::write(&part, &body[..there]).unwrap();
        }
        let mut meddled = false;
        let got = to_part(&format!("{}/f", server.base), &part, body.len() as u64, &mut |share| {
            if share >= 1.0 && !meddled {
                meddled = true;
                std::fs::OpenOptions::new().append(true).open(&part).unwrap().write_all(b"something else").unwrap();
            }
            true
        })
        .unwrap();
        assert!(meddled);
        let file = std::fs::read(&part).unwrap();
        assert_ne!(file, body);
        assert_eq!(got.sha256, sha256_hex(&file), "{way}: the hash is not the file's");
        assert_eq!(got.size, file.len() as u64, "{way}: the size is not the file's");
    }
}

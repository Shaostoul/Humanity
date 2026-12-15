// Child of chat/attach_send.rs (#[path]): something given to HumanityOS (2026-12-11, renamed from
// "offer" 2026-12-12; pages/give_made.rs, docs/design/contributions.md). The details ride in the
// file's own marker, so the promise, the name to show and the fingerprint travel in the one sealed,
// signed message with the key; these hold that the fingerprint names the bytes that were actually
// encrypted, that a gift never goes public, that the Give steps' job is private whatever is on
// screen, and that a hostile marker is cut down before anything shows it.

use super::*;
use crate::net::dm_pq::{build_given_marker, decrypt_attachment, file_marker_given, parse_file_marker, DmAttachment, Given, GIVEN_TITLE_MAX, GIVE_AGREEMENT};

fn given() -> Given {
    Given { agreed: GIVE_AGREEMENT.into(), title: "Live backgrounds".into(), about: "Aquarium and ISS streams as the desktop background.".into(), name: "Big brother".into(), blake3: String::new() }
}

fn job(to: &str, path: &std::path::Path, len: u64) -> AttachJob {
    AttachJob {
        server: "https://chat.example".into(),
        token: "tok".into(),
        filename: "live-backgrounds.tar.gz".into(),
        mime: "application/gzip".into(),
        body: Body::File { path: path.to_path_buf(), len },
        share: false,
        to: Destination::of(to),
        limit: ATTACH_MAX_BYTES,
        clean: false,
        allow_unchecked: false,
    }
}

/// The details arrive in the marker with the BLAKE3 of the very bytes that were encrypted and
/// uploaded, read on the worker (a file changed after it was picked is fingerprinted as sent), and
/// the marker's key opens exactly those bytes. The file changes between picking and sending here on
/// purpose: a hash taken when it was picked would name "first" while "second, later" went.
#[test]
fn a_gift_carries_the_fingerprint_of_the_bytes_it_sent() {
    let path = humanity_core::test_temp::file("given_bytes", "gz");
    std::fs::write(&path, b"\x1f\x8bfirst").unwrap();
    let j = job("dm:abc", &path, 7);
    std::fs::write(&path, b"\x1f\x8bsecond, later").unwrap();
    let mut seen = None;
    let marker = read_and_give(j, given(), |_, _, up| {
        seen = Some(up);
        Ok(FAKE_GIVEN_URL.to_string())
    })
    .expect("the gift goes");
    let up = seen.expect("uploaded");
    assert!(up.encrypted && up.filename == "attachment.enc", "only ciphertext under a neutral name reaches the server");
    let att = parse_file_marker(&marker).expect("still an ordinary file marker to an app that knows nothing of gifts");
    let plain = decrypt_attachment(&up.bytes, &att.k, &att.n).expect("the marker's key opens the upload");
    assert_eq!(plain, b"\x1f\x8bsecond, later", "sent exactly as it is (clean off)");
    let got = file_marker_given(&marker).expect("the marker carries the details");
    assert_eq!(got.blake3, blake3::hash(&plain).to_hex().to_string(), "the fingerprint names the bytes sent");
    assert_eq!((got.title.as_str(), got.name.as_str(), got.agreed.as_str()), ("Live backgrounds", "Big brother", GIVE_AGREEMENT));
}

const FAKE_GIVEN_URL: &str = "/uploads/given.enc";

/// What someone made may hold a secret: it never goes to a public room, and the uploader is never
/// called for one.
#[test]
fn a_gift_never_goes_public() {
    let path = humanity_core::test_temp::file("given_public", "gz");
    std::fs::write(&path, b"\x1f\x8bx").unwrap();
    for room in ["global", "general"] {
        let out = read_and_give(job(room, &path, 3), given(), |_, _, _| panic!("{room}: a gift was uploaded to a public room"));
        assert!(out.is_err(), "{room}");
    }
}

/// The Give steps send from the Donate page, so their job is a direct message's whatever is on
/// screen: encrypted, never shared, sent exactly as it is, and held to the private file limit.
/// Seen red 2026-12-12 with `give_job` taking its destination from the conversation on screen, as
/// `job_for` does: with a public room open the job came out public (`to` Public, `share` free).
#[test]
fn the_give_job_is_private_whatever_is_on_screen() {
    let mut gs = GuiState::default();
    gs.servers.server_url = "https://chat.example".into();
    gs.chat.upload_token = Some(("https://chat.example".into(), "tok".into()));
    gs.chat.chat_active_channel = "global".into();
    let j = give_job(&gs, "live-backgrounds.tar.gz", b"\x1f\x8bx".to_vec()).expect("a job");
    assert!(j.to == Destination::DirectMessage && j.to.encrypts_file(), "private, though a public room is on screen");
    assert!(!j.share && !j.clean, "never shared, sent exactly as it is");
    assert_eq!(j.limit, limit_for(Limits::of(&gs), Destination::DirectMessage));
    let over = vec![0u8; (j.limit + 1) as usize];
    assert!(give_job(&gs, "big.tar.gz", over).is_err(), "over the private file limit");
    gs.chat.upload_token = None;
    assert!(give_job(&gs, "x.tar.gz", vec![1]).is_err(), "not connected: nothing to send with");
}

/// What a marker says is cut to its most before anything shows it, and a marker without an
/// agreement or with a hash of the wrong shape carries no gift at all (an ordinary file card).
#[test]
fn a_hostile_given_marker_is_cut_down_or_refused() {
    let att = DmAttachment { url: FAKE_GIVEN_URL.into(), k: "k".into(), n: "n".into(), name: "x.tar.gz".into(), mime: "application/gzip".into(), size: 1 };
    let hex = "ab".repeat(32);
    let long = Given { title: "t".repeat(10_000), about: "a".repeat(100_000), name: "c".repeat(5_000), blake3: hex.clone(), ..given() };
    let got = file_marker_given(&build_given_marker(&att, &long)).expect("still a gift");
    assert_eq!(got.title.chars().count(), GIVEN_TITLE_MAX);
    assert!(got.about.chars().count() <= crate::net::dm_pq::GIVEN_ABOUT_MAX && got.name.chars().count() <= crate::net::dm_pq::GIVEN_NAME_MAX);
    for bad in [Given { agreed: String::new(), blake3: hex.clone(), ..given() }, Given { blake3: "not-a-hash".into(), ..given() }, Given { blake3: "AB".repeat(32), ..given() }] {
        assert!(file_marker_given(&build_given_marker(&att, &bad)).is_none(), "{bad:?}");
    }
    assert!(file_marker_given(&crate::net::dm_pq::build_file_marker(&att)).is_none(), "a plain file carries no gift");
}

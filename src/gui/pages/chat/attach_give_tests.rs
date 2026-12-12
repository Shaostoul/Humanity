// Child of chat/attach_send.rs (#[path]): a file offered to the project (2026-12-11,
// pages/offer_work.rs, docs/design/contributions.md). The offer rides in the file's own marker, so
// the agreement, the credit and the fingerprint travel in the one sealed, signed message with the
// key; these hold that the fingerprint names the bytes that were actually encrypted, that an offer
// never goes public, and that a hostile marker is cut down before anything shows it.

use super::*;
use crate::net::dm_pq::{build_offer_marker, decrypt_attachment, file_marker_offer, parse_file_marker, DmAttachment, Offer, OFFER_AGREEMENT, OFFER_TITLE_MAX};

fn offer() -> Offer {
    Offer { agreed: OFFER_AGREEMENT.into(), title: "Live backgrounds".into(), about: "Aquarium and ISS streams as the desktop background.".into(), credit: "Big brother".into(), blake3: String::new() }
}

fn job(to: &str, path: &std::path::Path, len: u64) -> AttachJob {
    AttachJob {
        server: "https://chat.example".into(),
        token: "tok".into(),
        filename: "live-backgrounds.zip".into(),
        mime: "application/zip".into(),
        body: Body::File { path: path.to_path_buf(), len },
        share: false,
        to: Destination::of(to),
        limit: ATTACH_MAX_BYTES,
        clean: false,
        allow_unchecked: false,
    }
}

/// The offer arrives in the marker with the BLAKE3 of the very bytes that were encrypted and
/// uploaded, read on the worker (a file changed after it was picked is fingerprinted as sent), and
/// the marker's key opens exactly those bytes. The file changes between picking and sending here on
/// purpose: a hash taken when it was picked would name "first" while "second, later" went.
#[test]
fn an_offer_carries_the_fingerprint_of_the_bytes_it_sent() {
    let path = humanity_core::test_temp::file("offer_bytes", "zip");
    std::fs::write(&path, b"PK\x03\x04first").unwrap();
    let j = job("dm:abc", &path, 9);
    std::fs::write(&path, b"PK\x03\x04second, later").unwrap();
    let mut seen = None;
    let marker = read_and_offer(j, offer(), |_, _, up| {
        seen = Some(up);
        Ok(FAKE_OFFER_URL.to_string())
    })
    .expect("the offer goes");
    let up = seen.expect("uploaded");
    assert!(up.encrypted && up.filename == "attachment.enc", "only ciphertext under a neutral name reaches the server");
    let att = parse_file_marker(&marker).expect("still an ordinary file marker to an app that knows nothing of offers");
    let plain = decrypt_attachment(&up.bytes, &att.k, &att.n).expect("the marker's key opens the upload");
    assert_eq!(plain, b"PK\x03\x04second, later", "sent exactly as it is (clean off)");
    let got = file_marker_offer(&marker).expect("the marker carries the offer");
    assert_eq!(got.blake3, blake3::hash(&plain).to_hex().to_string(), "the fingerprint names the bytes sent");
    assert_eq!((got.title.as_str(), got.credit.as_str(), got.agreed.as_str()), ("Live backgrounds", "Big brother", OFFER_AGREEMENT));
}

const FAKE_OFFER_URL: &str = "/uploads/offer.enc";

/// Code offered to the project may hold a secret: it never goes to a public room, and the uploader
/// is never called for one.
#[test]
fn an_offer_never_goes_public() {
    let path = humanity_core::test_temp::file("offer_public", "zip");
    std::fs::write(&path, b"PK\x03\x04x").unwrap();
    for room in ["global", "general"] {
        let out = read_and_offer(job(room, &path, 5), offer(), |_, _, _| panic!("{room}: an offer was uploaded to a public room"));
        assert!(out.is_err(), "{room}");
    }
}

/// What a marker says is cut to its most before anything shows it, and a marker without an
/// agreement or with a hash of the wrong shape is no offer at all (an ordinary file card).
#[test]
fn a_hostile_offer_marker_is_cut_down_or_refused() {
    let att = DmAttachment { url: FAKE_OFFER_URL.into(), k: "k".into(), n: "n".into(), name: "x.zip".into(), mime: "application/zip".into(), size: 1 };
    let hex = "ab".repeat(32);
    let long = Offer { title: "t".repeat(10_000), about: "a".repeat(100_000), credit: "c".repeat(5_000), blake3: hex.clone(), ..offer() };
    let got = file_marker_offer(&build_offer_marker(&att, &long)).expect("still an offer");
    assert_eq!(got.title.chars().count(), OFFER_TITLE_MAX);
    assert!(got.about.chars().count() <= crate::net::dm_pq::OFFER_ABOUT_MAX && got.credit.chars().count() <= crate::net::dm_pq::OFFER_CREDIT_MAX);
    for bad in [Offer { agreed: String::new(), blake3: hex.clone(), ..offer() }, Offer { blake3: "not-a-hash".into(), ..offer() }, Offer { blake3: "AB".repeat(32), ..offer() }] {
        assert!(file_marker_offer(&build_offer_marker(&att, &bad)).is_none(), "{bad:?}");
    }
    assert!(file_marker_offer(&crate::net::dm_pq::build_file_marker(&att)).is_none(), "a plain file is no offer");
}

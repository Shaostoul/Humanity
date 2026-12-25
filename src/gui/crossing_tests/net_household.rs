//! From net/household.rs's tests: the household permits, their owners named the way the relay names
//! a plot's owner (`relay::storage::plot_owner_id`).

use crate::net::household::*;
use humanity_core::build_permission::{Permit, PermitMay};
use crate::net::dm_pq::CTL_PERMIT;
use crate::net::household::tests::DAY;
use crate::net::household::tests::NOW;
use crate::net::household::tests::SERIAL;
use crate::net::household::tests::SERVER;
use crate::net::household::tests::key;
use humanity_protocol::pq_crypto::DilithiumKeypair;
use humanity_protocol::pq_crypto::PLOT_PERMIT_FIELD_MAX_LEN;
use humanity_protocol::pq_crypto::build_plot_permit;
use humanity_protocol::pq_crypto::derive_dilithium_seed;
use humanity_protocol::pq_crypto::plot_permit_preimage;
use crate::relay::storage::plot_owner_id;
use humanity_core::build_permission::Why;
use crate::net::household::tests::given;
use std::collections::BTreeSet;

/// Their `did:hum:`, as the relay holds plots under it.
fn did(n: u8) -> String {
    plot_owner_id(&key(n))
}

/// The permit to build that `giver` mints at the server its app opened as `aud` for `grantee` on `plot`,
/// running out at `expiry`, minted at `minted`, named `serial`.
fn permit_on(aud: &str, giver: u8, plot: &str, grantee: u8, serial: &str, expiry: u64, minted: u64) -> Permit {
    let sig = build_plot_permit(&[giver; 32], aud, plot, &did(grantee), "build", serial, expiry, minted).expect("minted");
    Permit { issuer: key(giver), aud: aud.into(), plot: plot.into(), grantee: did(grantee), may: PermitMay::Build, serial: serial.into(), expiry, sig }
}

/// [`permit_on`] this server, minted now, named [`SERIAL`].
fn permit(giver: u8, plot: &str, grantee: u8, expiry: u64) -> Permit {
    permit_on(SERVER, giver, plot, grantee, SERIAL, expiry, NOW)
}

/// A permit for the keeping rules, which never look at its signature.
fn unsigned(from: &str, plot: &str, serial: &str, expiry: u64, at: u64) -> HeldPermit {
    let permit = Permit {
        issuer: from.into(),
        aud: SERVER.into(),
        plot: plot.into(),
        grantee: "did:hum:me".into(),
        may: PermitMay::Build,
        serial: serial.into(),
        expiry,
        sig: "c2ln".into(),
    };
    HeldPermit { from: from.into(), permit, at }
}

/// THE PERMIT NOTE (plan section 3.1). Its text is exactly the marker `[[hum:permit:v1]]`
/// followed by the permit's JSON in the order its words are signed; it reads back as the same
/// permit, about 8.6 KB of it (padded to the 16,384 bucket). Each malformed one (not JSON,
/// not a permit, an issuer not hex or over the cap, a signature over the cap, an empty plot, a
/// line break in an id, a grantee over the cap, a serial in capitals, a body over the cap) is
/// read as no permit, yet is still a note, so it is never stored or shown as a message. A
/// text that does not START with the marker is not a note.
/// Seen red 2026-10-12 with the marker spelt `[[hum:permit]]` in dm_pq.rs: "the marker, then
/// the permit's JSON" failed on `"[[hum:permit]]{\"issuer\":\"da0280f47df7e04"`.
#[test]
fn the_permit_note_round_trips_and_a_bad_one_is_still_a_note() {
    let p = permit(1, "r0-32-0", 2, NOW + 30 * DAY);
    let text = note_text(&p);
    assert!(text.starts_with("[[hum:permit:v1]]{\"issuer\":\""), "the marker, then the permit's JSON: {:?}", humanity_core::text::prefix(&text, 40));
    let order: Vec<usize> = ["\"issuer\":", "\"aud\":", "\"plot\":", "\"grantee\":", "\"may\":", "\"serial\":", "\"expiry\":", "\"sig\":"]
        .iter()
        .map(|k| text.find(k).unwrap_or_else(|| panic!("{k} in the note")))
        .collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]), "the fields in the order their words are signed: {order:?}");
    assert!((8_000..NOTE_BODY_MAX_LEN).contains(&text.len()), "a real note is about 8.4 KB: {}", text.len());
    assert!(is_note(&text));
    assert_eq!(parse_note(&text), Some(p.clone()), "it reads back as the permit");

    let with = |f: &dyn Fn(&mut Permit)| {
        let mut q = p.clone();
        f(&mut q);
        note_text(&q)
    };
    let bad: Vec<(&str, String)> = vec![
        ("not JSON", format!("{CTL_PERMIT}{{not json")),
        ("JSON that is not a permit", format!("{CTL_PERMIT}{{\"issuer\":\"aa\"}}")),
        ("an issuer that is not hex", with(&|q| q.issuer = format!("zz{}", q.issuer.get(2..).unwrap_or("")))),
        ("an issuer over the cap", with(&|q| q.issuer = "a".repeat(ISSUER_MAX_LEN + 1))),
        ("a signature over the cap", with(&|q| q.sig = "A".repeat(SIG_MAX_LEN + 1))),
        ("an empty plot", with(&|q| q.plot = String::new())),
        ("a line break in the plot", with(&|q| q.plot = "r0-32-0\np2".into())),
        ("a grantee over the cap", with(&|q| q.grantee = "d".repeat(PLOT_PERMIT_FIELD_MAX_LEN + 1))),
        ("a serial in capitals", with(&|q| q.serial = SERIAL.to_uppercase())),
        ("a body over the cap", with(&|q| {
            q.issuer = "a".repeat(ISSUER_MAX_LEN);
            q.sig = "A".repeat(SIG_MAX_LEN);
        })),
    ];
    for (what, text) in &bad {
        assert!(is_note(text), "{what}: still a note");
        assert_eq!(parse_note(text), None, "{what}: no permit");
    }
    for not in ["hello", " [[hum:permit:v1]]{}", "[[hum:choice:v1]]abc/invite", "[[hum:permit:v2]]{}"] {
        assert!(!is_note(not) && parse_note(not).is_none(), "{not:?} is not a permit note");
    }
}

/// WHO A PERMIT IS KEPT FROM (plan section 3.1). I am Bo; Ada gives me a 30-day permit for
/// her r0-32-0 on this server, and it is kept. Not kept, each for its own reason: the same permit
/// forwarded by Cy (`NotFromItsIssuer`), one she gave Cy (`NotForMe`), one that ran out
/// (`RanOut`), one signed for 92 days (`TooLong`), one whose signature is not one, one whose
/// serial is not the one signed and one whose server address is not the one signed
/// (`DoesNotCheckOut`). Which server an address is stays the relay's to judge (v3, 2026-11-21:
/// a permit names the address its giver's app opened, and the relay refuses one naming another
/// server's), so this side no longer asks whether it knows the server's identity.
/// Seen red 2026-10-12 with the issuer-equals-sender line removed from `judge_arrival`:
/// "a permit Cy forwarded from Ada: Err(DoesNotCheckOut), expected Err(NotFromItsIssuer)" (the
/// signature, checked against the sender's key, still refused it).
#[test]
fn a_permit_is_kept_only_from_its_giver_for_me_on_this_server() {
    use base64::{engine::general_purpose::STANDARD as B64, Engine};
    let (ada_key, me, cy_key) = (key(1), did(2), key(3));
    let (ada, cy) = (ada_key.as_str(), cy_key.as_str());
    let good = permit(1, "r0-32-0", 2, NOW + 30 * DAY);
    let too_long = {
        // Signed by hand, as a modified app could: the minting never makes one past 90 days.
        let mut p = good.clone();
        p.expiry = NOW + 92 * DAY;
        let signer = DilithiumKeypair::from_seed(&derive_dilithium_seed(&[1; 32]));
        p.sig = B64.encode(signer.sign(plot_permit_preimage(SERVER, "r0-32-0", &me, "build", SERIAL, p.expiry).as_bytes()));
        p
    };
    let to_come_in = {
        let sig = build_plot_permit(&[1; 32], SERVER, "r0-32-0", &me, "come_in", SERIAL, NOW + DAY, NOW).expect("minted");
        Permit { may: PermitMay::ComeIn, expiry: NOW + DAY, sig, ..good.clone() }
    };
    let rows: Vec<(&str, Permit, &str, Result<(), Arrival>)> = vec![
        ("Ada's permit, from Ada", good.clone(), ada, Ok(())),
        ("a permit Cy forwarded from Ada", good.clone(), cy, Err(Arrival::NotFromItsIssuer)),
        ("a permit Ada gave Cy", permit(1, "r0-32-0", 3, NOW + DAY), ada, Err(Arrival::NotForMe)),
        ("a permit that ran out", permit_on(SERVER, 1, "r0-32-0", 2, SERIAL, NOW - DAY, NOW - 10 * DAY), ada, Err(Arrival::RanOut)),
        ("a permit signed for 92 days", too_long, ada, Err(Arrival::TooLong)),
        ("a permit to build made out of one to come in", Permit { may: PermitMay::Build, ..to_come_in.clone() }, ada, Err(Arrival::DoesNotCheckOut)),
        ("a permit to come in", to_come_in, ada, Ok(())),
        ("a permit whose signature is not one", Permit { sig: "bm90LWEtc2ln".into(), ..good.clone() }, ada, Err(Arrival::DoesNotCheckOut)),
        (
            "a permit whose serial is not the one signed",
            Permit { serial: "ffeeddccbbaa99887766554433221100".into(), ..good.clone() },
            ada,
            Err(Arrival::DoesNotCheckOut),
        ),
        ("a permit whose server address is not the one signed", Permit { aud: "elsewhere.example".into(), ..good }, ada, Err(Arrival::DoesNotCheckOut)),
    ];
    let mut wrong = Vec::new();
    for (what, p, sender, want) in &rows {
        let got = judge_arrival(p, sender, &me, NOW);
        if got != *want {
            wrong.push(format!("{what}: {got:?}, expected {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// ONE PERMIT PER GIVER AND PLOT, THE ONE GIVEN LATER WINNING (plan section 3.2). Ada's
/// first permit for r0-32-0 is new; one she gave EARLIER, read late from the mailbox, changes
/// nothing even though it runs longer; her renewal replaces the first; the renewal again
/// changes nothing; her r0-30-0 and Cy's r0-32-0 each get a row of their own. Past 64 rows the
/// earliest-ended go.
/// Seen red 2026-10-12 with the comparison in `keep_held` reversed (`later(k, &h)`): "an
/// earlier permit read late" left `Replaced`, right `Unchanged`.
#[test]
fn a_later_permit_replaces_and_an_earlier_one_changes_nothing() {
    let mut held = Vec::new();
    let first = unsigned("ada", "r0-32-0", "11111111111111111111111111111111", NOW + 30 * DAY, 2_000);
    assert_eq!(keep_held(&mut held, first.clone()), Kept::New, "the first");
    let earlier = unsigned("ada", "r0-32-0", "22222222222222222222222222222222", NOW + 90 * DAY, 1_000);
    assert_eq!(keep_held(&mut held, earlier), Kept::Unchanged, "an earlier permit read late");
    assert_eq!(held, vec![first.clone()], "the first still stands");
    let renewal = unsigned("ada", "r0-32-0", "33333333333333333333333333333333", NOW + 60 * DAY, 3_000);
    assert_eq!(keep_held(&mut held, renewal.clone()), Kept::Replaced, "the renewal");
    assert_eq!(keep_held(&mut held, renewal.clone()), Kept::Unchanged, "the renewal again");
    assert_eq!(held, vec![renewal.clone()]);
    assert_eq!(keep_held(&mut held, unsigned("ada", "r0-30-0", SERIAL, NOW + DAY, 4_000)), Kept::New, "her other plot");
    assert_eq!(keep_held(&mut held, unsigned("cy", "r0-32-0", SERIAL, NOW + DAY, 4_000)), Kept::New, "Cy's r0-32-0");
    assert_eq!(held.len(), 3);

    let mut many = Vec::new();
    for i in 0..(HELD_MAX as u64 + 6) {
        keep_held(&mut many, unsigned(&format!("giver{i}"), "r0-32-0", SERIAL, NOW + (i + 1) * DAY, 1));
    }
    assert_eq!(many.len(), HELD_MAX);
    assert!(many.iter().all(|h| h.permit.expiry > NOW + 6 * DAY), "the earliest-ended went");
}

/// A PERMIT TO LIVE THERE STAYS BESIDE A LATER ONE TO DO LESS (docs/design/joined-homes.md, section 5): it is what brings
/// home the things its holder built. Another to live there replaces both, and then nothing older is taken in again.
#[test]
fn a_permit_to_live_there_outlives_a_later_one_to_do_less() {
    let ada = |n: u8, may: PermitMay, at: u64| {
        let mut h = unsigned("ada", "r0-32-0", &format!("{n:02x}").repeat(16), NOW + 30 * DAY, at);
        h.permit.may = may;
        h
    };
    let (live, enter) = (ada(1, PermitMay::Live, 1_000), ada(2, PermitMay::ComeIn, 2_000));
    let mut held = Vec::new();
    assert_eq!((keep_held(&mut held, live.clone()), keep_held(&mut held, enter.clone())), (Kept::New, Kept::New));
    assert_eq!(held, vec![live.clone(), enter.clone()]);
    assert_eq!(keep_held(&mut held, ada(3, PermitMay::Build, 1_500)), Kept::Unchanged, "one given before the last, read late");
    assert_eq!((keep_held(&mut held, live), held.len()), (Kept::Unchanged, 2), "the first again");
    let again = ada(4, PermitMay::Live, 3_000);
    assert_eq!((keep_held(&mut held, again.clone()), held.clone()), (Kept::Replaced, vec![again.clone()]));
    assert_eq!((keep_held(&mut held, enter), held), (Kept::Unchanged, vec![again]), "an older one to do less");
}

/// AN ENDED PERMIT STAYS LISTED FOR THE KEPT DAYS, THEN GOES (plan section 3.2), from both
/// lists: with 30 days kept, one that ended 31 days ago goes, one that ended 29 days ago
/// stays ("ran out on <date>"), and a standing one stays.
/// Seen red 2026-10-12 with `prune` skipping the given list: "given" left `["31", "29",
/// "live"]`, right `["29", "live"]`.
#[test]
fn ended_permits_leave_both_lists_after_the_kept_days() {
    let ends = [("31", NOW - 31 * DAY), ("29", NOW - 29 * DAY), ("live", NOW + DAY)];
    let mut held: Vec<HeldPermit> = ends.iter().map(|(from, e)| unsigned(from, "r0-32-0", SERIAL, *e, 1)).collect();
    let mut gave: Vec<GivenPermit> = ends.iter().map(|(to, e)| given(to, "r0-30-0", &format!("{:0>32}", to.len()), *e, GivenState::Taken)).collect();
    prune(&mut held, &mut gave, NOW, 30);
    assert_eq!(held.iter().map(|h| h.from.as_str()).collect::<Vec<_>>(), ["29", "live"], "held");
    assert_eq!(gave.iter().map(|g| g.to.as_str()).collect::<Vec<_>>(), ["29", "live"], "given");
}

/// WHAT THIS SESSION MAY USE (plan sections 3.2 and 3.7). Of the permits held, only one the
/// relay said works, for a plot of this ship that is not my own, and not run out, is usable:
/// here r0-32-0. Not r0-38-0 (still being checked), r0-28-0 (refused), r0-40-0 (ran out since the check), r0-30-0 (my
/// own plot) or p99 (not on this ship). r0-46-0, whose permit is to come in, is one to walk into and not one to
/// build on. And a given permit sent before a restart, whose send
/// is no longer in memory, reads as unconfirmed; one still on its way reads as on its way.
/// Seen red 2026-10-12 with the verdict filter removed from `usable_plots`: left `{"p1",
/// "p3", "p4", "p6"}`, right `{"p1"}`.
#[test]
fn only_a_working_permit_for_a_plot_of_this_ship_is_usable() {
    let mut hh = Household { my_plot: Some("r0-30-0".into()), ..Default::default() };
    let rows = [
        ("r0-32-0", NOW + DAY, Some(Verdict::Works)),
        ("r0-38-0", NOW + DAY, Some(Verdict::Checking)),
        ("r0-28-0", NOW + DAY, Some(Verdict::Refused(Why::PermitNotFromHolder))),
        ("r0-40-0", NOW - 1, Some(Verdict::Works)),
        ("r0-30-0", NOW + DAY, Some(Verdict::Works)),
        ("p99", NOW + DAY, Some(Verdict::Works)),
        ("r0-24-0", NOW + DAY, None),
        ("r0-46-0", NOW + DAY, Some(Verdict::Works)),
    ];
    let mut held: Vec<HeldPermit> = rows.iter().map(|(plot, expiry, _)| unsigned("ada", plot, SERIAL, *expiry, 1)).collect();
    held.last_mut().expect("r0-46-0's").permit.may = PermitMay::ComeIn;
    for (h, (_, _, v)) in held.iter().zip(rows.iter()) {
        if let Some(v) = v {
            hh.verdicts.insert(PermitKey::of(h), Judged { verdict: *v, at: 0.0 });
        }
    }
    let on_ship = |p: &str| p != "p99";
    assert_eq!(hh.usable_plots(&held, PermitMay::ComeIn, on_ship, NOW), BTreeSet::from(["r0-32-0", "r0-46-0"].map(String::from)), "to walk into");
    assert_eq!(hh.usable_plots(&held, PermitMay::Build, on_ship, NOW), BTreeSet::from(["r0-32-0".to_string()]), "to build on");

    let gone = given("bo", "r0-30-0", SERIAL, NOW + DAY, GivenState::OnItsWay { reference: "before-restart".into() });
    assert_eq!(hh.given_state(&gone), GivenState::Unconfirmed, "its send is not in memory any more");
    hh.on_their_way.push(PermitPut {
        reference: "now".into(),
        peer: "bo".into(),
        plot: "r0-30-0".into(),
        serial: SERIAL.into(),
        expiry: NOW + DAY,
        days: 1,
        self_copy: serde_json::Value::Null,
        at: std::time::Instant::now(),
    });
    let sent = given("bo", "r0-30-0", SERIAL, NOW + DAY, GivenState::OnItsWay { reference: "now".into() });
    assert_eq!(hh.given_state(&sent), sent.state, "still on its way");
}

//! The organisation door's relay half (handlers/door.rs; D2, D5 and D10 of
//! docs/reference/research/2026-12-08-org-round8/design.md), driven through `handle_dm_put`,
//! `handle_dm_fetch` and the `cert_*` handlers against a real database, as the other handler tests
//! are. The storage rules of the organisation rows are in storage/org_rows_tests.rs. Each test was
//! seen red first; the message it printed is in its comment.

use super::*;
use crate::relay::handlers::msg_handlers::{handle_dm_fetch, handle_dm_put};
use crate::relay::handlers::reach::DmAsk;
use crate::relay::storage::Storage;
use humanity_protocol::pq_crypto::{build_org_pass, org_pass_serial};

fn fresh_state(tag: &str) -> Arc<RelayState> {
    Arc::new(RelayState::new(Storage::open_temp(&format!("door_{tag}"))))
}

fn block<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Runtime::new().expect("tokio rt").block_on(f)
}

/// A real Dilithium identity: (BIP39 seed, public key hex).
fn identity(seed_byte: u8) -> (Vec<u8>, String) {
    let seed = vec![seed_byte; 32];
    let dil = humanity_protocol::pq_crypto::derive_dilithium_seed(&seed);
    (seed, hex::encode(humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&dil).public_key()))
}

/// A syntactically valid v2 envelope of about `bytes` bytes (the relay cannot check more).
fn envelope_of(bytes: usize) -> String {
    serde_json::json!({ "v": 2, "ek_ct_b64": "QUJD", "nonce_b64": "REVG", "ct_b64": "A".repeat(bytes) }).to_string()
}

const ORG: &str = "the door tests' organisation";

/// Ada (the recipient, who gives the pass) and Bo (the member who sends), both an hour old, Ada's
/// message audience at its default ("friends": Bo is no friend of hers, so without the door Bo's
/// note is refused).
struct Pair {
    ada_seed: Vec<u8>,
    ada: String,
    bo: String,
}

fn pair(st: &Arc<RelayState>) -> Pair {
    let (ada_seed, ada) = identity(21);
    let (_, bo) = identity(22);
    for (name, key) in [("Ada", &ada), ("Bo", &bo)] {
        st.db.register_name(name, key).unwrap();
        st.db
            .conn
            .lock()
            .unwrap()
            .execute("UPDATE registered_names SET registered_at = registered_at - 3600000 WHERE public_key = ?1", rusqlite::params![key])
            .unwrap();
    }
    Pair { ada_seed, ada, bo }
}

/// Ada's pass for Bo, good through `until`, minted as on relay day `minted` (the app mints from the
/// relay's day; a test can pretend another).
fn pass(st: &Arc<RelayState>, p: &Pair, until: i64, minted: i64) -> String {
    let aud = crate::relay::audience::test_pass_audience(st);
    let serial = org_pass_serial(&p.ada_seed, ORG, &p.bo);
    build_org_pass(&p.ada_seed, &aud, &p.ada, &p.bo, &serial, until, minted).expect("a pass")
}

/// What one put did.
#[derive(Debug, Default)]
struct Heard {
    stored: bool,
    /// None for `dm_put_ok`, Some(reason) for `dm_put_refused`.
    answer: Option<Option<String>>,
    /// The `dm_new` as the recipient's socket reads it.
    dm_new: Option<serde_json::Value>,
    reach_refused: usize,
    /// The `door_spent` a `dm_put_ok` stated (a door note's), as the sender's socket reads it.
    door_spent: Option<u64>,
}

fn put(st: &Arc<RelayState>, from: &str, to: &str, content: String, door: DoorPut) -> Heard {
    let mut rx = st.broadcast_tx.subscribe();
    let before = st.db.mailbox_fetch(to, 0, 10_000).unwrap().len();
    block(handle_dm_put(st, from, to.to_string(), content, None, DmAsk::Ordinary, Some("r1".into()), None, door));
    let mut heard = Heard { stored: st.db.mailbox_fetch(to, 0, 10_000).unwrap().len() > before, ..Heard::default() };
    while let Ok(msg) = rx.try_recv() {
        match &msg {
            RelayMessage::DmPutOk { .. } => {
                heard.answer = Some(None);
                heard.door_spent = serde_json::to_value(&msg).unwrap()["door_spent"].as_u64();
            }
            RelayMessage::DmPutRefused { reason, .. } => heard.answer = Some(Some(reason.clone())),
            RelayMessage::DmNew { .. } => heard.dm_new = Some(serde_json::to_value(&msg).unwrap()),
            RelayMessage::ReachRefused { sender, .. } if sender == from => heard.reach_refused += 1,
            _ => {}
        }
    }
    heard
}

fn through(org_pass: &str) -> DoorPut {
    DoorPut { org_pass: Some(org_pass.to_string()), ..DoorPut::default() }
}

/// THE PASS IS CHECKED, AND WHAT IT CHECKED GOES BACK (D2). Without the door Bo's note is refused
/// at Ada's default audience; with her pass it comes in free (no stranger's knock spent), the row
/// keeps door, serial and until, and `dm_new` carries `"door":"org","pass":<serial>,"until":<day>`.
/// An ordinary DM's `dm_new` carries none of the three.
/// Seen red 2026-12-09 with `door::check` answering `Ok(None)` for every put (the door shut): "the
/// pass lets the note in / left: Some(Some(\"reach\")) / right: Some(None)".
#[test]
fn a_valid_pass_lets_the_note_in_and_its_mark_goes_back() {
    let st = fresh_state("valid");
    let p = pair(&st);
    let today = today();
    let plain = put(&st, &p.bo, &p.ada, envelope_of(10), DoorPut::default());
    assert_eq!(plain.answer, Some(Some("reach".into())), "without the door, Ada's default audience refuses Bo");
    let heard = put(&st, &p.bo, &p.ada, envelope_of(10), through(&pass(&st, &p, today + 180, today)));
    assert_eq!(heard.answer, Some(None), "the pass lets the note in");
    let serial = org_pass_serial(&p.ada_seed, ORG, &p.bo);
    let new = heard.dm_new.expect("delivered live");
    assert_eq!((new["door"].as_str(), new["pass"].as_str(), new["until"].as_i64()), (Some("org"), Some(serial.as_str()), Some(today + 180)), "{new}");
    let rows = st.db.mailbox_fetch(&p.ada, 0, 10).unwrap();
    assert_eq!(rows[0].door, Some(DoorMark { door: "org".into(), serial: Some(serial), until: Some(today + 180) }));
    // An ordinary DM (Ada lets anyone write now) carries no door field at all.
    st.db.set_reach_settings(&p.ada, &[("message", "anyone")]).unwrap();
    let ordinary = put(&st, &p.bo, &p.ada, envelope_of(10), DoorPut::default()).dm_new.expect("delivered");
    assert!(ordinary.get("door").is_none() && ordinary.get("pass").is_none() && ordinary.get("until").is_none(), "{ordinary}");
}

/// EXPIRED, FAR-FUTURE AND WITHDRAWN PASSES ARE REFUSED; A RENEWAL UNDER THE SAME SERIAL IS
/// ACCEPTED AND ONE WITHDRAWAL COVERS IT (D1, D2, D5). The day window is the relay's: an `until`
/// before today is refused, today plus 187 (180 and the slack) is accepted, plus 188 refused. A
/// refused pass refuses as reach, telling the sender as any reach refusal does, even where the
/// recipient's audience would have let an ordinary DM in (the door decides alone).
/// Seen red 2026-12-09 with the withdrawal check left out of `org_pass_of`: "a withdrawn pass is
/// refused / left: Some(None) / right: Some(Some(\"reach\"))".
#[test]
fn expired_far_and_withdrawn_passes_are_refused_and_a_renewal_shares_its_withdrawal() {
    let st = fresh_state("refused");
    let p = pair(&st);
    let today = today();
    let note = |pass_text: String| {
        st.dm_rate.forget(&p.bo);
        put(&st, &p.bo, &p.ada, envelope_of(10), through(&pass_text))
    };
    let expired = note(pass(&st, &p, today - 1, today - 10));
    assert_eq!((expired.answer, expired.reach_refused), (Some(Some("reach".into())), 1), "an expired pass is refused, the sender told");
    assert_eq!(note(pass(&st, &p, today + 188, today + 8)).answer, Some(Some("reach".into())), "a pass past today plus 187 is refused");
    assert_eq!(note(pass(&st, &p, today + 187, today + 7)).answer, Some(None), "today plus 187 is within the slack");
    // A renewal: the same serial, a later until. Both versions come in.
    assert_eq!(note(pass(&st, &p, today + 30, today)).answer, Some(None), "the 30-day invitation pass");
    assert_eq!(note(pass(&st, &p, today + 180, today)).answer, Some(None), "its renewal, under the same serial");
    // One withdrawal (a switch) covers both.
    let serial = org_pass_serial(&p.ada_seed, ORG, &p.bo);
    st.db.withdraw_org_pass(&p.ada, &serial, OrgKind::Switch, None, today).unwrap();
    assert_eq!(note(pass(&st, &p, today + 30, today)).answer, Some(Some("reach".into())), "a withdrawn pass is refused");
    assert_eq!(note(pass(&st, &p, today + 180, today)).answer, Some(Some("reach".into())), "and its renewal with it");
    // Refused as reach even where an ordinary DM would come in.
    st.db.set_reach_settings(&p.ada, &[("message", "anyone")]).unwrap();
    assert_eq!(note(pass(&st, &p, today + 180, today)).answer, Some(Some("reach".into())), "the door decides alone");
    // A pass Ada gave someone else is no pass for Bo.
    let (_, cy) = identity(23);
    let aud = crate::relay::audience::test_pass_audience(&st);
    let cy_serial = org_pass_serial(&p.ada_seed, ORG, &cy);
    let for_cy = build_org_pass(&p.ada_seed, &aud, &p.ada, &cy, &cy_serial, today + 100, today).unwrap();
    st.db.set_reach_settings(&p.ada, &[("message", "friends")]).unwrap();
    assert_eq!(note(for_cy).answer, Some(Some("reach".into())), "a pass is checked against the signed-in sender");
}

/// T4 AND T8 STILL APPLY (D2): a muted sender is refused with a pass; and the DM rate, a burst of
/// 8 then 1 a second, holds door notes as any DM.
/// Seen red 2026-12-09 with the mute check in `deposit_dm` skipped for a put carrying a pass: "a
/// muted sender is refused / left: Some(None) / right: Some(Some(\"other\"))"; and with the rate
/// check skipped for door notes: "the ninth note in a burst waits / left: Some(None) / right:
/// Some(Some(\"rate\"))".
#[test]
fn mute_and_the_rate_still_hold_door_notes() {
    let st = fresh_state("mute_rate");
    let p = pair(&st);
    let today = today();
    let ok = pass(&st, &p, today + 180, today);
    // The limiter's clock stopped, as dm_rate_tests.rs stops it: each put checks a Dilithium3 pass,
    // and on a loaded machine a refill landed between two puts (2026-12-09, `just test-lib` beside
    // two builds: "the ninth note in a burst waits" failed, then passed alone).
    st.dm_rate.freeze();
    for i in 0..8 {
        assert_eq!(put(&st, &p.bo, &p.ada, envelope_of(10), through(&ok)).answer, Some(None), "burst note {i}");
    }
    assert_eq!(put(&st, &p.bo, &p.ada, envelope_of(10), through(&ok)).answer, Some(Some("rate".into())), "the ninth note in a burst waits");
    st.dm_rate.forget(&p.bo);
    st.db.mute_user(&p.bo, "Bo").unwrap();
    assert_eq!(put(&st, &p.bo, &p.ada, envelope_of(10), through(&ok)).answer, Some(Some("other".into())), "a muted sender is refused");
}

/// THE BYTE BUDGET (D2): at most `door_day_mib` of door notes a day from one sender, then
/// `door_budget`; self-copies and ordinary DMs spend none of it; another sender has their own.
/// Seen red 2026-12-09 with `door::spend` returning Ok for everything: "past the day's MiB:
/// door_budget / left: Some(None) / right: Some(Some(\"door_budget\"))".
#[test]
fn the_door_byte_budget_refuses_past_a_day() {
    let st = fresh_state("budget");
    let p = pair(&st);
    let mut s = st.db.get_server_settings().unwrap();
    s.door_day_mib = 1;
    st.db.set_server_settings(&s, "admin").unwrap();
    let today = today();
    let ok = pass(&st, &p, today + 180, today);
    let note = |door: DoorPut, to: &str| {
        st.dm_rate.forget(&p.bo);
        put(&st, &p.bo, to, envelope_of(100_000), door)
    };
    for i in 0..10 {
        assert_eq!(note(through(&ok), &p.ada).answer, Some(None), "door note {i} of ten, about 1,000,000 bytes in all");
        let own = note(DoorPut { door: Some("org".into()), ..DoorPut::default() }, &p.bo);
        assert!(own.stored, "self-copy {i}");
    }
    assert_eq!(note(through(&ok), &p.ada).answer, Some(Some("door_budget".into())), "past the day's MiB: door_budget");
    // An ordinary DM is not the door's: Ada lets anyone write, and it still goes.
    st.db.set_reach_settings(&p.ada, &[("message", "anyone")]).unwrap();
    assert_eq!(note(DoorPut::default(), &p.ada).answer, Some(None), "an ordinary DM spends none of the door's budget");
    // Another day starts again.
    assert!(st.reach.door.spend(&p.bo, 1, today + 1, 1024 * 1024), "a new day, a new budget");
}

/// SELF-COPIES ARE MARKED, AND PASS NOTES KEEP 30 DAYS (D2, D7): a self-copy with `"door":"org"`
/// is stored and delivered as a door note without a pass; a note marked `carries_pass` is stored
/// as `org-pass` (it waits the DM lifetime, storage/dms.rs) and delivered as "org". The fetch page
/// carries each item's mark, and the relay's day as `today`.
/// Seen red 2026-12-09 with the self-copy's door word ignored: "a self-copy is marked / left: None
/// / right: Some(\"org\")"; and with the page's `today` written as 0: "the relay's day in every
/// page / left: Some(0) / right: Some(20796)".
#[test]
fn self_copies_and_pass_notes_are_marked_and_the_page_states_today() {
    let st = fresh_state("marks");
    let p = pair(&st);
    let today = today();
    let own = put(&st, &p.bo, &p.bo, envelope_of(10), DoorPut { door: Some("org".into()), ..DoorPut::default() });
    let new = own.dm_new.expect("delivered to Bo's other devices");
    assert_eq!(new["door"].as_str(), Some("org"), "a self-copy is marked");
    assert!(new.get("pass").is_none(), "a self-copy needs no pass");
    let carrying = DoorPut { org_pass: Some(pass(&st, &p, today + 180, today)), carries_pass: true, ..DoorPut::default() };
    assert_eq!(put(&st, &p.bo, &p.ada, envelope_of(10), carrying).answer, Some(None));
    let stored = st.db.mailbox_fetch(&p.ada, 0, 10).unwrap();
    assert_eq!(stored[0].door.as_ref().map(|d| d.door.as_str()), Some("org-pass"), "a pass note is kept as org-pass");
    // The fetch page: each item's mark, and today.
    let mut rx = st.broadcast_tx.subscribe();
    block(handle_dm_fetch(&st, &p.ada, 0, Some("f1".into())));
    let page = std::iter::from_fn(|| rx.try_recv().ok()).find(|m| matches!(m, RelayMessage::DmBatch { .. })).expect("a page");
    let page = serde_json::to_value(&page).unwrap();
    assert_eq!(page["today"].as_i64(), Some(today), "the relay's day in every page");
    assert_eq!(page["messages"][0]["door"].as_str(), Some("org"), "a pass note delivers as an org note: {page}");
    assert_eq!(page["messages"][0]["until"].as_i64(), Some(today + 180));
}

/// THE PAGE STATES THE DAY'S DOOR BUDGET (BUG-499; D2 of the round-8 design, v16): beside `today`,
/// every `dm_batch` carries `door_day_mib` as the admin set it, so an app reckons its reserve against
/// this relay's real budget (a quarter of it, at most 64 MiB), never a constant of its own.
/// Seen red 2026-12-09 with the page's field left at 0 (`day_mib` answering 0, as the build sent
/// none): "assertion `left == right` failed: the default, stated / left: Some(0) / right:
/// Some(256)".
#[test]
fn the_page_states_the_door_budget() {
    let st = fresh_state("budget_stated");
    let p = pair(&st);
    let fetch = |r: &str| {
        let mut rx = st.broadcast_tx.subscribe();
        block(handle_dm_fetch(&st, &p.ada, 0, Some(r.into())));
        let page = std::iter::from_fn(|| rx.try_recv().ok()).find(|m| matches!(m, RelayMessage::DmBatch { .. })).expect("a page");
        serde_json::to_value(&page).unwrap()
    };
    assert_eq!(fetch("f1")["door_day_mib"].as_i64(), Some(256), "the default, stated");
    let mut s = st.db.get_server_settings().unwrap();
    s.door_day_mib = 64;
    st.db.set_server_settings(&s, "admin").unwrap();
    assert_eq!(fetch("f2")["door_day_mib"].as_i64(), Some(64), "the admin's 64 MiB, stated in the page");
}

/// THE KEY'S DOOR BYTES SPENT TODAY ARE STATED (the delivery critic's finding 5, BUG-504): each door
/// note's `dm_put_ok` states the bytes the sender's key spent through the door today, every device
/// of it together, and so does every `dm_batch` page the key fetches; an ordinary DM's answer
/// carries exactly type and ref.
/// Seen red 2026-12-10 with nothing stated (the build): "assertion `left == right` failed: the
/// first door note's answer states it / left: None / right: Some(100057)".
#[test]
fn the_keys_door_bytes_spent_today_are_stated() {
    let st = fresh_state("spent_stated");
    let p = pair(&st);
    let today = today();
    let ok = pass(&st, &p, today + 180, today);
    let note = |door: DoorPut| {
        st.dm_rate.forget(&p.bo);
        put(&st, &p.bo, &p.ada, envelope_of(100_000), door)
    };
    let len = envelope_of(100_000).len() as u64;
    assert_eq!(note(through(&ok)).door_spent, Some(len), "the first door note's answer states it");
    assert_eq!(note(through(&ok)).door_spent, Some(2 * len), "the second's, both notes (every device's count is the key's)");
    st.db.set_reach_settings(&p.ada, &[("message", "anyone")]).unwrap();
    assert_eq!(note(DoorPut::default()).door_spent, None, "an ordinary DM's answer states nothing");
    let mut rx = st.broadcast_tx.subscribe();
    block(handle_dm_fetch(&st, &p.bo, 0, Some("f1".into())));
    let page = std::iter::from_fn(|| rx.try_recv().ok()).find(|m| matches!(m, RelayMessage::DmBatch { .. })).expect("a page");
    assert_eq!(serde_json::to_value(&page).unwrap()["door_spent"].as_u64(), Some(2 * len), "and the sender's page states the same count");
}

/// THE BUDGET MAP IS NEVER CLEARED (BUG-500; D2, v16): at 100,000 senders, a new sender evicts the
/// one that spent least today, and a heavy spender's count is kept (it stays refused past its day's
/// budget). Clearing the map reset every budget on demand for anyone able to sign in 100,000 keys.
/// Seen red 2026-12-09 with the build's `map.clear()` at the bound: "assertion failed: the heavy
/// spender's count is kept: refused past its budget".
/// (2026-12-10, the delivery critic's finding 10, BUG-509) The map keys a sender by the 32-byte
/// BLAKE3 hash of its key, and at the bound one pass evicts the smallest tenth, so the next tenth of
/// new senders come in with no scan at all.
/// Seen red 2026-12-10 with one sender evicted per new sender (the build): "assertion `left ==
/// right` failed: one pass evicts the smallest tenth / left: 100000 / right: 90001".
#[test]
fn the_budget_map_evicts_the_smallest_spender() {
    let budget = DoorBudget::default();
    let today = today();
    let limit = 1_000;
    assert!(budget.spend("heavy", 990, today, limit));
    for i in 0..DOOR_BUDGET_KEYS_MAX - 2 {
        assert!(budget.spend(&format!("k{i}"), 5 + (i % 7) as u64, today, limit));
    }
    assert!(budget.spend("least", 1, today, limit));
    assert_eq!(budget.holds("least"), (DOOR_BUDGET_KEYS_MAX, true), "set up: the map is full");
    // The map is full: one more sender comes in.
    assert!(budget.spend("newcomer", 5, today, limit));
    assert!(!budget.spend("heavy", 20, today, limit), "the heavy spender's count is kept: refused past its budget");
    assert_eq!(budget.spent_today("heavy", today), 990, "and its count stated as it is");
    let (len, least) = budget.holds("least");
    assert_eq!(len, DOOR_BUDGET_KEYS_MAX - DOOR_BUDGET_KEYS_MAX / 10 + 1, "one pass evicts the smallest tenth");
    assert!(!least && budget.holds("newcomer").1 && budget.holds("heavy").1, "the smallest spender was evicted");
    // The next new senders come in with no eviction until the map is full again.
    for i in 0..DOOR_BUDGET_KEYS_MAX / 10 - 1 {
        assert!(budget.spend(&format!("n{i}"), 5, today, limit));
    }
    assert_eq!(budget.holds("heavy"), (DOOR_BUDGET_KEYS_MAX, true), "a tenth of new senders fit before the next pass");
}

/// THE WIRE (D2, D5): `dm_put` reads `org_pass`, `door` and `carries_pass` as top-level fields;
/// `cert_revoke` with `org` answers `cert_revoked` with the kind and `org_until`; `cert_list` gives
/// the key its own rows with the relay's day; `cert_restore` names the kind and answers what it did;
/// a removal without a tag is refused; with 4,096 switches a new row is refused as `full`.
/// Seen red 2026-12-09 with `handle_org_revoke` returning false (every withdrawal a friendship
/// one): "an org withdrawal answers its kind and day / left: None / right: Some(\"switch\")".
#[test]
fn the_cert_frames_and_the_put_fields() {
    let put_frame: RelayMessage = serde_json::from_value(serde_json::json!({
        "type": "dm_put", "to": "k", "content": "c", "org_pass": "{}", "door": "org", "carries_pass": true
    }))
    .unwrap();
    let RelayMessage::DmPut { door, .. } = put_frame else { panic!("a dm_put") };
    assert_eq!(door, DoorPut { org_pass: Some("{}".into()), door: Some("org".into()), carries_pass: true });

    let st = fresh_state("frames");
    let (_, ada) = identity(31);
    let serial = "ab".repeat(16);
    let heard = |raw: serde_json::Value, revoke: bool| -> Vec<serde_json::Value> {
        let mut rx = st.broadcast_tx.subscribe();
        if revoke {
            block(crate::relay::handlers::friend_passes::handle_cert_revoke(&st, &ada, &raw));
        } else if raw["type"] == "cert_list" {
            handle_cert_list(&st, &ada);
        } else {
            handle_cert_restore(&st, &ada, &raw);
        }
        std::iter::from_fn(|| rx.try_recv().ok())
            .filter_map(|m| match &m {
                RelayMessage::CertRevoked { to, .. } | RelayMessage::CertRows { to, .. } | RelayMessage::CertRestored { to, .. } | RelayMessage::CertRefused { to, .. } | RelayMessage::Private { to, .. } if to == &ada => {
                    let mut v = serde_json::to_value(&m).unwrap();
                    v["to_key"] = to.clone().into();
                    Some(v)
                }
                _ => None,
            })
            .collect()
    };
    let today = today();
    let got = heard(serde_json::json!({ "type": "cert_revoke", "serial": serial, "org": "switch" }), true);
    assert_eq!(got[0]["org"].as_str(), Some("switch"), "an org withdrawal answers its kind and day: {got:?}");
    assert_eq!(got[0]["org_until"].as_i64(), Some(today + 187));
    assert_eq!(st.db.friend_cert_withdrawals_of(&ada), 0, "not a friendship withdrawal");
    let refused = heard(serde_json::json!({ "type": "cert_revoke", "serial": "cd".repeat(16), "org": "removal" }), true);
    assert_eq!(refused[0]["type"].as_str(), Some("private"), "a removal without its tag is refused: {refused:?}");
    let rows = heard(serde_json::json!({ "type": "cert_list" }), false);
    assert_eq!(rows[0]["type"], "cert_rows");
    assert_eq!(rows[0]["today"].as_i64(), Some(today));
    assert_eq!(rows[0]["rows"], serde_json::json!([{ "serial": serial, "org": "switch", "org_until": today + 187 }]));
    assert!(rows[0].get("to").is_none(), "the key is routing, never sent");
    let back = heard(serde_json::json!({ "type": "cert_restore", "serial": serial, "org": "switch" }), false);
    assert_eq!((back[0]["type"].as_str(), back[0]["org"].as_str(), back[0]["kept"].is_null()), (Some("cert_restored"), Some("switch"), true));
    assert!(st.db.org_rows_of(&ada, today).is_empty(), "turned back on");
    // 4,096 switches: a new one is refused as full.
    let fp = st.db.friend_pass_withdrawal_fingerprint(&ada);
    st.db.with_conn_mut(|conn| {
        let tx = conn.transaction().unwrap();
        for i in 0..crate::relay::storage::ORG_ROWS_MAX {
            tx.execute(
                "INSERT INTO friend_cert_revocations (issuer_fingerprint, serial, revoked_day, org, org_until) VALUES (?1, ?2, ?3, 'switch', ?4)",
                rusqlite::params![fp, format!("{i:032x}"), today, today + 187],
            )
            .unwrap();
        }
        tx.commit().unwrap();
    });
    let full = heard(serde_json::json!({ "type": "cert_revoke", "serial": "ef".repeat(16), "org": "switch" }), true);
    assert_eq!((full[0]["type"].as_str(), full[0]["reason"].as_str()), (Some("cert_refused"), Some("full")), "{full:?}");
}

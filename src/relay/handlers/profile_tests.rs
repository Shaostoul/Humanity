// Child of profile.rs (#[path], so `use super::*` reaches everything it has): the profile
// field `accepts_files`, who a person accepts files in messages from (2026-10-11,
// docs/design/files-showcase.md "Files on the sender's device and in messages, exact", part 3),
// the person's own copy, and what the lookups show. Was msg_handlers_profile_tests.rs, a child of
// msg_handlers.rs, until the profile handlers moved to profile.rs (2026-10-12, BUG-191 Wave 0).
//
// Since BUG-191 a save no longer writes the copy kept for other servers (the person's own app
// signs it after the save), so a test that looks the profile up at /api/profile/{key} without
// going through the signing stores a copy itself. The tests at the end (BUG-191 Wave 1A, plan
// 3.3, 3.5 and 3.9) go through it: a save asks each device, the test plays the person's app
// (`app_signs`, what both apps do with an own copy that asks), and a fake linked server
// (`link_a_server`) receives what is passed on. Those tests need real keys: a copy is asked for
// and kept only for a key with the shape people's keys have (3,904 hex characters).

use super::*;
use humanity_protocol::pq_crypto::{derive_dilithium_seed, DilithiumKeypair};
use humanity_protocol::profile_copy::{is_withdrawal, next_copy_time, public_copy, sign_copy, verify_copy, withdrawal, PublicCopy};
use crate::relay::relay::{FederatedConnection, Peer, RelayState};
use crate::relay::storage::{now_millis, Storage};
use serde_json::{json, Value};

/// A privacy map that lists the person (BUG-241, 2026-11-03: only the word "listed" lists, so a
/// test about a listed person's copy says it; before, a map without the key listed).
const LISTED: &str = r#"{"directory":"listed"}"#;
/// Listed, with the location kept for friends.
const LISTED_LOCATION_PRIVATE: &str = r#"{"directory":"listed","location":"private"}"#;

fn fresh_state() -> Arc<RelayState> {
    Arc::new(RelayState::new(Storage::open_temp("profile_files")))
}

fn block<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Runtime::new().expect("tokio rt").block_on(f)
}

/// `key` signed in as `name` (a profile is saved under the socket's display name).
fn sign_in(st: &Arc<RelayState>, key: &str, name: &str) {
    st.db.register_name(name, key).unwrap();
    st.db.join_server(key, name).unwrap();
    online_as(st, key, name);
}

/// `key`'s socket is open and shows `name`, registered or not (a placeholder name is not).
fn online_as(st: &Arc<RelayState>, key: &str, name: &str) {
    block(async {
        st.peers.write().await.insert(
            key.to_string(),
            Peer { public_key_hex: key.to_string(), display_name: Some(name.to_string()), upload_token: None, conn_id: 1 },
        );
    });
}

/// `device` linked to `owner`'s name with a link code (its own key under the name), and online.
fn link_device(st: &Arc<RelayState>, name: &str, owner: &str, device: &str) {
    let code = st.db.create_link_code(name, owner).unwrap().expect("test setup: a code for a name its maker holds");
    assert_eq!(st.db.redeem_link_code(&code, device).unwrap().as_deref(), Some(name), "test setup: the device is linked");
    st.db.join_server(device, name).unwrap();
    online_as(st, device, name);
}

/// A person's key as their app has it: the Dilithium3 key of the seed `[seed; 32]`.
/// The row of whoever goes by `name`, as the member list has it.
fn member_named(st: &Arc<RelayState>, name: &str) -> Option<crate::relay::handlers::member_list::MemberRow> {
    use crate::relay::handlers::member_list::{Ask, View};
    let ask = Ask::Named { names: vec![name.to_string()], start: String::new() };
    match block(View::of([0; 16]).answer(st, ask)) {
        Some(RelayMessage::MembersNamed { mut rows, .. }) => rows.pop(),
        other => panic!("not the answer: {other:?}"),
    }
}

fn key_of(seed: u8) -> String {
    hex::encode(DilithiumKeypair::from_seed(&derive_dilithium_seed(&[seed; 32])).public_key())
}

/// A server this one is linked with: a fake link whose frames land in the returned receiver.
fn link_a_server(st: &Arc<RelayState>, id: &str) -> tokio::sync::mpsc::UnboundedReceiver<String> {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let link = FederatedConnection { tx, server_id: id.to_string(), server_name: id.to_string(), trust_tier: 1, connected_at: Instant::now() };
    block(async { st.federation_connections.write().await.insert(id.to_string(), link) });
    rx
}

/// The `profile_gossip` frames a linked server has received since last asked: on their own (a
/// link's catch-up) or carried by a numbered frame (federation_log.rs, since 2026-10-22).
fn gossip_got(rx: &mut tokio::sync::mpsc::UnboundedReceiver<String>) -> Vec<Value> {
    let mut got = Vec::new();
    while let Ok(text) = rx.try_recv() {
        let frame: Value = serde_json::from_str(&text).expect("a frame is JSON");
        let frame = if frame["type"] == "fed_event" { frame["event"].clone() } else { frame };
        if frame["type"] == "profile_gossip" {
            got.push(frame);
        }
    }
    got
}

/// The person's own copy among `sent` for `key` (the one carrying the privacy map), as the wire
/// carries it.
fn own_copy_for(sent: &[RelayMessage], key: &str) -> Value {
    sent.iter()
        .map(|m| serde_json::to_value(m).unwrap())
        .find(|w| w["type"] == "profile_data" && w["target"] == key && w.get("privacy").is_some())
        .unwrap_or_else(|| panic!("no own copy for {}: {sent:?}", humanity_core::text::prefix(&key, 8)))
}

/// What the person's app does with an own copy that asks (plan 3.10 and 3.11): the public copy of
/// the frame's name and fields under its privacy map (a field the frame leaves out is empty),
/// dated after the newest seen, signed with the seed `[seed; 32]`. Returns `(at, signature)`.
fn app_signs(frame: &Value, seed: u8, last_here: u64) -> (u64, String) {
    let s = |k: &str| frame[k].as_str().unwrap_or("").to_string();
    let copy = public_copy(&s("name"), &s("bio"), &s("avatar_url"), &s("banner_url"), &s("socials"), &s("pronouns"), &s("location"), &s("website"), &s("privacy"));
    let at = next_copy_time(now_millis(), frame["signed_at"].as_u64().unwrap_or(0), last_here);
    (at, sign_copy(&[seed; 32], &key_of(seed), &copy, at))
}

/// `key` sends `profile_sign`; what the relay sent (to people) while handling it.
fn send_sign(st: &Arc<RelayState>, key: &str, at: u64, signature: &str) -> Vec<RelayMessage> {
    let mut rx = st.broadcast_tx.subscribe();
    block(handle_profile_sign(st, key, at, signature.to_string()));
    let mut out = Vec::new();
    while let Ok(m) = rx.try_recv() {
        out.push(m);
    }
    out
}

/// The copy a gossip frame carries.
fn copy_in(frame: &Value) -> PublicCopy {
    let s = |k: &str| frame[k].as_str().unwrap_or("").to_string();
    PublicCopy {
        name: s("name"),
        bio: s("bio"),
        avatar_url: s("avatar_url"),
        banner_url: s("banner_url"),
        socials: s("socials"),
        pronouns: s("pronouns"),
        location: s("location"),
        website: s("website"),
    }
}

/// `GET /api/profile/{key}`: the status and the body.
fn lookup(st: &Arc<RelayState>, key: &str) -> (axum::http::StatusCode, Value) {
    use axum::extract::{Path, State};
    use axum::response::IntoResponse;
    let resp = block(crate::relay::api::get_signed_profile(State(st.clone()), Path(key.to_string()))).into_response();
    let status = resp.status();
    let bytes = block(axum::body::to_bytes(resp.into_body(), usize::MAX)).unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

/// `key` sends `frame`, the JSON an app writes, parsed as the relay parses it; what the relay
/// sent while handling it. `last` is the socket's profile rate-limit slot.
fn send_with(st: &Arc<RelayState>, key: &str, frame: serde_json::Value, last: &mut Option<Instant>) -> Vec<RelayMessage> {
    let mut rx = st.broadcast_tx.subscribe();
    let msg: RelayMessage = serde_json::from_value(frame).expect("a profile frame parses");
    block(async {
        match msg {
            RelayMessage::ProfileUpdate { bio, socials, avatar_url, banner_url, pronouns, location, website, privacy, accepts_files, socials_for_friends, links_base } => {
                handle_profile_update(st, key, last, bio, socials, avatar_url, banner_url, pronouns, location, website, privacy, accepts_files, socials_for_friends, links_base).await
            }
            RelayMessage::ProfileRequest { name, friend_cert } => handle_profile_request(st, key, name, friend_cert).await,
            _ => panic!("not a profile frame"),
        }
    });
    let mut out = Vec::new();
    while let Ok(m) = rx.try_recv() {
        out.push(m);
    }
    out
}

/// As `send_with`, from a socket that has not updated its profile before (the 30-second limit is
/// not what these tests are about).
fn send(st: &Arc<RelayState>, key: &str, frame: serde_json::Value) -> Vec<RelayMessage> {
    send_with(st, key, frame, &mut None)
}

/// Each ProfileData in `sent`: (who it is for, `accepts_files` as the wire carries it).
fn profile_datas(sent: &[RelayMessage]) -> Vec<(Option<String>, Option<String>)> {
    sent.iter()
        .filter(|m| matches!(m, RelayMessage::ProfileData { .. }))
        .map(|m| {
            let wire = serde_json::to_value(m).unwrap();
            let target = wire["target"].as_str().map(str::to_string);
            (target, wire["accepts_files"].as_str().map(str::to_string))
        })
        .collect()
}

/// The notices in `sent` for `key`.
fn notices(sent: &[RelayMessage], key: &str) -> Vec<String> {
    sent.iter()
        .filter_map(|m| match m {
            RelayMessage::Private { to, message } if to == key => Some(message.clone()),
            _ => None,
        })
        .collect()
}

fn some(word: &str) -> Option<String> {
    Some(word.to_string())
}

/// The copy for other servers of what this server stored for `name`, as the person's app signs it
/// after the echo of their save (a save no longer writes one: BUG-191).
fn signed_copy_of(st: &Arc<RelayState>, name: &str) -> PublicCopy {
    let (bio, socials, avatar, banner, pronouns, location, website, privacy) =
        st.db.get_profile_extended(name).unwrap().expect("a stored profile");
    public_copy(name, &bio, &avatar, &banner, &socials, &pronouns, &location, &website, &privacy)
}

/// A profile update that names the word stores it, and every profile answer carries it on the
/// wire: both ProfileData the update sends (the public one and the person's own), another
/// person's `profile_request` (no friendship pass needed: it is published so a stranger's app can
/// say so first), and the answer for someone with no profile at all (the default).
///
/// Seen red 2026-10-11 with `None` passed for the word to `save_profile_extended` in
/// `handle_profile_update`: "the update's two ProfileData carry the word: [(None,
/// Some(\"friends\")), (Some(\"ann_key\"), Some(\"friends\"))]".
#[test]
fn a_profile_update_sets_it_and_every_profile_answer_carries_it() {
    let st = fresh_state();
    sign_in(&st, "ann_key", "Ann");
    sign_in(&st, "bob_key", "Bob");

    let sent = send(&st, "ann_key", serde_json::json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "accepts_files": "anyone" }));
    let datas = profile_datas(&sent);
    assert_eq!(datas, vec![(None, some("anyone")), (some("ann_key"), some("anyone"))], "the update's two ProfileData carry the word: {datas:?}");
    assert!(notices(&sent, "ann_key").is_empty(), "{:?}", notices(&sent, "ann_key"));
    assert_eq!(st.db.accepts_files_of("Ann"), "anyone");

    let answer = send(&st, "bob_key", serde_json::json!({ "type": "profile_request", "name": "Ann" }));
    assert_eq!(profile_datas(&answer), vec![(some("bob_key"), some("anyone"))], "a stranger's profile_request is answered with it");

    let answer = send(&st, "ann_key", serde_json::json!({ "type": "profile_request", "name": "Bob" }));
    assert_eq!(profile_datas(&answer), vec![(some("ann_key"), some("friends"))], "no profile at all answers the default");
}

/// A word that is not one of the three (here a capital letter, as a careless app might send)
/// REFUSES THE WHOLE UPDATE with a notice that names the word and the three it may be, and
/// changes nothing: the stored word and the rest of the profile stay, no ProfileData goes out.
/// The refusal does not spend the 30-second limit, so the corrected update goes through at once.
///
/// Seen red 2026-10-11 with the word check taken out of `handle_profile_update` (the storage
/// still refused it, with its general "Failed to save profile."): "the notice names the word and
/// the three: [\"Failed to save profile.\"]".
#[test]
fn a_word_that_is_not_one_of_the_three_refuses_the_whole_update() {
    let st = fresh_state();
    sign_in(&st, "ann_key", "Ann");
    send(&st, "ann_key", serde_json::json!({ "type": "profile_update", "bio": "first", "socials": "{}", "accepts_files": "nobody" }));

    let mut last = None;
    let sent = send_with(&st, "ann_key", serde_json::json!({ "type": "profile_update", "bio": "second", "socials": "{}", "accepts_files": "Friends" }), &mut last);
    let told = notices(&sent, "ann_key");
    assert!(
        told.len() == 1 && told[0].contains("not saved") && told[0].contains("\"Friends\"") && told[0].contains("nobody, friends, anyone"),
        "the notice names the word and the three: {told:?}"
    );
    assert!(profile_datas(&sent).is_empty(), "nothing was sent as saved");
    assert_eq!(st.db.accepts_files_of("Ann"), "nobody", "the stored word stays");
    assert_eq!(st.db.get_profile("Ann").unwrap().map(|p| p.0).as_deref(), Some("first"), "and so does the rest");

    let sent = send_with(&st, "ann_key", serde_json::json!({ "type": "profile_update", "bio": "second", "socials": "{}", "accepts_files": "friends" }), &mut last);
    assert_eq!(profile_datas(&sent).len(), 2, "the corrected update goes through at once: {:?}", notices(&sent, "ann_key"));
    assert_eq!(st.db.accepts_files_of("Ann"), "friends");
}

/// An older app (v0.1485.1 and before) sends a profile update without the field: the rest of the
/// profile saves, the stored word is KEPT, and the answers carry the kept word. Someone whose
/// first profile comes from an older app gets the default.
///
/// Seen red 2026-10-11 with the upsert's `COALESCE(?10, accepts_files)` changed to
/// `COALESCE(?10, ?11)` (not sent resets to the default): "an older app's update keeps the
/// word: [(None, Some(\"friends\")), (Some(\"ann_key\"), Some(\"friends\"))]".
#[test]
fn an_older_apps_update_without_the_field_keeps_the_stored_word() {
    let st = fresh_state();
    sign_in(&st, "ann_key", "Ann");
    sign_in(&st, "cy_key", "Cy");
    send(&st, "ann_key", serde_json::json!({ "type": "profile_update", "bio": "first", "socials": "{}", "accepts_files": "nobody" }));

    let older = |bio: &str| serde_json::json!({ "type": "profile_update", "bio": bio, "socials": "{}" });
    let sent = send(&st, "ann_key", older("changed by an older app"));
    let datas = profile_datas(&sent);
    assert_eq!(datas, vec![(None, some("nobody")), (some("ann_key"), some("nobody"))], "an older app's update keeps the word: {datas:?}");
    assert_eq!(st.db.accepts_files_of("Ann"), "nobody");
    assert_eq!(st.db.get_profile("Ann").unwrap().map(|p| p.0).as_deref(), Some("changed by an older app"), "the rest saved");

    let sent = send(&st, "cy_key", older("new here"));
    assert_eq!(profile_datas(&sent), vec![(None, some("friends")), (some("cy_key"), some("friends"))], "a first profile from an older app takes the default");
}

/// The two HTTP lookups that carry profile fields carry it too: `/api/members/{key}`, and
/// `/api/profile/{key}` for a key with an account on this server. A profile gossiped from
/// another server (no account here) is answered without it: this server does not know.
///
/// Seen red 2026-10-11 with the `accepts_files` lookup taken out of `api::get_signed_profile`:
/// "the signed profile of a local account carries it: null".
#[test]
fn the_member_and_profile_lookups_carry_it() {
    use axum::extract::{Path, State};
    use axum::response::IntoResponse;
    let st = fresh_state();
    sign_in(&st, "ann_key", "Ann");
    send(&st, "ann_key", serde_json::json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "privacy": LISTED, "accepts_files": "nobody" }));
    let now = crate::relay::storage::now_millis();
    st.db.store_signed_profile("ann_key", &signed_copy_of(&st, "Ann"), now, "sig").unwrap();
    let far = PublicCopy { name: "Far".into(), bio: "from a peer server".into(), socials: "{}".into(), ..Default::default() };
    st.db.store_signed_profile("far_key", &far, now, "sig").unwrap();

    let body = |resp: axum::response::Response| -> serde_json::Value {
        let bytes = block(axum::body::to_bytes(resp.into_body(), usize::MAX)).unwrap();
        serde_json::from_slice(&bytes).unwrap()
    };
    let member = block(crate::relay::api::get_member_by_key(State(st.clone()), Path("ann_key".to_string()))).expect("a listed member");
    assert_eq!(member.0["accepts_files"], "nobody", "the member lookup carries it: {}", member.0);

    let signed = body(block(crate::relay::api::get_signed_profile(State(st.clone()), Path("ann_key".to_string()))).into_response());
    assert_eq!(signed["accepts_files"], "nobody", "the signed profile of a local account carries it: {}", signed["accepts_files"]);

    let far = body(block(crate::relay::api::get_signed_profile(State(st.clone()), Path("far_key".to_string()))).into_response());
    assert_eq!(far["bio"], "from a peer server");
    assert!(far.get("accepts_files").is_none(), "a gossiped profile is answered without it: {far}");
}

/// The person's privacy map rides THEIR OWN copy (the echo of their save, `target` = their key),
/// so their other apps can send the whole profile back (a profile update is saved whole,
/// BUG-194); the public copy and an answer to anyone else never carry it (their own request is
/// answered with it: `asking_for_your_own_profile_gets_your_complete_copy`).
///
/// Seen red 2026-10-11 with the own copy's `privacy` put back to `None` in
/// `handle_profile_update`: "the own copy carries the privacy map: [(None, None), (Some(\"ann_key\"),
/// None)]".
#[test]
fn only_the_persons_own_copy_carries_their_privacy_map() {
    let st = fresh_state();
    sign_in(&st, "ann_key", "Ann");
    sign_in(&st, "bob_key", "Bob");
    let privacy = r#"{"directory":"unlisted","location":"friends"}"#;
    let sent = send(&st, "ann_key", serde_json::json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "location": "Lisbon", "privacy": privacy }));
    let wires: Vec<(Option<String>, Option<String>)> = sent
        .iter()
        .filter(|m| matches!(m, RelayMessage::ProfileData { .. }))
        .map(|m| {
            let w = serde_json::to_value(m).unwrap();
            (w["target"].as_str().map(str::to_string), w["privacy"].as_str().map(str::to_string))
        })
        .collect();
    assert_eq!(wires, vec![(None, None), (some("ann_key"), some(privacy))], "the own copy carries the privacy map: {wires:?}");

    let answer = send(&st, "bob_key", serde_json::json!({ "type": "profile_request", "name": "Ann" }));
    let w = serde_json::to_value(&answer[0]).unwrap();
    assert_eq!(w["type"], "profile_data");
    assert!(w.get("privacy").is_none(), "an answer to someone else never carries it: {w}");
}

/// A "<" IN A BIO IS A LETTER LIKE ANY OTHER (BUG-755): every word is kept, and no page is handed a tag. Until
/// 2026-12-25 "I <3 cats" was kept as "I ".
#[test]
fn a_bio_keeps_every_word_and_holds_no_tag() {
    let st = fresh_state();
    sign_in(&st, "ann_key", "Ann");
    for (said, kept) in [
        ("I <3 cats", "I <3 cats"),
        ("5 < 6 and 7 > 2 <", "5 < 6 and 7 > 2 <"),
        ("a<b, so c", "a< b, so c"),
        ("<b>bold</b> <!-- x --> <?x", "< b>bold< /b> < !-- x --> < ?x"),
        ("<<img src=x onerror=alert(1)>", "<< img src=x onerror=alert(1)>"),
    ] {
        for bio in [said, kept] {
            send(&st, "ann_key", serde_json::json!({ "type": "profile_update", "bio": bio, "socials": "{}" }));
            assert_eq!(st.db.get_profile("Ann").unwrap().map(|p| p.0).as_deref(), Some(kept), "{bio}");
        }
    }
}

/// The bio limit is 280 CHARACTERS, as the refusal says: a bio in Greek (two bytes a letter) of 200
/// letters saves; 281 characters do not.
///
/// Seen red 2026-10-11 with the limit counted in bytes (as it was): "200 Greek letters save" failed.
#[test]
fn the_bio_limit_counts_characters() {
    let st = fresh_state();
    sign_in(&st, "ann_key", "Ann");
    let greek: String = std::iter::repeat('α').take(200).collect();
    let sent = send(&st, "ann_key", serde_json::json!({ "type": "profile_update", "bio": greek, "socials": "{}" }));
    assert!(notices(&sent, "ann_key").is_empty(), "200 Greek letters save: {:?}", notices(&sent, "ann_key"));
    assert_eq!(st.db.get_profile("Ann").unwrap().map(|p| p.0).as_deref(), Some(greek.as_str()));
    let long: String = std::iter::repeat('a').take(281).collect();
    let sent = send(&st, "ann_key", serde_json::json!({ "type": "profile_update", "bio": long, "socials": "{}" }));
    assert!(notices(&sent, "ann_key").iter().any(|n| n.contains("Bio too long")), "281 characters do not");
}

/// The own copy reaches every device signed in under the name, a linked one with its own key
/// included, so its next save does not undo this one (the relay review of 2026-10-11).
///
/// Seen red 2026-10-11 with the echo sent to the saving key alone: "the linked phone gets the own
/// copy" failed.
#[test]
fn the_persons_own_copy_reaches_each_of_their_devices() {
    let st = fresh_state();
    sign_in(&st, "ann_key", "Ann");
    let code = st.db.create_link_code("Ann", "ann_key").unwrap().expect("test setup: a code for a name its maker holds");
    assert_eq!(st.db.redeem_link_code(&code, "ann_phone").unwrap().as_deref(), Some("Ann"), "test setup: the phone is linked");
    let sent = send(&st, "ann_key", serde_json::json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "privacy": "{\"directory\":\"unlisted\"}" }));
    let own: Vec<String> = sent
        .iter()
        .map(|m| serde_json::to_value(m).unwrap())
        .filter(|w| w["type"] == "profile_data" && w.get("privacy").is_some())
        .filter_map(|w| w["target"].as_str().map(str::to_string))
        .collect();
    assert!(own.contains(&"ann_key".to_string()), "the saving device gets it: {own:?}");
    assert!(own.contains(&"ann_phone".to_string()), "the linked phone gets the own copy: {own:?}");
}

/// Asking for your OWN profile (an app that switched to this server without a fresh connect has had
/// no own copy from it) gets the complete copy, privacy map and private fields included; someone
/// else asking gets neither; a person with no profile here gets an empty one with an empty map.
///
/// Seen red 2026-10-11 without the own-profile answer in `handle_profile_request`: "her own
/// request is answered with her privacy map" failed.
#[test]
fn asking_for_your_own_profile_gets_your_complete_copy() {
    let st = fresh_state();
    sign_in(&st, "ann_key", "Ann");
    sign_in(&st, "bob_key", "Bob");
    let privacy = r#"{"location":"private"}"#;
    send(&st, "ann_key", serde_json::json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "location": "Lisbon", "privacy": privacy }));

    let answer = send(&st, "ann_key", serde_json::json!({ "type": "profile_request", "name": "Ann" }));
    let w = serde_json::to_value(&answer[0]).unwrap();
    assert_eq!(w["privacy"], privacy, "her own request is answered with her privacy map: {w}");
    assert_eq!(w["location"], "Lisbon", "and the field she keeps for friends");
    assert_eq!(w["target"], "ann_key");

    let answer = send(&st, "bob_key", serde_json::json!({ "type": "profile_request", "name": "Ann" }));
    let w = serde_json::to_value(&answer[0]).unwrap();
    assert!(w.get("privacy").is_none() && w.get("location").is_none(), "Bob gets neither: {w}");

    let answer = send(&st, "bob_key", serde_json::json!({ "type": "profile_request", "name": "Bob" }));
    let w = serde_json::to_value(&answer[0]).unwrap();
    assert_eq!((w["privacy"].as_str(), w["bio"].as_str()), (Some("{}"), Some("")), "no profile yet: an empty copy: {w}");
}

/// A field the person keeps for friends stays out of the HTTP lookups anyone can call
/// (`/api/members/{key}` and `/api/profile/{key}`) and out of the copy kept for other servers;
/// a public one is shown. Also a copy cached before this rule is answered by the privacy map as
/// it is now.
///
/// Since BUG-191 the copy for other servers is the person's app's signed public copy of what was
/// stored, which this test stores itself (2026-10-12).
///
/// Seen red 2026-10-11 with the lookups as they were (the relay review of that day): "the member
/// lookup leaves out a private location" failed with "Lisbon".
#[test]
fn private_fields_stay_out_of_the_lookups() {
    use axum::extract::{Path, State};
    use axum::response::IntoResponse;
    let st = fresh_state();
    sign_in(&st, "ann_key", "Ann");
    send(&st, "ann_key", serde_json::json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "location": "Lisbon", "pronouns": "she", "privacy": LISTED_LOCATION_PRIVATE }));
    let kept = signed_copy_of(&st, "Ann");
    assert_eq!(kept.location, "", "the copy for other servers leaves it out");
    let now = crate::relay::storage::now_millis();
    st.db.store_signed_profile("ann_key", &kept, now, "sig").unwrap();
    let body = |resp: axum::response::Response| -> serde_json::Value {
        let bytes = block(axum::body::to_bytes(resp.into_body(), usize::MAX)).unwrap();
        serde_json::from_slice(&bytes).unwrap()
    };
    let member = block(crate::relay::api::get_member_by_key(State(st.clone()), Path("ann_key".to_string()))).expect("a member");
    assert_eq!(member.0["location"], "", "the member lookup leaves out a private location: {}", member.0);
    let signed = body(block(crate::relay::api::get_signed_profile(State(st.clone()), Path("ann_key".to_string()))).into_response());
    assert_eq!(signed["location"], "", "the profile lookup too: {signed}");
    assert_eq!(signed["pronouns"], "she", "a public field is shown");

    // A copy cached before the rule, still holding the location.
    let older = PublicCopy { location: "Lisbon".to_string(), ..kept };
    st.db.store_signed_profile("ann_key", &older, now + 1, "sig").unwrap();
    let signed = body(block(crate::relay::api::get_signed_profile(State(st.clone()), Path("ann_key".to_string()))).into_response());
    assert_eq!(signed["location"], "", "an older cached copy is answered by the map as it is now");
}

// `a_copy_for_someone_no_longer_here_leaves_out_the_private_fields` (2026-10-11) was deleted on
// 2026-10-12 (BUG-191 Wave 0): it stored this server's own UNSIGNED copy of someone with no account
// here and checked that /api/profile/{key} left out their friends-only fields. That case can no
// longer arise: the save stores no copy, the storage refuses an unsigned one, and the open drops
// the old unsigned rows (storage/signed_profiles.rs). Every copy held now is a public copy its
// owner signed, which leaves those fields out before it is signed.

/// The person's own copy says whether this server holds a profile for them (`stored`): false in
/// the answer to their own request when there is none yet (its words are defaults, so their app
/// sends its own "Accept files from" there), true once there is one, in that answer and on the
/// echo of a save; never on a copy for anyone else (BUG-200, the review of 2026-10-12).
///
/// Seen red 2026-10-12 with the own request's answer always `stored: Some(true)`: "no profile
/// here yet: stored false" failed.
#[test]
fn the_own_copy_says_whether_a_profile_is_stored_here() {
    let st = fresh_state();
    sign_in(&st, "ann_key", "Ann");
    sign_in(&st, "bob_key", "Bob");
    let stored_of = |sent: &[RelayMessage]| -> Vec<(Option<String>, Option<bool>)> {
        sent.iter()
            .filter(|m| matches!(m, RelayMessage::ProfileData { .. }))
            .map(|m| {
                let w = serde_json::to_value(m).unwrap();
                (w["target"].as_str().map(str::to_string), w["stored"].as_bool())
            })
            .collect()
    };
    let ask = serde_json::json!({ "type": "profile_request", "name": "Ann" });
    assert_eq!(stored_of(&send(&st, "ann_key", ask.clone())), vec![(some("ann_key"), Some(false))], "no profile here yet: stored false");
    assert_eq!(stored_of(&send(&st, "bob_key", ask.clone())), vec![(some("bob_key"), None)], "never on an answer to someone else");

    let echo = send(&st, "ann_key", serde_json::json!({ "type": "profile_update", "bio": "hi", "socials": "{}" }));
    assert_eq!(stored_of(&echo), vec![(None, None), (some("ann_key"), Some(true))], "the echo of a save: stored, on the own copy only");
    assert_eq!(stored_of(&send(&st, "ann_key", ask.clone())), vec![(some("ann_key"), Some(true))], "a profile here now: stored true");
    assert_eq!(stored_of(&send(&st, "bob_key", ask)), vec![(some("bob_key"), None)]);
}

// ── The copy for other servers: asked, checked, kept, passed on (BUG-191 Wave 1A) ──

/// (who it is for, `sign_now`, `signed_at`) of each ProfileData in `sent`, sorted.
fn asks_in(sent: &[RelayMessage]) -> Vec<(Option<String>, Option<bool>, Option<u64>)> {
    let mut asks: Vec<_> = sent
        .iter()
        .filter(|m| matches!(m, RelayMessage::ProfileData { .. }))
        .map(|m| {
            let w = serde_json::to_value(m).unwrap();
            (w["target"].as_str().map(str::to_string), w["sign_now"].as_bool(), w["signed_at"].as_u64())
        })
        .collect();
    asks.sort();
    asks
}

/// A SAVE ASKS EACH OF THE PERSON'S DEVICES TO SIGN: Ann's laptop and her linked phone (a key of
/// its own under her name) both get `sign_now` and `signed_at: 0` (nothing held yet); the public
/// copy everyone gets carries neither. Once the laptop's copy is kept, a save that changes nothing
/// anyone may see (here only who she accepts files from) does not ask the laptop again, but still
/// asks the phone, whose key has no copy yet.
///
/// Seen red 2026-10-12 with the echo's `sign_now` left `None`: "each device is asked: [(None,
/// None, None), (Some(\"9bb07f42\"), None, Some(0)), (Some(\"cc2f9782\"), None, Some(0))]" (the
/// message cuts keys to 8 characters).
#[test]
fn a_save_asks_each_of_the_persons_devices_to_sign() {
    let st = fresh_state();
    let (ann, phone) = (key_of(7), key_of(8));
    sign_in(&st, &ann, "Ann");
    link_device(&st, "Ann", &ann, &phone);

    let sent = send(&st, &ann, json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "privacy": LISTED, "location": "Lisbon" }));
    let mut expected = vec![(None, None, None), (Some(ann.clone()), Some(true), Some(0)), (Some(phone.clone()), Some(true), Some(0))];
    expected.sort();
    let got = asks_in(&sent);
    assert!(got == expected, "each device is asked: {:?}", got.iter().map(|(t, s, a)| (t.as_deref().map(|k| humanity_core::text::prefix(&k, 8)), *s, *a)).collect::<Vec<_>>());

    let (at, sig) = app_signs(&own_copy_for(&sent, &ann), 7, 0);
    send_sign(&st, &ann, at, &sig);
    assert!(st.db.get_signed_profile(&ann).unwrap().is_some(), "test setup: the laptop's copy is kept");

    let sent = send(&st, &ann, json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "privacy": LISTED, "location": "Lisbon", "accepts_files": "anyone" }));
    let mut expected = vec![(None, None, None), (Some(ann.clone()), Some(false), Some(at)), (Some(phone.clone()), Some(true), Some(0))];
    expected.sort();
    assert!(asks_in(&sent) == expected, "nothing anyone may see changed: the laptop is not asked again");
}

/// A PLACEHOLDER NAME KEEPS NO PROFILE, AND NOBODY READS ANOTHER'S PRIVATE FIELDS THROUGH ONE
/// (2026-11-29, the critic's review; until then "a name nobody registered is never asked" let a
/// socket showing "Player" save). A placeholder name ("Player", "DesktopUser_1234") is registered to
/// nobody, and its one profile row was shared by everyone signed in under it: connecting handed over
/// its location, privacy map and links kept for friends, and a save could wipe them. Now a save
/// under it is refused in plain words and changes nothing; connecting under it hands over no copy;
/// asking for it shows only what anyone may see. A registered name shown by a socket whose key it is
/// not registered to is the same: not that socket's to save or read. Its owner still gets hers.
///
/// Seen red 2026-11-29 with the registration check taken out of `own_copy_on_connect`: "connecting
/// as Player hands over the location kept for friends" failed; and with `save_refusal_for_name`
/// answering None: "a save under Player is refused in words" failed (left [], right the notice).
#[test]
fn a_placeholder_name_keeps_no_profile_and_hands_over_nothing() {
    let st = fresh_state();
    let kept = r#"{"links":[{"url":"https://www.facebook.com/someone"}]}"#;
    // A row under "Player" from before the fix: whoever was signed in under it saved there.
    st.db.save_profile_extended("Player", "earlier", "{}", "", "", "", "Lisbon", "", r#"{"location":"private"}"#, None, Some(kept)).unwrap();
    let stranger = key_of(9);
    for name in ["Player", "DesktopUser_4321"] {
        online_as(&st, &stranger, name);
        assert!(own_copy_on_connect(&st, name, &stranger).is_none(), "connecting as {name} hands over the location kept for friends");
        let sent = send(&st, &stranger, json!({ "type": "profile_update", "bio": "mine now", "socials": "{}", "socials_for_friends": "{}" }));
        let said = notices(&sent, &stranger);
        assert!(said.len() == 1 && said[0].contains("placeholder name") && said[0].contains("Settings > Account"), "a save under {name} is refused in words: {said:?}");
        assert!(profile_datas(&sent).is_empty(), "no copy goes out for a refused save under {name}");
    }
    let row = st.db.get_profile_extended("Player").unwrap().expect("the old row");
    assert_eq!((row.0.as_str(), row.5.as_str()), ("earlier", "Lisbon"), "nothing saved over it");
    assert_eq!(st.db.socials_for_friends_of("Player").unwrap(), kept, "nor wiped");
    let answer = send(&st, &stranger, json!({ "type": "profile_request", "name": "Player" }));
    let answer: Vec<Value> = answer.iter().map(|m| serde_json::to_value(m).unwrap()).filter(|w| w["type"] == "profile_data").collect();
    assert_eq!(answer.len(), 1);
    for private in ["privacy", "location", "socials_for_friends"] {
        assert!(answer[0].get(private).is_none(), "asking for Player shows {private}: {}", answer[0]);
    }

    // A registered name, shown by a socket whose key it is not registered to.
    let ann = key_of(10);
    sign_in(&st, &ann, "Ann");
    let mine = send(&st, &ann, json!({ "type": "profile_update", "bio": "hers", "socials": "{}", "location": "Porto", "privacy": r#"{"location":"private"}"# }));
    assert!(notices(&mine, &ann).is_empty(), "{:?}", notices(&mine, &ann));
    online_as(&st, &stranger, "Ann");
    assert!(own_copy_on_connect(&st, "Ann", &stranger).is_none(), "Ann's copy is not the stranger's");
    let said = notices(&send(&st, &stranger, json!({ "type": "profile_update", "bio": "taken", "socials": "{}" })), &stranger);
    assert!(said.len() == 1 && said[0].contains("not registered to your key"), "{said:?}");
    assert_eq!(st.db.get_profile_extended("Ann").unwrap().unwrap().0, "hers");
    let hers = serde_json::to_value(own_copy_on_connect(&st, "Ann", &ann).expect("Ann gets her own copy")).unwrap();
    assert_eq!(hers["location"], "Porto", "with what she keeps for friends");
}

/// The one-time code in a `/link` answer, or None when it made none.
fn code_in(said: &str) -> Option<String> {
    said.split("Link code: ").nth(1).and_then(|rest| rest.split_whitespace().next()).map(str::to_string)
}

/// /LINK MAKES A CODE ONLY FOR A NAME THE KEY HOLDS, AND NO CODE OUTLIVES ITS MAKER'S HOLD
/// (2026-11-29, the second critic's review). `/link` made a code for whatever name the socket showed,
/// so a socket signed in as "Player" linked a device into it, registering the placeholder; redeeming
/// it never asked. Now: `/link` under a placeholder or a name registered to another key makes no code
/// and says why in words; a code row under a placeholder from before the fix links nothing; a code
/// made before its maker's device was revoked, or before an admin released the name, links nothing.
/// Ann's own `/link` still links her phone through the redeem the relay runs.
///
/// Seen red 2026-11-29 with the hold check taken out of `create_link_code`: "/link as Player makes
/// no code" failed; with the whole guard taken out of `redeem_link_code_on`: "an old code under
/// Player links nothing" failed (left Linked("Player")); and with only its hold check taken out and
/// the link-code delete out of `tidy_released_name`: "a code made before the laptop was revoked
/// links nothing" failed (left Linked("Ann")).
#[test]
fn a_link_code_is_only_for_a_name_the_key_holds() {
    use crate::relay::handlers::profile_gate::link_command;
    use crate::relay::storage::erased_accounts::LinkRedeemed;
    let st = fresh_state();
    let (stranger, ann, phone, tablet, bo, admin) = (key_of(40), key_of(41), key_of(42), key_of(43), key_of(44), key_of(45));
    for name in ["Player", "DesktopUser_4321"] {
        let said = link_command(&st, &stranger, name);
        assert!(code_in(&said).is_none() && said.contains("placeholder name") && said.contains("Settings > Account"), "/link as {name} makes no code: {said}");
    }
    sign_in(&st, &ann, "Ann");
    let said = link_command(&st, &stranger, "Ann");
    assert!(code_in(&said).is_none() && said.contains("not registered to your key"), "/link as someone else's name makes no code: {said}");
    assert!(st.db.keys_for_name("Player").unwrap().is_empty(), "nothing was registered under Player");

    // A code row under "Player" from before the fix.
    let later = now_millis() as i64 + 300_000;
    st.db.with_conn(|c| c.execute("INSERT INTO link_codes (code, name, created_by, created_at, expires_at) VALUES ('0LD0C0DE', 'Player', ?1, 0, ?2)", rusqlite::params![stranger, later])).unwrap();
    assert_eq!(st.db.redeem_link_code_unless_erased("0LD0C0DE", &tablet).unwrap(), LinkRedeemed::NoSuchCode, "an old code under Player links nothing");
    assert!(st.db.keys_for_name("Player").unwrap().is_empty(), "nor registers the placeholder");

    let code = code_in(&link_command(&st, &ann, "Ann")).expect("Ann's /link makes a code");
    assert_eq!(st.db.redeem_link_code_unless_erased(&code, &phone).unwrap(), LinkRedeemed::Linked("Ann".into()), "her phone is linked");
    let early = code_in(&link_command(&st, &ann, "Ann")).expect("a second code from the laptop");
    st.db.revoke_device(&phone, "Ann", humanity_core::text::prefix(&ann, 16)).unwrap();
    assert_eq!(st.db.redeem_link_code_unless_erased(&early, &tablet).unwrap(), LinkRedeemed::NoSuchCode, "a code made before the laptop was revoked links nothing");

    sign_in(&st, &bo, "Bo");
    sign_in(&st, &admin, "Admin");
    st.db.set_role(&admin, "admin").unwrap();
    let early = code_in(&link_command(&st, &bo, "Bo")).expect("Bo's code");
    block(crate::relay::handlers::role_commands::name_command(&st, &admin, "/name-release", "Bo"));
    assert_eq!(st.db.redeem_link_code_unless_erased(&early, &tablet).unwrap(), LinkRedeemed::NoSuchCode, "a code made before the name was released links nothing");
    assert!(st.db.keys_for_name("Bo").unwrap().is_empty());
}

/// A REVOKED DEVICE, AND WHOEVER HELD A RELEASED NAME, IS SIGNED OUT AT ONCE (2026-11-29, the second
/// critic's review): each stayed connected under the name it no longer held, so it could link a
/// device back in with `/link`. Revoking a device from another (`handle_device_revoke`), an admin's
/// `/name-release` and `/gc` each close the sockets: the key leaves the peer list and is marked for
/// its connection to end. Someone else is untouched, and a key with no socket open is not marked
/// (its next connection would be closed instead).
///
/// Seen red 2026-11-29 with `close_sockets_of` doing nothing: "the revoked laptop is signed out"
/// failed.
#[test]
fn a_revoked_device_and_a_released_names_holder_are_signed_out() {
    let st = fresh_state();
    let (ann, phone, bo, cy, admin) = (key_of(50), key_of(51), key_of(52), key_of(53), key_of(54));
    let signed_out = |key: &str| block(async { !st.peers.read().await.contains_key(key) && st.kicked_keys.read().await.contains(key) });
    sign_in(&st, &ann, "Ann");
    link_device(&st, "Ann", &ann, &phone);
    sign_in(&st, &admin, "Admin");
    st.db.set_role(&admin, "admin").unwrap();
    block(crate::relay::handlers::msg_handlers::handle_device_revoke(&st, &phone, humanity_core::text::prefix(&ann, 16).to_string()));
    assert!(signed_out(&ann), "the revoked laptop is signed out");
    assert!(!signed_out(&phone), "the phone that revoked it stays");

    sign_in(&st, &bo, "Bo");
    online_as(&st, &cy, "Cy");
    block(crate::relay::handlers::role_commands::name_command(&st, &admin, "/name-release", "Bo"));
    assert!(signed_out(&bo), "Bo's socket closes once his name is released");
    assert!(!signed_out(&cy), "someone else is untouched");

    // /gc takes Cy's name (no messages in 90 days); her socket closes with it.
    st.db.register_name("Cy", &cy).unwrap();
    let said = block(crate::relay::handlers::role_commands::gc_command(&st, &admin));
    assert!(said.contains("Cy") && signed_out(&cy), "/gc signs out whoever holds a collected name: {said}");
    assert!(!signed_out(&admin), "the admin is untouched");

    let offline = key_of(55);
    block(crate::relay::handlers::profile_gate::close_sockets_of(&st, &[offline.clone()]));
    assert!(!block(async { st.kicked_keys.read().await.contains(&offline) }), "a key with no socket open is not marked");
}

/// A FRIEND'S PASS WORKS WHILE THE OWNER IS OFFLINE, AND FROM ANY OF THEIR DEVICES (2026-11-29,
/// the critic's review): the owner is whoever the name is registered to, not whoever is connected.
/// Ann's laptop gave Bob a pass and went offline; Bob still sees her location and links kept for
/// friends. With only her phone online, the laptop's pass still works; a stranger sees neither.
///
/// Seen red 2026-11-29 with the owner looked for among the open sockets again: "Bob sees what Ann
/// keeps for friends while she is offline" failed.
#[test]
fn a_friends_pass_works_while_the_owner_is_offline() {
    let st = fresh_state();
    let (ann, phone, bob, cy) = (key_of(31), key_of(34), key_of(32), key_of(33));
    sign_in(&st, &ann, "Ann");
    sign_in(&st, &bob, "Bob");
    sign_in(&st, &cy, "Cy");
    let friends = r#"{"links":[{"url":"https://www.facebook.com/ann"}]}"#;
    let sent = send(&st, &ann, json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "socials_for_friends": friends, "location": "Lisbon", "privacy": r#"{"location":"private"}"# }));
    assert!(notices(&sent, &ann).is_empty(), "{:?}", notices(&sent, &ann));
    let (pass, _) = crate::relay::handlers::friend_passes::test_pass(&st, &[31; 32], &ann, &bob);
    let asked = |who: &str, cert: Option<&str>| -> Value {
        let mut frame = json!({ "type": "profile_request", "name": "Ann" });
        if let Some(c) = cert {
            frame["friend_cert"] = json!(c);
        }
        send(&st, who, frame).iter().map(|m| serde_json::to_value(m).unwrap()).find(|w| w["type"] == "profile_data" && w["target"] == who).expect("an answer")
    };
    block(async { st.peers.write().await.remove(&ann) });
    let seen = asked(&bob, Some(&pass));
    assert!(seen["socials_for_friends"] == friends && seen["location"] == "Lisbon", "Bob sees what Ann keeps for friends while she is offline: {seen}");
    link_device(&st, "Ann", &ann, &phone);
    let seen = asked(&bob, Some(&pass));
    assert_eq!(seen["socials_for_friends"], friends, "the laptop's pass, with only her phone online");
    let stranger = asked(&cy, Some(&pass));
    assert!(stranger.get("socials_for_friends").is_none() && stranger.get("location").is_none(), "a pass made out to Bob is nobody else's: {stranger}");
}

/// A WITHDRAWN PASS STAYS WITHDRAWN WHATEVER NAMES ITS KEY LOSES, AND NO OTHER KEY TAKES BACK A
/// PASS IT DID NOT GIVE (2026-11-29, the fifth critic's review, settling the second, third and
/// fourth). A pass is given by one key, and only devices holding that key know it (the apps share
/// the passes they gave through the key's own mailbox), so a withdrawal is that key's: Ann's laptop
/// takes back its pass to Bob, and her profile and every reach gate (DMs, things held out, calls, which call
/// `friend_pass`) refuse it, from any of her keys, and still once her phone has revoked the laptop.
/// Her phone, a key of its own, taking back the serial of another of the laptop's passes changes
/// nothing for it: a linked device never sees those passes, and nobody withdraws a pass they did not
/// give.
///
/// Seen red 2026-11-29 against the name-scoped withdrawals of a78e2a12e: "the phone, a key of its
/// own, took back a pass it did not give" failed (the phone's row under "Ann" withdrew the laptop's
/// pass).
#[test]
fn a_withdrawn_pass_stays_withdrawn_whatever_names_its_key_loses() {
    use crate::relay::handlers::friend_passes::{friend_pass, handle_cert_revoke, test_pass};
    let st = fresh_state();
    let (ann, phone, bob) = (key_of(61), key_of(62), key_of(63));
    sign_in(&st, &ann, "Ann");
    sign_in(&st, &bob, "Bob");
    let friends = r#"{"links":[{"url":"https://www.facebook.com/ann"}]}"#;
    let sent = send(&st, &ann, json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "socials_for_friends": friends, "location": "Lisbon", "privacy": r#"{"location":"private"}"# }));
    assert!(notices(&sent, &ann).is_empty(), "{:?}", notices(&sent, &ann));
    link_device(&st, "Ann", &ann, &phone);
    let (pass, serial) = test_pass(&st, &[61; 32], &ann, &bob);
    let (other_pass, other_serial) = test_pass(&st, &[61; 32], &ann, &bob);
    let asked = || -> Value {
        let frame = json!({ "type": "profile_request", "name": "Ann", "friend_cert": pass });
        send(&st, &bob, frame).iter().map(|m| serde_json::to_value(m).unwrap()).find(|w| w["type"] == "profile_data" && w["target"] == bob.as_str()).expect("an answer")
    };
    assert_eq!(asked()["socials_for_friends"], friends, "test setup: the laptop's pass shows Bob what Ann keeps for friends");

    block(handle_cert_revoke(&st, &phone, &json!({ "type": "cert_revoke", "serial": other_serial })));
    assert!(friend_pass(&st, &ann, &bob, Some(&other_pass)).is_some(), "the phone, a key of its own, took back a pass it did not give");

    block(handle_cert_revoke(&st, &ann, &json!({ "type": "cert_revoke", "serial": serial })));
    let seen = asked();
    assert!(seen.get("socials_for_friends").is_none() && seen.get("location").is_none(), "the pass the laptop took back still shows Bob what Ann keeps for friends: {seen}");
    assert!(friend_pass(&st, &ann, &bob, Some(&pass)).is_none(), "and the reach gates' check refuses it");
    let (said, _) = block(crate::relay::handlers::profile_gate::revoke_command(&st, &phone, Some("Ann"), humanity_core::text::prefix(&ann, 16)));
    assert!(said.starts_with("Revoked 1"), "test setup: the phone revokes the laptop: {said}");
    assert!(friend_pass(&st, &ann, &bob, Some(&pass)).is_none(), "the withdrawal lapsed when the laptop lost the name");
}

/// A REVOKE NEEDS THE NAME AND A PLAIN PREFIX (2026-11-29, the third critic's review): `/revoke`
/// trusted the name the socket showed, and its prefix was a LIKE pattern, so a socket still showing
/// "Ann" after losing her name could run `/revoke %%%%%%` and take every one of her devices off it.
/// Now a socket whose key does not hold the name revokes nothing, `%` is a plain character, a
/// prefix under six characters is refused on the devices list's path too, and Ann's own revoke of
/// her phone still works.
///
/// Seen red 2026-11-29 with the hold check taken out of `revoke_device`: "a socket showing Ann
/// without her name revoked her phone" failed; and with the prefix matched by LIKE again:
/// "/revoke %%%%%% took every other device" failed. The short prefix is the tablet's own first five
/// characters (the fourth critic's review: "a" matched no test key, so it could not fail); with the
/// least length taken out of `revoke_command` and `revoke_device`: "nothing revoked: a short prefix
/// on the devices list's path neither" failed (left 2).
#[test]
fn a_revoke_needs_the_name_and_a_plain_prefix() {
    use crate::relay::handlers::profile_gate::revoke_command;
    let st = fresh_state();
    let (ann, phone, tablet, thief) = (key_of(81), key_of(82), key_of(84), key_of(83));
    sign_in(&st, &ann, "Ann");
    link_device(&st, "Ann", &ann, &phone);
    link_device(&st, "Ann", &ann, &tablet);
    online_as(&st, &thief, "Ann");
    let (said, keys) = block(revoke_command(&st, &thief, Some("Ann"), humanity_core::text::prefix(&phone, 16)));
    assert!(keys.is_empty() && said.contains("not registered"), "a socket showing Ann without her name revoked her phone: {said}");
    let (said, keys) = block(revoke_command(&st, &phone, Some("Ann"), "%%%%%%"));
    assert!(keys.is_empty(), "/revoke %%%%%% took every other device: {keys:?} ({said})");
    block(crate::relay::handlers::msg_handlers::handle_device_revoke(&st, &phone, humanity_core::text::prefix(&tablet, 5).to_string()));
    assert_eq!(st.db.keys_for_name("Ann").unwrap().len(), 3, "nothing revoked: a short prefix on the devices list's path neither");
    let (said, keys) = block(revoke_command(&st, &phone, Some("Ann"), humanity_core::text::prefix(&tablet, 16)));
    assert_eq!(keys, vec![tablet.clone()], "{said}");
    assert_eq!(st.db.keys_for_name("Ann").unwrap().len(), 2, "her tablet, and only it, is off her name");
}

/// A STATUS LEAVES WITH ITS NAME, IN WHAT PEOPLE ARE SENT (2026-11-29, the fourth critic's review):
/// the peer list and the full user list read each status from memory, which nothing emptied, so
/// after Ann erased her account, the next person to register "Ann" showed as "at the oncologist"; a
/// release and a kick the same. Now each takes the name's status out of memory once no key holds
/// it, and a sign-in whose name has no stored status shows none.
///
/// Seen red 2026-11-29 with `forget_statuses_of_released` doing nothing: "Bea, who took Ann's name,
/// is sent Ann's status" failed (left "at the oncologist").
#[test]
fn a_status_leaves_with_its_name_in_what_people_are_sent() {
    use crate::relay::handlers::account_erase::{carry_out, ErasedBy};
    let st = fresh_state();
    let (ann, bea, cy, dee, admin) = (key_of(101), key_of(102), key_of(103), key_of(104), key_of(105));
    sign_in(&st, &admin, "Admin");
    st.db.set_role(&admin, "admin").unwrap();
    let set_status = |name: &str, text: &str| {
        st.db.save_user_status(name, "busy", text).unwrap();
        block(async { st.user_statuses.write().await.insert(name.to_lowercase(), ("busy".to_string(), text.to_string())) });
    };
    // What a person is sent: their entry in the peer list, and the name's row in the member list.
    let sent_status = |key: &str, name: &str| -> (String, String) {
        let peers = block(crate::relay::handlers::live_conns::peer_list_for(&st, key, "token"));
        let in_peers = peers.iter().find(|p| p.public_key == key).map(|p| p.status_text.clone()).unwrap_or_default();
        block(crate::relay::handlers::member_list::tell_of_key(&st, key));
        let listed = member_named(&st, name).map(|u| u.status_text).unwrap_or_default();
        (in_peers, listed)
    };

    sign_in(&st, &ann, "Ann");
    set_status("Ann", "at the oncologist");
    block(carry_out(&st, &ann, "Ann", ErasedBy::Themselves));
    sign_in(&st, &bea, "Ann");
    assert_eq!(sent_status(&bea, "Ann"), (String::new(), String::new()), "Bea, who took Ann's name, is sent Ann's status");

    sign_in(&st, &cy, "Cy");
    set_status("Cy", "moving house");
    block(crate::relay::handlers::role_commands::name_command(&st, &admin, "/name-release", "Cy"));
    sign_in(&st, &key_of(106), "Cy");
    assert_eq!(sent_status(&key_of(106), "Cy"), (String::new(), String::new()), "the next holder of a released name is sent its status");

    sign_in(&st, &dee, "Dee");
    set_status("Dee", "in hospital");
    block(crate::relay::handlers::msg_handlers::handle_mod_action(&st, &admin, "kick", &dee, ""));
    sign_in(&st, &key_of(107), "Dee");
    assert_eq!(sent_status(&key_of(107), "Dee"), (String::new(), String::new()), "the next holder of a kicked name is sent its status");
}

/// A RELEASED NAME CANNOT COME BACK BY A LINK CODE EITHER, UNTIL AN ADMIN LIFTS THE HOLD (2026-11-29,
/// the fourth critic's review): the day a released name is held from the identities it was taken
/// from was read only when a name was claimed, so a throwaway identity claimed it and `/link`ed the
/// released key back within a minute. The link code is refused with the same words and kept; an
/// admin's `/name-unhold` (in the registry, so both apps' "Every admin action" list offers it)
/// lifts the hold, and the code then works.
///
/// Seen red 2026-11-29 with the hold check taken out of `redeem_link_code_unless_erased` and
/// `redeem_link_code_on`: "the released key came back by a link code" failed (left Linked("Mia")).
#[test]
fn a_released_name_cannot_come_back_by_a_link_code() {
    use crate::relay::handlers::profile_gate::link_command;
    use crate::relay::storage::erased_accounts::LinkRedeemed;
    let st = fresh_state();
    let (mia, admin, throwaway) = (key_of(111), key_of(112), key_of(113));
    sign_in(&st, &mia, "Mia");
    sign_in(&st, &admin, "Admin");
    st.db.set_role(&admin, "admin").unwrap();
    block(crate::relay::handlers::role_commands::name_command(&st, &admin, "/name-release", "Mia"));
    sign_in(&st, &throwaway, "Mia");
    let code = code_in(&link_command(&st, &throwaway, "Mia")).expect("the throwaway holds Mia");
    let refused = st.db.redeem_link_code_unless_erased(&code, &mia).unwrap();
    assert!(matches!(refused, LinkRedeemed::ReleasedFromYou { .. }), "the released key came back by a link code: {refused:?}");
    assert!(!st.db.keys_for_name("Mia").unwrap().contains(&mia));
    let (said, changed) = crate::relay::handlers::role_commands::name_command_in(&st, &throwaway, "/name-unhold", "Mia");
    assert!(!changed && said.starts_with("Only admins"), "{said}");
    let (said, changed) = crate::relay::handlers::role_commands::name_command_in(&st, &admin, "/name-unhold", "Mia");
    assert!(changed && said.contains("lifted"), "{said}");
    assert_eq!(st.db.redeem_link_code_unless_erased(&code, &mia).unwrap(), LinkRedeemed::Linked("Mia".into()), "the code was kept, and works once the hold is lifted");
}

/// AN ERASED ACCOUNT IS SIGNED OUT, AND NO SOCKET KEEPS A NAME ITS KEY LOST (2026-11-29, the third
/// critic's review). An erase, the person's own or an admin's, left the account's sockets signed in
/// under its name; a new nameless socket of the key took the live name over (`settle_name`); and a
/// socket that signed in while its device was being revoked was missed by the sign-out (it was not
/// listed yet) and stayed as "Ann". Now each erase takes the key out of the peer list (its sockets
/// close after `account_erased`), a live name counts only while it is the key's, and a socket bound
/// under a name its key no longer holds is signed out (`bound_name_still_held`, right after the
/// bind in relay.rs).
///
/// Seen red 2026-11-29 with `sign_out_erased` doing nothing: "her own erase signs her out" failed;
/// with the held check taken out of `settle_name`: "a new socket of a key without the name takes it
/// over" failed (left Some("Ann")); and with `bound_name_still_held` answering true: "a socket bound
/// under a name lost while signing in stays" failed.
#[test]
fn an_erased_account_is_signed_out_and_no_socket_keeps_a_lost_name() {
    use crate::relay::handlers::account_erase::{carry_out, handle_admin_erase, ErasedBy};
    let st = fresh_state();
    let (ann, bob, admin, cy, dee) = (key_of(91), key_of(92), key_of(93), key_of(94), key_of(95));
    sign_in(&st, &ann, "Ann");
    sign_in(&st, &bob, "Bob");
    sign_in(&st, &admin, "Admin");
    st.db.set_role(&admin, "admin").unwrap();
    let listed = |key: &str| block(async { st.peers.read().await.contains_key(key) });
    block(carry_out(&st, &ann, "Ann", ErasedBy::Themselves));
    assert!(!listed(&ann), "her own erase signs her out");
    block(handle_admin_erase(&st, &admin, bob.clone(), "Bob".to_string()));
    assert!(!listed(&bob), "an admin's erase signs the person out");
    assert!(listed(&admin), "the admin stays");

    online_as(&st, &cy, "Ann");
    assert_ne!(block(crate::relay::handlers::live_conns::settle_name(&st, &cy, None)).as_deref(), Some("Ann"), "a new socket of a key without the name takes it over");

    sign_in(&st, &dee, "Dee"); // its socket bound as connection 1 (online_as)
    st.db.release_name("Dee").unwrap(); // between the name check and the bind
    assert!(!block(crate::relay::handlers::profile_gate::bound_name_still_held(&st, &dee, Some("Dee"), 1)), "a socket bound under a name lost while signing in stays");
    assert!(!listed(&dee), "it comes off the peer list again");
    assert!(!block(async { st.kicked_keys.read().await.contains(&dee) }), "and only it: the key's other sockets are not marked");
    for (key, name) in [(admin.as_str(), Some("Admin")), (cy.as_str(), Some("Player")), (cy.as_str(), None), ("bot_x", Some("Helper"))] {
        assert!(block(crate::relay::handlers::profile_gate::bound_name_still_held(&st, key, name, 1)), "{name:?} is kept");
    }
    let relay = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/src/relay/relay.rs")).unwrap().replace("\r\n", "\n");
    let bind = relay.find("state.peers.write().await.insert(public_key.clone(), peer);").expect("the bind");
    let after_bind = humanity_core::text::prefix(&relay[bind..], 2400);
    assert!(after_bind.contains("bound_name_still_held(&state, &public_key, final_name.as_deref(), my_conn_id)"), "relay.rs checks the name right after the bind");
    let check = after_bind.find("bound_name_still_held").expect("the check");
    let token = after_bind.find("state.upload_tokens.write().await.insert").expect("the upload token, after the check");
    assert!(check < token && after_bind[check..token].contains("return;"), "and stops before the upload token and the arrival");
}

/// TWO DEVICES SAVING AT ONCE BOTH KEEP THEIR LINKS (2026-11-29, the second critic's review): each
/// save sent both link sets whole, so of two saves in flight from the same copy the second undid the
/// first's links. A save says which copy its links started from (`links_base`), and the relay puts
/// them together link by link with what is stored (storage/profile.rs `save_profile_as`): Ann's
/// laptop adds GitHub, her phone, from the same copy, adds Facebook for friends; both stay, and her
/// own copy says so. A merge the rules refuse (more links than a set keeps) saves nothing and says
/// why. A save with no base keeps its sets whole, as before.
///
/// Seen red 2026-11-29 with `save_profile_as` ignoring the base: "the laptop's GitHub survives the
/// phone's save" failed.
#[test]
fn two_devices_saving_at_once_both_keep_their_links() {
    let st = fresh_state();
    let (ann, phone) = (key_of(71), key_of(72));
    sign_in(&st, &ann, "Ann");
    link_device(&st, "Ann", &ann, &phone);
    let twitch = r#"{"links":[{"url":"https://www.twitch.tv/ann"}]}"#;
    let sent = send(&st, &ann, json!({ "type": "profile_update", "bio": "hi", "socials": twitch, "socials_for_friends": "{}" }));
    assert!(notices(&sent, &ann).is_empty(), "{:?}", notices(&sent, &ann));
    let base = json!({ "socials": twitch, "socials_for_friends": "{}" });
    let laptop = json!({ "type": "profile_update", "bio": "hi", "links_base": base,
        "socials": r#"{"links":[{"url":"https://www.twitch.tv/ann"},{"url":"https://github.com/ann"}]}"#, "socials_for_friends": "{}" });
    assert!(notices(&send(&st, &ann, laptop), &ann).is_empty());
    let from_phone = json!({ "type": "profile_update", "bio": "hi", "links_base": base,
        "socials": twitch, "socials_for_friends": r#"{"links":[{"url":"https://www.facebook.com/ann"}]}"# });
    let sent = send(&st, &phone, from_phone);
    assert!(notices(&sent, &phone).is_empty(), "{:?}", notices(&sent, &phone));
    let kept = st.db.get_profile("Ann").unwrap().unwrap().1;
    assert_eq!(kept, r#"{"links":[{"url":"https://www.twitch.tv/ann"},{"url":"https://github.com/ann"}]}"#, "the laptop's GitHub survives the phone's save");
    assert_eq!(st.db.socials_for_friends_of("Ann").unwrap(), r#"{"links":[{"url":"https://www.facebook.com/ann"}]}"#, "and the phone's Facebook is kept for friends");
    let echo = own_copy_for(&sent, &phone);
    assert_eq!((echo["socials"].as_str(), echo["socials_for_friends"].as_str()), (Some(kept.as_str()), Some(r#"{"links":[{"url":"https://www.facebook.com/ann"}]}"#)), "her own copy carries both");

    // Thirty links each, from the same copy: together more than a set keeps.
    let many = |from: usize| json!({ "links": (from..from + 30).map(|i| json!({ "url": format!("https://e{i}.example") })).collect::<Vec<_>>() }).to_string();
    let empty = json!({ "socials": "{}", "socials_for_friends": "{}" });
    assert!(notices(&send(&st, &ann, json!({ "type": "profile_update", "bio": "hi", "socials": many(0), "socials_for_friends": "{}" })), &ann).is_empty());
    let said = notices(&send(&st, &phone, json!({ "type": "profile_update", "bio": "hi", "links_base": empty, "socials": many(100), "socials_for_friends": "{}" })), &phone);
    assert!(said.len() == 1 && said[0].contains("another of your devices") && said[0].contains("more links than a server keeps"), "{said:?}");
    assert_eq!(st.db.get_profile("Ann").unwrap().unwrap().1, many(0), "nothing saved");
    assert!(notices(&send(&st, &phone, json!({ "type": "profile_update", "bio": "hi", "socials": many(100), "socials_for_friends": "{}" })), &phone).is_empty());
    assert_eq!(st.db.get_profile("Ann").unwrap().unwrap().1, many(100), "no base: the sets as sent");
}

/// A SIGNED COPY IS KEPT AND PASSED ON, WITHOUT WHAT FRIENDS SEE: Ann keeps her location for
/// friends; her app signs the public copy of her own copy; this server keeps it and the linked
/// server gets exactly one `profile_gossip`, with her location blank and her pronouns shown, whose
/// signature checks as hers. The ask is used up: the same frame again passes nothing on.
///
/// Seen red 2026-10-12 with the relay's copy built without the map (`"{}"` for the privacy map in
/// `handle_profile_sign`): "the other server got one copy" (left 0, right 1). The plan named the text
/// "Lisbon reached the other server while Ann kept it for friends", but the copy the relay then
/// builds no longer matches the one Ann's app signed, so nothing is passed on at all: the
/// signature check stops it first.
#[test]
fn a_signed_copy_is_kept_and_passed_on_without_what_friends_see() {
    let st = fresh_state();
    let ann = key_of(7);
    sign_in(&st, &ann, "Ann");
    let mut other_server = link_a_server(&st, "peer_b");
    let sent = send(&st, &ann, json!({
        "type": "profile_update", "bio": "hi", "socials": "{}", "pronouns": "she", "location": "Lisbon",
        "privacy": LISTED_LOCATION_PRIVATE,
    }));
    let own = own_copy_for(&sent, &ann);
    assert_eq!(own["location"], "Lisbon", "her own copy carries it");
    let (at, sig) = app_signs(&own, 7, 0);
    let told = send_sign(&st, &ann, at, &sig);
    assert!(notices(&told, &ann).is_empty(), "{:?}", notices(&told, &ann));

    let got = gossip_got(&mut other_server);
    assert_eq!(got.len(), 1, "the other server got one copy");
    assert_eq!(got[0]["location"], "", "Lisbon reached the other server while Ann kept it for friends");
    assert_eq!((got[0]["name"].as_str(), got[0]["bio"].as_str(), got[0]["pronouns"].as_str()), (Some("Ann"), Some("hi"), Some("she")));
    assert_eq!((got[0]["public_key"].as_str(), got[0]["timestamp"].as_u64()), (Some(ann.as_str()), Some(at)));
    assert!(verify_copy(&ann, &copy_in(&got[0]), at, got[0]["signature"].as_str().unwrap()), "the copy passed on is the one her key signed");
    let held = st.db.get_signed_profile(&ann).unwrap().expect("this server keeps it");
    assert_eq!((held.location.as_str(), held.timestamp), ("", at));

    send_sign(&st, &ann, at, &sig);
    assert!(gossip_got(&mut other_server).is_empty(), "the ask was used up: nothing more passed on");
}

/// A COPY THAT DOES NOT MATCH IS NOT KEPT OR PASSED ON, and nobody is told: neither another key's
/// signature over Ann's copy, nor Ann's over a copy with a bio she did not save. The ask stays (the
/// mismatch may be a race with a save from another device), so her real copy is still kept after.
///
/// Seen red 2026-10-12 with the verify result ignored (`good` always true): "a copy another key
/// signed was kept".
#[test]
fn a_copy_that_does_not_match_is_not_kept_or_passed_on() {
    let st = fresh_state();
    let ann = key_of(7);
    sign_in(&st, &ann, "Ann");
    let mut other_server = link_a_server(&st, "peer_b");
    let own = own_copy_for(&send(&st, &ann, json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "privacy": LISTED })), &ann);

    let (at, _) = app_signs(&own, 7, 0);
    let (_, by_someone_else) = app_signs(&own, 8, 0);
    let told = send_sign(&st, &ann, at, &by_someone_else);
    assert!(st.db.get_signed_profile(&ann).unwrap().is_none(), "a copy another key signed was kept");
    assert!(notices(&told, &ann).is_empty(), "and nobody is told: {:?}", notices(&told, &ann));

    let mut other_bio = own.clone();
    other_bio["bio"] = json!("hi!");
    let (at, sig) = app_signs(&other_bio, 7, 0);
    let told = send_sign(&st, &ann, at, &sig);
    assert!(st.db.get_signed_profile(&ann).unwrap().is_none(), "a copy of a bio she did not save was kept");
    assert!(notices(&told, &ann).is_empty());
    assert!(gossip_got(&mut other_server).is_empty(), "nothing is passed on");

    let (at, sig) = app_signs(&own, 7, at);
    send_sign(&st, &ann, at, &sig);
    assert!(st.db.get_signed_profile(&ann).unwrap().is_some(), "the ask stayed: her real copy is kept");
    assert_eq!(gossip_got(&mut other_server).len(), 1);
}

/// A COPY NOBODY ASKED FOR IS DROPPED: Ann's profile is stored here (no save frame, so no ask),
/// and her app's correct signature over its public copy is not kept or passed on. Nor is one sent
/// after its ask is more than a minute old.
///
/// Seen red 2026-10-12 with the ask check taken out of `handle_profile_sign`: "a copy nobody asked
/// for was kept".
#[test]
fn a_copy_nobody_asked_for_is_dropped() {
    let st = fresh_state();
    let ann = key_of(7);
    sign_in(&st, &ann, "Ann");
    let mut other_server = link_a_server(&st, "peer_b");
    st.db.save_profile_extended("Ann", "hi", "{}", "", "", "", "", "", LISTED, None, None).unwrap();
    let copy = public_copy("Ann", "hi", "", "", "{}", "", "", "", LISTED);
    let at = now_millis();
    let sig = sign_copy(&[7; 32], &ann, &copy, at);
    send_sign(&st, &ann, at, &sig);
    assert!(st.db.get_signed_profile(&ann).unwrap().is_none(), "a copy nobody asked for was kept");
    assert!(gossip_got(&mut other_server).is_empty());

    if let Some(long_ago) = Instant::now().checked_sub(ASK_LIFETIME + Duration::from_secs(1)) {
        st.profile_sign_asks.lock().unwrap().insert(ann.clone(), long_ago);
        send_sign(&st, &ann, at, &sig);
        assert!(st.db.get_signed_profile(&ann).unwrap().is_none(), "a copy asked for more than a minute ago was kept");
    }
}

/// A COPY FOR AN OLDER SAVE DOES NOT USE UP THE ASK: Ann saves twice; her app's copy of the first
/// save arrives after the second (it no longer matches what is stored, so it is not kept), and
/// the copy of the second is still taken.
///
/// Seen red 2026-10-12 with the ask taken before the check (`remove` in place of `get` at step 1
/// of `handle_profile_sign`): "the copy of the newer
/// save is kept" (left None, right Some("second")).
#[test]
fn a_copy_for_an_older_save_does_not_use_up_the_ask() {
    let st = fresh_state();
    let ann = key_of(7);
    sign_in(&st, &ann, "Ann");
    let first = own_copy_for(&send(&st, &ann, json!({ "type": "profile_update", "bio": "first", "socials": "{}", "privacy": LISTED })), &ann);
    let second = own_copy_for(&send(&st, &ann, json!({ "type": "profile_update", "bio": "second", "socials": "{}", "privacy": LISTED })), &ann);

    let (at1, sig1) = app_signs(&first, 7, 0);
    send_sign(&st, &ann, at1, &sig1);
    assert!(st.db.get_signed_profile(&ann).unwrap().is_none(), "the copy of the older save is not kept");

    let (at2, sig2) = app_signs(&second, 7, at1);
    send_sign(&st, &ann, at2, &sig2);
    let held = st.db.get_signed_profile(&ann).unwrap();
    assert_eq!(held.map(|h| h.bio).as_deref(), Some("second"), "the copy of the newer save is kept");
}

/// A COPY DATED MORE THAN A DAY AHEAD IS REFUSED WITH WORDS: the one refusal the person can fix
/// (their clock), so they are told, in words that name the clock; nothing is kept or passed on.
/// The ask stays, so a copy dated right is still taken.
///
/// Seen red 2026-10-12 with the clock check taken out of `handle_profile_sign` (left to the
/// store, which refuses it silently): "the notice names the clock: []".
#[test]
fn a_copy_dated_more_than_a_day_ahead_is_refused_with_words() {
    let st = fresh_state();
    let ann = key_of(7);
    sign_in(&st, &ann, "Ann");
    let mut other_server = link_a_server(&st, "peer_b");
    let own = own_copy_for(&send(&st, &ann, json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "privacy": LISTED })), &ann);

    let ahead = now_millis() + MAX_AHEAD_MS + 60_000;
    let copy = public_copy("Ann", "hi", "", "", "{}", "", "", "", LISTED);
    let told = notices(&send_sign(&st, &ann, ahead, &sign_copy(&[7; 32], &ann, &copy, ahead)), &ann);
    assert!(told.len() == 1 && told[0].contains("clock is more than a day ahead"), "the notice names the clock: {told:?}");
    assert!(st.db.get_signed_profile(&ann).unwrap().is_none(), "nothing is kept");
    assert!(gossip_got(&mut other_server).is_empty(), "nothing is passed on");

    let (at, sig) = app_signs(&own, 7, 0);
    send_sign(&st, &ann, at, &sig);
    assert!(st.db.get_signed_profile(&ann).unwrap().is_some(), "a copy dated right is still taken");
}

/// GOING UNLISTED SIGNS A WITHDRAWAL THAT REPLACES THE COPY: once Ann goes unlisted, this
/// server's lookup answers 404 at once; her own copy asks her to sign, her app's public copy is
/// the withdrawal, and the linked server gets it (empty name, every field blank), replacing what
/// it held. This server holds the withdrawal (so it can replace the copy everywhere) and still
/// answers 404.
///
/// Seen red 2026-10-12 with the old delete-only path put back after the echo (this server's row
/// deleted when unlisted): "the linked server gets the withdrawal" (left 0, right 1): the store
/// keeps no withdrawal where nothing is held, so nothing is passed on and the linked server keeps
/// her listed copy.
#[test]
fn going_unlisted_signs_a_withdrawal_that_replaces_the_copy() {
    let st = fresh_state();
    let ann = key_of(7);
    sign_in(&st, &ann, "Ann");
    let mut other_server = link_a_server(&st, "peer_b");
    let own = own_copy_for(&send(&st, &ann, json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "privacy": LISTED, "location": "Lisbon" })), &ann);
    let (at1, sig1) = app_signs(&own, 7, 0);
    send_sign(&st, &ann, at1, &sig1);
    assert_eq!(gossip_got(&mut other_server).len(), 1, "test setup: her listed copy went out");
    assert_eq!(lookup(&st, &ann).0, axum::http::StatusCode::OK);

    let sent = send(&st, &ann, json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "location": "Lisbon", "privacy": "{\"directory\":\"unlisted\"}" }));
    assert_eq!(lookup(&st, &ann).0, axum::http::StatusCode::NOT_FOUND, "the lookup answers 404 at once");
    let own = own_copy_for(&sent, &ann);
    assert_eq!((own["sign_now"].as_bool(), own["signed_at"].as_u64()), (Some(true), Some(at1)), "she is asked to sign the withdrawal");

    let (at2, sig2) = app_signs(&own, 7, at1);
    send_sign(&st, &ann, at2, &sig2);
    let got = gossip_got(&mut other_server);
    assert_eq!(got.len(), 1, "the linked server gets the withdrawal");
    assert!(is_withdrawal(&copy_in(&got[0])) && copy_in(&got[0]) == withdrawal(), "it carries nothing but the mark: {}", got[0]);
    assert!(verify_copy(&ann, &copy_in(&got[0]), at2, got[0]["signature"].as_str().unwrap()), "signed by her key");
    let held = st.db.get_signed_profile(&ann).unwrap().expect("the withdrawal is held");
    assert_eq!((held.copy(), held.timestamp), (withdrawal(), at2));
    assert_eq!(lookup(&st, &ann).0, axum::http::StatusCode::NOT_FOUND);
}

/// A CONNECT (and the person's own request, which asks the same way) ASKS ONLY WHEN THE COPY OUT
/// THERE SHOWS MORE THAN ALLOWED HERE: not when nothing changed, not when the profile here differs
/// in a way anyone may see (a newer save made on another server must never be overwritten by a
/// device that merely connects), but yes once a field in that copy is kept for friends here, and
/// yes once the person is unlisted here. After the narrowed copy is kept, no more.
///
/// Seen red 2026-10-12 with the own request passing `just_saved: true` to `ask_for_copy`:
/// "a benign difference asked to sign on connect" (left (Some(true), Some(1791836990831)), right
/// (Some(false), Some(1791836990831))).
#[test]
fn a_connect_asks_only_when_the_copy_out_there_shows_more_than_allowed() {
    let st = fresh_state();
    let ann = key_of(7);
    sign_in(&st, &ann, "Ann");
    let own = own_copy_for(&send(&st, &ann, json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "privacy": LISTED, "location": "Lisbon" })), &ann);
    let (at, sig) = app_signs(&own, 7, 0);
    send_sign(&st, &ann, at, &sig);

    let ask = json!({ "type": "profile_request", "name": "Ann" });
    let asked = |st: &Arc<RelayState>| {
        let own = own_copy_for(&send(st, &ann, ask.clone()), &ann);
        (own["sign_now"].as_bool(), own["signed_at"].as_u64())
    };
    assert_eq!(asked(&st), (Some(false), Some(at)), "nothing changed: not asked");

    st.db.save_profile_extended("Ann", "changed elsewhere", "{}", "", "", "", "Lisbon", "", LISTED, None, None).unwrap();
    assert_eq!(asked(&st), (Some(false), Some(at)), "a benign difference asked to sign on connect");

    st.db.save_profile_extended("Ann", "changed elsewhere", "{}", "", "", "", "Lisbon", "", LISTED_LOCATION_PRIVATE, None, None).unwrap();
    let narrowed = own_copy_for(&send(&st, &ann, ask.clone()), &ann);
    assert_eq!(narrowed["sign_now"].as_bool(), Some(true), "her location out there is now kept for friends here: asked");
    let (at2, sig2) = app_signs(&narrowed, 7, at);
    send_sign(&st, &ann, at2, &sig2);
    assert_eq!(st.db.get_signed_profile(&ann).unwrap().map(|h| h.location), Some(String::new()), "the narrowed copy is kept");
    assert_eq!(asked(&st), (Some(false), Some(at2)), "and then no more");

    st.db.save_profile_extended("Ann", "changed elsewhere", "{}", "", "", "", "Lisbon", "", "{\"directory\":\"unlisted\"}", None, None).unwrap();
    assert_eq!(asked(&st).0, Some(true), "unlisted here: asked for the withdrawal");
}

/// THE OWN COPY NAMES THE SOCKET: Ann asks for "ann"; her own copy is named "Ann", as her socket
/// is, because her app signs that name into the copy for other servers and the relay rebuilds the
/// copy under the socket's name.
///
/// Seen red 2026-10-12 with the asked name used for the own copy: "her own copy names her as her socket
/// does" (left String("ann"), right "Ann").
#[test]
fn the_own_copy_names_the_socket() {
    let st = fresh_state();
    let ann = key_of(7);
    sign_in(&st, &ann, "Ann");
    send(&st, &ann, json!({ "type": "profile_update", "bio": "hi", "socials": "{}" }));
    let own = own_copy_for(&send(&st, &ann, json!({ "type": "profile_request", "name": "ann" })), &ann);
    assert_eq!(own["name"], "Ann", "her own copy names her as her socket does");
}

/// A PRIVACY MAP MUST BE WORDS: an object whose every value is a word. Anything else (a number, a
/// list, a map that is not an object) is refused with "Invalid privacy map." and nothing is saved;
/// the words both apps write are saved.
///
/// Seen red 2026-10-12 with the old check (any JSON at all): "a map that is not words is refused:
/// {"location":1}" (left [], right ["Invalid privacy map."]).
#[test]
fn a_privacy_map_must_be_words() {
    let st = fresh_state();
    sign_in(&st, "ann_key", "Ann");
    for bad in [r#"{"location":1}"#, r#"{"directory":["unlisted"]}"#, "[]", r#""private""#] {
        let sent = send(&st, "ann_key", json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "privacy": bad }));
        assert_eq!(notices(&sent, "ann_key"), vec!["Invalid privacy map.".to_string()], "a map that is not words is refused: {bad}");
        assert!(profile_datas(&sent).is_empty() && st.db.get_profile("Ann").unwrap().is_none(), "nothing is saved: {bad}");
    }
    let words = r#"{"location":"private","pronouns":"public","directory":"unlisted"}"#;
    let sent = send(&st, "ann_key", json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "privacy": words }));
    assert!(notices(&sent, "ann_key").is_empty(), "{:?}", notices(&sent, "ann_key"));
    assert_eq!(st.db.get_profile_extended("Ann").unwrap().map(|r| r.7).as_deref(), Some(words));
}

/// A LINE BREAK IN A ONE-LINE FIELD IS REFUSED: pronouns, location, the three links and the
/// social links, with words that say so, and nothing is saved (the signed words split by line, and
/// only the bio may hold one). The bio keeps its line breaks; a line break at the end of a field
/// is trimmed away like any other space.
///
/// Seen red 2026-10-12 with the line-break check taken out of `handle_profile_update`:
/// "a line break in location is refused" (left [], right ["Pronouns, location and links cannot
/// hold a line break."]).
#[test]
fn a_line_break_in_a_one_line_field_is_refused() {
    let st = fresh_state();
    sign_in(&st, "ann_key", "Ann");
    let cases = [
        ("location", json!("Lis\nbon")),
        ("pronouns", json!("she\nher")),
        ("avatar_url", json!("https://ann.example/\na.png")),
        ("banner_url", json!("https://ann.example/\nb.png")),
        ("website", json!("https://ann.example/\nx")),
        // A link set the link rule keeps, with a line break between its keys (JSON allows it).
        ("socials", json!("{\n\"links\":[{\"url\":\"https://ann.example\"}]}")),
    ];
    for (field, value) in cases {
        let mut frame = json!({ "type": "profile_update", "bio": "hi", "socials": "{}" });
        frame[field] = value;
        let sent = send(&st, "ann_key", frame);
        assert_eq!(
            notices(&sent, "ann_key"),
            vec!["Pronouns, location and links cannot hold a line break.".to_string()],
            "a line break in {field} is refused"
        );
        assert!(st.db.get_profile("Ann").unwrap().is_none(), "nothing is saved: {field}");
    }
    let sent = send(&st, "ann_key", json!({ "type": "profile_update", "bio": "line one\nline two", "socials": "{}", "location": "Lisbon\n" }));
    assert!(notices(&sent, "ann_key").is_empty(), "{:?}", notices(&sent, "ann_key"));
    let row = st.db.get_profile_extended("Ann").unwrap().expect("saved");
    assert_eq!((row.0.as_str(), row.5.as_str()), ("line one\nline two", "Lisbon"));
}

/// THE LINKS MUST BE A LINK SET (2026-11-29, humanity_protocol::profile_links; an object of any
/// shape since 2026-10-12): anything else, in the public set or the one kept for friends (a list,
/// null, the old object of handles, an http link, "I'm live" with no stream link), refuses the
/// whole update with why, and nothing is saved, because the copy for other servers is held to the
/// same rule and a profile it could never be signed for would leave the copy out there as it was.
/// A link set is saved.
///
/// Seen red 2026-11-29 with the old check (any object): "a link set the rule refuses is refused:
/// {\"github\":\"ann\"}" (left [\"Failed to save profile.\"], the storage's own floor, right the notice).
#[test]
fn a_link_set_the_rule_refuses_refuses_the_whole_update() {
    let st = fresh_state();
    sign_in(&st, "ann_key", "Ann");
    let shape = "Your profile was not saved: your public links were refused (they are not in the shape both apps write).".to_string();
    let cases = [
        ("socials", "[]", shape.clone()),
        ("socials", "null", "Your profile was not saved: your public links were refused (they are not in the shape both apps write).".to_string()),
        ("socials", "{\"github\":\"ann\"}", shape.clone()),
        ("socials", r#"{"links":[{"url":"http://ann.example"}]}"#, "Your profile was not saved: your public links were refused (a link does not start with https://).".to_string()),
        ("socials_for_friends", r#"{"links":[{"url":"https://ann.example"}],"live":1764400000000}"#, "Your profile was not saved: your links kept for friends were refused (\"I'm live\" was sent without a link marked as a stream).".to_string()),
    ];
    for (field, bad, notice) in cases {
        let mut frame = json!({ "type": "profile_update", "bio": "hi", "socials": "{}" });
        frame[field] = json!(bad);
        let sent = send(&st, "ann_key", frame);
        assert_eq!(notices(&sent, "ann_key"), vec![notice], "a link set the rule refuses is refused: {bad}");
        assert!(st.db.get_profile("Ann").unwrap().is_none(), "nothing is saved: {bad}");
    }
    let good = r#"{"links":[{"url":"https://www.twitch.tv/ann","stream":true}],"live":1764400000000}"#;
    let sent = send(&st, "ann_key", json!({ "type": "profile_update", "bio": "hi", "socials": good }));
    assert!(notices(&sent, "ann_key").is_empty(), "{:?}", notices(&sent, "ann_key"));
    assert_eq!(st.db.get_profile("Ann").unwrap().map(|p| p.1).as_deref(), Some(good));
}

/// A LINK IN BOTH SETS, OR AN "I'M LIVE" MORE THAN AN HOUR AHEAD, REFUSES THE WHOLE UPDATE (the
/// critic's review of 2026-11-29): one address public and kept for friends at once is public, and a
/// live time far ahead kept someone shown live for up to 36 hours. Both say why; nothing is saved.
/// A live time a few minutes ahead (a clock a little fast) is kept.
///
/// Seen red 2026-11-29 with the `both_refusal` check taken out: "a link in both sets is refused"
/// failed (left [], right the notice); and with the live time check taken out: "a live time two
/// hours ahead is refused" failed.
#[test]
fn a_link_in_both_sets_or_a_live_time_far_ahead_is_refused() {
    let st = fresh_state();
    sign_in(&st, "ann_key", "Ann");
    let fb = r#"{"links":[{"url":"https://www.facebook.com/ann"}]}"#;
    let said = notices(&send(&st, "ann_key", json!({ "type": "profile_update", "bio": "hi", "socials": fb, "socials_for_friends": fb })), "ann_key");
    assert_eq!(said, vec!["Your profile was not saved: one link is in your public links and in your links kept for friends at once.".to_string()], "a link in both sets is refused");
    assert!(st.db.get_profile("Ann").unwrap().is_none(), "nothing saved");
    // Kept for friends earlier, then sent public without the friends' set: still both, still refused.
    send(&st, "ann_key", json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "socials_for_friends": fb }));
    let said = notices(&send(&st, "ann_key", json!({ "type": "profile_update", "bio": "hi", "socials": fb })), "ann_key");
    assert_eq!(said.len(), 1, "the stored friends' set counts too: {said:?}");

    let live_at = |ms: u64| format!(r#"{{"links":[{{"url":"https://www.twitch.tv/ann","stream":true}}],"live":{ms}}}"#, ms = ms);
    let now = now_millis();
    let said = notices(&send(&st, "ann_key", json!({ "type": "profile_update", "bio": "hi", "socials": live_at(now + 2 * 60 * 60 * 1000), "socials_for_friends": "{}" })), "ann_key");
    assert!(said.len() == 1 && said[0].contains("more than an hour ahead"), "a live time two hours ahead is refused: {said:?}");
    let said = notices(&send(&st, "ann_key", json!({ "type": "profile_update", "bio": "hi", "socials": live_at(now + 5 * 60 * 1000), "socials_for_friends": "{}" })), "ann_key");
    assert!(said.is_empty(), "five minutes ahead is kept: {said:?}");
}

/// A SERVED COPY SHOWS ONLY THE LINKS STILL PUBLIC (the critic's review of 2026-11-29): the copy
/// held for Ann shows two links; she then moves one to friends only, and before her device signs
/// the narrower copy, `/api/signed-profile/{key}` already leaves it out, as it leaves out a field
/// kept for friends.
///
/// Seen red 2026-11-29 with the narrowing taken out of `get_signed_profile`: "the link moved to
/// friends only is not served" failed.
#[test]
fn a_served_copy_shows_only_the_links_still_public() {
    use humanity_protocol::profile_copy::PublicCopy;
    let st = fresh_state();
    let ann = key_of(41);
    sign_in(&st, &ann, "Ann");
    let both = r#"{"links":[{"url":"https://www.twitch.tv/ann","stream":true},{"url":"https://www.facebook.com/ann"}]}"#;
    let held = PublicCopy { name: "Ann".into(), bio: "hi".into(), socials: both.into(), ..Default::default() };
    st.db.store_signed_profile(&ann, &held, now_millis() - 1_000, "sig").unwrap();
    st.db.save_profile_extended("Ann", "hi", both, "", "", "", "", "", LISTED, None, None).unwrap();
    let (status, body) = lookup(&st, &ann);
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(body["socials"]["links"].as_array().map(Vec::len), Some(2), "both links while both are public");
    st.db.save_profile_extended("Ann", "hi", r#"{"links":[{"url":"https://www.twitch.tv/ann","stream":true}]}"#, "", "", "", "", "", LISTED, None, Some(r#"{"links":[{"url":"https://www.facebook.com/ann"}]}"#)).unwrap();
    let (_, body) = lookup(&st, &ann);
    assert_eq!(body["socials"], json!({ "links": [{ "url": "https://www.twitch.tv/ann", "stream": true }] }), "the link moved to friends only is not served");
}

/// THE LINKS KEPT FOR FRIENDS REACH ONLY FRIENDS (2026-11-29): a save keeps them; the person's own
/// copy (each of their devices) carries them; the public copy of the save, a stranger's request and
/// the copy for other servers do not; a request carrying the person's friendship pass gets them; and
/// a save that leaves them out keeps them (an app or page that sends only the public set never
/// wipes them).
///
/// Seen red 2026-11-29 with `get_public_profile` adding them for everyone: "a stranger never sees
/// the links kept for friends" failed.
#[test]
fn the_links_kept_for_friends_reach_only_friends() {
    let st = fresh_state();
    let (ann, bob, cy) = (key_of(31), key_of(32), key_of(33));
    sign_in(&st, &ann, "Ann");
    sign_in(&st, &bob, "Bob");
    sign_in(&st, &cy, "Cy");
    let public = r#"{"links":[{"url":"https://www.twitch.tv/ann","stream":true}]}"#;
    let friends = r#"{"links":[{"url":"https://www.facebook.com/ann"}]}"#;
    let sent = send(&st, &ann, json!({ "type": "profile_update", "bio": "hi", "socials": public, "socials_for_friends": friends, "privacy": LISTED }));
    assert!(notices(&sent, &ann).is_empty(), "{:?}", notices(&sent, &ann));
    assert_eq!(own_copy_for(&sent, &ann)["socials_for_friends"], friends, "her own copy carries them");
    let broadcast: Vec<Value> = sent.iter().map(|m| serde_json::to_value(m).unwrap()).filter(|w| w["type"] == "profile_data" && w.get("target").is_none()).collect();
    assert_eq!(broadcast.len(), 1, "one public copy");
    assert!(broadcast[0].get("socials_for_friends").is_none(), "the public copy never carries them");
    assert_eq!(broadcast[0]["socials"], public);
    let copy = signed_copy_of(&st, "Ann");
    assert!(!copy.socials.contains("facebook"), "the copy for other servers never carries them");

    let asked = |who: &str, cert: Option<String>| -> Value {
        let mut frame = json!({ "type": "profile_request", "name": "Ann" });
        if let Some(c) = cert {
            frame["friend_cert"] = json!(c);
        }
        let sent = send(&st, who, frame);
        sent.iter().map(|m| serde_json::to_value(m).unwrap()).find(|w| w["type"] == "profile_data" && w["target"] == who).expect("an answer")
    };
    assert!(asked(&cy, None).get("socials_for_friends").is_none(), "a stranger never sees the links kept for friends");
    let (pass, _) = crate::relay::handlers::friend_passes::test_pass(&st, &[31; 32], &ann, &bob);
    assert_eq!(asked(&bob, Some(pass))["socials_for_friends"], friends, "Bob holds her pass: he sees them");

    // A save without them keeps them.
    let later = send_with(&st, &ann, json!({ "type": "profile_update", "bio": "still hi", "socials": public, "privacy": LISTED }), &mut None);
    assert!(notices(&later, &ann).is_empty());
    assert_eq!(st.db.socials_for_friends_of("Ann").unwrap(), friends, "not sent: kept");
}

/// "I'M LIVE" REACHES THE MEMBER LIST AT ONCE (2026-11-29): a save that changes the public live time
/// tells whoever has the list open, Ann's row carrying the time; a friends-only live time never
/// reaches the list; a save that leaves it as it was tells nobody.
///
/// Seen red 2026-11-29 with the `live_before` comparison taken out (no list sent): "the save that
/// went live sends the member list" failed.
#[test]
fn i_am_live_reaches_the_member_list_at_once() {
    let st = fresh_state();
    sign_in(&st, "ann_key", "Ann");
    // Someone has the list open: from here on they are told what changes in it.
    use crate::relay::handlers::member_list::{Ask, MemberRow, View};
    let mut reader = View::of([0; 16]);
    block(reader.answer(&st, Ask::List { open: true, search: String::new(), from: 0 })).expect("the list");
    let lists = |sent: &[RelayMessage]| -> Vec<Vec<MemberRow>> {
        let part = |m: &RelayMessage| match m { RelayMessage::MembersMoved(moved) => reader.part(moved), _ => None };
        sent.iter().filter_map(part).map(|m| match m { RelayMessage::Members { rows, .. } => rows, other => panic!("{other:?}") }).collect()
    };
    let live = r#"{"links":[{"url":"https://www.twitch.tv/ann","stream":true}],"live":1764400000000}"#;
    let sent = send(&st, "ann_key", json!({ "type": "profile_update", "bio": "hi", "socials": live }));
    let got = lists(&sent);
    assert_eq!(got.len(), 1, "the save that went live sends the member list");
    let ann_row = got[0].iter().find(|u| u.name == "Ann").expect("Ann listed");
    assert_eq!(ann_row.live, Some(1_764_400_000_000));
    let wire = serde_json::to_value(&got[0]).unwrap();
    assert_eq!(wire[0]["live"].as_u64(), Some(1_764_400_000_000), "on the wire as `live`");

    let again = send(&st, "ann_key", json!({ "type": "profile_update", "bio": "same live", "socials": live }));
    assert!(lists(&again).is_empty(), "nothing changed in the list: none sent");

    let friends_only_live = r#"{"links":[{"url":"https://www.twitch.tv/ann","stream":true}],"live":1764400000000}"#;
    let off = send(&st, "ann_key", json!({ "type": "profile_update", "bio": "off", "socials": r#"{"links":[{"url":"https://example.org"}]}"#, "socials_for_friends": friends_only_live }));
    let got = lists(&off);
    assert_eq!(got.len(), 1, "off in public: the list again");
    assert_eq!(got[0].iter().find(|u| u.name == "Ann").unwrap().live, None, "a live time kept for friends never reaches the list");
}

/// THE LOOKUP ANSWERS NOT FOUND FOR A WITHDRAWAL AND FOR AN UNLISTED ACCOUNT (plan 3.9), with the
/// same answer as for a key never seen: a withdrawal held for someone with no account here (it
/// arrived from a linked server), and a listed copy of someone whose account here is unlisted now
/// (the seconds before their device signs the withdrawal). Listed again, the copy is answered.
///
/// Seen red 2026-10-12 with the withdrawal check taken out of `api::get_signed_profile`:
/// "a withdrawal is not found" (left 200, right 404); and with the unlisted check taken out: "an account
/// unlisted here is not found" (left 200, right 404).
#[test]
fn the_lookup_answers_not_found_for_a_withdrawal_and_an_unlisted_account() {
    use axum::http::StatusCode;
    let st = fresh_state();
    let now = now_millis();
    let never_seen = lookup(&st, &key_of(9));
    assert_eq!(never_seen.0, StatusCode::NOT_FOUND);

    let far = key_of(8);
    let listed = PublicCopy { name: "Far".into(), bio: "from a peer".into(), socials: "{}".into(), ..Default::default() };
    st.db.store_signed_profile(&far, &listed, now - 2, "sig").unwrap();
    assert_eq!(lookup(&st, &far).0, StatusCode::OK, "test setup: the listed copy is answered");
    st.db.store_signed_profile(&far, &withdrawal(), now - 1, "sig").unwrap();
    let answer = lookup(&st, &far);
    assert_eq!(answer.0, StatusCode::NOT_FOUND, "a withdrawal is not found");
    assert_eq!(answer.1, never_seen.1, "the same answer as for a key never seen");

    let ann = key_of(7);
    sign_in(&st, &ann, "Ann");
    st.db.save_profile_extended("Ann", "hi", "{}", "", "", "", "", "", "{\"directory\":\"unlisted\"}", None, None).unwrap();
    st.db.store_signed_profile(&ann, &public_copy("Ann", "hi", "", "", "{}", "", "", "", "{\"directory\":\"listed\"}"), now, "sig").unwrap();
    let answer = lookup(&st, &ann);
    assert_eq!(answer.0, StatusCode::NOT_FOUND, "an account unlisted here is not found");
    assert_eq!(answer.1, never_seen.1);
    st.db.save_profile_extended("Ann", "hi", "{}", "", "", "", "", "", "{\"directory\":\"listed\"}", None, None).unwrap();
    assert_eq!(lookup(&st, &ann).0, StatusCode::OK, "listed again: answered");
}

// ── The public member directory lists only those who chose it (BUG-241, 2026-11-03) ──

/// `GET /api/members` as anyone on the web reads it, signed in or not: its total and the names
/// listed; `search` is its `?search=`.
fn directory(st: &Arc<RelayState>, search: Option<&str>) -> (i64, Vec<String>) {
    use axum::extract::{Query, State};
    let query = crate::relay::api::MembersQuery { limit: None, offset: None, search: search.map(str::to_string), staff: false };
    let body = block(crate::relay::api::get_members(State(st.clone()), Query(query))).0;
    (body.total, body.members.into_iter().filter_map(|m| m.name).collect())
}

/// `GET /api/members?staff=true` (2026-12-19, the People page's "Who looks after this server"):
/// the address as a page asks it, parsed the way the route parses it, then answered. Ann, a listed
/// admin, and Ben, a listed moderator, are its answer; Cat, a listed member, is not, and the plain
/// directory still lists all three. A query without the word is the plain directory.
///
/// Seen red 2026-12-19 with the route ignoring `staff`: "only the listed admins and moderators:
/// left: ["Ann", "Ben", "Cat"]".
#[test]
fn the_directory_narrowed_to_staff_names_the_listed_admins_and_moderators() {
    use axum::extract::{Query, State};
    let st = fresh_state();
    for (n, name, role) in [(7, "Ann", "admin"), (8, "Ben", "mod"), (9, "Cat", "")] {
        let key = key_of(n);
        sign_in(&st, &key, name);
        st.db.save_profile_extended(name, "", "{}", "", "", "", "", "", "{\"directory\":\"listed\"}", None, None).unwrap();
        if !role.is_empty() {
            st.db.set_role(&key, role).unwrap();
        }
    }
    let ask = |address: &str| {
        let query = Query::<crate::relay::api::MembersQuery>::try_from_uri(&address.parse().unwrap()).expect("the route parses the address");
        let body = block(crate::relay::api::get_members(State(st.clone()), query)).0;
        let mut names: Vec<(String, String)> = body.members.into_iter().filter_map(|m| m.name.map(|n| (n, m.role))).collect();
        names.sort();
        (body.total, names)
    };
    let staff = ask("http://relay/api/members?staff=true");
    assert_eq!(
        staff.1.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
        vec!["Ann", "Ben"],
        "only the listed admins and moderators"
    );
    assert_eq!(staff.0, 2, "and its total counts them");
    assert_eq!(staff.1, vec![("Ann".to_string(), "admin".to_string()), ("Ben".to_string(), "mod".to_string())], "each with the role the relay enforces");
    assert_eq!(ask("http://relay/api/members").1.len(), 3, "the plain directory lists all three");
}

/// `GET /api/members/{key}` finds the member.
fn member_found(st: &Arc<RelayState>, key: &str) -> bool {
    use axum::extract::{Path, State};
    block(crate::relay::api::get_member_by_key(State(st.clone()), Path(key.to_string()))).is_ok()
}

/// A NEW MEMBER IS IN THE PUBLIC DIRECTORY ONLY ONCE THEY CHOOSE IT. Ann signs in (which joins
/// her to the server): `GET /api/members` (public, no sign-in) neither lists nor counts her, her
/// key finds nothing there, while she is a member. A save that does not say "listed" (the bio
/// alone, a per-field choice) leaves her out. Ticking the box (`"directory": "listed"`, what both
/// apps now write) lists her, finds her by key and by search, and her copy goes to the linked
/// server. Unticking (`"unlisted"`) takes her out again and withdraws that copy there.
///
/// Seen red 2026-11-03 against the old directory query (no word listed): "a new member is not in
/// the public directory" failed, left `(1, ["Ann"])`, right `(0, [])`.
#[test]
fn a_new_member_is_in_the_directory_only_once_they_choose_it() {
    let st = fresh_state();
    let ann = key_of(7);
    sign_in(&st, &ann, "Ann");
    let mut other_server = link_a_server(&st, "peer_b");
    assert_eq!(directory(&st, None), (0, vec![]), "a new member is not in the public directory");
    assert!(!member_found(&st, &ann), "nor found there by her key");
    assert!(st.db.is_member(&ann) && st.db.member_total().unwrap() == 1, "though she is a member");

    // Saves that never chose: still out, and nothing goes to the linked server.
    for privacy in ["{}", r#"{"location":"private"}"#] {
        let own = own_copy_for(&send(&st, &ann, json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "location": "Lisbon", "privacy": privacy })), &ann);
        assert_eq!(directory(&st, None), (0, vec![]), "a save without the word leaves her out: {privacy}");
        assert_eq!(own["sign_now"].as_bool(), Some(false), "no copy goes out for someone who never chose: {privacy}");
    }
    assert!(gossip_got(&mut other_server).is_empty(), "the linked server got nothing");

    // She ticks the box.
    let own = own_copy_for(&send(&st, &ann, json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "location": "Lisbon", "privacy": "{\"directory\":\"listed\"}" })), &ann);
    assert_eq!(directory(&st, None), (1, vec!["Ann".to_string()]), "chose listed: listed and counted");
    assert_eq!(directory(&st, Some("an")).1, vec!["Ann".to_string()], "found by search");
    assert!(member_found(&st, &ann), "found by her key");
    assert_eq!(own["sign_now"].as_bool(), Some(true), "asked to sign the copy for the linked servers");
    let (at1, sig1) = app_signs(&own, 7, 0);
    send_sign(&st, &ann, at1, &sig1);
    let got = gossip_got(&mut other_server);
    assert_eq!(got.len(), 1, "her listed copy went to the linked server");
    assert_eq!(copy_in(&got[0]).location, "Lisbon", "with what anyone may see");
    assert_eq!(lookup(&st, &ann).0, axum::http::StatusCode::OK, "her key finds her copy");

    // She unticks it.
    let own = own_copy_for(&send(&st, &ann, json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "location": "Lisbon", "privacy": "{\"directory\":\"unlisted\"}" })), &ann);
    assert_eq!(directory(&st, None), (0, vec![]), "chose unlisted: out again");
    assert!(!member_found(&st, &ann));
    assert_eq!(lookup(&st, &ann).0, axum::http::StatusCode::NOT_FOUND, "her key finds nothing, at once");
    let (at2, sig2) = app_signs(&own, 7, at1);
    send_sign(&st, &ann, at2, &sig2);
    let got = gossip_got(&mut other_server);
    assert_eq!(got.len(), 1, "the linked server is sent the withdrawal");
    assert_eq!(copy_in(&got[0]), withdrawal(), "which replaces her copy there");
}

/// A PROFILE SAVED BEFORE THE WORD COUNTS AS UNLISTED. Until 2026-11-03 choosing listed took the
/// `directory` key out, so every listed profile on a live server has none. No compatibility code
/// (CLAUDE.md, before v1.0): such a person drops out of the directory, their key finds nothing
/// here at once, and on their next connect (here, their own profile request, which asks the same
/// way) their app is asked for the withdrawal, which replaces the listed copy it signed back then
/// on every linked server. Ticking the box again lists them.
///
/// Seen red 2026-11-03 against the old rule (directory query and `profile_copy::unlisted`): "a
/// profile without the word is not in the directory" failed, left `(1, ["Ann"])`, right `(0, [])`.
#[test]
fn a_profile_saved_before_the_word_counts_as_unlisted() {
    let st = fresh_state();
    let ann = key_of(7);
    sign_in(&st, &ann, "Ann");
    let mut other_server = link_a_server(&st, "peer_b");
    // As it stands on a live server: the profile with no word, and the listed copy her app signed.
    st.db.save_profile_extended("Ann", "hi", "{}", "", "", "", "Lisbon", "", "{}", None, None).unwrap();
    let then = PublicCopy { name: "Ann".into(), bio: "hi".into(), socials: "{}".into(), location: "Lisbon".into(), ..Default::default() };
    let at0 = now_millis() - 60_000;
    st.db.store_signed_profile(&ann, &then, at0, &sign_copy(&[7; 32], &ann, &then, at0)).unwrap();

    assert_eq!(directory(&st, None), (0, vec![]), "a profile without the word is not in the directory");
    assert_eq!(lookup(&st, &ann).0, axum::http::StatusCode::NOT_FOUND, "her key finds nothing here, at once");

    let own = own_copy_for(&send(&st, &ann, json!({ "type": "profile_request", "name": "Ann" })), &ann);
    assert_eq!((own["sign_now"].as_bool(), own["signed_at"].as_u64()), (Some(true), Some(at0)), "her next connect asks for the withdrawal");
    let (at1, sig1) = app_signs(&own, 7, 0);
    send_sign(&st, &ann, at1, &sig1);
    let got = gossip_got(&mut other_server);
    assert_eq!(got.len(), 1, "the withdrawal goes to the linked server");
    assert_eq!(copy_in(&got[0]), withdrawal(), "and replaces the copy she signed back then");
    assert_eq!(st.db.get_signed_profile(&ann).unwrap().map(|h| h.copy()), Some(withdrawal()), "held here too");

    // Ticking the box again lists her.
    send(&st, &ann, json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "location": "Lisbon", "privacy": "{\"directory\":\"listed\"}" }));
    assert_eq!(directory(&st, None), (1, vec!["Ann".to_string()]), "listed again once she chooses it");
}

/// THE ADMINS STILL COUNT EVERY MEMBER. The public directory leaves out whoever has not chosen it,
/// but the server's admin dashboard (`POST /api/admin/stats`, the website's Server settings page and the
/// desktop's Relay Control) counts every member, as its list of recent joins already shows every
/// join: three members, none listed, one of them the admin asking.
///
/// Seen red 2026-11-03 with the dashboard on the directory's count (`get_member_count(None)`):
/// "the dashboard counts every member" (left Number(0), right 3).
#[test]
fn the_admins_count_every_member_listed_or_not() {
    use axum::extract::State;
    let st = fresh_state();
    let admin = key_of(5);
    sign_in(&st, &admin, "Admin");
    st.db.set_role(&admin, "admin").unwrap();
    sign_in(&st, &key_of(6), "Bea");
    sign_in(&st, &key_of(7), "Ann");
    assert_eq!(directory(&st, None).0, 0, "test setup: nobody is in the public directory");
    let ts = now_millis();
    let keys = DilithiumKeypair::from_seed(&derive_dilithium_seed(&[5; 32]));
    let sig = hex::encode(keys.sign(crate::relay::signed_request::request_preimage(crate::relay::audience::TEST_AUDIENCE, "admin_stats", ts).as_bytes()));
    let query = crate::relay::api::SignedBody { key: admin.clone(), timestamp: ts, sig };
    let stats = block(crate::relay::api::post_admin_stats(State(st.clone()), axum::Json(query))).expect("an admin's stats").0;
    assert_eq!(stats["user_count"], 3, "the dashboard counts every member");
    assert_eq!(stats["your_role"], "admin", "and says who asked: the website shows the owner's panels to the owner");
}

/// NO PROFILE HERE: NOTHING ASKED, AND HER KEY FINDS NOTHING HERE. Ann has an account here (she
/// signed in) but has saved no profile here, and a listed copy she signed on another server is
/// held. She never chose here, so this server leaves her out of its directory and its lookup
/// answers not found, as her app's box for this server says (unticked); the copy stays as it is
/// on the other servers (she chose it there). Her own request asks her to sign nothing: this
/// server keeps a copy only of a profile stored here (`handle_profile_sign`), and since BUG-241
/// the public copy of no profile is the withdrawal, which `sign_wanted` would ask for and the
/// sign handler would then drop.
///
/// Seen red 2026-11-03 before the two changes: "her own request asks for nothing" (left
/// Some(true), right Some(false)); with only the guard in: "her key finds nothing here" (left
/// 200, right 404).
#[test]
fn no_profile_here_asks_for_no_copy_and_answers_nothing_for_her_key() {
    let st = fresh_state();
    let ann = key_of(7);
    sign_in(&st, &ann, "Ann");
    let there = PublicCopy { name: "Ann".into(), bio: "chosen on another server".into(), socials: "{}".into(), ..Default::default() };
    let at0 = now_millis() - 60_000;
    st.db.store_signed_profile(&ann, &there, at0, &sign_copy(&[7; 32], &ann, &there, at0)).unwrap();

    let own = own_copy_for(&send(&st, &ann, json!({ "type": "profile_request", "name": "Ann" })), &ann);
    assert_eq!(own["stored"].as_bool(), Some(false), "test setup: no profile here");
    assert_eq!(own["sign_now"].as_bool(), Some(false), "her own request asks for nothing");
    assert_eq!(own["signed_at"].as_u64(), Some(at0), "and still says the time of the copy held");
    assert_eq!(lookup(&st, &ann).0, axum::http::StatusCode::NOT_FOUND, "her key finds nothing here");
    assert_eq!(st.db.get_signed_profile(&ann).unwrap().map(|h| h.copy()), Some(there), "the copy she chose elsewhere is left as it is");
}

// ── An erase takes the copy off the linked servers (BUG-191 Wave 2B, plan section 9 decision 2) ──

/// `key` erases their account, typing `name`, with `withdrawal`; what the relay sent meanwhile.
fn erase(st: &Arc<RelayState>, key: &str, name: &str, withdrawal: Option<Withdrawal>) -> Vec<RelayMessage> {
    let mut rx = st.broadcast_tx.subscribe();
    block(crate::relay::handlers::msg_handlers::handle_account_delete(st, key, name.to_string(), withdrawal));
    let mut out = Vec::new();
    while let Ok(m) = rx.try_recv() {
        out.push(m);
    }
    out
}

/// What the person's app sends with an erase: the withdrawal, dated after the copy the server holds
/// (`signed_at`, from their own copy), signed with the seed `[seed; 32]` for the key of `[for_key; 32]`.
fn withdrawal_by(seed: u8, for_key: u8, signed_at: u64) -> Withdrawal {
    let at = next_copy_time(now_millis(), signed_at, 0);
    Withdrawal { at, signature: sign_copy(&[seed; 32], &key_of(for_key), &withdrawal(), at) }
}

/// `name` (the key of `[seed; 32]`) saved a listed profile here, and their app signed its copy,
/// which this server kept and passed on to `other_server`. Returns their key and the copy's time.
fn listed_and_passed_on(st: &Arc<RelayState>, other_server: &mut tokio::sync::mpsc::UnboundedReceiver<String>, seed: u8, name: &str) -> (String, u64) {
    let key = key_of(seed);
    sign_in(st, &key, name);
    let own = own_copy_for(&send(st, &key, json!({ "type": "profile_update", "bio": "hi", "socials": "{}", "privacy": LISTED, "location": "Lisbon" })), &key);
    let (at, sig) = app_signs(&own, seed, 0);
    send_sign(st, &key, at, &sig);
    assert_eq!(gossip_got(other_server).len(), 1, "test setup: {name}'s listed copy went out");
    (key, at)
}

/// AN ERASE PASSES ON ONLY THE PERSON'S OWN WITHDRAWAL, BEFORE THEIR ACCOUNT GOES. Ann erases her
/// account with the withdrawal her app signed: the linked server gets it (nothing in it but the
/// mark, her signature over it), and her account and the copy held here are gone. An erase the
/// server refuses (her name mistyped) passes nothing on and keeps her copy. Bo's erase carries a
/// withdrawal another key signed, Cy's her own signature over her LISTED copy rather than the
/// withdrawal, and Di's none (an older app): each is erased, and nothing is passed on. An admin's
/// erase of Eve cannot carry one (only her key can sign it): erased, nothing passed on, and the
/// linked server keeps her copy.
///
/// Seen red 2026-10-12 with the `withdraw_on_erase` call taken out of `handle_account_delete`:
/// "Ann's withdrawal reaches the linked server" (left 0, right 1); with it called AFTER `carry_out`
/// instead of before: the same (the copy held here is gone with the account, so the store keeps
/// no withdrawal and nothing goes); and with the signature check skipped in `withdraw_on_erase`
/// (`good` always true): "a withdrawal another key signed was passed on".
#[test]
fn an_erase_passes_on_only_the_persons_own_withdrawal() {
    let st = fresh_state();
    let mut other_server = link_a_server(&st, "peer_b");
    let (ann, ann_at) = listed_and_passed_on(&st, &mut other_server, 7, "Ann");

    erase(&st, &ann, "ann", Some(withdrawal_by(7, 7, ann_at)));
    assert!(gossip_got(&mut other_server).is_empty(), "a refused erase passes nothing on");
    assert!(st.db.get_signed_profile(&ann).unwrap().is_some_and(|h| !is_withdrawal(&h.copy())), "and keeps her copy");

    let mine = withdrawal_by(7, 7, ann_at);
    erase(&st, &ann, "Ann", Some(mine.clone()));
    let got = gossip_got(&mut other_server);
    assert_eq!(got.len(), 1, "Ann's withdrawal reaches the linked server");
    assert_eq!(copy_in(&got[0]), withdrawal(), "nothing in it but the mark: {}", got[0]);
    assert_eq!((got[0]["public_key"].as_str(), got[0]["timestamp"].as_u64()), (Some(ann.as_str()), Some(mine.at)));
    assert!(verify_copy(&ann, &withdrawal(), mine.at, got[0]["signature"].as_str().unwrap()), "signed by her key");
    assert_eq!(st.db.current_name_for_key(&ann).unwrap(), None, "her account is erased");
    assert!(st.db.get_signed_profile(&ann).unwrap().is_none(), "and the copy held here with it");

    let (bo, bo_at) = listed_and_passed_on(&st, &mut other_server, 8, "Bo");
    erase(&st, &bo, "Bo", Some(withdrawal_by(9, 8, bo_at)));
    assert!(gossip_got(&mut other_server).is_empty(), "a withdrawal another key signed was passed on");
    assert_eq!(st.db.current_name_for_key(&bo).unwrap(), None, "Bo is erased all the same");

    let (cy, cy_at) = listed_and_passed_on(&st, &mut other_server, 10, "Cy");
    let listed = public_copy("Cy", "hi", "", "", "{}", "", "Lisbon", "", LISTED);
    let at = next_copy_time(now_millis(), cy_at, 0);
    erase(&st, &cy, "Cy", Some(Withdrawal { at, signature: sign_copy(&[10; 32], &cy, &listed, at) }));
    assert!(gossip_got(&mut other_server).is_empty(), "her signature over her listed copy is not a withdrawal");
    assert_eq!(st.db.current_name_for_key(&cy).unwrap(), None);

    let (di, _) = listed_and_passed_on(&st, &mut other_server, 11, "Di");
    erase(&st, &di, "Di", None);
    assert!(gossip_got(&mut other_server).is_empty(), "no withdrawal sent, nothing passed on");
    assert_eq!(st.db.current_name_for_key(&di).unwrap(), None, "an older app's erase still erases");

    let (eve, _) = listed_and_passed_on(&st, &mut other_server, 12, "Eve");
    sign_in(&st, "admin_key", "Admin");
    st.db.set_role("admin_key", "admin").unwrap();
    block(crate::relay::handlers::account_erase::handle_admin_erase(&st, "admin_key", eve.clone(), "Eve".to_string()));
    assert_eq!(st.db.current_name_for_key(&eve).unwrap(), None, "the admin erased Eve");
    assert!(gossip_got(&mut other_server).is_empty(), "an admin's erase has no withdrawal to pass on");
}

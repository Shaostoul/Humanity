//! BUG-NEW, 2026-12-21: the desktop's open group against a server on this machine's loopback
//! address that answers a member's signed reads as the relay does. Every 2 seconds the app loaded
//! the open group from nothing (four to six reads and every epoch key opened again), went on asking
//! at that rate after the server had answered 429 with a time to wait, and drew an empty group when
//! a read of its log failed. The website had the first two parts already (BUG-590). The group's
//! objects are real: signed with ML-DSA-65, sealed with ML-KEM-768.

use super::*;
use crate::net::api_v2::{self, P2pGroupInfo};
use crate::net::group_e2ee::{build_group_epoch_key_v1, build_group_msg_v1, random_epoch_key, GroupMemberKey};
use crate::net::keys::IdentityKeys;
use humanity_protocol::encoding::{cbor_map, cbor_text};
use humanity_protocol::object::ObjectBuilder;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Older than the 20 s for which the view keeps a just-shown message its server has not listed yet.
const T0: u64 = 1_790_000_000_000;

/// What the server holds, changed by a test while the app reads it.
#[derive(Default)]
struct Held {
    group: Value,
    epochs: Vec<Value>,
    members: Vec<Value>,
    messages: Vec<Value>,
    /// Answer every read with this instead: a status, and the seconds of its `Retry-After`.
    refuse: Option<(u16, Option<u64>)>,
    /// The address of each read, in the order they came.
    asked: Vec<String>,
}

fn serve(held: Arc<Mutex<Held>>) -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port");
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    std::thread::spawn(move || {
        for stream in listener.incoming().take(64) {
            let Ok(mut s) = stream else { continue };
            let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
            let (mut got, mut buf) = (Vec::new(), [0u8; 8192]);
            let path = loop {
                let Ok(n) = s.read(&mut buf) else { break String::new() };
                if n == 0 {
                    break String::new();
                }
                got.extend_from_slice(&buf[..n]);
                let text = String::from_utf8_lossy(&got).to_string();
                let Some(end) = text.find("\r\n\r\n") else { continue };
                let len = text[..end].lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse::<usize>().ok())).unwrap_or(0);
                if got.len() >= end + 4 + len {
                    break text.split_whitespace().nth(1).unwrap_or("").to_string();
                }
            };
            if path.is_empty() {
                continue;
            }
            let mut h = held.lock().unwrap();
            let last = path.rsplit('/').next().unwrap_or("").to_string();
            let what = if path.starts_with("/api/v2/objects/") { "group".to_string() } else { last };
            h.asked.push(what.clone());
            let (status, wait, body) = match (h.refuse, what.as_str()) {
                (Some((status, wait)), _) => (status, wait, json!({ "error": "wait" })),
                (None, "group") => (200, None, h.group.clone()),
                (None, "epoch") => h.epochs.last().map_or((404, None, json!({})), |e| (200, None, e.clone())),
                (None, "epochs") => (200, None, json!({ "epochs": h.epochs })),
                (None, "members") => (200, None, json!({ "members": h.members })),
                (None, "messages") => (200, None, json!({ "messages": h.messages })),
                _ => (404, None, json!({})),
            };
            drop(h);
            let (body, wait) = (body.to_string(), wait.map(|s| format!("Retry-After: {s}\r\n")).unwrap_or_default());
            let _ = write!(s, "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\n{wait}Content-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        }
    });
    base
}

fn person(n: u8) -> (IdentityKeys, String, String) {
    let keys = IdentityKeys::from_seed(&[n; 32]).expect("32 bytes");
    let hex = keys.public_key_hex();
    let fp = api_v2::author_fingerprint_hex(&keys.public_key());
    (keys, hex, fp)
}

/// Ann's group "Readers", which Ben is in: Ben's app is on its server with the group open.
struct Room {
    held: Arc<Mutex<Held>>,
    gs: GuiState,
    ann: IdentityKeys,
    ann_fp: String,
    to: Vec<(String, String)>,
    gid: String,
    keys: Vec<Vec<u8>>,
}

impl Room {
    fn open() -> Room {
        crate::config::keep_saves_off_disk();
        let ((ann, ann_hex, ann_fp), (ben, ben_hex, ben_fp)) = (person(41), person(42));
        let group = ObjectBuilder::new("group_v1").created_at(T0).payload_cbor(&cbor_map(vec![("name", cbor_text("Readers"))])).unwrap();
        let (gid, group) = api_v2::sign_submission(&ann, group).unwrap();
        let to = vec![(ann_fp.clone(), ann.dm_keypair().unwrap().public_base64()), (ben_fp, ben.dm_keypair().unwrap().public_base64())];
        let held = Held {
            group: serde_json::from_str(&group).unwrap(),
            members: vec![json!({ "pubkey": ann_hex }), json!({ "pubkey": ben_hex })],
            ..Default::default()
        };
        let held = Arc::new(Mutex::new(held));
        let mut gs = GuiState::default();
        gs.servers.server_url = serve(held.clone());
        gs.identity.identity_keys = Some(ben);
        gs.profile.profile_public_key = ben_hex.clone();
        gs.chat.p2p_groups = vec![P2pGroupInfo { group_id: gid.clone(), name: "Readers".into(), members: vec![ann_hex, ben_hex], is_creator: false }];
        gs.chat.chat_active_channel = format!("p2pgroup:{gid}");
        let mut room = Room { held, gs, ann, ann_fp, to, gid, keys: Vec::new() };
        room.new_key();
        room.ann_says(0, "Chapter one is up");
        room
    }

    /// Ann issues the next epoch key, sealed to both.
    fn new_key(&mut self) {
        let key = random_epoch_key();
        let to: Vec<GroupMemberKey> = self.to.iter().map(|(fp, k)| GroupMemberKey { fp: fp.clone(), kyber_pub_b64: k.clone() }).collect();
        let (_, json) = api_v2::sign_submission(&self.ann, build_group_epoch_key_v1(&self.gid, self.keys.len() as u64 + 1, &key, &to).unwrap()).unwrap();
        self.held.lock().unwrap().epochs.push(serde_json::from_str(&json).unwrap());
        self.keys.push(key);
    }

    /// Ann's message, under the newest key, `i` minutes into the group.
    fn ann_says(&mut self, i: u64, text: &str) {
        let b = build_group_msg_v1(&self.gid, self.keys.len() as u64, self.keys.last().unwrap(), text).unwrap().created_at(T0 + i * 60_000);
        let (id, json) = api_v2::sign_submission(&self.ann, b).unwrap();
        let mut v: Value = serde_json::from_str(&json).unwrap();
        v["object_id"] = json!(id);
        v["author_fp"] = json!(self.ann_fp);
        self.held.lock().unwrap().messages.push(v);
    }

    /// A frame of the open group once its 2 seconds are over, and the answer applied: what was asked.
    fn tick(&mut self) -> Vec<String> {
        self.held.lock().unwrap().asked.clear();
        self.gs.chat.p2p_group_last_fetch = None;
        let gid = self.gid.clone();
        poll_open_group(&mut self.gs, &gid);
        let end = Instant::now() + Duration::from_secs(60);
        while self.gs.chat.p2p_group_loader.is_some() {
            assert!(Instant::now() < end, "the server on this machine answers");
            std::thread::sleep(Duration::from_millis(5));
            drain_p2p_loaders(&mut self.gs);
        }
        let mut asked = self.held.lock().unwrap().asked.clone();
        asked.sort();
        asked
    }

    fn said(&self) -> Vec<&str> {
        self.gs.chat.chat_messages.iter().map(|m| m.content.as_str()).collect()
    }
}

/// An open group is refreshed with two reads, and a whole load comes when someone joined or the
/// half minute is over.
#[test]
fn bug_new_an_open_group_is_refreshed_with_two_reads() {
    let mut r = Room::open();
    assert_eq!(r.tick(), ["epochs", "group", "members", "messages"], "opened: loaded in full");
    assert_eq!(r.said(), ["Chapter one is up"]);
    r.ann_says(1, "Chapter two is up");
    assert_eq!(r.tick(), ["epoch", "messages"], "then the log, and whether there is a newer key");
    assert_eq!(r.said(), ["Chapter one is up", "Chapter two is up"]);
    assert_eq!(r.gs.chat.chat_messages[1].sender_key, person(41).1, "the roster is kept: the message is Ann's");
    // The group list, read every 6 s, counts a third member.
    r.gs.chat.p2p_groups[0].members.push(person(43).1);
    assert!(r.tick().contains(&"members".to_string()), "someone joined: the roster is read again");
    r.gs.chat.p2p_groups[0].members.pop();
    assert_eq!(r.tick(), ["epoch", "messages"]);
    r.gs.chat.p2p_group_last_full = Instant::now().checked_sub(FULL_LOAD_EVERY);
    assert!(r.tick().contains(&"members".to_string()), "the half minute is over: loaded in full");
}

/// A new key issued while the group is open is taken up by the next refresh: what is said under it
/// is read, what was said before stays readable, and this person's next message goes out under it.
#[test]
fn bug_new_a_refresh_takes_up_a_new_group_key() {
    let mut r = Room::open();
    r.tick();
    r.new_key();
    r.ann_says(1, "New key, chapter two");
    assert_eq!(r.tick(), ["epoch", "messages"]);
    assert_eq!(r.said(), ["Chapter one is up", "New key, chapter two"], "both keys open the log");
    assert_eq!(r.gs.chat.p2p_group_chat_epoch, 2, "the next message is sent under the new key");
    assert_eq!(r.gs.chat.p2p_group_chat_epoch_key.as_ref(), r.keys.last());
    assert!(r.tick().contains(&"members".to_string()), "a new key means the members changed: loaded in full");
    // One not sealed to Ben changes nothing, and does not make every refresh a full load.
    r.to.pop();
    r.new_key();
    assert_eq!(r.tick(), ["epoch", "messages"]);
    assert_eq!(r.tick(), ["epoch", "messages"]);
    assert_eq!(r.gs.chat.p2p_group_chat_epoch, 2);
}

/// The creator removes someone while a full load is on its way: the load's older key does not come
/// back in place of the new one, which the person removed does not hold.
#[test]
fn bug_new_a_load_on_its_way_never_brings_an_older_group_key_back() {
    let mut r = Room::open();
    r.tick();
    let gid = r.gid.clone();
    spawn_group_load(&mut r.gs, &gid, false);
    let (_, late) = r.gs.chat.p2p_group_loader.take().unwrap();
    let mut late = late.recv_timeout(Duration::from_secs(20)).unwrap();
    late.keys = Some([(1, r.keys[0].clone())].into());
    late.full = true;
    // As engine/group_report.rs does when the removal is done.
    let new = random_epoch_key();
    r.gs.chat.p2p_group_chat_epoch = 2;
    r.gs.chat.p2p_group_epoch_keys.insert(2, new.clone());
    r.gs.chat.p2p_group_chat_epoch_key = Some(new.clone());
    apply_group_load(&mut r.gs, late);
    assert_eq!((r.gs.chat.p2p_group_chat_epoch, r.gs.chat.p2p_group_chat_epoch_key.as_ref()), (2, Some(&new)), "the next message is sent under the new key");
}

/// A server that answers 429 is asked nothing more until the time it gave is over.
#[test]
fn bug_new_the_open_group_waits_as_long_as_the_server_asks() {
    let mut r = Room::open();
    r.tick();
    r.held.lock().unwrap().refuse = Some((429, Some(50)));
    assert!(!r.tick().is_empty());
    let left = crate::net::read_wait::held(&r.gs.servers.server_url).expect("the wait is kept");
    assert!(left <= Duration::from_secs(50) && left > Duration::from_secs(5), "as long as it asked, not the five seconds of a 429 that names none: {left:?}");
    r.held.lock().unwrap().refuse = None;
    r.ann_says(1, "Chapter two is up");
    assert_eq!(r.tick(), Vec::<String>::new(), "it asked us to wait: nothing is sent");
    spawn_groups_list_refresh(&mut r.gs);
    assert!(r.gs.chat.p2p_groups_list_loader.is_none(), "nor is the list of groups read");
    assert_eq!(r.said(), ["Chapter one is up"], "what was read stays on the screen");
    crate::net::read_wait::end_for_tests(&r.gs.servers.server_url);
    assert_eq!(r.tick(), ["epoch", "messages"], "the wait is over");
    assert_eq!(r.said(), ["Chapter one is up", "Chapter two is up"]);
}

/// A failed read never empties an open group, and a group that could not be read when it was opened
/// says so instead of "no messages".
#[test]
fn bug_new_a_failed_read_keeps_the_open_group() {
    let mut r = Room::open();
    r.tick();
    r.held.lock().unwrap().refuse = Some((500, None));
    r.tick();
    assert_eq!(r.said(), ["Chapter one is up"], "a failed refresh keeps the messages");
    r.gs.chat.p2p_group_last_full = None;
    r.tick();
    assert_eq!(r.said(), ["Chapter one is up"], "and so does a failed full load");
    assert!(r.gs.chat.p2p_group_chat_epoch_key.is_some() && !r.gs.chat.p2p_group_fp_to_key.is_empty(), "with the key and the names");

    let mut r = Room::open();
    r.held.lock().unwrap().refuse = Some((500, None));
    r.tick();
    let (ctx, theme) = crate::gui::pages::chat::room_history::read_back_tests::ctx_theme();
    let words = |gs: &mut GuiState| {
        // Drawn without a poll of its own: the last read was just now.
        gs.chat.p2p_group_last_fetch = Some(Instant::now());
        gs.chat.p2p_groups_last_fetch = Some(Instant::now());
        let out = crate::gui::pages::chat::room_history::read_back_tests::settled(&ctx, &theme, gs);
        let failed = humanity_core::i18n::t("chat.rows.group_read_failed");
        crate::gui::screen_surface::find_text_in_shapes(&out.shapes, failed).is_some()
    };
    assert!(words(&mut r.gs), "it says the group could not be read");
    r.held.lock().unwrap().refuse = None;
    r.tick();
    assert_eq!(r.said(), ["Chapter one is up"], "and shows it once it can be");
    assert!(!words(&mut r.gs));
}

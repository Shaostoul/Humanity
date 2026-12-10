// Child of engine/org_mail.rs (#[path]): organisations rung 2's delivery between two desktop apps,
// each with its own state and a socket that records what is sent, no screen and no server: what one
// app sends is opened with the other's seed and handed to its arrival rule, as the relay would hand
// it over. Each test was seen failing once on purpose, recorded at the test.

use super::*;
use crate::net::dm_pq::DmInner;
use humanity_protocol::org::{Act, Directory, MEMBER};
use humanity_protocol::pq_crypto::{derive_dilithium_seed, DilithiumKeypair};
use serde_json::Value;
use std::sync::mpsc::Receiver;

fn identity(n: u8) -> (Vec<u8>, String) {
    let seed = vec![n; 32];
    (seed.clone(), hex::encode(DilithiumKeypair::from_seed(&derive_dilithium_seed(&seed)).public_key()))
}

fn kyber(seed: &[u8]) -> String {
    crate::net::dm_pq::DmPqKeypair::from_bip39_seed(seed).unwrap().public_base64()
}

/// A signed-in app whose socket records what is sent, its mailbox read, holding the checked key
/// cards of `others` (seed, key).
fn app(seed: &[u8], me: &str, others: &[(&[u8], &str)]) -> (GuiState, Receiver<String>) {
    let mut gs = GuiState::default();
    gs.profile_public_key = me.to_string();
    gs.private_key_bytes = Some(seed.to_vec());
    for (s, k) in others {
        gs.peer_kyber_keys.insert(k.to_string(), kyber(s));
    }
    let (client, sent) = crate::net::ws_client::WsClient::recording();
    gs.ws_client = Some(client);
    gs.dm_fetch = crate::net::mailbox_fetch::MailboxFetch::already_read();
    assert!(ensure(&mut gs));
    (gs, sent)
}

/// Pump `gs`'s waiting deliveries out (as many frames as it takes), and hand every `dm_put` sealed
/// to `to` (key `to_key`, seed `to_seed`) to that app's arrival rule. How many notes arrived.
fn deliver(gs: &mut GuiState, sent: &Receiver<String>, to: &mut GuiState, to_key: &str, to_seed: &[u8]) -> usize {
    let mut n = 0;
    for _ in 0..20 {
        gs.pass_pacer = Default::default();
        pump(gs, std::time::Instant::now());
        let frames: Vec<Value> = sent.try_iter().map(|f| serde_json::from_str(&f).unwrap()).collect();
        for put in frames.iter().filter(|v| v["type"] == "dm_put" && v["to"] == to_key) {
            let kp = crate::net::dm_pq::DmPqKeypair::from_bip39_seed(to_seed).unwrap();
            let inner: DmInner = crate::net::dm_pq::parse_verify_inner(&crate::net::dm_pq::open_v2(&kp, put["content"].as_str().unwrap()).unwrap()).unwrap();
            assert!(screens_dm(to, &inner), "an organisation note is never shown as a message");
            n += 1;
        }
        if gs.orgs_page.outbox_len() == 0 {
            break;
        }
    }
    n
}

fn state(gs: &mut GuiState, org: &str) -> humanity_protocol::org::OrgState {
    gs.orgs_page.state_of(org).cloned().expect("the organisation folds here")
}

/// The whole of rung 2's delivery between two apps, with nobody copying text: A founds and invites
/// B; the invitation reaches B's app, which shows it; B accepts; the acceptance reaches A, whose app
/// sends B the whole log; A's later change reaches B and applies there; both apps fold the same
/// bytes to the same log. Then A removes B: the removal reaches B, and nothing after it does.
///
/// Red first, 2026-11-15: with `forward_joins` not called in `take`, "B holds the whole log" failed
/// (B's app held only the invitation's chain and its own acceptance, not A's change made while the
/// invitation was open); with `recipients` also listing everyone ever invited, "nothing after the
/// removal reaches B" failed.
#[test]
fn a_change_delivered_by_sealed_dm_is_applied_by_the_other_members_app() {
    let ((sa, ka), (sb, kb)) = (identity(41), identity(42));
    let (mut a, sent_a) = app(&sa, &ka, &[(&sb, &kb)]);
    let (mut b, sent_b) = app(&sb, &kb, &[(&sa, &ka)]);
    let org = a.orgs_page.found(&sa, "Cart crew", "Saturday cans", Directory::Members).expect("founds");
    let b_key = hex::decode(&kb).unwrap();
    let (inv, refused) = a.orgs_page.sign(&sa, &org, Act::Invite { who: b_key.clone(), role: MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
    assert_eq!(refused, None);
    let inv = inv.object_id().unwrap().to_hex();

    assert!(deliver(&mut a, &sent_a, &mut b, &kb, &sb) >= 1, "the invitation reaches B");
    assert!(b.orgs_page.objects(&org).len() >= 2, "B's app keeps the invitation");
    // A change while the invitation is open: not in the invitation's chain, so B gets it only with the
    // whole log the inviter sends after B joins.
    a.orgs_page.sign(&sa, &org, Act::Settings { name: None, about: Some("Saturday cans, Kitsap".into()), directory: None }).unwrap();
    deliver(&mut a, &sent_a, &mut b, &kb, &sb);
    let (_, refused) = b.orgs_page.sign(&sb, &org, Act::Accept { invite: inv }).unwrap();
    assert_eq!(refused, None);

    assert!(deliver(&mut b, &sent_b, &mut a, &ka, &sa) >= 1, "the acceptance reaches A");
    assert!(state(&mut a, &org).member(&b_key).is_some(), "A's app applied B's acceptance");
    deliver(&mut a, &sent_a, &mut b, &kb, &sb);
    assert_eq!(b.orgs_page.objects(&org).len(), a.orgs_page.objects(&org).len(), "B holds the whole log");

    a.orgs_page.sign(&sa, &org, Act::Settings { name: Some("Cart crew of Kitsap".into()), about: None, directory: None }).unwrap();
    assert!(deliver(&mut a, &sent_a, &mut b, &kb, &sb) >= 1);
    let (sa_state, sb_state) = (state(&mut a, &org), state(&mut b, &org));
    assert_eq!(sb_state.name, "Cart crew of Kitsap", "A's change applied in B's app");
    assert_eq!(sb_state.held, 0, "nothing waits in B's app");
    assert_eq!(sa_state.log, sb_state.log, "both apps fold the same log");

    a.orgs_page.sign(&sa, &org, Act::Remove { who: b_key.clone() }).unwrap();
    assert!(deliver(&mut a, &sent_a, &mut b, &kb, &sb) >= 1, "the removal reaches B");
    assert!(state(&mut b, &org).member(&b_key).is_none(), "B's app knows B was removed");
    a.orgs_page.sign(&sa, &org, Act::Settings { name: Some("Cans".into()), about: None, directory: None }).unwrap();
    assert_eq!(deliver(&mut a, &sent_a, &mut b, &kb, &sb), 0, "nothing after the removal reaches B");
}

/// A forged change is refused: a note whose entry's signature was broken on the way is merged as
/// bytes but never applied (the fold drops it), and a note sealed by someone outside the
/// organisation is not merged at all.
///
/// Red first, 2026-11-15: with `judge` answering Merge for everyone, "a stranger's note is not
/// merged" failed (the stranger's entry sat in B's log).
#[test]
fn a_forged_or_strangers_change_is_never_applied() {
    let ((sa, ka), (sb, kb), (ss, ks)) = (identity(51), identity(52), identity(59));
    let (mut a, sent_a) = app(&sa, &ka, &[(&sb, &kb)]);
    let (mut b, sent_b) = app(&sb, &kb, &[(&sa, &ka)]);
    let org = a.orgs_page.found(&sa, "Club", "", Directory::Members).unwrap();
    let (inv, _) = a.orgs_page.sign(&sa, &org, Act::Invite { who: hex::decode(&kb).unwrap(), role: MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
    deliver(&mut a, &sent_a, &mut b, &kb, &sb);
    b.orgs_page.sign(&sb, &org, Act::Accept { invite: inv.object_id().unwrap().to_hex() }).unwrap();
    deliver(&mut b, &sent_b, &mut a, &ka, &sa);
    deliver(&mut a, &sent_a, &mut b, &kb, &sb);
    let before = state(&mut b, &org);

    // A real change by A with its signature broken, delivered to B in A's own note.
    let heads = state(&mut a, &org).heads;
    let kp_a = DilithiumKeypair::from_seed(&derive_dilithium_seed(&sa));
    let mut forged = humanity_protocol::org::build_entry(&kp_a, &org, &Act::Remove { who: hex::decode(&kb).unwrap() }, &heads, now_ms()).unwrap();
    forged.signature[7] ^= 0xff;
    let text = crate::gui::org_mail::note_texts(&org, &[forged]).remove(0);
    let inner = DmInner { from: ka.clone(), to: kb.clone(), ts: now_ms(), text, sig_b64: String::new(), cert: None };
    assert!(screens_dm(&mut b, &inner));
    let after = state(&mut b, &org);
    assert!(after.member(&hex::decode(&kb).unwrap()).is_some(), "the forged removal is not applied");
    assert_eq!(after.log, before.log);

    // A stranger's own signed change, sealed to B: not merged.
    let kp_s = DilithiumKeypair::from_seed(&derive_dilithium_seed(&ss));
    let theirs = humanity_protocol::org::build_entry(&kp_s, &org, &Act::Leave, &heads, now_ms()).unwrap();
    let n = b.orgs_page.objects(&org).len();
    let text = crate::gui::org_mail::note_texts(&org, &[theirs]).remove(0);
    let inner = DmInner { from: ks.clone(), to: kb.clone(), ts: now_ms(), text, sig_b64: String::new(), cert: None };
    assert!(screens_dm(&mut b, &inner));
    assert_eq!(b.orgs_page.objects(&org).len(), n, "a stranger's note is not merged");
}

/// BUG-466'S `resync`: the relay told A's socket it skipped frames (it fell behind the broadcast
/// channel), so the answer to a note on its way may be gone. The note goes back in A's queue, no
/// answer is awaited for it any more, and it goes out again; B's app, which had it already, keeps
/// it once.
/// Seen red 2026-12-08 with the resync handling doing nothing (the frame dropped): "no answer is
/// awaited any more" failed.
#[test]
fn a_note_whose_answer_was_skipped_goes_again_after_a_resync_and_is_kept_once() {
    let ((sa, ka), (sb, kb)) = (identity(61), identity(62));
    let (mut a, sent_a) = app(&sa, &ka, &[(&sb, &kb)]);
    let (mut b, _sent_b) = app(&sb, &kb, &[(&sa, &ka)]);
    let org = a.orgs_page.found(&sa, "Cart crew", "Saturday cans", Directory::Members).expect("founds");
    a.orgs_page.sign(&sa, &org, Act::Invite { who: hex::decode(&kb).unwrap(), role: MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
    assert!(deliver(&mut a, &sent_a, &mut b, &kb, &sb) >= 1, "set up: the invitation reaches B");
    assert!(!a.orgs_page.mail.sent.is_empty() && a.orgs_page.outbox_len() == 0, "set up: on its way, its answer not come");
    let kept = b.orgs_page.objects(&org).len();

    // What `resync` does to the sends on their way (engine/mailbox.rs `on_resync` calls it; that
    // file is the engine's, which test code here may not reach: scripts/check-crate-layers.js).
    crate::engine::put_answer::unanswered_now(&mut a);
    assert!(a.orgs_page.mail.sent.is_empty(), "no answer is awaited any more");
    assert!(a.orgs_page.outbox_len() >= 1, "the note waits to go again");
    assert!(deliver(&mut a, &sent_a, &mut b, &kb, &sb) >= 1, "and goes again");
    assert_eq!(b.orgs_page.objects(&org).len(), kept, "B's app keeps it once");
}

/// The relay's day in these tests.
const DAY: i64 = 20_800;

/// A real organisation pass `issuer` (seed) gives `grantee` for `org`, through DAY + 30.
fn org_pass(issuer_seed: &[u8], issuer: &str, grantee: &str, org: &str) -> String {
    let serial = humanity_protocol::pq_crypto::org_pass_serial(issuer_seed, org, grantee);
    humanity_protocol::pq_crypto::build_org_pass(issuer_seed, "united-humanity.us", issuer, grantee, &serial, DAY + 30, DAY).unwrap()
}

/// Twelve real passes of twelve members for a newcomer `to`, as a forwarder carries them (about
/// 4,500 bytes each: the grantee's whole key in hex).
fn forwarded_passes(org: &str, to: &str) -> Vec<crate::gui::org_door::NotePass> {
    passes_of_members(org, to, 12)
}

/// `n` real passes of `n` members for a newcomer `to`.
fn passes_of_members(org: &str, to: &str, n: u8) -> Vec<crate::gui::org_door::NotePass> {
    (0..n)
        .map(|i| {
            let (seed, issuer) = identity(100 + i);
            crate::gui::org_door::NotePass { from: Some(issuer.clone()), to: Some(to.to_string()), pass: org_pass(&seed, &issuer, to, org) }
        })
        .collect()
}

/// Every `dm_put` to `to` waiting on `sent`, opened with `to_seed`: (frame length, the frame, the
/// inner payload's text).
fn opened(sent: &Receiver<String>, to: &str, to_seed: &[u8]) -> Vec<(usize, Value, String)> {
    let kp = crate::net::dm_pq::DmPqKeypair::from_bip39_seed(to_seed).unwrap();
    sent.try_iter()
        .filter_map(|f| {
            let v: Value = serde_json::from_str(&f).unwrap();
            (v["type"] == "dm_put" && v["to"] == to).then(|| {
                let inner = crate::net::dm_pq::parse_verify_inner(&crate::net::dm_pq::open_v2(&kp, v["content"].as_str().unwrap()).unwrap()).unwrap();
                (f.len(), v, inner.text)
            })
        })
        .collect()
}

/// A founds an organisation and signs `n` changes; A holds B's pass (so its notes to B go through
/// the door, each frame carrying it) on relay day DAY. The ids of the changes.
fn founded_with_changes(a: &mut GuiState, sa: &[u8], ka: &str, sb: &[u8], kb: &str, n: usize) -> (String, Vec<String>) {
    let org = a.orgs_page.found(sa, "Cart crew", "Saturday cans", Directory::Members).expect("founds");
    let ids = (0..n)
        .map(|i| {
            let (o, _) = a.orgs_page.sign(sa, &org, Act::Listing { name: format!("A {i}"), level: humanity_protocol::org::Listing::Members }).unwrap();
            o.object_id().unwrap().to_hex()
        })
        .collect();
    a.orgs_page.door_live.today = Some(DAY);
    let held = org_pass(sb, kb, ka, &org);
    assert_eq!(a.orgs_page.door_edit(|r| r.keep_held(&org, kb, ka, &held, DAY)), Some(true), "set up: A holds B's pass");
    (org, ids)
}

/// D10'S FRAME-SIZE TEST, desktop (BUG-491; D6; rung 0's acceptance, v16): real signed changes and
/// real waiting passes for one recipient, sealed and sent through the door, as v16-pass-packing
/// models it: a bare note with 62 passes (a forwarder's week), and a full note of 7 changes with 10.
/// Every frame stays under 131,072 - 8,192 (the relay ends the connection of a socket whose message
/// passes 131,072 bytes), and every change and every pass arrives.
/// Seen red 2026-12-09 with the old packer (every pass in the first note): "assertion `left ==
/// right` failed: every pass arrives / left: 0 / right: 62" (each over-limit frame held back by the
/// send guard; before the guard, it ended the connection).
#[test]
fn no_frame_passes_the_limit_however_many_passes_wait() {
    let ((sa, ka), (sb, kb)) = (identity(71), identity(72));
    let (mut a, sent_a) = app(&sa, &ka, &[(&sb, &kb)]);
    let (org, ids) = founded_with_changes(&mut a, &sa, &ka, &sb, &kb, 7);
    let _ = sent_a.try_iter().count();
    let send_all = |a: &mut GuiState, item: OutItem| {
        a.orgs_page.queue(vec![item]);
        let mut frames = Vec::new();
        for _ in 0..30 {
            a.pass_pacer = Default::default();
            pump(a, std::time::Instant::now());
            frames.extend(opened(&sent_a, &kb, &sb));
            if a.orgs_page.outbox_len() == 0 {
                break;
            }
        }
        frames
    };
    let bare = passes_of_members(&org, &kb, 62);
    let frames = send_all(&mut a, OutItem { org: org.clone(), to: kb.clone(), ids: Vec::new(), passes: bare.clone() });
    let mut got = Vec::new();
    for (len, put, text) in &frames {
        assert!(*len <= crate::gui::org_mail::FRAME_MAX, "a frame of {len} bytes stays under the relay's limit");
        assert!(put["org_pass"].is_string() && put["carries_pass"] == true, "through the door, marked as carrying passes");
        got.extend(crate::gui::org_door::passes_of(text));
    }
    assert_eq!(got.len(), bare.len(), "every pass arrives");
    assert!(bare.iter().all(|p| got.contains(p)));
    println!("62 passes: {} frames of {:?} bytes", frames.len(), frames.iter().map(|(l, _, _)| *l).collect::<Vec<_>>());
    let passes = passes_of_members(&org, &kb, 10);
    let frames = send_all(&mut a, OutItem { org: org.clone(), to: kb.clone(), ids: ids.clone(), passes: passes.clone() });
    assert!(!frames.is_empty(), "the delivery went");
    let (mut got_passes, mut got_objects) = (Vec::new(), Vec::new());
    for (len, put, text) in &frames {
        assert!(*len <= crate::gui::org_mail::FRAME_MAX, "a frame of {len} bytes stays under the relay's limit");
        assert!(put["org_pass"].is_string(), "each note goes through the door");
        let carried = crate::gui::org_door::passes_of(text);
        assert_eq!(put["carries_pass"] == true, !carried.is_empty(), "marked as carrying passes exactly when it does");
        got_passes.extend(carried);
        got_objects.extend(crate::gui::org_mail::parse_note(text).unwrap().1.iter().map(|o| o.object_id().unwrap().to_hex()));
    }
    assert_eq!(got_passes.len(), passes.len(), "every pass arrives");
    assert!(ids.iter().all(|id| got_objects.contains(id)), "every change arrives");
    println!("frames: {:?}", frames.iter().map(|(l, _, _)| *l).collect::<Vec<_>>());
}

/// A FAILED BUILD LOSES NOTHING (BUG-491): a delivery whose notes cannot be sealed (here a broken
/// key card) waits in the queue with every pass it carries, and goes once it can.
/// Seen red 2026-12-09 with the delivery taken out of the queue before it was built: "assertion
/// `left == right` failed: the delivery waits, passes and all / left: 0 / right: 12".
#[test]
fn a_delivery_that_cannot_be_built_waits_with_its_passes() {
    let ((sa, ka), (sb, kb)) = (identity(73), identity(74));
    let (mut a, sent_a) = app(&sa, &ka, &[(&sb, &kb)]);
    let (org, ids) = founded_with_changes(&mut a, &sa, &ka, &sb, &kb, 2);
    let passes = forwarded_passes(&org, &kb);
    let good = a.peer_kyber_keys.insert(kb.clone(), "not a key".into()).unwrap();
    a.orgs_page.queue(vec![OutItem { org: org.clone(), to: kb.clone(), ids, passes }]);
    pump(&mut a, std::time::Instant::now());
    assert_eq!(opened(&sent_a, &kb, &sb).len(), 0, "nothing could go");
    let waiting: usize = (0..a.orgs_page.outbox_len()).filter_map(|i| a.orgs_page.outbox_item(i)).filter(|it| it.to == kb).map(|it| it.passes.len()).sum();
    assert_eq!(waiting, 12, "the delivery waits, passes and all");
    a.peer_kyber_keys.insert(kb.clone(), good);
    let mut arrived = 0;
    for _ in 0..10 {
        a.pass_pacer = Default::default();
        pump(&mut a, std::time::Instant::now());
        arrived += opened(&sent_a, &kb, &sb).iter().map(|(_, _, t)| crate::gui::org_door::passes_of(t).len()).sum::<usize>();
    }
    assert_eq!(arrived, 12, "and goes once it can");
}

/// A DROPPED CONNECTION LOSES NOTHING (BUG-491; D4, "on reconnecting"): notes sent and not yet
/// answered when the connection ends go back in the queue, passes and all, and go out again on the
/// next connection (not only after the relay's `resync`).
/// Seen red 2026-12-09 with `pump` returning at once while disconnected (the build): "no answer is
/// awaited from a closed connection".
#[test]
fn a_dropped_connection_sends_the_unanswered_notes_again() {
    let ((sa, ka), (sb, kb)) = (identity(75), identity(76));
    let (mut a, sent_a) = app(&sa, &ka, &[(&sb, &kb)]);
    let (org, ids) = founded_with_changes(&mut a, &sa, &ka, &sb, &kb, 2);
    let passes = forwarded_passes(&org, &kb)[..3].to_vec();
    a.orgs_page.queue(vec![OutItem { org: org.clone(), to: kb.clone(), ids, passes }]);
    for _ in 0..4 {
        a.pass_pacer = Default::default();
        pump(&mut a, std::time::Instant::now());
    }
    assert!(!opened(&sent_a, &kb, &sb).is_empty() && !a.orgs_page.mail.sent.is_empty(), "set up: sent, no answer yet");
    a.ws_client.as_mut().unwrap().disconnect();
    pump(&mut a, std::time::Instant::now());
    assert!(a.orgs_page.mail.sent.is_empty(), "no answer is awaited from a closed connection");
    let waiting: usize = (0..a.orgs_page.outbox_len()).filter_map(|i| a.orgs_page.outbox_item(i)).filter(|it| it.to == kb).map(|it| it.passes.len()).sum();
    assert!(waiting == 3, "the unanswered delivery is back in the queue");
    let (client, sent_again) = crate::net::ws_client::WsClient::recording();
    a.ws_client = Some(client);
    let mut arrived = 0;
    for _ in 0..4 {
        a.pass_pacer = Default::default();
        pump(&mut a, std::time::Instant::now());
        arrived += opened(&sent_again, &kb, &sb).iter().map(|(_, _, t)| crate::gui::org_door::passes_of(t).len()).sum::<usize>();
    }
    assert_eq!(arrived, 3, "and goes on the next connection");
}

/// NO FALLBACK WHILE A HELD PASS IS GOOD (BUG-492): the relay refuses a door note as reach while the
/// pass I hold is within its day: they withdrew it (switched me off, or count me as removed). The
/// note does not go round by the ordinary way; they are listed as not reachable and the pass is
/// kept, and the passes it forwarded go back on the waiting list (D4). Once the pass ran out by the
/// relay's day, a refusal forgets it and the note goes again the ordinary way.
/// Seen red 2026-12-09 with every reach refusal forgetting the pass and queueing the note again (the
/// old `forget_held`): "assertion `left == right` failed: a withdrawn pass sends nothing round the
/// ordinary way / left: 1 / right: 0".
#[test]
fn a_refused_door_note_does_not_go_round_by_the_ordinary_way() {
    use crate::net::put_answers::Answer;
    let ((sa, ka), (sb, kb)) = (identity(77), identity(78));
    let (mut a, sent_a) = app(&sa, &ka, &[(&sb, &kb)]);
    let (org, ids) = founded_with_changes(&mut a, &sa, &ka, &sb, &kb, 1);
    let send = |a: &mut GuiState, ids: &[String], passes: Vec<crate::gui::org_door::NotePass>| -> String {
        a.orgs_page.queue(vec![OutItem { org: org.clone(), to: kb.clone(), ids: ids.to_vec(), passes }]);
        a.pass_pacer = Default::default();
        pump(a, std::time::Instant::now());
        let frames = opened(&sent_a, &kb, &sb);
        frames.last().expect("a note went").1["ref"].as_str().unwrap().to_string()
    };
    let r = send(&mut a, &ids, forwarded_passes(&org, &kb)[..2].to_vec());
    assert!(on_answer(&mut a, &Answer::Refused(r, "reach".into())));
    assert_eq!(a.orgs_page.outbox_len(), 0, "a withdrawn pass sends nothing round the ordinary way");
    assert!(a.orgs_page.mail.unreachable.contains(&(org.clone(), kb.clone())), "they are listed as not reachable");
    assert!(a.orgs_page.door().unwrap().held.contains_key(&(org.clone(), kb.clone())), "the pass is kept");
    assert_eq!(a.orgs_page.door().unwrap().forward.get(&(org.clone(), kb.clone())).map(Vec::len), Some(2), "the passes it forwarded wait again");
    // The relay's day passes the pass's last: refused now, it is forgotten and the note goes again.
    a.orgs_page.door_live.today = Some(DAY + 31);
    let r = send(&mut a, &ids, Vec::new());
    assert!(on_answer(&mut a, &Answer::Refused(r, "reach".into())));
    assert!(!a.orgs_page.door().unwrap().held.contains_key(&(org.clone(), kb.clone())), "a pass that ran out is forgotten");
    assert_eq!(a.orgs_page.outbox_len(), 1, "and the note goes again the ordinary way");
}

/// THE ORDINARY PATH OBEYS THE SWITCH (BUG-492): A turned B off; B's change reaches A's app as an
/// ordinary sealed DM (as a friend's, or with A's setting "anyone"), and A's copy does not take it
/// ("With this off, your copy of the organisation stops updating").
/// Seen red 2026-12-09 with `ordinary_gate` answering Take always (the build had no gate on that
/// path): "assertion `left == right` failed: a switched-off member's note by the ordinary path is
/// not taken / left: 4 / right: 3".
#[test]
fn a_switched_off_members_note_by_the_ordinary_path_is_not_taken() {
    let ((sa, ka), (sb, kb)) = (identity(81), identity(82));
    let (mut a, sent_a) = app(&sa, &ka, &[(&sb, &kb)]);
    let (mut b, sent_b) = app(&sb, &kb, &[(&sa, &ka)]);
    let org = a.orgs_page.found(&sa, "Cart crew", "Saturday cans", Directory::Members).expect("founds");
    let (inv, _) = a.orgs_page.sign(&sa, &org, Act::Invite { who: hex::decode(&kb).unwrap(), role: MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
    deliver(&mut a, &sent_a, &mut b, &kb, &sb);
    b.orgs_page.sign(&sb, &org, Act::Accept { invite: inv.object_id().unwrap().to_hex() }).unwrap();
    deliver(&mut b, &sent_b, &mut a, &ka, &sa);
    deliver(&mut a, &sent_a, &mut b, &kb, &sb);
    assert!(state(&mut a, &org).member(&hex::decode(&kb).unwrap()).is_some(), "set up: B is a member");
    a.orgs_page.door_edit(|r| r.set_switch(&org, &kb, true));
    let n = a.orgs_page.objects(&org).len();
    b.orgs_page.sign(&sb, &org, Act::Listing { name: "Bea".into(), level: humanity_protocol::org::Listing::Members }).unwrap();
    assert!(deliver(&mut b, &sent_b, &mut a, &ka, &sa) >= 1, "set up: B's note reached A's app");
    assert_eq!(a.orgs_page.objects(&org).len(), n, "a switched-off member's note by the ordinary path is not taken");
}

/// One app in the join below: its state, what its socket sent, its seed and key, and whether it is
/// online (an app offline sends nothing and is handed nothing; the relay keeps its mail).
struct Node {
    gs: GuiState,
    sent: Receiver<String>,
    seed: Vec<u8>,
    key: String,
    online: bool,
}

/// The relay, as far as the door goes, for `nodes` (D2): each online app pumps; a `dm_put`
/// carrying `org_pass` is checked as the relay checks it (`verify_org_pass` with the recipient as
/// issuer and the signed-in sender as grantee, on DAY) and handed to the recipient's door reader
/// with the mark the relay adds; one without goes the ordinary way only between `friends`, else it
/// is refused as reach; `cert_list` is answered with no rows. Every put is answered to its sender.
/// Notes for an app offline wait for it. How many notes were handed over.
fn relay_round(nodes: &mut [Node], friends: &[(usize, usize)], held: &mut Vec<(usize, Value)>) -> usize {
    use crate::net::put_answers::Answer;
    let mut handed = 0;
    let keys: Vec<String> = nodes.iter().map(|n| n.key.clone()).collect();
    for i in 0..nodes.len() {
        if !nodes[i].online {
            continue;
        }
        nodes[i].gs.pass_pacer = Default::default();
        pump(&mut nodes[i].gs, std::time::Instant::now());
        let frames: Vec<Value> = nodes[i].sent.try_iter().map(|f| serde_json::from_str(&f).unwrap()).collect();
        for f in frames {
            match f["type"].as_str() {
                Some("cert_list") => crate::engine::org_door::on_rows(&mut nodes[i].gs, &serde_json::json!({ "type": "cert_rows", "today": DAY, "rows": [] })),
                Some("dm_put") => {
                    let to = f["to"].as_str().unwrap_or_default().to_string();
                    let Some(j) = keys.iter().position(|k| k == &to).filter(|&j| j != i) else { continue };
                    let reference = f["ref"].as_str().unwrap_or_default().to_string();
                    let content = f["content"].as_str().unwrap_or_default().to_string();
                    let item = match f["org_pass"].as_str() {
                        Some(p) => match humanity_protocol::pq_crypto::verify_org_pass(&to, &keys[i], p, DAY) {
                            Ok(ok) => Some(serde_json::json!({ "door": "org", "pass": ok.serial, "until": ok.until, "content": content })),
                            Err(_) => None,
                        },
                        None if friends.contains(&(i.min(j), i.max(j))) => Some(serde_json::json!({ "content": content })),
                        None => None,
                    };
                    let answer = match item {
                        Some(item) => {
                            held.push((j, item));
                            Answer::Taken(reference)
                        }
                        None => Answer::Refused(reference, "reach".into()),
                    };
                    on_answer(&mut nodes[i].gs, &answer);
                }
                _ => {}
            }
        }
    }
    // Hand each online app what waits for it.
    let (now, later): (Vec<_>, Vec<_>) = std::mem::take(held).into_iter().partition(|(j, _)| nodes[*j].online);
    *held = later;
    for (j, item) in now {
        let n = &mut nodes[j];
        if !crate::engine::org_door::door_item(&mut n.gs, &item) {
            let kp = crate::net::dm_pq::DmPqKeypair::from_bip39_seed(&n.seed).unwrap();
            let inner = crate::net::dm_pq::parse_verify_inner(&crate::net::dm_pq::open_v2(&kp, item["content"].as_str().unwrap()).unwrap()).unwrap();
            assert!(screens_dm(&mut n.gs, &inner));
        }
        handed += 1;
    }
    handed
}

/// Rounds until nothing more is handed over (at most `max`).
fn settle(nodes: &mut [Node], friends: &[(usize, usize)], held: &mut Vec<(usize, Value)>, max: usize) {
    for _ in 0..max {
        if relay_round(nodes, friends, held) == 0 && nodes.iter().all(|n| !n.online || n.gs.orgs_page.outbox_len() == 0) {
            break;
        }
    }
}

/// THE JOIN END TO END, THE INVITER GOING OFFLINE AFTER THE FIRST ANSWERS (D10, rung 0's
/// acceptance; D4): Ana founds and brings in Mo and Mae; then she invites Nel, a friend of hers
/// only (Mo and Mae let only friends write, so without the door nothing of Nel's reaches them).
/// Nel accepts; Ana, the forwarder, passes Nel's passes on; Mo and Mae answer Nel directly; then
/// Ana goes offline. From then on Mo's change reaches Nel, and Nel's reaches Mo and Mae, through the
/// door alone.
/// Seen red 2026-12-09 with take_passes forwarding nothing (`member(&grantee)` made false): "Nel
/// holds Mo's and Mae's passes" failed.
#[test]
fn the_join_end_to_end_with_the_inviter_going_offline() {
    let ids: Vec<(Vec<u8>, String)> = (91..95).map(identity).collect();
    let mut nodes: Vec<Node> = ids
        .iter()
        .map(|(seed, key)| {
            let others: Vec<(&[u8], &str)> = ids.iter().filter(|(_, k)| k != key).map(|(s, k)| (s.as_slice(), k.as_str())).collect();
            let (mut gs, sent) = app(seed, key, &others);
            gs.server_url = "https://door-join.example".into();
            gs.orgs_page.door_live.today = Some(DAY);
            Node { gs, sent, seed: seed.clone(), key: key.clone(), online: true }
        })
        .collect();
    let (ana, mo, mae, nel) = (0, 1, 2, 3);
    // Ana knows each of them; Mo, Mae and Nel know only Ana.
    let friends = [(ana, mo), (ana, mae), (ana, nel)];
    let mut held = Vec::new();
    let key_of = |n: &[Node], i: usize| hex::decode(&n[i].key).unwrap();
    let org = nodes[ana].gs.orgs_page.found(&ids[ana].0, "Cart crew", "Saturday cans", Directory::Members).expect("founds");
    let join = |nodes: &mut Vec<Node>, held: &mut Vec<(usize, Value)>, who: usize| {
        let k = key_of(nodes, who);
        let (inv, _) = nodes[ana].gs.orgs_page.sign(&ids[ana].0, &org, Act::Invite { who: k.clone(), role: MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
        settle(nodes, &friends, held, 20);
        let (_, refused) = nodes[who].gs.orgs_page.sign(&ids[who].0, &org, Act::Accept { invite: inv.object_id().unwrap().to_hex() }).unwrap();
        assert_eq!(refused, None, "the acceptance applies in its own app");
        settle(nodes, &friends, held, 20);
    };
    join(&mut nodes, &mut held, mo);
    join(&mut nodes, &mut held, mae);
    assert!(state(&mut nodes[mo].gs, &org).member(&key_of(&nodes, mae)).is_some(), "set up: Mo knows Mae is a member");
    join(&mut nodes, &mut held, nel);
    let nel_key = nodes[nel].key.clone();
    let holds = |nodes: &[Node], at: usize, from: usize| nodes[at].gs.orgs_page.door().is_some_and(|r| r.held_for(&org, &nodes[from].key, DAY).is_some());
    assert!(holds(&nodes, nel, mo) && holds(&nodes, nel, mae), "Nel holds Mo's and Mae's passes");
    assert!(holds(&nodes, mo, nel) && holds(&nodes, mae, nel), "and they hold Nel's");
    // Ana goes offline.
    nodes[ana].online = false;
    nodes[mo].gs.orgs_page.sign(&ids[mo].0, &org, Act::Listing { name: "Mo".into(), level: humanity_protocol::org::Listing::Members }).unwrap();
    nodes[nel].gs.orgs_page.sign(&ids[nel].0, &org, Act::Listing { name: "Nel".into(), level: humanity_protocol::org::Listing::Members }).unwrap();
    settle(&mut nodes, &friends, &mut held, 20);
    let listed = |nodes: &mut Vec<Node>, at: usize, name: &str| state(&mut nodes[at].gs, &org).members.values().any(|m| m.name.as_deref() == Some(name));
    assert!(listed(&mut nodes, nel, "Mo"), "Mo's change reaches Nel with Ana offline");
    assert!(listed(&mut nodes, mo, "Nel") && listed(&mut nodes, mae, "Nel"), "Nel's change reaches Mo and Mae with Ana offline");
    assert!(state(&mut nodes[mae].gs, &org).member(&hex::decode(&nel_key).unwrap()).is_some(), "Mae holds Nel as a member");
}

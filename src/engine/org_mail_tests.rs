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

// Rung 3g: an organisation's chat and announcements between apps, with these harnesses.
#[path = "org_chat_tests.rs"]
mod chat;

/// The test identity as the app holds it: the key holder (src/net/keys.rs) and its public key.
fn identity(n: u8) -> (crate::net::keys::IdentityKeys, String) {
    let (seed, key) = identity_bytes(n);
    (crate::net::keys::IdentityKeys::from_seed(&seed).expect("32 bytes"), key)
}
fn identity_bytes(n: u8) -> (Vec<u8>, String) {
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
    gs.profile.profile_public_key = me.to_string();
    gs.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&seed);
    for (s, k) in others {
        gs.identity.peer_kyber_keys.insert(k.to_string(), kyber(s));
    }
    let (client, sent) = crate::net::ws_client::WsClient::recording();
    gs.chat.ws_client = Some(client);
    gs.chat.dm_fetch = crate::net::mailbox_fetch::MailboxFetch::already_read();
    assert!(ensure(&mut gs));
    (gs, sent)
}

/// Pump `gs`'s waiting deliveries out (as many frames as it takes), and hand every `dm_put` sealed
/// to `to` (key `to_key`, seed `to_seed`) to that app's arrival rule. How many notes arrived.
fn deliver(gs: &mut GuiState, sent: &Receiver<String>, to: &mut GuiState, to_key: &str, to_seed: &[u8]) -> usize {
    let mut n = 0;
    for _ in 0..20 {
        gs.chat.pass_pacer = Default::default();
        pump(gs, std::time::Instant::now());
        let frames: Vec<Value> = sent.try_iter().map(|f| serde_json::from_str(&f).unwrap()).collect();
        for put in frames.iter().filter(|v| v["type"] == "dm_put" && v["to"] == to_key) {
            let kp = crate::net::dm_pq::DmPqKeypair::from_bip39_seed(to_seed).unwrap();
            let inner: DmInner = crate::net::dm_pq::parse_verify_inner(&crate::net::dm_pq::open_v2(&kp, put["content"].as_str().unwrap()).unwrap()).unwrap();
            assert!(screens_dm(to, &inner), "an organisation note is never shown as a message");
            n += 1;
        }
        if gs.chat.orgs_page.outbox_len() == 0 {
            break;
        }
    }
    n
}

fn state(gs: &mut GuiState, org: &str) -> humanity_protocol::org::OrgState {
    gs.chat.orgs_page.state_of(org).cloned().expect("the organisation folds here")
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
    let (mut a, sent_a) = app(sa.secret(), &ka, &[(sb.secret(), &kb)]);
    let (mut b, sent_b) = app(sb.secret(), &kb, &[(sa.secret(), &ka)]);
    let org = a.chat.orgs_page.found(&sa, "Cart crew", "Saturday cans", Directory::Members).expect("founds");
    let b_key = hex::decode(&kb).unwrap();
    let (inv, refused) = a.chat.orgs_page.sign(&sa, &org, Act::Invite { who: b_key.clone(), role: MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
    assert_eq!(refused, None);
    let inv = inv.object_id().unwrap().to_hex();

    assert!(deliver(&mut a, &sent_a, &mut b, &kb, sb.secret()) >= 1, "the invitation reaches B");
    assert!(b.chat.orgs_page.objects(&org).len() >= 2, "B's app keeps the invitation");
    // A change while the invitation is open: not in the invitation's chain, so B gets it only with the
    // whole log the inviter sends after B joins.
    a.chat.orgs_page.sign(&sa, &org, Act::Settings { name: None, about: Some("Saturday cans, Kitsap".into()), directory: None }).unwrap();
    deliver(&mut a, &sent_a, &mut b, &kb, sb.secret());
    let (_, refused) = b.chat.orgs_page.sign(&sb, &org, Act::Accept { invite: inv }).unwrap();
    assert_eq!(refused, None);

    assert!(deliver(&mut b, &sent_b, &mut a, &ka, sa.secret()) >= 1, "the acceptance reaches A");
    assert!(state(&mut a, &org).member(&b_key).is_some(), "A's app applied B's acceptance");
    deliver(&mut a, &sent_a, &mut b, &kb, sb.secret());
    assert_eq!(b.chat.orgs_page.objects(&org).len(), a.chat.orgs_page.objects(&org).len(), "B holds the whole log");

    a.chat.orgs_page.sign(&sa, &org, Act::Settings { name: Some("Cart crew of Kitsap".into()), about: None, directory: None }).unwrap();
    assert!(deliver(&mut a, &sent_a, &mut b, &kb, sb.secret()) >= 1);
    let (sa_state, sb_state) = (state(&mut a, &org), state(&mut b, &org));
    assert_eq!(sb_state.name, "Cart crew of Kitsap", "A's change applied in B's app");
    assert_eq!(sb_state.held, 0, "nothing waits in B's app");
    assert_eq!(sa_state.log, sb_state.log, "both apps fold the same log");

    a.chat.orgs_page.sign(&sa, &org, Act::Remove { who: b_key.clone() }).unwrap();
    assert!(deliver(&mut a, &sent_a, &mut b, &kb, sb.secret()) >= 1, "the removal reaches B");
    assert!(state(&mut b, &org).member(&b_key).is_none(), "B's app knows B was removed");
    a.chat.orgs_page.sign(&sa, &org, Act::Settings { name: Some("Cans".into()), about: None, directory: None }).unwrap();
    assert_eq!(deliver(&mut a, &sent_a, &mut b, &kb, sb.secret()), 0, "nothing after the removal reaches B");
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
    let (mut a, sent_a) = app(sa.secret(), &ka, &[(sb.secret(), &kb)]);
    let (mut b, sent_b) = app(sb.secret(), &kb, &[(sa.secret(), &ka)]);
    let org = a.chat.orgs_page.found(&sa, "Club", "", Directory::Members).unwrap();
    let (inv, _) = a.chat.orgs_page.sign(&sa, &org, Act::Invite { who: hex::decode(&kb).unwrap(), role: MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
    deliver(&mut a, &sent_a, &mut b, &kb, sb.secret());
    b.chat.orgs_page.sign(&sb, &org, Act::Accept { invite: inv.object_id().unwrap().to_hex() }).unwrap();
    deliver(&mut b, &sent_b, &mut a, &ka, sa.secret());
    deliver(&mut a, &sent_a, &mut b, &kb, sb.secret());
    let before = state(&mut b, &org);

    // A real change by A with its signature broken, delivered to B in A's own note.
    let heads = state(&mut a, &org).heads;
    let kp_a = DilithiumKeypair::from_seed(&derive_dilithium_seed(sa.secret()));
    let mut forged = humanity_protocol::org::build_entry(&kp_a, &org, &Act::Remove { who: hex::decode(&kb).unwrap() }, &heads, now_ms()).unwrap();
    forged.signature[7] ^= 0xff;
    let text = crate::gui::org_mail::note_texts(&org, &[forged]).remove(0);
    let inner = DmInner { from: ka.clone(), to: kb.clone(), ts: now_ms(), text, sig_b64: String::new(), cert: None };
    assert!(screens_dm(&mut b, &inner));
    let after = state(&mut b, &org);
    assert!(after.member(&hex::decode(&kb).unwrap()).is_some(), "the forged removal is not applied");
    assert_eq!(after.log, before.log);

    // A stranger's own signed change, sealed to B: not merged.
    let kp_s = DilithiumKeypair::from_seed(&derive_dilithium_seed(ss.secret()));
    let theirs = humanity_protocol::org::build_entry(&kp_s, &org, &Act::Leave, &heads, now_ms()).unwrap();
    let n = b.chat.orgs_page.objects(&org).len();
    let text = crate::gui::org_mail::note_texts(&org, &[theirs]).remove(0);
    let inner = DmInner { from: ks.clone(), to: kb.clone(), ts: now_ms(), text, sig_b64: String::new(), cert: None };
    assert!(screens_dm(&mut b, &inner));
    assert_eq!(b.chat.orgs_page.objects(&org).len(), n, "a stranger's note is not merged");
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
    let (mut a, sent_a) = app(sa.secret(), &ka, &[(sb.secret(), &kb)]);
    let (mut b, _sent_b) = app(sb.secret(), &kb, &[(sa.secret(), &ka)]);
    let org = a.chat.orgs_page.found(&sa, "Cart crew", "Saturday cans", Directory::Members).expect("founds");
    a.chat.orgs_page.sign(&sa, &org, Act::Invite { who: hex::decode(&kb).unwrap(), role: MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
    assert!(deliver(&mut a, &sent_a, &mut b, &kb, sb.secret()) >= 1, "set up: the invitation reaches B");
    assert!(!a.chat.orgs_page.mail.sent.is_empty() && a.chat.orgs_page.outbox_len() == 0, "set up: on its way, its answer not come");
    let kept = b.chat.orgs_page.objects(&org).len();

    // What `resync` does to the sends on their way (engine/mailbox.rs `on_resync` calls it; that
    // file is the engine's, which test code here may not reach: scripts/check-crate-layers.js).
    crate::engine::put_answer::unanswered_now(&mut a);
    assert!(a.chat.orgs_page.mail.sent.is_empty(), "no answer is awaited any more");
    assert!(a.chat.orgs_page.outbox_len() >= 1, "the note waits to go again");
    assert!(deliver(&mut a, &sent_a, &mut b, &kb, sb.secret()) >= 1, "and goes again");
    assert_eq!(b.chat.orgs_page.objects(&org).len(), kept, "B's app keeps it once");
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
            crate::gui::org_door::NotePass { from: Some(issuer.clone()), to: Some(to.to_string()), pass: org_pass(seed.secret(), &issuer, to, org) }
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
fn founded_with_changes(a: &mut GuiState, sa: &crate::net::keys::IdentityKeys, ka: &str, sb: &crate::net::keys::IdentityKeys, kb: &str, n: usize) -> (String, Vec<String>) {
    let org = a.chat.orgs_page.found(&crate::net::keys::IdentityKeys::from_seed((sa).secret()).unwrap(), "Cart crew", "Saturday cans", Directory::Members).expect("founds");
    let ids = (0..n)
        .map(|i| {
            let (o, _) = a.chat.orgs_page.sign(&crate::net::keys::IdentityKeys::from_seed((sa).secret()).unwrap(), &org, Act::Listing { name: format!("A {i}"), level: humanity_protocol::org::Listing::Members }).unwrap();
            o.object_id().unwrap().to_hex()
        })
        .collect();
    a.chat.orgs_page.door_live.today = Some(DAY);
    let held = org_pass((sb).secret(), kb, ka, &org);
    assert_eq!(a.chat.orgs_page.door_edit(|r| r.keep_held(&org, kb, ka, &held, DAY)), Some(true), "set up: A holds B's pass");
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
    let (mut a, sent_a) = app(sa.secret(), &ka, &[(sb.secret(), &kb)]);
    let (org, ids) = founded_with_changes(&mut a, &sa, &ka, &sb, &kb, 7);
    let _ = sent_a.try_iter().count();
    let send_all = |a: &mut GuiState, item: OutItem| {
        a.chat.orgs_page.queue(vec![item]);
        let mut frames = Vec::new();
        for _ in 0..30 {
            a.chat.pass_pacer = Default::default();
            pump(a, std::time::Instant::now());
            frames.extend(opened(&sent_a, &kb, sb.secret()));
            if a.chat.orgs_page.outbox_len() == 0 {
                break;
            }
        }
        frames
    };
    let bare = passes_of_members(&org, &kb, 62);
    let frames = send_all(&mut a, OutItem { org: org.clone(), to: kb.clone(), ids: Vec::new(), passes: bare.clone(), ..OutItem::default() });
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
    let frames = send_all(&mut a, OutItem { org: org.clone(), to: kb.clone(), ids: ids.clone(), passes: passes.clone(), ..OutItem::default() });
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
    let (mut a, sent_a) = app(sa.secret(), &ka, &[(sb.secret(), &kb)]);
    let (org, ids) = founded_with_changes(&mut a, &sa, &ka, &sb, &kb, 2);
    let passes = forwarded_passes(&org, &kb);
    let good = a.identity.peer_kyber_keys.insert(kb.clone(), "not a key".into()).unwrap();
    a.chat.orgs_page.queue(vec![OutItem { org: org.clone(), to: kb.clone(), ids, passes, ..OutItem::default() }]);
    pump(&mut a, std::time::Instant::now());
    assert_eq!(opened(&sent_a, &kb, sb.secret()).len(), 0, "nothing could go");
    let waiting: usize = (0..a.chat.orgs_page.outbox_len()).filter_map(|i| a.chat.orgs_page.outbox_item(i)).filter(|it| it.to == kb).map(|it| it.passes.len()).sum();
    assert_eq!(waiting, 12, "the delivery waits, passes and all");
    a.identity.peer_kyber_keys.insert(kb.clone(), good);
    let mut arrived = 0;
    for _ in 0..10 {
        a.chat.pass_pacer = Default::default();
        pump(&mut a, std::time::Instant::now());
        arrived += opened(&sent_a, &kb, sb.secret()).iter().map(|(_, _, t)| crate::gui::org_door::passes_of(t).len()).sum::<usize>();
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
    let (mut a, sent_a) = app(sa.secret(), &ka, &[(sb.secret(), &kb)]);
    let (org, ids) = founded_with_changes(&mut a, &sa, &ka, &sb, &kb, 2);
    let passes = forwarded_passes(&org, &kb)[..3].to_vec();
    a.chat.orgs_page.queue(vec![OutItem { org: org.clone(), to: kb.clone(), ids, passes, ..OutItem::default() }]);
    for _ in 0..4 {
        a.chat.pass_pacer = Default::default();
        pump(&mut a, std::time::Instant::now());
    }
    assert!(!opened(&sent_a, &kb, sb.secret()).is_empty() && !a.chat.orgs_page.mail.sent.is_empty(), "set up: sent, no answer yet");
    a.chat.ws_client.as_mut().unwrap().disconnect();
    pump(&mut a, std::time::Instant::now());
    assert!(a.chat.orgs_page.mail.sent.is_empty(), "no answer is awaited from a closed connection");
    let waiting: usize = (0..a.chat.orgs_page.outbox_len()).filter_map(|i| a.chat.orgs_page.outbox_item(i)).filter(|it| it.to == kb).map(|it| it.passes.len()).sum();
    assert!(waiting == 3, "the unanswered delivery is back in the queue");
    let (client, sent_again) = crate::net::ws_client::WsClient::recording();
    a.chat.ws_client = Some(client);
    let mut arrived = 0;
    for _ in 0..4 {
        a.chat.pass_pacer = Default::default();
        pump(&mut a, std::time::Instant::now());
        arrived += opened(&sent_again, &kb, sb.secret()).iter().map(|(_, _, t)| crate::gui::org_door::passes_of(t).len()).sum::<usize>();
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
    let (mut a, sent_a) = app(sa.secret(), &ka, &[(sb.secret(), &kb)]);
    let (org, ids) = founded_with_changes(&mut a, &sa, &ka, &sb, &kb, 1);
    let send = |a: &mut GuiState, ids: &[String], passes: Vec<crate::gui::org_door::NotePass>| -> String {
        a.chat.orgs_page.queue(vec![OutItem { org: org.clone(), to: kb.clone(), ids: ids.to_vec(), passes, ..OutItem::default() }]);
        a.chat.pass_pacer = Default::default();
        pump(a, std::time::Instant::now());
        let frames = opened(&sent_a, &kb, sb.secret());
        frames.last().expect("a note went").1["ref"].as_str().unwrap().to_string()
    };
    let r = send(&mut a, &ids, forwarded_passes(&org, &kb)[..2].to_vec());
    assert!(on_answer(&mut a, &Answer::Refused(r, "reach".into())));
    assert_eq!(a.chat.orgs_page.outbox_len(), 0, "a withdrawn pass sends nothing round the ordinary way");
    assert!(a.chat.orgs_page.mail.unreachable.contains(&(org.clone(), kb.clone())), "they are listed as not reachable");
    assert!(a.chat.orgs_page.door().unwrap().held.contains_key(&(org.clone(), kb.clone())), "the pass is kept");
    assert_eq!(a.chat.orgs_page.door().unwrap().forward.get(&(org.clone(), kb.clone())).map(Vec::len), Some(2), "the passes it forwarded wait again");
    // The relay's day passes the pass's last: refused now, it is forgotten and the note goes again.
    a.chat.orgs_page.door_live.today = Some(DAY + 31);
    let r = send(&mut a, &ids, Vec::new());
    assert!(on_answer(&mut a, &Answer::Refused(r, "reach".into())));
    assert!(!a.chat.orgs_page.door().unwrap().held.contains_key(&(org.clone(), kb.clone())), "a pass that ran out is forgotten");
    assert_eq!(a.chat.orgs_page.outbox_len(), 1, "and the note goes again the ordinary way");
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
    let (mut a, sent_a) = app(sa.secret(), &ka, &[(sb.secret(), &kb)]);
    let (mut b, sent_b) = app(sb.secret(), &kb, &[(sa.secret(), &ka)]);
    let org = a.chat.orgs_page.found(&sa, "Cart crew", "Saturday cans", Directory::Members).expect("founds");
    let (inv, _) = a.chat.orgs_page.sign(&sa, &org, Act::Invite { who: hex::decode(&kb).unwrap(), role: MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
    deliver(&mut a, &sent_a, &mut b, &kb, sb.secret());
    b.chat.orgs_page.sign(&sb, &org, Act::Accept { invite: inv.object_id().unwrap().to_hex() }).unwrap();
    deliver(&mut b, &sent_b, &mut a, &ka, sa.secret());
    deliver(&mut a, &sent_a, &mut b, &kb, sb.secret());
    assert!(state(&mut a, &org).member(&hex::decode(&kb).unwrap()).is_some(), "set up: B is a member");
    a.chat.orgs_page.door_edit(|r| r.set_switch(&org, &kb, true, &[]));
    let n = a.chat.orgs_page.objects(&org).len();
    b.chat.orgs_page.sign(&sb, &org, Act::Listing { name: "Bea".into(), level: humanity_protocol::org::Listing::Members }).unwrap();
    assert!(deliver(&mut b, &sent_b, &mut a, &ka, sa.secret()) >= 1, "set up: B's note reached A's app");
    assert_eq!(a.chat.orgs_page.objects(&org).len(), n, "a switched-off member's note by the ordinary path is not taken");
}

/// One app in the join below: its state, what its socket sent, its seed and key, whether it is
/// online (an app offline sends nothing and is handed nothing; the relay keeps its mail), and how
/// many puts it may send a round (None: the pacer's burst; a slow connection sends fewer).
struct Node {
    gs: GuiState,
    sent: Receiver<String>,
    seed: crate::net::keys::IdentityKeys,
    key: String,
    online: bool,
    puts: Option<u32>,
}

thread_local! {
    /// When Some, every note `relay_round` hands over, opened: (from node, to node, its text). A test
    /// reads what went (rung 3e: which notes to a newcomer carried answers).
    static HANDED: std::cell::RefCell<Option<Vec<(usize, usize, String)>>> = const { std::cell::RefCell::new(None) };
}

/// The relay, as far as the door goes, for `nodes` (D2), on relay day `day`: each online app pumps
/// (within its `puts`); a `dm_put` carrying `org_pass` is checked as the relay checks it
/// (`verify_org_pass` with the recipient as issuer and the signed-in sender as grantee, on `day`)
/// and handed to the recipient's door reader with the mark the relay adds; one without goes the
/// ordinary way only between `friends`, else it is refused as reach; `cert_list` is answered with no
/// rows and `day`. Every put is answered to its sender. Notes for an app offline wait for it. How
/// many notes were handed over.
fn relay_round(nodes: &mut [Node], friends: &[(usize, usize)], held: &mut Vec<(usize, Value)>, day: i64) -> usize {
    use crate::net::put_answers::Answer;
    let mut handed = 0;
    let keys: Vec<String> = nodes.iter().map(|n| n.key.clone()).collect();
    for i in 0..nodes.len() {
        if !nodes[i].online {
            continue;
        }
        let now = std::time::Instant::now();
        nodes[i].gs.chat.pass_pacer = Default::default();
        if let Some(n) = nodes[i].puts {
            nodes[i].gs.chat.pass_pacer.spend((crate::net::put_pacer::BURST as u32).saturating_sub(n), now);
        }
        nodes[i].gs.chat.orgs_page.door_live.today = Some(day);
        pump(&mut nodes[i].gs, now);
        let frames: Vec<Value> = nodes[i].sent.try_iter().map(|f| serde_json::from_str(&f).unwrap()).collect();
        for f in frames {
            match f["type"].as_str() {
                Some("cert_list") => crate::engine::org_door::on_rows(&mut nodes[i].gs, &serde_json::json!({ "type": "cert_rows", "today": day, "rows": [] })),
                Some("dm_put") => {
                    let to = f["to"].as_str().unwrap_or_default().to_string();
                    let Some(j) = keys.iter().position(|k| k == &to).filter(|&j| j != i) else { continue };
                    let reference = f["ref"].as_str().unwrap_or_default().to_string();
                    let content = f["content"].as_str().unwrap_or_default().to_string();
                    let item = match f["org_pass"].as_str() {
                        Some(p) => match humanity_protocol::pq_crypto::verify_org_pass(&to, &keys[i], p, day) {
                            Ok(ok) => Some(serde_json::json!({ "door": "org", "pass": ok.serial, "until": ok.until, "content": content })),
                            Err(_) => None,
                        },
                        None if friends.contains(&(i.min(j), i.max(j))) => Some(serde_json::json!({ "content": content })),
                        None => None,
                    };
                    let answer = match item {
                        Some(item) => {
                            HANDED.with(|h| {
                                if let Some(seen) = h.borrow_mut().as_mut() {
                                    let kp = crate::net::dm_pq::DmPqKeypair::from_bip39_seed((&nodes[j].seed).secret()).unwrap();
                                    let inner = crate::net::dm_pq::parse_verify_inner(&crate::net::dm_pq::open_v2(&kp, &content).unwrap()).unwrap();
                                    seen.push((i, j, inner.text));
                                }
                            });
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
            let kp = crate::net::dm_pq::DmPqKeypair::from_bip39_seed(n.seed.secret()).unwrap();
            let inner = crate::net::dm_pq::parse_verify_inner(&crate::net::dm_pq::open_v2(&kp, item["content"].as_str().unwrap()).unwrap()).unwrap();
            assert!(screens_dm(&mut n.gs, &inner));
        }
        handed += 1;
    }
    handed
}


/// Rounds on relay day `day` until nothing more is handed over (at most `max`).
fn settle(nodes: &mut [Node], friends: &[(usize, usize)], held: &mut Vec<(usize, Value)>, max: usize, day: i64) {
    for _ in 0..max {
        if relay_round(nodes, friends, held, day) == 0 && nodes.iter().all(|n| !n.online || n.puts == Some(0) || n.gs.chat.orgs_page.outbox_len() == 0) {
            break;
        }
    }
}

/// The apps of a join test: each signed in, holding the others' key cards, on one server (a pass
/// names its audience), on relay day DAY.
fn nodes_for(ids: &[(crate::net::keys::IdentityKeys, String)]) -> Vec<Node> {
    ids.iter()
        .map(|(seed, key)| {
            let others: Vec<(&[u8], &str)> = ids.iter().filter(|(_, k)| k != key).map(|(s, k)| (s.secret().as_slice(), k.as_str())).collect();
            let (mut gs, sent) = app((seed).secret(), key, &others);
            gs.servers.server_url = "https://door-join.example".into();
            gs.chat.orgs_page.door_live.today = Some(DAY);
            Node { gs, sent, seed: seed.clone(), key: key.clone(), online: true, puts: None }
        })
        .collect()
}

/// THE JOIN END TO END, THE INVITER GOING OFFLINE MID-JOIN RIGHT AFTER THE FIRST ANSWER (D10, rung
/// 0's acceptance; D4; the delivery critic's finding 1, BUG-502): Ana founds and brings in Mo, Mae
/// and Max; then she invites Nel, a friend of hers only (the others let only friends write, so
/// without the door nothing of Nel's reaches them). Nel accepts. Ana's connection is slow (one note
/// a round) while she streams Nel's join and passes Nel's passes on; the first member to get Nel's
/// pass from her answers Nel directly, and right then Ana goes offline, the other members' passes
/// from Nel still in her outbox. From then on the join completes through the members who answered:
/// Nel's passes go again through them (7 days on, rotating), each member answers Nel directly, and
/// every change reaches every member through the door alone.
/// Seen red 2026-12-09 with take_passes forwarding nothing: "Nel holds Mo's and Mae's passes" (the
/// test's earlier version, which took Ana offline only after the whole join settled and so passed
/// whatever the forwarder did, as the critic found). Seen red 2026-12-10 with the build's forwarder
/// (the inviter for every resend; members answering directly and the forwarded acceptance already
/// in): "Nel and member 1 hold each other's passes with Ana offline (first to answer 2, stranded
/// [1, 3])".
#[test]
fn the_join_end_to_end_with_the_inviter_going_offline() {
    let ids: Vec<(crate::net::keys::IdentityKeys, String)> = (91..96).map(identity).collect();
    let mut nodes = nodes_for(&ids);
    let (ana, mo, mae, max, nel) = (0, 1, 2, 3, 4);
    // Ana knows each of them; the others know only Ana.
    let friends = [(ana, mo), (ana, mae), (ana, max), (ana, nel)];
    let mut held = Vec::new();
    let key_of = |n: &[Node], i: usize| hex::decode(&n[i].key).unwrap();
    let org = nodes[ana].gs.chat.orgs_page.found(&crate::net::keys::IdentityKeys::from_seed(ids[ana].0.secret()).unwrap(), "Cart crew", "Saturday cans", Directory::Members).expect("founds");
    let invite = |nodes: &mut Vec<Node>, held: &mut Vec<(usize, Value)>, who: usize| {
        let k = key_of(nodes, who);
        let (inv, _) = nodes[ana].gs.chat.orgs_page.sign(&crate::net::keys::IdentityKeys::from_seed(ids[ana].0.secret()).unwrap(), &org, Act::Invite { who: k, role: MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
        settle(nodes, &friends, held, 20, DAY);
        let (_, refused) = nodes[who].gs.chat.orgs_page.sign(&crate::net::keys::IdentityKeys::from_seed(ids[who].0.secret()).unwrap(), &org, Act::Accept { invite: inv.object_id().unwrap().to_hex() }).unwrap();
        assert_eq!(refused, None, "the acceptance applies in its own app");
    };
    for who in [mo, mae, max] {
        invite(&mut nodes, &mut held, who);
        settle(&mut nodes, &friends, &mut held, 30, DAY);
    }
    assert!(state(&mut nodes[mo].gs, &org).member(&key_of(&nodes, max)).is_some(), "set up: Mo knows Max is a member");
    let holds = |nodes: &[Node], at: usize, from: usize, day: i64| nodes[at].gs.chat.orgs_page.door().is_some_and(|r| r.held_for(&org, &nodes[from].key, day).is_some());
    let answered = |nodes: &[Node], m: usize| nodes[nel].gs.chat.orgs_page.door().and_then(|r| r.given.get(&(org.clone(), nodes[m].key.clone()))).is_some_and(|g| g.used);
    // Nel's join, Ana sending one note a round.
    invite(&mut nodes, &mut held, nel);
    nodes[ana].puts = Some(1);
    let members = [mo, mae, max];
    let mut first = None;
    for _ in 0..80 {
        relay_round(&mut nodes, &friends, &mut held, DAY);
        if first.is_none() {
            first = members.iter().copied().find(|&m| holds(&nodes, m, nel, DAY));
            if first.is_some() {
                nodes[ana].puts = Some(0); // her connection stalls: nothing more goes out
            }
        }
        if first.is_some_and(|m| answered(&nodes, m)) {
            break;
        }
    }
    let first = first.expect("set up: a member got Nel's pass from Ana");
    assert!(answered(&nodes, first), "set up: that member answered Nel directly");
    let stranded: Vec<usize> = members.iter().copied().filter(|&m| !holds(&nodes, m, nel, DAY)).collect();
    assert!(!stranded.is_empty(), "set up: Ana goes offline with other members' passes from Nel still in her outbox");
    // Ana goes offline, right after the first answer.
    nodes[ana].online = false;
    let mut day = DAY;
    // The day Ana goes offline, then ONE resend (D4: weekly): D10 (v17) asks every other member
    // connected with Nel within it.
    for d in [DAY, DAY + 7] {
        day = d;
        for n in nodes.iter_mut() {
            n.gs.chat.orgs_page.door_live.ask = true;
        }
        settle(&mut nodes, &friends, &mut held, 40, day);
    }
    for &m in &members {
        assert!(holds(&nodes, nel, m, day) && holds(&nodes, m, nel, day), "Nel and member {m} hold each other's passes with Ana offline (first to answer {first}, stranded {stranded:?})");
    }
    nodes[mo].gs.chat.orgs_page.sign(&crate::net::keys::IdentityKeys::from_seed(ids[mo].0.secret()).unwrap(), &org, Act::Listing { name: "Mo".into(), level: humanity_protocol::org::Listing::Members }).unwrap();
    nodes[nel].gs.chat.orgs_page.sign(&crate::net::keys::IdentityKeys::from_seed(ids[nel].0.secret()).unwrap(), &org, Act::Listing { name: "Nel".into(), level: humanity_protocol::org::Listing::Members }).unwrap();
    settle(&mut nodes, &friends, &mut held, 30, day);
    let listed = |nodes: &mut Vec<Node>, at: usize, name: &str| state(&mut nodes[at].gs, &org).members.values().any(|m| m.name.as_deref() == Some(name));
    assert!(listed(&mut nodes, nel, "Mo"), "Mo's change reaches Nel with Ana offline");
    for &m in &members {
        assert!(listed(&mut nodes, m, "Nel"), "Nel's change reaches member {m} with Ana offline");
    }
}

/// A scratch folder for one test's files (never the person's own), emptied first.
fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("hos-orgs-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// Ana founds an organisation, signs 18 changes (real entries, each about 7,500 to 8,000 carried
/// bytes with its 3,904-character key and its signature) and invites Nel; Nel accepts and the
/// acceptance reaches Ana's app, whose store is kept in files. Returns both apps, Ana's socket, the
/// organisation and the scratch folder.
fn join_with_a_history(name: &str, n: (u8, u8)) -> (GuiState, Receiver<String>, GuiState, String, (crate::net::keys::IdentityKeys, String), (crate::net::keys::IdentityKeys, String), std::path::PathBuf) {
    let ((sa, ka), (sn, kn)) = (identity(n.0), identity(n.1));
    let (mut a, sent_a) = app(sa.secret(), &ka, &[(sn.secret(), &kn)]);
    let (mut nel, sent_n) = app(sn.secret(), &kn, &[(sa.secret(), &ka)]);
    let dir = scratch(name);
    a.chat.orgs_page.store_on_disk(&ka, &sa, dir.join("ana.orgs"));
    let org = a.chat.orgs_page.found(&sa, "Cart crew", "Saturday cans", Directory::Members).expect("founds");
    for i in 0..18 {
        a.chat.orgs_page.sign(&sa, &org, Act::Settings { name: None, about: Some(format!("Saturday cans, week {i}: {}", "at the corner of Fifth and Main, by the old bank. ".repeat(9))), directory: None }).unwrap();
    }
    let (inv, _) = a.chat.orgs_page.sign(&sa, &org, Act::Invite { who: hex::decode(&kn).unwrap(), role: MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
    deliver(&mut a, &sent_a, &mut nel, &kn, sn.secret());
    nel.chat.orgs_page.sign(&sn, &org, Act::Accept { invite: inv.object_id().unwrap().to_hex() }).unwrap();
    assert!(deliver(&mut nel, &sent_n, &mut a, &ka, sa.secret()) >= 1, "set up: the acceptance reaches Ana");
    assert!(state(&mut a, &org).member(&hex::decode(&kn).unwrap()).is_some(), "set up: Ana's app applied it");
    (a, sent_a, nel, org, (sa, ka), (sn, kn), dir)
}

/// THE OUTBOX HOLDS A JOIN AS ONE STREAM ITEM, AND THE PUMP WRITES NOTHING AS IT GOES (the delivery
/// critic's finding 3, BUG-510; section 6, B4; X5): once the acceptance applied, Ana's outbox holds
/// the join as one item for Nel (recipient, organisation, next position), never one item per
/// delivery; streaming it through the real send path (`pump`, real keys of 3,904 characters)
/// writes nothing to disk, the state record being saved after a 2-second quiet spell (or on
/// close), not after every send; and that one batch is the small state record.
/// Seen red 2026-12-10 with the build (a flush after every send, every delivery its own item):
/// "assertion `left == right` failed: the join waits as one stream item / left: 3 / right: 1".
#[test]
fn a_join_waits_as_one_stream_item_and_the_pump_writes_nothing_as_it_goes() {
    let (mut a, sent_a, mut nel, org, _, (sn, kn), dir) = join_with_a_history("b4", (121, 122));
    let to_nel: Vec<OutItem> = (0..a.chat.orgs_page.outbox_len()).filter_map(|i| a.chat.orgs_page.outbox_item(i)).filter(|i| i.to == kn).collect();
    assert_eq!(to_nel.len(), 1, "the join waits as one stream item");
    a.chat.orgs_page.flush_store();
    let before = a.chat.orgs_page.store_bytes_written();
    let notes = deliver(&mut a, &sent_a, &mut nel, &kn, sn.secret());
    assert!(notes >= 3, "set up: the history went in several notes ({notes})");
    assert_eq!(nel.chat.orgs_page.objects(&org).len(), a.chat.orgs_page.objects(&org).len(), "Nel holds the whole history");
    assert_eq!(a.chat.orgs_page.store_bytes_written() - before, 0, "the pump wrote nothing while the join streamed");
    a.chat.orgs_page.flush_store();
    let batch = a.chat.orgs_page.store_bytes_written() - before;
    assert!(batch < 16 * 1024, "the batch after it is the small state record: {batch} bytes");
    let _ = std::fs::remove_dir_all(&dir);
}

/// DELIVERIES ARE CHUNKED BY BYTES (the delivery critic's finding 7, BUG-511; D6): a join's history
/// goes in notes full by bytes, about 6 real entries a note, never chunks of 7 ids that each split
/// into a full note and a note of one.
/// Seen red 2026-12-10 with CHUNK_IDS 7 (the build): "the history goes in notes full by bytes: 6
/// notes for 4 notes' worth".
#[test]
fn a_joins_history_goes_in_notes_full_by_bytes() {
    let (mut a, sent_a, mut nel, org, _, (sn, kn), dir) = join_with_a_history("chunks", (123, 124));
    let all = a.chat.orgs_page.objects(&org).to_vec();
    let full = crate::gui::org_mail::pack_notes(&org, &all, &[]).len();
    let notes = deliver(&mut a, &sent_a, &mut nel, &kn, sn.secret());
    assert_eq!(nel.chat.orgs_page.objects(&org).len(), all.len(), "Nel holds the whole history");
    assert!(notes <= full + 1, "the history goes in notes full by bytes: {notes} notes for {full} notes' worth");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A NOTE REFUSED FOR ANY REASON BUT ITS SIZE PUTS ITS PASSES BACK (the delivery critic's finding 4,
/// BUG-512; D4): Ana forwards a newcomer's pass to Bo; the relay refuses the note as "other" (Bo
/// muted Ana, say): the pass goes back on the waiting list for Bo's next note. Refused for its size,
/// it is dropped (the packer keeps every note far below the limit).
/// Seen red 2026-12-10 with only reach, rate and door_budget putting passes back (the build):
/// "refused as other, the forwarded pass waits again".
#[test]
fn a_note_refused_for_another_reason_puts_its_passes_back() {
    use crate::net::put_answers::Answer;
    let ((sa, ka), (sb, kb)) = (identity(131), identity(132));
    let (mut a, sent_a) = app(sa.secret(), &ka, &[(sb.secret(), &kb)]);
    let org = a.chat.orgs_page.found(&sa, "Cart crew", "", Directory::Members).unwrap();
    let fw = crate::gui::org_door::NotePass { from: Some("cd".repeat(976)), to: None, pass: "{\"v\":1}".into() };
    let send_one = |a: &mut GuiState| {
        a.chat.orgs_page.door_edit(|r| r.forward.insert((org.clone(), kb.clone()), vec![fw.clone()]));
        a.chat.orgs_page.queue(vec![OutItem { org: org.clone(), to: kb.clone(), ..OutItem::default() }]);
        a.chat.pass_pacer = Default::default();
        pump(a, std::time::Instant::now());
        let _: Vec<String> = sent_a.try_iter().collect();
        assert!(a.chat.orgs_page.door().is_some_and(|r| !r.forward.contains_key(&(org.clone(), kb.clone()))), "set up: the pass left with the note");
        a.chat.orgs_page.mail.sent.last().map(|(r, _, _)| r.clone()).expect("set up: the note waits for its answer")
    };
    let reference = send_one(&mut a);
    assert!(on_answer(&mut a, &Answer::Refused(reference, "other".into())));
    assert!(a.chat.orgs_page.door().and_then(|r| r.forward.get(&(org.clone(), kb.clone()))).is_some_and(|ps| ps.contains(&fw)), "refused as other, the forwarded pass waits again");
    let reference = send_one(&mut a);
    assert!(on_answer(&mut a, &Answer::Refused(reference, "size".into())));
    assert!(a.chat.orgs_page.door().is_some_and(|r| !r.forward.contains_key(&(org.clone(), kb.clone()))), "refused for its size, it is dropped");
}

/// THE RESERVE IS RECKONED FROM THE RELAY'S COUNT FOR THE KEY (the delivery critic's finding 5,
/// BUG-504): `door_spent` stated in a `dm_batch` page, and in a door note's `dm_put_ok`, is what
/// this device reckons its reserve from: with 200 MiB spent by the key today (another device of
/// mine streamed a join), a history waits here though this device sent nothing.
/// Seen red 2026-12-10 with neither read (the build): "200 MiB spent by the key today: histories
/// wait". Rung 3e's line seen red 2026-12-13 with `waits_for_reserve`'s answers arm taken out (an
/// empty `ids` counted as all mine): "in the reserve, answers alone wait".
#[test]
fn the_reserve_is_reckoned_from_the_relays_count_for_the_key() {
    const MIB: u64 = 1024 * 1024;
    let ((sa, ka), (sb, kb)) = (identity(141), identity(142));
    let (mut a, sent_a) = app(sa.secret(), &ka, &[(sb.secret(), &kb)]);
    let (mut b, sent_b) = app(sb.secret(), &kb, &[(sa.secret(), &ka)]);
    let org = a.chat.orgs_page.found(&sa, "Cart crew", "", Directory::Members).unwrap();
    let (inv, _) = a.chat.orgs_page.sign(&sa, &org, Act::Invite { who: hex::decode(&kb).unwrap(), role: MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
    deliver(&mut a, &sent_a, &mut b, &kb, sb.secret());
    let (accept, _) = b.chat.orgs_page.sign(&sb, &org, Act::Accept { invite: inv.object_id().unwrap().to_hex() }).unwrap();
    deliver(&mut b, &sent_b, &mut a, &ka, sa.secret());
    let history = OutItem { org: org.clone(), to: kb.clone(), ids: vec![accept.object_id().unwrap().to_hex()], ..OutItem::default() };
    crate::engine::org_door::note_today(&mut a, &serde_json::json!({ "type": "dm_batch", "today": DAY, "door_day_mib": 256, "door_spent": 10 * MIB }));
    assert!(!crate::engine::org_door::waits_for_reserve(&a, &history), "set up: 10 MiB spent, histories go");
    crate::engine::org_door::note_today(&mut a, &serde_json::json!({ "type": "dm_batch", "today": DAY, "door_day_mib": 256, "door_spent": 200 * MIB }));
    assert!(crate::engine::org_door::waits_for_reserve(&a, &history), "200 MiB spent by the key today: histories wait");
    // Rung 3e: a delivery of answers alone waits in the reserve too (organisations.md section 8c.3).
    let r = humanity_protocol::org_answers::Rsvp { event: "e1".repeat(16), n: 0, say: humanity_protocol::org_answers::Say::Yes, at: 1 };
    let answers = OutItem { org: org.clone(), to: kb.clone(), rsvp: vec![r], ..OutItem::default() };
    assert!(crate::engine::org_door::waits_for_reserve(&a, &answers), "in the reserve, answers alone wait");
    // A door note's answer states it too.
    crate::engine::put_answer::on_frame(&mut a, &serde_json::json!({ "type": "dm_put_ok", "ref": "orgs-none", "door_spent": 20 * MIB }));
    assert!(!crate::engine::org_door::waits_for_reserve(&a, &history), "the answer's 20 MiB is the count now");
}

/// ONLY THE DEVICE THAT SIGNED THE INVITATION STREAMS THE JOIN (the delivery critic's finding 5,
/// BUG-504; X3): Ana has two devices; the first signs Nel's invitation; Nel's acceptance reaches
/// both (the relay hands it to every device of the key). Only the first queues Nel's history.
/// Seen red 2026-12-10 with every device streaming (the build): "assertion `left == right` failed:
/// the other device streams nothing / left: 1 / right: 0".
#[test]
fn only_the_device_that_signed_the_invitation_streams_the_join() {
    let ((sa, ka), (sn, kn)) = (identity(151), identity(152));
    let (mut a1, sent_a1) = app(sa.secret(), &ka, &[(sn.secret(), &kn)]);
    let (mut a2, _sent_a2) = app(sa.secret(), &ka, &[(sn.secret(), &kn)]);
    let (mut nel, sent_n) = app(sn.secret(), &kn, &[(sa.secret(), &ka)]);
    let org = a1.chat.orgs_page.found(&sa, "Cart crew", "", Directory::Members).unwrap();
    let (inv, _) = a1.chat.orgs_page.sign(&sa, &org, Act::Invite { who: hex::decode(&kn).unwrap(), role: MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
    a2.chat.orgs_page.add(&org, a1.chat.orgs_page.objects(&org).to_vec()); // Ana's other device holds the copy
    deliver(&mut a1, &sent_a1, &mut nel, &kn, sn.secret());
    nel.chat.orgs_page.sign(&sn, &org, Act::Accept { invite: inv.object_id().unwrap().to_hex() }).unwrap();
    // Nel's notes, handed to both of Ana's devices.
    nel.chat.pass_pacer = Default::default();
    pump(&mut nel, std::time::Instant::now());
    let kp = crate::net::dm_pq::DmPqKeypair::from_bip39_seed(sa.secret()).unwrap();
    for put in sent_n.try_iter().map(|f| serde_json::from_str::<Value>(&f).unwrap()).filter(|v| v["type"] == "dm_put" && v["to"] == ka.as_str()) {
        let inner: DmInner = crate::net::dm_pq::parse_verify_inner(&crate::net::dm_pq::open_v2(&kp, put["content"].as_str().unwrap()).unwrap()).unwrap();
        assert!(screens_dm(&mut a1, &inner));
        assert!(screens_dm(&mut a2, &inner));
    }
    let to_nel = |gs: &GuiState| (0..gs.chat.orgs_page.outbox_len()).filter_map(|i| gs.chat.orgs_page.outbox_item(i)).filter(|i| i.to == kn && !i.ids.is_empty() || i.to == kn && i.from.is_some()).count();
    assert!(state(&mut a2, &org).member(&hex::decode(&kn).unwrap()).is_some(), "set up: the other device applied the acceptance");
    assert!(to_nel(&a1) >= 1, "the device that signed the invitation streams the join");
    assert_eq!(to_nel(&a2), 0, "the other device streams nothing");
}

/// "SEND MY PASS AGAIN" REACHES A MEMBER WHO LOST IT (the delivery critic's finding 15, BUG-508;
/// D4, LV14): Bo's install was restored and holds no pass of Ana's; Ana presses "Send my pass
/// again" on Bo's row: her pass goes to Bo in a note of its own at once, and Bo holds it.
/// Seen red 2026-12-10 with the button doing nothing (not built): "a note goes at once".
#[test]
fn send_my_pass_again_reaches_a_member_who_lost_it() {
    let ((sa, ka), (sb, kb)) = (identity(161), identity(162));
    let (mut a, sent_a) = app(sa.secret(), &ka, &[(sb.secret(), &kb)]);
    let (mut b, sent_b) = app(sb.secret(), &kb, &[(sa.secret(), &ka)]);
    a.servers.server_url = "https://door-join.example".into();
    a.chat.orgs_page.door_live.today = Some(DAY);
    b.chat.orgs_page.door_live.today = Some(DAY);
    b.servers.server_url = "https://door-join.example".into();
    let org = a.chat.orgs_page.found(&sa, "Cart crew", "", Directory::Members).unwrap();
    let (inv, _) = a.chat.orgs_page.sign(&sa, &org, Act::Invite { who: hex::decode(&kb).unwrap(), role: MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
    deliver(&mut a, &sent_a, &mut b, &kb, sb.secret());
    b.chat.orgs_page.sign(&sb, &org, Act::Accept { invite: inv.object_id().unwrap().to_hex() }).unwrap();
    deliver(&mut b, &sent_b, &mut a, &ka, sa.secret());
    crate::engine::org_door::on_rows(&mut a, &serde_json::json!({ "type": "cert_rows", "today": DAY, "rows": [] }));
    deliver(&mut a, &sent_a, &mut b, &kb, sb.secret());
    let holds = |b: &GuiState| b.chat.orgs_page.door().is_some_and(|r| r.held_for(&org, &ka, DAY).is_some());
    assert!(holds(&b), "set up: Bo holds Ana's pass");
    b.chat.orgs_page.door_edit(|r| r.held.clear()); // the restored install
    assert!(!holds(&b), "set up: lost");
    crate::engine::org_door::send_pass_again(&mut a, &org, &kb);
    assert!(deliver(&mut a, &sent_a, &mut b, &kb, sb.secret()) >= 1, "a note goes at once");
    assert!(holds(&b), "Bo holds Ana's pass again");
}

/// AN ORGANISATION'S EVENT MADE IN ONE APP'S CALENDAR SHOWS IN THE OTHER MEMBER'S (rung 3d): A
/// founds the Allotment with B a member; A adds an event through the Calendar's own rule
/// (calendar_orgs `sign_event`); the sealed note reaches B's app, whose Calendar shows it on its day
/// named by its calendar, read-only for B; A calls it off and B's Calendar shows it called off.
/// Seen red with `sign_event` keeping the event in A's own calendar (`state.calendar.save_event`):
/// "the event reaches B" found no note.
#[test]
fn an_event_made_in_one_apps_calendar_shows_in_the_other_members_calendar() {
    use crate::gui::{calendar_mine, calendar_month, calendar_orgs};
    use humanity_protocol::calendar as rules;
    let ((sa, ka), (sb, kb)) = (identity(71), identity(72));
    let (mut a, sent_a) = app(sa.secret(), &ka, &[(sb.secret(), &kb)]);
    let (mut b, sent_b) = app(sb.secret(), &kb, &[(sa.secret(), &ka)]);
    let org = a.chat.orgs_page.found(&sa, "Allotment", "", Directory::Members).expect("founds");
    let (inv, _) = a.chat.orgs_page.sign(&sa, &org, Act::Invite { who: hex::decode(&kb).unwrap(), role: MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
    deliver(&mut a, &sent_a, &mut b, &kb, sb.secret());
    b.chat.orgs_page.sign(&sb, &org, Act::Accept { invite: inv.object_id().unwrap().to_hex() }).unwrap();
    deliver(&mut b, &sent_b, &mut a, &ka, sa.secret());
    deliver(&mut a, &sent_a, &mut b, &kb, sb.secret());

    let dig = humanity_protocol::org::OrgEvent {
        id: "d1".repeat(16),
        title: "Dig day".into(),
        day: Some("2026-06-21".into()),
        last_day: None,
        at: None,
        until: None,
        repeat: None,
        repeat_until: None,
        place: Some("Plot 4".into()),
        details: None,
        color: None,
        cancelled: false,
    };
    calendar_orgs::sign_event(&mut a, &org, dig.clone()).expect("signed in A's Calendar");
    assert!(deliver(&mut a, &sent_a, &mut b, &kb, sb.secret()) >= 1, "the event reaches B");

    let on_21st = |gs: &mut GuiState| {
        calendar_mine::sync(gs);
        let cals = calendar_orgs::calendars(gs);
        let d = rules::days_from_civil(2026, 6, 21);
        let month = calendar_month::build(calendar_orgs::sources(gs, &cals), calendar_month::grid_first(d - 14), d, &|_| 0);
        month.picked.iter().map(|i| (i.event.title.clone(), cals[i.cal].name.clone(), cals[i.cal].edit, i.event.cancelled)).collect::<Vec<_>>()
    };
    assert_eq!(on_21st(&mut b), vec![("Dig day".to_string(), "Allotment".to_string(), false, false)], "in B's Calendar, read-only for B");
    calendar_orgs::set_cancelled(&mut a, &org, &dig.id, true).expect("called off");
    assert!(deliver(&mut a, &sent_a, &mut b, &kb, sb.secret()) >= 1);
    assert_eq!(on_21st(&mut b), vec![("Dig day".to_string(), "Allotment".to_string(), false, true)], "called off in B's Calendar too");
}

/// ANSWERS BETWEEN TWO DESKTOP APPS, ON THE EVENT CARD (rung 3e, docs/design/organisations.md
/// section 8c.2): Ana founds the Choir with Bo a member and adds a weekly rehearsal through the
/// Calendar's own rule; Bo answers the third rehearsal Going on its card, and the sealed note reaches
/// Ana's app, whose card for that occurrence counts and names Bo (and another occurrence shows none);
/// Bo changes to Can't go and Ana's card follows; Ana answers Maybe and Bo's card counts both.
/// Seen red 2026-12-13 with `card_answers` counting the next occurrence instead of the one shown:
/// "Ana's card counts Bo's answer" failed (left (0, 0, 0), right (1, 0, 0)).
#[test]
fn answers_go_between_two_apps_and_show_on_the_event_card() {
    use crate::gui::calendar_orgs;
    use humanity_protocol::org_answers::Say;
    let ((sa, ka), (sb, kb)) = (identity(75), identity(76));
    let (mut a, sent_a) = app(sa.secret(), &ka, &[(sb.secret(), &kb)]);
    let (mut b, sent_b) = app(sb.secret(), &kb, &[(sa.secret(), &ka)]);
    let org = a.chat.orgs_page.found(&sa, "Choir", "", Directory::Members).expect("founds");
    let (inv, _) = a.chat.orgs_page.sign(&sa, &org, Act::Invite { who: hex::decode(&kb).unwrap(), role: MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
    deliver(&mut a, &sent_a, &mut b, &kb, sb.secret());
    b.chat.orgs_page.sign(&sb, &org, Act::Accept { invite: inv.object_id().unwrap().to_hex() }).unwrap();
    b.chat.orgs_page.sign(&sb, &org, Act::Listing { name: "Bo".into(), level: humanity_protocol::org::Listing::Members }).unwrap();
    deliver(&mut b, &sent_b, &mut a, &ka, sa.secret());
    deliver(&mut a, &sent_a, &mut b, &kb, sb.secret());
    let rehearsal = humanity_protocol::org::OrgEvent {
        id: "c4".repeat(16),
        title: "Rehearsal".into(),
        day: Some("2030-01-05".into()),
        last_day: None,
        at: None,
        until: None,
        repeat: Some(humanity_protocol::calendar::Repeat::Weekly),
        repeat_until: None,
        place: None,
        details: None,
        color: None,
        cancelled: false,
    };
    calendar_orgs::sign_event(&mut a, &org, rehearsal.clone()).expect("signed in Ana's Calendar");
    assert!(deliver(&mut a, &sent_a, &mut b, &kb, sb.secret()) >= 1, "set up: the rehearsal reaches Bo");
    let card = |gs: &mut GuiState, n: u64| {
        calendar_orgs::calendars(gs); // folds what changed, as the Calendar does each frame
        calendar_orgs::card_answers(gs, &org, &rehearsal.id, n).expect("a member's card shows the answers")
    };
    calendar_orgs::answer(&mut b, &org, &rehearsal.id, 2, Say::Yes).expect("Bo answers on the card");
    assert_eq!(card(&mut b, 2).mine, Some(Say::Yes), "Bo's own card shows his answer at once");
    assert!(deliver(&mut b, &sent_b, &mut a, &ka, sa.secret()) >= 1, "the answer goes to Ana");
    let at_ana = card(&mut a, 2);
    assert_eq!((at_ana.tally.yes, at_ana.tally.maybe, at_ana.tally.no), (1, 0, 0), "Ana's card counts Bo's answer");
    assert_eq!(calendar_orgs::who_lines(&at_ana.tally), vec!["Bo: Going".to_string()], "and names him");
    assert_eq!(card(&mut a, 3).tally, Default::default(), "another rehearsal has no answer");
    calendar_orgs::answer(&mut b, &org, &rehearsal.id, 2, Say::No).unwrap();
    deliver(&mut b, &sent_b, &mut a, &ka, sa.secret());
    let at_ana = card(&mut a, 2);
    assert_eq!((at_ana.tally.yes, at_ana.tally.no), (0, 1), "Bo's later answer takes the place of the first");
    calendar_orgs::answer(&mut a, &org, &rehearsal.id, 2, Say::Maybe).unwrap();
    deliver(&mut a, &sent_a, &mut b, &kb, sb.secret());
    let at_bo = card(&mut b, 2);
    assert_eq!((at_bo.tally.yes, at_bo.tally.maybe, at_bo.tally.no, at_bo.mine), (0, 1, 1, Some(Say::No)), "Bo's card counts both");
    // Called off: the card shows no answers, and none can be given.
    calendar_orgs::set_cancelled(&mut a, &org, &rehearsal.id, true).unwrap();
    deliver(&mut a, &sent_a, &mut b, &kb, sb.secret());
    calendar_orgs::calendars(&mut b);
    assert!(calendar_orgs::card_answers(&b, &org, &rehearsal.id, 2).is_none(), "a called-off event shows no answers");
    assert!(calendar_orgs::answer(&mut b, &org, &rehearsal.id, 2, Say::Yes).is_err(), "and takes none");
}

/// A NEWCOMER GETS THE ANSWERS FOR COMING EVENTS WITH NO EXTRA NOTE (rung 3e, the 3e row of section
/// 8c.10): Ana and Mo are members; Ana adds a weekly event that began two weeks ago and another she
/// calls off; Mo answers an occurrence that is over, a coming one, and the called-off event. Then
/// Nel joins through the door. Nel's app holds Mo's answer to the coming occurrence and neither of
/// the others, and every note to Nel that carried answers also carried its sender's own pass: the
/// answers rode on the pass notes.
/// Seen red 2026-12-13: with `rsvp_for` returning only the answers queued with a delivery (none
/// riding on a pass note), "Nel holds Mo's answer to the coming occurrence" failed (left None, right
/// Some(Maybe)).
#[test]
fn a_newcomer_gets_answers_for_coming_events_with_no_extra_note() {
    use crate::gui::calendar_orgs;
    use humanity_protocol::calendar as rules;
    use humanity_protocol::org_answers::{of_note, Say};
    let ids: Vec<(crate::net::keys::IdentityKeys, String)> = (171..174).map(identity).collect();
    let mut nodes = nodes_for(&ids);
    let (ana, mo, nel) = (0, 1, 2);
    let friends = [(ana, mo), (ana, nel)];
    let mut held = Vec::new();
    let key_of = |n: &[Node], i: usize| hex::decode(&n[i].key).unwrap();
    let org = nodes[ana].gs.chat.orgs_page.found(&crate::net::keys::IdentityKeys::from_seed(ids[ana].0.secret()).unwrap(), "Choir", "", Directory::Members).expect("founds");
    let join = |nodes: &mut Vec<Node>, held: &mut Vec<(usize, Value)>, who: usize| {
        let k = key_of(nodes, who);
        let (inv, _) = nodes[ana].gs.chat.orgs_page.sign(&crate::net::keys::IdentityKeys::from_seed(ids[ana].0.secret()).unwrap(), &org, Act::Invite { who: k, role: MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
        settle(nodes, &friends, held, 20, DAY);
        let (_, refused) = nodes[who].gs.chat.orgs_page.sign(&crate::net::keys::IdentityKeys::from_seed(ids[who].0.secret()).unwrap(), &org, Act::Accept { invite: inv.object_id().unwrap().to_hex() }).unwrap();
        assert_eq!(refused, None);
        settle(nodes, &friends, held, 40, DAY);
    };
    join(&mut nodes, &mut held, mo);
    let today = rules::local_day(now_ms() as i64, &|_| 0);
    let event = |id: &str, day: i64, cancelled: bool| humanity_protocol::org::OrgEvent {
        id: id.repeat(16),
        title: "Rehearsal".into(),
        day: Some(rules::date_string(day)),
        last_day: None,
        at: None,
        until: None,
        repeat: Some(rules::Repeat::Weekly),
        repeat_until: None,
        place: None,
        details: None,
        color: None,
        cancelled,
    };
    // Occurrence 0 two weeks ago, 1 a week ago, 2 today, 3 next week.
    calendar_orgs::sign_event(&mut nodes[ana].gs, &org, event("a5", today - 14, false)).unwrap();
    calendar_orgs::sign_event(&mut nodes[ana].gs, &org, event("b6", today + 3, false)).unwrap();
    settle(&mut nodes, &friends, &mut held, 20, DAY);
    calendar_orgs::calendars(&mut nodes[mo].gs);
    for (id, n, say) in [("a5", 0, Say::Yes), ("a5", 3, Say::Maybe), ("b6", 0, Say::No)] {
        calendar_orgs::answer(&mut nodes[mo].gs, &org, &id.repeat(16), n, say).expect("Mo answers");
    }
    calendar_orgs::set_cancelled(&mut nodes[ana].gs, &org, &"b6".repeat(16), true).unwrap();
    settle(&mut nodes, &friends, &mut held, 20, DAY);
    let mo_did = humanity_protocol::did::did_for_pubkey(&key_of(&nodes, mo));
    assert!(nodes[ana].gs.chat.orgs_page.answers(&org).is_some_and(|b| b.of(&mo_did, &"a5".repeat(16), 3).is_some()), "set up: Ana holds Mo's answers");

    HANDED.with(|h| *h.borrow_mut() = Some(Vec::new()));
    join(&mut nodes, &mut held, nel);
    for n in nodes.iter_mut() {
        n.gs.chat.orgs_page.door_live.ask = true;
    }
    settle(&mut nodes, &friends, &mut held, 40, DAY);
    let handed = HANDED.with(|h| h.borrow_mut().take()).unwrap_or_default();
    assert!(nodes[mo].gs.chat.orgs_page.door().is_some_and(|r| r.held_for(&org, &nodes[nel].key, DAY).is_some()), "set up: Mo holds Nel's pass, so Mo's pass went to Nel");
    let book = nodes[nel].gs.chat.orgs_page.answers(&org).cloned().unwrap_or_default();
    assert_eq!(book.of(&mo_did, &"a5".repeat(16), 3).map(|(say, _)| say), Some(Say::Maybe), "Nel holds Mo's answer to the coming occurrence");
    assert_eq!(book.of(&mo_did, &"a5".repeat(16), 0), None, "an answer to an occurrence that is over stays behind");
    assert_eq!(book.of(&mo_did, &"b6".repeat(16), 0), None, "an answer to an event called off stays behind");
    let to_nel: Vec<&(usize, usize, String)> = handed.iter().filter(|(_, to, text)| *to == nel && !of_note(text).is_empty()).collect();
    assert!(!to_nel.is_empty(), "set up: answers went to Nel");
    for (from, _, text) in &to_nel {
        let own_pass = crate::gui::org_door::passes_of(text).iter().any(|p| p.from.is_none() && p.to.is_none());
        assert!(own_pass, "every note to Nel carrying answers carries its sender's pass (from node {from})");
    }
}

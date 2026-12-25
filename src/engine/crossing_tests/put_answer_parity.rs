
use crate::engine::put_answer::tests::app;
use crate::engine::put_answer::tests::frames;
use crate::engine::put_answer::tests::identity;
use crate::engine::put_answer::tests::notes_in;
use crate::engine::put_answer::tests::open;
use crate::engine::put_answer::tests::pass_in;
use crate::engine::put_answer::tests::puts_to;
use crate::engine::put_answer::tests::revoked;
use crate::engine::put_answer::tests::sweep;
use crate::engine::put_answer::tests::tidy;
use crate::gui::GuiState;
use crate::net::dm_store::DmStore;
use crate::net::dm_store::SentPass;
use crate::net::reach::FriendTicks;
use crate::net::reach::ReachKind;
use serde_json::{json, Value};
use crate::engine::put_answer::tests::kyber;
// Child of engine/put_answer_tests.rs (#[path]): section 10o of docs/design/blocking-and-safe-mode.md,
// "The parity review of 10n" (2026-10-10), the desktop's half, with the app state and a recording
// socket, no screen. Uses the parent's helpers (`app`, `frames`, `puts_to`, `notes_in`, `pass_in`,
// `revoked`, `sweep`, ...). Each test was seen failing once on purpose, recorded at the test. O1's
// ref rules alone are in net/mailbox_fetch.rs, O6 on the store in net/dm_store.rs, and the second
// half of O7 (the echo of my own contact request) is engine/choice_tests.rs
// `my_own_contact_requests_echo_follows_the_echo_rule`.

use crate::engine::bg_connections::{bg_begin_fetch, bg_dm_batch, bg_dm_new};
use crate::engine::mailbox::{begin_fetch, on_batch, on_new};
use crate::net::choice::ChoiceNote;
use crate::net::dm_pq::{build_signed_inner, parse_verify_inner, DmInner, CTL_FOLLOW, CTL_UNFOLLOW};
use crate::net::dm_store::CLEARED;
use crate::net::mailbox_fetch::MailboxFetch;

const BASE: u64 = 1_760_000_000_000;

/// A choice note as my other device signs it: from me, to me, at `at`.
fn note(seed: &[u8], me: &str, key: &str, may: &str, at: u64) -> DmInner {
    parse_verify_inner(&build_signed_inner(&crate::net::keys::IdentityKeys::from_seed(seed).unwrap(), me, me, at, &ChoiceNote::new(key, may).text()).unwrap()).unwrap()
}

/// A mailbox row as the relay pages it: its id, and a choice note sealed to my own key.
fn note_row(id: i64, seed: &[u8], me: &str, key: &str, may: &str, at: u64) -> Value {
    let inner = build_signed_inner(&crate::net::keys::IdentityKeys::from_seed(seed).unwrap(), me, me, at, &ChoiceNote::new(key, may).text()).unwrap();
    json!({ "id": id, "content": crate::net::dm_pq::seal_v2(&kyber(seed), &inner).unwrap() })
}

/// A `dm_batch` page carrying `reference`.
fn page(reference: &str, rows: &[Value], done: bool) -> Value {
    json!({ "type": "dm_batch", "ref": reference, "messages": rows, "done": done })
}

/// The same row delivered live, as `dm_new`.
fn live(row: &Value) -> Value {
    json!({ "type": "dm_new", "id": row["id"], "content": row["content"] })
}

/// The `dm_fetch`es among `frames`: (after_id, ref).
fn fetches(frames: &[Value]) -> Vec<(i64, String)> {
    frames.iter().filter(|f| f["type"] == "dm_fetch").map(|f| (f["after_id"].as_i64().unwrap(), f["ref"].as_str().expect("a fetch carries a ref").to_string())).collect()
}

fn may_in(store: &DmStore, key: &str) -> Option<String> {
    store.choice(key).map(|c| c.may.clone())
}

/// What each frame was: "note" (a choice note to my own mailbox), "ours" (another put to my own
/// mailbox), "theirs", "withdraw", or its type.
fn order(frames: &[Value], me: &str, seed: &[u8]) -> Vec<String> {
    frames
        .iter()
        .map(|f| match (f["type"].as_str(), f["to"].as_str()) {
            (Some("dm_put"), Some(to)) if to == me && ChoiceNote::is_note(&open(f, seed).text) => "note".to_string(),
            (Some("dm_put"), Some(to)) if to == me => "ours".to_string(),
            (Some("dm_put"), _) => "theirs".to_string(),
            (Some("cert_revoke"), _) => "withdraw".to_string(),
            (t, _) => t.unwrap_or("?").to_string(),
        })
        .collect()
}

// ── O1. A device's own mailbox pages ────────────────────────────────────────────────────────

/// O1, THE REVIEW'S SEQUENCE, on the server we are on: two devices of one person on one server,
/// both fetching their mailbox (a backlog over one page). Device B's two pages reach device A
/// first, carrying B's refs: A takes in no row, does not move its read position, does not count
/// its mailbox read, and sends nothing (no page asked for, no sweep, no pass). A live note arrives
/// during A's fetch: it is handled, but A's read position does not move. A's own first page moves
/// the position to its last id, and A asks for the next page from there with a fresh ref; so the
/// row past the first page (my choice for Ben) is not skipped, and only on A's own last page does
/// the sweep run, giving Ben a pass carrying that choice.
/// Seen red 2026-10-10 two ways: with `MailboxFetch::page` taking any page as ours (its ref
/// comparison taken out), "B's pages change nothing at A" failed (Dee's and Ben's choices taken in
/// from B's pages); and with `on_new` moving the read position during the fetch (`moves` forced
/// true, the old rule, under which the next page was then asked for from 12 and row 8 skipped),
/// "a live note does not move A's read position" failed (left 12).
#[test]
fn a_device_counts_only_its_own_mailbox_pages() {
    crate::config::keep_saves_off_disk();
    let (seed, me) = identity(210);
    let (ben, cy, dee) = (identity(211), identity(212), identity(213));
    let (mut a, a_sent) = app(seed.secret(), &me, "o1-a", &[ben.clone()]);
    let (mut b, b_sent) = app(seed.secret(), &me, "o1-b", &[ben.clone()]);
    a.chat.dm_fetch = MailboxFetch::default(); // new connections: nothing fetched yet
    b.chat.dm_fetch = MailboxFetch::default();
    let rows = [
        note_row(3, seed.secret(), &me, &dee.1, "call,give", BASE + 1),
        note_row(5, seed.secret(), &me, &cy.1, "give", BASE + 2),
        note_row(8, seed.secret(), &me, &ben.1, "give", BASE + 3), // past the first page
        note_row(12, seed.secret(), &me, &cy.1, "message", BASE + 4), // also delivered live during the fetch
    ];
    let water = |d: &GuiState| d.chat.dm_store.as_ref().unwrap().high_water();
    let may = |d: &GuiState, k: &str| may_in(d.chat.dm_store.as_ref().unwrap(), k);

    assert!(begin_fetch(&mut a) && begin_fetch(&mut b));
    let a_fetch = fetches(&frames(&a_sent));
    let b_fetch = fetches(&frames(&b_sent));
    assert_eq!(a_fetch.len(), 1);
    assert_eq!(a_fetch[0].0, 0, "A fetches from its read position");
    assert_ne!(a_fetch[0].1, b_fetch[0].1, "each device's fetch has its own ref");

    // B's pages, which every device of mine receives, reach A before A's own.
    let b1 = page(&b_fetch[0].1, &rows[..2], false);
    on_batch(&mut b, &b1);
    let b2 = page(&fetches(&frames(&b_sent))[0].1, &rows[2..], true);
    on_batch(&mut a, &b1);
    on_batch(&mut a, &b2);
    assert_eq!((may(&a, &dee.1), may(&a, &ben.1)), (None, None), "B's pages change nothing at A: not one row taken in");
    assert_eq!(water(&a), 0, "nor its read position");
    assert!(!crate::engine::dm::mailbox_read(&a), "A does not count its mailbox read on B's last page");
    assert!(frames(&a_sent).is_empty(), "and sends nothing: no page asked for, no sweep, no pass to Ben");

    on_new(&mut a, &live(&rows[3]));
    assert_eq!(may(&a, &cy.1).as_deref(), Some("message"), "a live note during A's fetch is handled");
    assert_eq!(water(&a), 0, "a live note does not move A's read position while its fetch is unfinished");

    on_batch(&mut a, &page(&a_fetch[0].1, &rows[..2], false));
    assert_eq!(may(&a, &dee.1).as_deref(), Some("call,give"), "A's own page is taken in");
    assert_eq!(water(&a), 5, "and moves the read position to its last id");
    let next = fetches(&frames(&a_sent));
    assert_eq!(next.len(), 1, "the next page is asked for");
    assert_eq!(next[0].0, 5, "from the last id of A's own page, never past a row A has not read");
    assert_ne!(next[0].1, a_fetch[0].1, "with a fresh ref");
    assert!(!crate::engine::dm::mailbox_read(&a), "not read before its last page");

    a.chat.pass_pacer = Default::default();
    on_batch(&mut a, &page(&next[0].1, &rows[2..], true));
    assert_eq!(may(&a, &ben.1).as_deref(), Some("give"), "no row was skipped: Ben's choice is read");
    assert_eq!(may(&a, &cy.1).as_deref(), Some("message"), "and the live note, fetched again, is applied once");
    assert_eq!(water(&a), 12);
    assert!(crate::engine::dm::mailbox_read(&a), "A's own last page counts its mailbox read");
    assert_eq!(pass_in(&puts_to(&frames(&a_sent), &ben.1)[0], ben.0.secret()).may, "give", "and only now the sweep gives Ben a pass, carrying the choice it read");
    tidy(&a);
    tidy(&b);
}

/// O1 ON A PARKED SERVER (`ServerConnection.mailbox`, engine/bg_connections.rs): the same rules.
/// Another device's pages change nothing in that server's store and do not count its mailbox
/// read; a live note during its fetch is applied without moving the read position; its own pages
/// page from their own last id, and its own last page counts it read.
/// Seen red 2026-10-10 two ways: with `MailboxFetch::page`'s ref comparison taken out, "another
/// device's pages change nothing there" failed (left Dee's choice and 12); and with `bg_dm_new`
/// moving the read position during the fetch (`moves` forced true), "a live note does not move
/// its read position" failed (left 12).
#[test]
fn a_parked_server_counts_only_its_own_mailbox_pages() {
    crate::config::keep_saves_off_disk();
    let (seed, me) = identity(214);
    let (ben, dee) = (identity(215), identity(216));
    let (mut gs, _active) = app(seed.secret(), &me, "o1-parked-active", &[]);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let url = crate::gui::pages::chat::norm_server_url(&format!("https://o1-parked-{nanos}.example"));
    let (ws, sent) = crate::net::ws_client::WsClient::recording();
    gs.chat.connections.push(crate::gui::ServerConnection { url: url.clone(), display_url: url.clone(), ws: Some(ws), ..Default::default() });
    let store = || DmStore::load(&seed, &me, &url);
    let rows = [
        note_row(3, seed.secret(), &me, &dee.1, "call,give", BASE + 1),
        note_row(5, seed.secret(), &me, &ben.1, "call", BASE + 2),
        note_row(8, seed.secret(), &me, &ben.1, "give", BASE + 3),
        note_row(12, seed.secret(), &me, &dee.1, "message", BASE + 4),
    ];

    bg_begin_fetch(&mut gs, 0);
    let first = fetches(&frames(&sent));
    assert_eq!(first.iter().map(|f| f.0).collect::<Vec<_>>(), [0]);
    bg_dm_batch(&mut gs, 0, &page("another-device-1", &rows[..2], false));
    bg_dm_batch(&mut gs, 0, &page("another-device-2", &rows[2..], true));
    assert_eq!((may_in(&store(), &dee.1), store().high_water()), (None, 0), "another device's pages change nothing there");
    assert!(!gs.chat.connections[0].mailbox.is_read() && frames(&sent).is_empty(), "nor count its mailbox read, nor ask for a page");

    bg_dm_new(&mut gs, 0, &live(&rows[3]));
    assert_eq!(may_in(&store(), &dee.1).as_deref(), Some("message"), "a live note during its fetch is applied");
    assert_eq!(store().high_water(), 0, "a live note does not move its read position");

    bg_dm_batch(&mut gs, 0, &page(&first[0].1, &rows[..2], false));
    assert_eq!(store().high_water(), 5);
    let next = fetches(&frames(&sent));
    assert_eq!(next[0].0, 5, "its next page from the last id of its own page");
    bg_dm_batch(&mut gs, 0, &page(&next[0].1, &rows[2..], true));
    let parked = store();
    assert_eq!((may_in(&parked, &ben.1).as_deref(), may_in(&parked, &dee.1).as_deref()), (Some("give"), Some("message")), "no row skipped, none applied twice");
    assert_eq!(parked.high_water(), 12);
    assert!(gs.chat.connections[0].mailbox.is_read(), "its own last page counts it read");
    parked.remove_file_for_test();
    tidy(&gs);
}

// ── BUG-466. A live DM past the next number ─────────────────────────────────────────────────

/// A mailbox row: a DM I wrote `to` on my other device (its copy for me, sealed to my own key).
fn dm_row(id: i64, seed: &[u8], me: &str, to: &str, text: &str, at: u64) -> Value {
    let inner = build_signed_inner(&crate::net::keys::IdentityKeys::from_seed(seed).unwrap(), me, to, at, text).unwrap();
    json!({ "id": id, "content": crate::net::dm_pq::seal_v2(&kyber(seed), &inner).unwrap() })
}

/// Where the BUG-466 tests' devices have read to: a mailbox number on unix day 20,430 (the day
/// shifted up by `DAY_SHIFT`, src/relay/storage/dms.rs, plus its place that day).
const DAY: i64 = 20_430;
const DAY_SHIFT: u32 = 20;

/// BUG-466 ON THE SERVER WE ARE ON: row N never reaches this socket (it fell behind the relay's
/// broadcast channel, which skips to the present), and N+1 arrives live. The read position stays
/// before N, the live DM is kept at once, and the mailbox is fetched again from the read position,
/// the mailbox still counted read. Another live DM while that fetch waits is kept, starts no second
/// fetch and moves nothing. The fetch's page brings N: it is shown in its place in the open
/// conversation, the live ones once each, and the read position moves past every row the page
/// brought. Then the very next number moves it with no fetch.
/// Seen red 2026-12-08 with `MailboxFetch::live` keeping the old rule (any number past the read
/// position moves it): "the read position does not pass the skipped row" failed (left n0 + 2).
#[test]
fn a_skipped_live_dm_is_fetched_and_shown_and_the_read_position_never_passes_it() {
    crate::config::keep_saves_off_disk();
    let (seed, me) = identity(230);
    let ben = identity(231);
    let (mut a, sent) = app(seed.secret(), &me, "bug466", &[ben.clone()]);
    let n0 = (DAY << DAY_SHIFT) + 4;
    a.chat.dm_store.as_mut().unwrap().set_high_water(n0);
    a.chat.chat_active_channel = format!("dm:{}", ben.1);
    let rows: Vec<Value> = ["one", "two", "three"].iter().enumerate().map(|(i, t)| dm_row(n0 + 1 + i as i64, seed.secret(), &me, &ben.1, t, BASE + i as u64)).collect();
    let water = |d: &GuiState| d.chat.dm_store.as_ref().unwrap().high_water();
    let kept = |d: &GuiState| d.chat.dm_store.as_ref().unwrap().conversation(&ben.1).iter().map(|m| m.text.clone()).collect::<Vec<_>>();
    let channel = format!("dm:{}", ben.1);
    let shown = |d: &GuiState| d.chat.chat_messages.iter().filter(|m| m.channel == channel).map(|m| m.content.clone()).collect::<Vec<_>>();

    on_new(&mut a, &live(&rows[1]));
    assert_eq!(water(&a), n0, "the read position does not pass the skipped row");
    assert_eq!(kept(&a), ["two"], "the live DM is kept at once");
    let again = fetches(&frames(&sent));
    assert_eq!(again.iter().map(|f| f.0).collect::<Vec<_>>(), [n0], "the mailbox is fetched again from the read position");
    assert!(crate::engine::dm::mailbox_read(&a), "and stays counted read: nothing that waits for it pauses");

    on_new(&mut a, &live(&rows[2]));
    assert!(fetches(&frames(&sent)).is_empty(), "a live DM while that fetch waits starts no second one");
    assert_eq!(water(&a), n0, "nor moves the read position");

    on_batch(&mut a, &page(&again[0].1, &rows, true));
    assert_eq!(kept(&a), ["one", "two", "three"], "the skipped DM is fetched, the live ones kept once each");
    assert_eq!(shown(&a), ["one", "two", "three"], "and shown in its place in the open conversation");
    assert_eq!(water(&a), n0 + 3, "the read position moves past every row the page brought");

    on_new(&mut a, &live(&dm_row(n0 + 4, seed.secret(), &me, &ben.1, "four", BASE + 4)));
    assert_eq!(water(&a), n0 + 4, "the very next number moves it");
    assert!(fetches(&frames(&sent)).is_empty(), "and fetches nothing");
    tidy(&a);
}

/// BUG-466, THE DAY'S FIRST ENVELOPE AND THE DUPLICATE: a mailbox's first envelope of a day is
/// numbered from that day's base (`day << DAY_SHIFT`), past the next number, so it costs one fetch
/// from the read position, and the live copy and the fetched one are kept once; after it the next
/// number moves the position again. A live copy of a row at or below the read position (a row a
/// page brought before its live copy came) is kept once, moves nothing and fetches nothing.
/// Seen red 2026-12-08 with the old rule in `live`: "the day's first envelope does not move the
/// read position by itself" failed (left the day's base).
#[test]
fn the_days_first_envelope_costs_one_fetch_and_a_duplicate_none() {
    crate::config::keep_saves_off_disk();
    let (seed, me) = identity(232);
    let ben = identity(233);
    let (mut a, sent) = app(seed.secret(), &me, "bug466-day", &[ben.clone()]);
    let n0 = (DAY << DAY_SHIFT) + 7;
    a.chat.dm_store.as_mut().unwrap().set_high_water(n0);
    let water = |d: &GuiState| d.chat.dm_store.as_ref().unwrap().high_water();
    let kept = |d: &GuiState| d.chat.dm_store.as_ref().unwrap().conversation(&ben.1).len();

    let morning = dm_row((DAY + 1) << DAY_SHIFT, seed.secret(), &me, &ben.1, "good morning", BASE + 10);
    on_new(&mut a, &live(&morning));
    assert_eq!(water(&a), n0, "the day's first envelope does not move the read position by itself");
    let again = fetches(&frames(&sent));
    assert_eq!(again.iter().map(|f| f.0).collect::<Vec<_>>(), [n0], "one fetch from the read position");
    on_batch(&mut a, &page(&again[0].1, std::slice::from_ref(&morning), true));
    assert_eq!(water(&a), (DAY + 1) << DAY_SHIFT, "its page moves the position to it");
    assert_eq!(kept(&a), 1, "live and fetched, it is kept once");

    on_new(&mut a, &live(&morning));
    assert_eq!((water(&a), kept(&a)), ((DAY + 1) << DAY_SHIFT, 1), "a duplicate moves nothing and is kept once");
    assert!(fetches(&frames(&sent)).is_empty(), "and fetches nothing");

    on_new(&mut a, &live(&dm_row(((DAY + 1) << DAY_SHIFT) + 1, seed.secret(), &me, &ben.1, "and again", BASE + 11)));
    assert_eq!(water(&a), ((DAY + 1) << DAY_SHIFT) + 1, "then the next number moves it");
    assert!(fetches(&frames(&sent)).is_empty(), "with no fetch");
    tidy(&a);
}

/// BUG-466 ON A PARKED SERVER (`ServerConnection.mailbox`, engine/bg_connections.rs): the same
/// rule. Row N is skipped and N+1 arrives live: that store's read position stays before N, its
/// mailbox is fetched again from there, and the page brings N into that store and the parked
/// conversation, the live one kept once, and moves the read position past both.
/// Seen red 2026-12-08 with the old rule in `live`: "the read position does not pass the skipped
/// row" failed (left n0 + 2).
#[test]
fn a_parked_server_fetches_a_skipped_live_dm_and_never_reads_past_it() {
    crate::config::keep_saves_off_disk();
    let (seed, me) = identity(234);
    let ben = identity(235);
    let (mut gs, _active) = app(seed.secret(), &me, "bug466-parked-active", &[]);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let url = crate::gui::pages::chat::norm_server_url(&format!("https://bug466-parked-{nanos}.example"));
    let (ws, sent) = crate::net::ws_client::WsClient::recording();
    gs.chat.connections.push(crate::gui::ServerConnection { url: url.clone(), display_url: url.clone(), ws: Some(ws), mailbox: MailboxFetch::already_read(), ..Default::default() });
    let store = || DmStore::load(&seed, &me, &url);
    let n0 = (DAY << DAY_SHIFT) + 2;
    let mut s = store();
    s.set_high_water(n0);
    s.save();
    let rows = [dm_row(n0 + 1, seed.secret(), &me, &ben.1, "one", BASE + 1), dm_row(n0 + 2, seed.secret(), &me, &ben.1, "two", BASE + 2)];

    bg_dm_new(&mut gs, 0, &live(&rows[1]));
    assert_eq!(store().high_water(), n0, "the read position does not pass the skipped row");
    let again = fetches(&frames(&sent));
    assert_eq!(again.iter().map(|f| f.0).collect::<Vec<_>>(), [n0], "that mailbox is fetched again from the read position");

    bg_dm_batch(&mut gs, 0, &page(&again[0].1, &rows, true));
    let parked = store();
    assert_eq!(parked.conversation(&ben.1).iter().map(|m| m.text.as_str()).collect::<Vec<_>>(), ["one", "two"], "the skipped DM is in that store, the live one once");
    assert_eq!(parked.high_water(), n0 + 2, "and the read position is past both");
    let mut listed: Vec<&str> = gs.chat.connections[0].messages.iter().filter(|m| m.channel == format!("dm:{}", ben.1)).map(|m| m.content.as_str()).collect();
    listed.sort_unstable();
    assert_eq!(listed, ["one", "two"], "the parked conversation shows each once");
    assert!(gs.chat.connections[0].mailbox.is_read());
    parked.remove_file_for_test();
    tidy(&gs);
}

/// FOLLOWS AND PASSES ON A PARKED SERVER (BUG-753): friends made or lost there while the app is on
/// another server count, and none of the notes is filed as a message.
#[test]
fn a_parked_server_takes_in_follows_and_passes() {
    use crate::net::dm_pq::CTL_FRIEND_CERT;
    crate::config::keep_saves_off_disk();
    let (seed, me) = identity(236);
    let (ben, cy) = (identity(237), identity(238));
    let (mut gs, _active) = app(seed.secret(), &me, "parked-follow-active", &[]);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let url = crate::gui::pages::chat::norm_server_url(&format!("https://parked-follow-{nanos}.example"));
    gs.chat.connections.push(crate::gui::ServerConnection { url: url.clone(), display_url: url.clone(), mailbox: MailboxFetch::already_read(), ..Default::default() });
    let store = || DmStore::load(&seed, &me, &url);
    let mut s = store();
    s.set_following(&cy.1, true);
    s.record_pass_sent(&cy.1, SentPass { serial: "c1".repeat(16), may: "invite,message".into(), at: 0 });
    s.save();

    let pass = |issuer: &(crate::net::keys::IdentityKeys, String), to: &str, serial: &str| {
        humanity_protocol::pq_crypto::build_friend_cert(issuer.0.secret(), "relay.example", &issuer.1, to, &serial.repeat(16), &humanity_protocol::pq_crypto::FRIEND_PASS_DEFAULT_MAY).unwrap()
    };
    let mine = (identity(236).0, me.clone());
    let mut id = 0u64;
    let mut arrives = |gs: &mut GuiState, from: &(crate::net::keys::IdentityKeys, String), to: &str, text: &str, cert: Option<String>| {
        id += 1;
        let inner = crate::net::dm_pq::build_signed_inner_ext(&from.0, &from.1, to, BASE + id, text, cert.as_deref()).unwrap();
        bg_dm_new(gs, 0, &json!({ "type": "dm_new", "id": id, "content": crate::net::dm_pq::seal_v2(&kyber(seed.secret()), &inner).unwrap() }));
    };
    arrives(&mut gs, &ben, &me, CTL_FOLLOW, None);
    arrives(&mut gs, &ben, &me, CTL_FRIEND_CERT, Some(pass(&ben, &me, "b1")));
    arrives(&mut gs, &mine, &ben.1, CTL_FOLLOW, None);
    arrives(&mut gs, &mine, &ben.1, CTL_FRIEND_CERT, Some(pass(&mine, &ben.1, "b2")));
    arrives(&mut gs, &mine, &cy.1, CTL_UNFOLLOW, None);

    let s = store();
    assert!(s.is_follower(&ben.1) && s.is_following(&ben.1), "friends there");
    assert!(s.cert_for(&ben.1).is_some() && s.cert_sent_to(&ben.1), "with both passes");
    assert!(!s.is_following(&cy.1) && !s.cert_sent_to(&cy.1), "and unfollowed there");
    assert_eq!(s.pending_withdrawals(), ["c1".repeat(16)], "her pass is withdrawn once we are on that server");
    assert!(s.conversation(&ben.1).is_empty() && s.conversation(&cy.1).is_empty() && gs.chat.connections[0].dms.is_empty(), "none of it is a message");

    // Ben blocked, unblocked and followed again on my phone: the store there acts on the block before it
    // takes in the follow, so the follow is not taken back for it once we are on that server.
    crate::engine::block::block(&mut gs, &ben.1);
    crate::engine::block::unblock(&mut gs, &ben.1);
    let after = crate::engine::block::date_for(&gs, &ben.1) + 1;
    let inner = crate::net::dm_pq::build_signed_inner(&mine.0, &me, &ben.1, after, CTL_FOLLOW).unwrap();
    bg_dm_new(&mut gs, 0, &json!({ "type": "dm_new", "id": 99, "content": crate::net::dm_pq::seal_v2(&kyber(seed.secret()), &inner).unwrap() }));
    let mut s = store();
    assert!(!s.cert_sent_to(&ben.1), "what he was given there before the block is taken back");
    crate::engine::block::catch_up(&gs, &mut s);
    assert!(s.is_following(&ben.1), "and what came after it stays");
    s.remove_file_for_test();
    tidy(&gs);
}

/// BUG-466'S `resync` ON THE SERVER WE ARE ON: the relay told this socket it skipped frames (it fell
/// behind the broadcast channel), so a live DM, the last one too, or a put's answer may be gone. A
/// pass to Ben and a DM to Ben are on their way, neither answered. On `resync` the mailbox is
/// fetched again from the read position, the mailbox still counted read; the pass counts as not
/// taken, as 30 seconds of silence would make it, and stays among those perhaps given; the DM waits
/// to go again, and goes once more with the same ref (Ben's app keeps it once), and once only.
/// Seen red 2026-12-08 with the resync handling doing nothing (the frame dropped): "the mailbox is
/// fetched again from the read position" failed (no fetch).
#[test]
fn a_resync_fetches_the_mailbox_and_counts_every_send_waiting_for_an_answer_unanswered() {
    crate::config::keep_saves_off_disk();
    let (seed, me) = identity(236);
    let ben = identity(237);
    let (mut a, sent) = app(seed.secret(), &me, "bug466-resync", &[ben.clone()]);
    a.chat.ws_identified = true;
    let n0 = (DAY << DAY_SHIFT) + 9;
    a.chat.dm_store.as_mut().unwrap().set_high_water(n0);
    a.chat.chat_active_channel = format!("dm:{}", ben.1);
    sweep(&mut a);
    a.chat.pass_pacer = Default::default();
    assert!(crate::gui::pages::chat::send_composed_content(&mut a, "are you there"), "set up: sent");
    let out = frames(&sent);
    let dm_to_ben = |f: &[Value]| puts_to(f, &ben.1).into_iter().filter(|p| open(p, ben.0.secret()).text == "are you there").collect::<Vec<_>>();
    let first = dm_to_ben(&out);
    assert_eq!(first.len(), 1, "set up: the DM went");
    assert_eq!(puts_to(&out, &ben.1).len(), 2, "set up: and the pass the sweep owed Ben");
    assert!(!a.chat.pending_puts.is_empty(), "set up: the pass waits for its answer");
    let ts = a.chat.dm_store.as_ref().unwrap().outbox()[0].ts;

    crate::engine::mailbox::on_resync(&mut a); // the pump's `resync` arm (frame_ws_poll.rs)
    let out = frames(&sent);
    assert_eq!(fetches(&out).iter().map(|f| f.0).collect::<Vec<_>>(), [n0], "the mailbox is fetched again from the read position");
    assert!(crate::engine::dm::mailbox_read(&a), "and stays counted read: nothing that waits for it pauses");
    assert!(a.chat.pending_puts.is_empty(), "the pass on its way counts as not taken now");
    let store = a.chat.dm_store.as_ref().unwrap();
    assert!(!store.cert_sent_to(&ben.1) && store.passes_unanswered_to(&ben.1).len() == 1, "and stays among those perhaps given, never as given");
    assert_eq!(crate::gui::pages::chat::outbox::dm_state(&a, &ben.1, ts), crate::gui::pages::chat::line_limit::LineSend::Waiting, "the DM waits to go again");

    a.chat.pass_pacer = Default::default();
    crate::gui::pages::chat::outbox::pump(&mut a, std::time::Instant::now(), false);
    crate::gui::pages::chat::outbox::pump(&mut a, std::time::Instant::now(), false);
    let again = dm_to_ben(&frames(&sent));
    assert_eq!(again.len(), 1, "and goes again, once");
    assert_eq!(again[0]["ref"], first[0]["ref"], "with the same ref");
    tidy(&a);
}

/// BUG-466'S `resync` ON A PARKED SERVER (`bg_resync`): that link's mailbox is fetched again from its
/// store's read position; a link whose first fetch has not begun sends nothing (that fetch comes on
/// its own, from the same place).
/// Seen red 2026-12-08 with `bg_resync` doing nothing: "that mailbox is fetched again" failed.
#[test]
fn a_parked_server_fetches_its_mailbox_again_on_a_resync() {
    crate::config::keep_saves_off_disk();
    let (seed, me) = identity(238);
    let (mut gs, _active) = app(seed.secret(), &me, "bug466-resync-parked-active", &[]);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let url = crate::gui::pages::chat::norm_server_url(&format!("https://bug466-resync-parked-{nanos}.example"));
    let (ws, sent) = crate::net::ws_client::WsClient::recording();
    gs.chat.connections.push(crate::gui::ServerConnection { url: url.clone(), display_url: url.clone(), ws: Some(ws), ..Default::default() });
    let n0 = (DAY << DAY_SHIFT) + 3;
    let mut s = DmStore::load(&seed, &me, &url);
    s.set_high_water(n0);
    s.save();

    crate::engine::bg_connections::bg_resync(&mut gs, 0);
    assert!(fetches(&frames(&sent)).is_empty(), "nothing before that link's first fetch");
    gs.chat.connections[0].mailbox = MailboxFetch::already_read();
    crate::engine::bg_connections::bg_resync(&mut gs, 0);
    assert_eq!(fetches(&frames(&sent)).iter().map(|f| f.0).collect::<Vec<_>>(), [n0], "that mailbox is fetched again from its read position");
    DmStore::load(&seed, &me, &url).remove_file_for_test();
    tidy(&gs);
}

// ── O3. A queued Unfollow goes only while it still holds ────────────────────────────────────

/// O3 (the desktop's rule, kept): an Unfollow made with no server connected waits, and is dropped
/// rather than sent when, by the time it would go, I follow them again or have blocked them. It is
/// cleared at once by following again here (Ben), by the echo of my own follow from my other device
/// (Cy) and by Block (Dee); and the flush checks again as it goes (Eve, followed again by a path
/// that left her Unfollow waiting). On the next connection no Unfollow goes to anyone.
/// Seen red 2026-10-10 two ways: with `enforce_on_store` not dropping a waiting Unfollow, "cleared
/// by Block" failed; and with `flush` not asking `is_following`, "no Unfollow goes to anyone"
/// failed (Eve's went).
#[test]
fn a_queued_unfollow_goes_only_while_it_still_holds() {
    crate::config::keep_saves_off_disk();
    let (seed, me) = identity(217);
    let (ben, cy, dee, eve) = (identity(218), identity(219), identity(220), identity(221));
    let (mut a, sent) = app(seed.secret(), &me, "o3", &[ben.clone(), cy.clone(), dee.clone(), eve.clone()]);
    let link = a.chat.ws_client.take();
    for k in [&ben.1, &cy.1, &dee.1, &eve.1] {
        crate::engine::dm::set_follow(&mut a, k, false);
    }
    let waiting = |a: &GuiState| a.chat.dm_store.as_ref().unwrap().pending_follows().iter().filter(|u| !u.on).map(|u| u.peer.clone()).collect::<Vec<_>>();
    assert_eq!(waiting(&a).len(), 4, "four Unfollows wait");

    crate::engine::dm::set_follow(&mut a, &ben.1, true);
    assert!(!waiting(&a).contains(&ben.1), "cleared by following again here");
    let later = a.chat.dm_store.as_ref().unwrap().pending_follows().iter().map(|u| u.at).max().unwrap() + 1;
    let echo = DmInner { from: me.clone(), to: cy.1.clone(), ts: later, text: CTL_FOLLOW.into(), sig_b64: "my-follow-of-cy".into(), cert: None };
    crate::engine::dm::ingest_dm(&mut a, &echo);
    assert!(!waiting(&a).contains(&cy.1), "cleared by the echo of my own follow");
    crate::engine::block::block(&mut a, &dee.1);
    assert!(!waiting(&a).contains(&dee.1), "cleared by Block");
    a.chat.dm_store.as_mut().unwrap().set_following(&eve.1, true);
    assert_eq!(waiting(&a), [eve.1.clone()]);

    a.chat.ws_client = link;
    sweep(&mut a);
    let out = frames(&sent);
    for who in [&ben, &cy, &dee, &eve] {
        assert!(puts_to(&out, &who.1).iter().all(|p| open(p, who.0.secret()).text != CTL_UNFOLLOW), "no Unfollow goes to anyone");
    }
    assert!(waiting(&a).is_empty(), "and none waits any more");
    tidy(&a);
}

// ── O4. Block drops a queued choice note ────────────────────────────────────────────────────

/// O4: a choice note waiting to go out is dropped when Block clears the choice (the web's rule).
/// The desk, offline, unticks Message for Ben and ticks Call for Cy: two notes wait. On the next
/// connection its mailbox holds my other device's block of Ben: reading it clears Ben's choice and
/// his waiting note, so no note about Ben ever goes (sent after the Block, it gave my other
/// devices a choice this one had cleared). Cy's note still goes.
/// Seen red 2026-10-10 with `clear_ticks` leaving the waiting note in place: "no note about Ben
/// ever goes" failed.
#[test]
fn block_drops_a_queued_choice_note() {
    crate::config::keep_saves_off_disk();
    let (seed, me) = identity(222);
    let (ben, cy) = (identity(223), identity(224));
    let (mut desk, sent) = app(seed.secret(), &me, "o4", &[ben.clone(), cy.clone()]);
    let link = desk.chat.ws_client.take();
    crate::engine::reach::set_tick(&mut desk, &ben.1, ReachKind::Message, false);
    crate::engine::reach::set_tick(&mut desk, &cy.1, ReachKind::Call, true);
    assert_eq!(desk.chat.dm_store.as_ref().unwrap().pending_choices().len(), 2, "two notes wait");

    desk.chat.ws_client = link;
    desk.chat.dm_fetch.done = false; // a new connection, its mailbox not read yet
    crate::engine::block::block(&mut desk, &ben.1);
    let store = desk.chat.dm_store.as_ref().unwrap();
    assert_eq!(store.pending_choices().iter().map(|p| p.peer.clone()).collect::<Vec<_>>(), Vec::<String>::new(), "Ben's note is dropped (Cy's has gone already, O5)");
    assert_eq!(may_in(store, &ben.1).as_deref(), Some(CLEARED), "his choice is cleared");
    desk.chat.pass_pacer = Default::default();
    crate::engine::dm::on_mailbox_read(&mut desk);
    let notes: Vec<String> = notes_in(&frames(&sent), &me, seed.secret()).into_iter().map(|(n, _)| n.key).collect();
    assert!(!notes.contains(&ben.1), "no note about Ben ever goes");
    assert_eq!(notes, [cy.1.clone()], "Cy's note still goes");
    tidy(&desk);
}

// ── O5. Waiting choice notes go before any withdrawal ───────────────────────────────────────

/// O5: every path that sends withdrawals sends the waiting choice notes first (the web's rule),
/// so my other devices hear the new choice before they hear an old pass was withdrawn. The desk,
/// offline, unticks Message for Ben (his default pass is taken back at once, and the note waits).
/// On a new connection, before its mailbox was read: blocking Cy sends Ben's note BEFORE the
/// withdrawals. Offline again, another untick (Cy is gone; Dee loses Give), then a note from my
/// other device about Fay arrives on the new connection, withdrawing her pass: again the waiting
/// note goes first.
/// Seen red 2026-10-10 with `send_pending_withdrawals` not flushing the notes: "Ben's note goes
/// before the withdrawals" failed (left ["withdraw", "withdraw", "ours"]).
#[test]
fn waiting_choice_notes_go_before_any_withdrawal() {
    crate::config::keep_saves_off_disk();
    let (seed, me) = identity(225);
    let (ben, cy, dee, fay) = (identity(226), identity(227), identity(228), identity(229));
    let (mut desk, sent) = app(seed.secret(), &me, "o5", &[ben.clone(), cy.clone(), dee.clone(), fay.clone()]);
    let default_may = crate::net::reach::intended_may_wire(FriendTicks::default());
    for (who, s) in [(&ben, "b5"), (&cy, "c5"), (&dee, "d5"), (&fay, "f5")] {
        desk.chat.dm_store.as_mut().unwrap().record_pass_sent(&who.1, SentPass { serial: s.repeat(16), may: default_may.clone(), at: 0 });
    }

    let link = desk.chat.ws_client.take();
    crate::engine::reach::set_tick(&mut desk, &ben.1, ReachKind::Message, false);
    desk.chat.ws_client = link;
    desk.chat.dm_fetch.done = false; // a new connection, its mailbox not read yet
    crate::engine::block::block(&mut desk, &cy.1);
    let out = order(&frames(&sent), &me, seed.secret());
    assert_eq!(out, ["note", "withdraw", "withdraw"], "Ben's note goes before the withdrawals");

    let link = desk.chat.ws_client.take();
    crate::engine::reach::set_tick(&mut desk, &dee.1, ReachKind::Give, false);
    desk.chat.ws_client = link;
    crate::engine::dm::ingest_dm(&mut desk, &note(seed.secret(), &me, &fay.1, "give", BASE));
    let out = frames(&sent);
    let kinds = order(&out, &me, seed.secret());
    // The withdrawals not yet confirmed by the relay (Ben's and Cy's, with Dee's and Fay's) all go.
    assert!(kinds[0] == "note" && kinds.len() == 5 && kinds[1..].iter().all(|k| k == "withdraw"), "on a note's arrival too, the waiting note goes first: {kinds:?}");
    assert_eq!(notes_in(&out, &me, seed.secret())[0].0.key, dee.1, "Dee's");
    assert!(revoked(&out).contains(&"f5".repeat(16)), "and Fay's pass is withdrawn after it");
    tidy(&desk);
}

/// WHAT IS GIVEN AFTER AN UNBLOCK COUNTS ON EVERY DEVICE (BUG-437). The desk, off since before Ben was
/// blocked, unblocked, followed and allowed less on my phone, hears of the block first and of the rest in
/// its mailbox: the phone's choice stands, not the defaults. Then a block by the phone whose clock now
/// runs three minutes ahead, so it is dated later than anything the desk does: the desk's own follow and
/// choice are dated after it, or my other devices would take them for older than the block.
#[test]
fn what_is_given_after_an_unblock_counts_on_every_device() {
    crate::config::keep_saves_off_disk();
    let (seed, me) = identity(239);
    let ben = identity(240);
    let (mut desk, sent) = app(seed.secret(), &me, "after-desk", &[ben.clone()]);
    let (mut third, _sent) = app(seed.secret(), &me, "after-third", &[]);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
    let blocked_and_unblocked = |gs: &mut GuiState, at: u64| {
        let list = gs.chat.block_list.as_mut().unwrap();
        list.block(&ben.1, "Ben", at);
        list.unblock(&crate::net::block_list::id_of(&ben.1), at + 1);
        crate::engine::block::sweep(gs);
    };
    blocked_and_unblocked(&mut desk, now);
    assert!(!desk.chat.dm_store.as_ref().unwrap().is_following(&ben.1), "set up: the desk's follow from before the block is gone");
    crate::engine::dm::ingest_dm(&mut desk, &note(seed.secret(), &me, &ben.1, "give", now + 2));
    assert_eq!(may_in(desk.chat.dm_store.as_ref().unwrap(), &ben.1).as_deref(), Some("give"), "the phone's choice stands");

    blocked_and_unblocked(&mut desk, now + 180_000);
    blocked_and_unblocked(&mut third, now + 180_000);
    frames(&sent);
    crate::engine::dm::set_follow(&mut desk, &ben.1, true);
    crate::engine::reach::set_tick(&mut desk, &ben.1, ReachKind::Call, true);
    for put in puts_to(&frames(&sent), &me) {
        crate::engine::dm::ingest_dm(&mut third, &open(&put, seed.secret()));
    }
    let store = third.chat.dm_store.as_ref().unwrap();
    assert!(store.is_following(&ben.1), "the desk's follow counts on the third device");
    let chosen = crate::net::reach::intended_may_wire(FriendTicks { call: true, ..Default::default() });
    assert_eq!(may_in(store, &ben.1), Some(chosen), "and so does its choice");
    tidy(&desk);
    tidy(&third);
}

// ── O7. A note about someone blocked is not remembered as seen ──────────────────────────────

/// O7 (the desktop's order, kept): a choice note about someone I blocked is ignored and NOT
/// remembered as seen, so after Unblock the same note, delivered again, applies.
/// Seen red 2026-10-10 with `apply_in` asking `first_sight_note` before the blocked check: "after
/// Unblock the same note, delivered again, applies" failed (the choice stayed cleared).
#[test]
fn a_note_about_someone_blocked_is_not_remembered_as_seen() {
    crate::config::keep_saves_off_disk();
    let (seed, me) = identity(209);
    let cy = identity(208);
    let (mut a, _sent) = app(seed.secret(), &me, "o7", &[]);
    crate::engine::block::block(&mut a, &cy.1);
    let later = note(seed.secret(), &me, &cy.1, "call,give", 4_000_000_000_000);
    crate::engine::dm::ingest_dm(&mut a, &later);
    assert_eq!(may_in(a.chat.dm_store.as_ref().unwrap(), &cy.1), None, "ignored while blocked");
    crate::engine::block::unblock(&mut a, &cy.1);
    crate::engine::dm::ingest_dm(&mut a, &later);
    assert_eq!(may_in(a.chat.dm_store.as_ref().unwrap(), &cy.1).as_deref(), Some("call,give"), "after Unblock the same note, delivered again, applies");
    tidy(&a);
}

//! BUG-580, 2026-12-20: a shared room's history on a linked server, as the operator asked of
//! public.guide's #announcements: "Can we have the public guide announcements contain the full list
//! of the HumanityOS updates as well like united-humanity?" Two complete relays on loopback, linked
//! both ways at tier 2 (the PHASE 3 harness, federation_phase3_tests.rs): A stands for
//! united-humanity.us, whose #announcements holds Deploy Bot's release posts; B for public.guide.
//!
//! RED RUN (2026-12-20): every test here was run against one build with each part of BUG-580 taken
//! out (the bot route's forward, filling in, the trigger `fed_copy_removed`, the copies and the time
//! order in `load_channel_page`, the bot's name in `take_federated_line`, the answer's budget), and
//! failed; each test's note quotes the line it failed at.

use std::sync::Arc;

use serde_json::Value;

use super::federation_phase3_tests::{link, relay, within, within_for, Relay};
use crate::relay::relay::{RelayMessage, RelayState};
use crate::relay::storage::{Page, Storage};
use humanity_protocol::chat_access::{PostLevel, ReadLevel};

const ROOM: &str = "announcements";

/// #announcements on `r`: anyone may read it, moderators post, and it is shared.
fn announcements(r: &Relay) {
    let _ = r.state.db.create_channel(ROOM, "announcements", None, "test", PostLevel::Mods);
    let _ = r.state.db.set_channel_access(ROOM, ReadLevel::Anyone, PostLevel::Mods);
    assert!(r.state.db.set_channel_federated(ROOM, true).unwrap(), "#announcements is shared");
}

/// The time post `i` of Deploy Bot's was made: one a minute from a minute after the room opened
/// (so after the other server's #announcements opened too, a moment later).
fn stamp(r: &Relay, i: u64) -> u64 {
    crate::relay::chat_access::levels(&r.state.db, ROOM).2 as u64 + (i + 1) * 60_000
}

/// Deploy Bot's post `i` on `r`, stored as the bot route stores it.
fn deploy(r: &Relay, i: u64) {
    let chat = RelayMessage::Chat {
        from: "bot_deploy_bot".into(),
        from_name: Some("Deploy Bot".into()),
        content: format!("v0.{}.0: release notes {i}", 4 + i),
        timestamp: stamp(r, i),
        signature: None,
        channel: ROOM.into(),
        reply_to: None,
        thread_count: None,
        message_id: None,
    };
    r.state.db.store_message_in_channel(&chat, ROOM).unwrap();
}

/// How many copies of A's posts in #announcements `b` holds.
fn copies(b: &Relay) -> i64 {
    b.state
        .db
        .with_conn(|c| c.query_row("SELECT COUNT(*) FROM messages WHERE msg_type = 'federated_chat' AND channel_id = ?1", [ROOM], |r| r.get(0)))
        .unwrap()
}

/// The posts B's history page of #announcements holds, oldest first: each one's words.
fn history(b: &Relay) -> Vec<String> {
    let page = b.state.db.load_channel_page(ROOM, Page::Newest, 200, 0).unwrap();
    page.messages
        .iter()
        .map(|m| match m {
            RelayMessage::Chat { content, .. } | RelayMessage::FederatedChat { content, .. } => content.clone(),
            other => panic!("a history page holds posts, not {other:?}"),
        })
        .collect()
}

/// A SHARED ROOM'S EARLIER POSTS ARE COPIED TO A LINKED SERVER, AND ITS HISTORY SERVES THEM. A holds
/// 60 of Deploy Bot's posts in #announcements before the two are linked; once linked, B holds a copy
/// of each (asked for 25 at a time from the index of A's posts), its history page holds them in
/// order, and a visitor reading B's #announcements over HTTP is served them without any key.
///
/// Seen red in the RED RUN: "not within 90s: B holds A's 60 earlier posts". With filling in and
/// pages by row id, red at "B's history of #announcements is A's posts, in order" (left v0.63.0,
/// v0.62.0, ...: the copies stored newest first); with no answer budget, the 60 never arrived (an
/// answer of 25 was over the socket's 128 KB and the link dropped).
#[tokio::test]
async fn a_shared_rooms_earlier_posts_are_copied_and_served() {
    let (a, b) = (relay("hist_fill_a").await, relay("hist_fill_b").await);
    announcements(&a);
    announcements(&b);
    for i in 0..60 {
        deploy(&a, i);
    }
    link(&a, &b).await;
    // A test of completeness, not of speed: a debug relay signs and checks 60 Dilithium3 signatures
    // slowly on a machine busy with other builds (the phase 3 flood test's own note).
    let took = within_for(std::time::Duration::from_secs(90), "B holds A's 60 earlier posts", || copies(&b) == 60).await;
    println!("FILLING IN: 60 posts took {took:?}");
    let want: Vec<String> = (0..60).map(|i| format!("v0.{}.0: release notes {i}", 4 + i)).collect();
    assert_eq!(history(&b), want, "B's history of #announcements is A's posts, in order");

    let base = format!("http://127.0.0.1:{}", b.port);
    let read: Value = humanity_protocol::http_client::client().get(format!("{base}/api/messages?channel={ROOM}&limit=100")).send().await.unwrap().json().await.unwrap();
    let posts = read["messages"].as_array().expect("a page of posts");
    assert_eq!(posts.len(), 60, "a visitor is served the copies: {read}");
    assert!(posts.iter().all(|p| p["type"] == "federated_chat" && p.get("from_key").is_none() && p.get("signature").is_none()), "with no key: {}", posts[0]);
    assert_eq!(posts[0]["from_name"], "Deploy Bot");
}

/// A COPY REMOVED HERE STAYS REMOVED, AND WHAT IS ALREADY HELD IS NOT ASKED FOR AGAIN. After B's
/// moderator removes one copy, filling in from A again (as the next link-up does) brings back
/// nothing: B holds the other 9 and not the removed one. A post A deletes itself leaves no trace on
/// B.
///
/// Seen red in the RED RUN: "not within 10s: B holds A's 10 posts". The trigger's own part is held by
/// [`a_copy_removed_here_is_remembered_and_nothing_else_is`].
#[tokio::test]
async fn a_copy_removed_here_is_not_copied_again() {
    let (a, b) = (relay("hist_removed_a").await, relay("hist_removed_b").await);
    announcements(&a);
    announcements(&b);
    for i in 0..10 {
        deploy(&a, i);
    }
    link(&a, &b).await;
    within("B holds A's 10 posts", || copies(&b) == 10).await;
    assert!(b.state.db.delete_message(&a.key, stamp(&a, 3)).unwrap(), "B's moderator removes post 3's copy");
    assert_eq!(copies(&b), 9);

    again(&b, &a.key).await;
    tokio::time::sleep(std::time::Duration::from_secs(3)).await;
    assert_eq!(copies(&b), 9, "the removed copy is not copied again");
    let known = b.state.db.fed_stamps_known(&a.key, ROOM, 0, u64::MAX, 16).unwrap();
    assert!(known.contains(&(stamp(&a, 3), "bot_deploy_bot".to_string())), "B remembers what it removed: {known:?}");
    assert!(b.state.db.fed_message_delete(&a.key, "bot_deploy_bot", stamp(&a, 5)).unwrap(), "A deletes post 5, and B's copy goes");
    let known = b.state.db.fed_stamps_known(&a.key, ROOM, 0, u64::MAX, 16).unwrap();
    assert!(!known.contains(&(stamp(&a, 5), "bot_deploy_bot".to_string())), "an origin's delete leaves no trace: {known:?}");
}

/// Fill in `b`'s shared rooms from the linked server `peer` again, as its next link-up does.
async fn again(b: &Relay, peer: &str) {
    let tx = b.state.federation_connections.read().await.get(peer).expect("the link is up").tx.clone();
    crate::relay::handlers::federation_history::start(&b.state, peer, &tx);
}

/// A BOT'S POST IN A SHARED ROOM GOES TO THE LINKED SERVERS AS IT IS POSTED, and is taken there by
/// the bot's name. The bot route's post on A (api.rs `post_as_bot`) is on B within the bound, as
/// Deploy Bot.
///
/// Seen red in the RED RUN: "not within 10s: Deploy Bot's post reaches B".
#[tokio::test]
async fn a_bots_post_in_a_shared_room_reaches_the_linked_server() {
    let (a, b) = (relay("hist_bot_a").await, relay("hist_bot_b").await);
    announcements(&a);
    announcements(&b);
    link(&a, &b).await;
    crate::relay::api::post_as_bot(&a.state, ROOM, "Deploy Bot", "v0.1595.0: what changed").await.expect("the bot route takes it");
    within("Deploy Bot's post reaches B", || copies(&b) == 1).await;
    assert_eq!(history(&b), vec!["v0.1595.0: what changed".to_string()]);
}

/// AN ANSWER OF POSTS FITS THE SOCKET IT GOES OVER, AND NAMES WHAT IT LEFT OUT. Asked for 25 posts
/// of 3,000 characters each (about 10 KB each with its signature), the answer stays under the 128 KB
/// a socket that dialed in takes (relay/mod.rs), and the posts it holds and the stamps it names in
/// `rest` are the 25 asked for.
///
/// Found 2026-12-20 as [`a_shared_rooms_earlier_posts_are_copied_and_served`] failing: 25 posts of a
/// few words in one answer were over 128 KB, B's socket refused it and the link dropped ("not
/// within 90s: B holds A's 60 earlier posts"; 10 posts in one answer had arrived). Seen red in
/// the RED RUN: "the answer fits a socket that dialed in: 243314 bytes".
#[tokio::test]
async fn an_answer_of_posts_fits_the_socket_and_names_the_rest() {
    let state = Arc::new(RelayState::new(Storage::open_temp("hist_answer_budget")));
    let _ = state.db.create_channel(ROOM, "announcements", None, "test", PostLevel::Mods);
    let _ = state.db.set_channel_access(ROOM, ReadLevel::Anyone, PostLevel::Mods);
    assert!(state.db.set_channel_federated(ROOM, true).unwrap());
    let since = crate::relay::chat_access::levels(&state.db, ROOM).2 as u64;
    for i in 0..25u64 {
        let chat = RelayMessage::Chat { from: "bot_deploy_bot".into(), from_name: Some("Deploy Bot".into()), content: format!("{i} {}", "x".repeat(3_000)), timestamp: since + 1 + i, signature: None, channel: ROOM.into(), reply_to: None, thread_count: None, message_id: None };
        state.db.store_message_in_channel(&chat, ROOM).unwrap();
    }
    let (stamps, _) = state.db.own_posts_index(ROOM, since as i64, None, 500, crate::relay::handlers::federation_history::KEY_SHOWN).unwrap();
    assert_eq!(stamps.len(), 25);
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
    crate::relay::handlers::federation_history::serve_posts(&state, &tx, ROOM, &stamps);
    let frame = rx.try_recv().expect("an answer");
    assert!(frame.len() < 131_072, "the answer fits a socket that dialed in: {} bytes", frame.len());
    let v: Value = serde_json::from_str(&frame).unwrap();
    let (posts, rest) = (v["posts"].as_array().unwrap().len(), v["rest"].as_array().unwrap().len());
    assert!(posts > 0 && rest > 0, "some posts, and the rest named: {posts} and {rest}");
    assert_eq!(posts + rest, 25, "the posts and the rest are the 25 asked for");
}

/// Two relays' storage with `b` trusting `a` at tier 2, its key pinned: the receiving side of a
/// link without the sockets.
fn pinned_pair(tag: &str) -> (Arc<RelayState>, Arc<RelayState>, String) {
    let a = Arc::new(RelayState::new(Storage::open_temp(&format!("{tag}_a"))));
    let b = Arc::new(RelayState::new(Storage::open_temp(&format!("{tag}_b"))));
    let (a_key, _) = a.db.get_or_create_server_keypair().unwrap();
    b.db.add_federated_server("https://a.example", "A", "https://a.example").unwrap();
    b.db.set_server_trust_tier("https://a.example", 2).unwrap();
    b.db.update_federated_server_info("https://a.example", "A", Some(&a_key), false).unwrap();
    let _ = b.db.create_channel(ROOM, "announcements", None, "test", PostLevel::Mods);
    assert!(b.db.set_channel_federated(ROOM, true).unwrap());
    (a, b, a_key)
}

/// A line `a` signs as a live one is signed.
fn signed_line(a: &RelayState, a_key: &str, from_key: &str, from_name: &str, ts: u64) -> crate::relay::handlers::federation::FederatedLine {
    let words = crate::relay::handlers::federation::chat_words(from_key, from_name, ROOM, "hello", ts);
    crate::relay::handlers::federation::FederatedLine {
        server_id: a_key.to_string(),
        server_name: "A".into(),
        from_name: from_name.into(),
        content: "hello".into(),
        timestamp: ts,
        channel: ROOM.into(),
        signature: crate::relay::handlers::federation::sign_with_server_key(&a.db, &words),
        from_key: from_key.into(),
    }
}

/// A BOT'S NAME IS TAKEN FROM A LINKED SERVER UNDER THE BOT'S OWN KEY, AND ONLY THERE. "Deploy Bot"
/// (a space a person's name may not hold) is taken under `bot_deploy_bot`; under another key, or as
/// "S y s t e m" (the app's own name, spaced out), it is refused, as a person's name with a space is.
///
/// Seen red in the RED RUN: "Deploy Bot under its own key is taken".
#[test]
fn a_bots_name_is_taken_under_the_bots_own_key_only() {
    let (a, b, a_key) = pinned_pair("hist_bot_name");
    let now = crate::relay::storage::now_millis();
    let take = |key: &str, name: &str, ts: u64| crate::relay::handlers::federation::take_federated_line(&b, &signed_line(&a, &a_key, key, name, ts));
    assert!(take("bot_deploy_bot", "Deploy Bot", now), "Deploy Bot under its own key is taken");
    assert!(!take("bot_someone_else", "Deploy Bot", now + 1), "Deploy Bot under another key is refused");
    assert!(!take("bot_s_y_s_t_e_m", "S y s t e m", now + 2), "the app's own name spaced out is refused");
    assert!(!take(&"ab".repeat(20), "Deploy Bot", now + 3), "a person's key with a spaced name is refused");
    assert!(take(&"ab".repeat(20), "Deployer", now + 4), "a person's honest name is taken, as before");
}

/// A COPY REMOVED HERE IS REMEMBERED; ITS ORIGIN'S OWN DELETE AND THE EXPIRY OF OLD MESSAGES LEAVE NO
/// TRACE. The storage half of [`a_copy_removed_here_is_not_copied_again`], without sockets: a copy a
/// moderator here deletes is named by `fed_stamps_known` as removed (and a copy kept from before
/// copies named their author is named by its time alone); a copy its origin deletes, or one the
/// expiry sweep takes, is not.
///
/// Seen red in the RED RUN: "a copy removed here is remembered: {(1000, \"bot_deploy_bot\")}" (the
/// trigger never fired, so only the copy still held was known).
#[test]
fn a_copy_removed_here_is_remembered_and_nothing_else_is() {
    let db = Storage::open_temp("hist_removed_store");
    let _ = db.create_channel(ROOM, "announcements", None, "test", PostLevel::Mods);
    let now = crate::relay::storage::now_millis();
    let copy = |author: Option<&str>, ts: u64| {
        let mut raw = serde_json::json!({ "type": "federated_chat", "server_id": "origin", "server_name": "O", "from_name": "Deploy Bot", "content": "notes", "timestamp": ts, "channel": ROOM });
        if let Some(a) = author {
            raw["from_key"] = serde_json::json!(a);
        }
        db.store_federated_message(ROOM, "Deploy Bot", "origin", "notes", ts, &raw.to_string(), "origin").unwrap();
    };
    copy(Some("bot_deploy_bot"), now);
    copy(Some("bot_deploy_bot"), now + 1);
    copy(None, now + 2);
    copy(Some("bot_deploy_bot"), 1_000); // long ago, in #announcements, which is kept whole (BUG-469)
    let _ = db.create_channel("lounge", "lounge", None, "test", PostLevel::Members);
    db.store_federated_message("lounge", "Ann", "origin", "hello", 2_000, r#"{"from_key":"ann"}"#, "origin").unwrap();
    assert!(db.delete_message("origin", now).unwrap(), "a moderator here removes the first copy");
    assert!(db.delete_message("origin", now + 2).unwrap(), "and the one kept from before copies named their author");
    assert!(db.fed_message_delete("origin", "bot_deploy_bot", now + 1).unwrap(), "the origin deletes the second");
    let known = db.fed_stamps_known("origin", ROOM, 0, u64::MAX, 16).unwrap();
    assert!(known.contains(&(now, "bot_deploy_bot".to_string())), "a copy removed here is remembered: {known:?}");
    assert!(known.contains(&(now + 2, String::new())), "by its time alone when its author was never named: {known:?}");
    assert!(!known.contains(&(now + 1, "bot_deploy_bot".to_string())), "an origin's delete leaves no trace: {known:?}");
    // The test's own upload folders, never the relay's real data/uploads (nothing is in them).
    let scratch = std::env::temp_dir().join(format!("hos_hist_removed_{}", std::process::id()));
    let folders = crate::relay::storage::files::Folders { uploads: &scratch, members: &scratch, resume: &scratch, waiting: &scratch };
    db.set_channel_keep_minutes(ROOM, 0).unwrap(); // as the default channels' file has it
    db.expire_rooms_in(30 * 1_440, folders).unwrap();
    let known = db.fed_stamps_known("origin", ROOM, 0, u64::MAX, 16).unwrap();
    assert!(known.contains(&(1_000, "bot_deploy_bot".to_string())), "an old announcement is still held: {known:?}");
    let lounge = db.fed_stamps_known("origin", "lounge", 0, u64::MAX, 16).unwrap();
    assert!(!lounge.iter().any(|k| k.0 == 2_000), "the expiry of old messages leaves no trace: {lounge:?}");
}

/// A CHANNEL'S HISTORY SERVES THE COPIES OF A LINKED SERVER'S POSTS WITH ITS OWN, BY ROW. A page of
/// #announcements holds the post made here and the copy taken from a linked server, in the order
/// they were stored; the page before the newest one (`older`) counts the copy as a post too.
///
/// Seen red in the RED RUN: "the page holds the copy too / left: 1".
#[test]
fn a_channels_history_serves_copies_with_its_own_posts() {
    let db = Storage::open_temp("hist_page_serves_copies");
    let _ = db.create_channel(ROOM, "announcements", None, "test", PostLevel::Mods);
    let raw = serde_json::json!({ "type": "federated_chat", "server_id": "origin", "server_name": "O", "from_name": "Deploy Bot", "content": "copied", "timestamp": 5_000, "channel": ROOM, "from_key": "bot_deploy_bot" });
    db.store_federated_message(ROOM, "Deploy Bot", "origin", "copied", 5_000, &raw.to_string(), "origin").unwrap();
    let own = RelayMessage::Chat { from: "bot_local".into(), from_name: Some("Local".into()), content: "own".into(), timestamp: 6_000, signature: None, channel: ROOM.into(), reply_to: None, thread_count: None, message_id: None };
    db.store_message_in_channel(&own, ROOM).unwrap();
    let page = db.load_channel_page(ROOM, Page::Newest, 50, 0).unwrap();
    assert_eq!(page.messages.len(), 2, "the page holds the copy too");
    assert!(matches!(page.messages[0], RelayMessage::FederatedChat { .. }), "the copy first, as stored");
    let newest_only = db.load_channel_page(ROOM, Page::Newest, 1, 0).unwrap();
    assert!(newest_only.older.is_some_and(|o| o > 0), "the copy is a post before the newest: {:?}", newest_only.older);
}

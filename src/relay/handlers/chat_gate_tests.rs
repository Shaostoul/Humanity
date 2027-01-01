//! The chat gate's length limits: a channel's own longest line (GitHub #85, 2026-12-21).

use std::sync::Arc;

use super::{edit_refused, line_limit, refused};
use crate::relay::relay::{RelayMessage, RelayState};
use crate::relay::storage::Storage;

/// Every `chat_refused` sent so far: (reason, limit, channel_limit).
fn refusals(rx: &mut tokio::sync::broadcast::Receiver<RelayMessage>) -> Vec<(String, Option<usize>, bool)> {
    let mut out = Vec::new();
    while let Ok(m) = rx.try_recv() {
        if let RelayMessage::ChatRefused { reason, limit, channel_limit, .. } = m {
            out.push((reason, limit, channel_limit));
        }
    }
    out
}

/// A FIRST-TIME VISITOR CAN SEND SEVERAL PARAGRAPHS TO #FEEDBACK, AND NOWHERE ELSE PAST THEIR ROLE'S
/// LIMIT (GitHub #85, BUG-602). A visitor's 2,170-character review of the site could not be posted
/// in #feedback, where newcomers are asked for feedback: their role allows 280 characters, and no
/// line past 2,000 went anywhere. #feedback, made from data/server/default_channels.json, has its
/// own longest line, 10,000, which replaces the role's there: the review is posted in #feedback and
/// refused in #global at the role's 280; a line past 10,000 is refused in #feedback naming the
/// channel's limit as the channel's (`channel_limit`), so the apps never take it as the sender's.
/// An admin's limit above the ceiling is kept at the ceiling.
///
/// Seen red 2026-12-21 with the gate taking no channel's limit (`own` 0, as before): "a newcomer's
/// review is posted in #feedback".
#[tokio::test]
async fn bug_602_a_channels_own_longest_line_lets_a_newcomer_post_several_paragraphs_there_and_only_there() {
    let state = Arc::new(RelayState::new(Storage::open_temp("chat_gate_feedback")));
    crate::relay::default_channels::make_missing(&state.db, false);
    assert_eq!(state.db.channel_max_chars("feedback"), 10_000, "#feedback is made with its own limit");
    assert_eq!(state.db.channel_max_chars("global"), 0, "#global has none: each poster's role limit");
    let key = "ab".repeat(32);
    let review = "x".repeat(2_170);
    let mut rx = state.broadcast_tx.subscribe();

    assert!(!refused(&state, &key, "", "feedback", &review, 1).await, "a newcomer's review is posted in #feedback");
    assert!(refusals(&mut rx).is_empty(), "and nothing is refused");
    assert!(refused(&state, &key, "", "global", &review, 2).await, "the same review in #global is past the role's limit");
    assert_eq!(refusals(&mut rx), vec![("too_long".to_string(), Some(280), false)], "#global names the role's limit, the sender's own");
    assert!(refused(&state, &key, "", "feedback", &"x".repeat(10_001), 3).await, "past #feedback's own limit");
    assert_eq!(refusals(&mut rx), vec![("too_long".to_string(), Some(10_000), true)], "named as the channel's, not the sender's");

    assert!(state.db.set_channel_max_chars("global", 50_000).unwrap());
    assert_eq!(state.db.channel_max_chars("global"), humanity_protocol::chat_access::CHANNEL_LINE_CEILING as u32, "kept at the ceiling");
    assert!(!state.db.set_channel_max_chars("nowhere", 100).unwrap(), "no such channel");
}

/// A NEW ACCOUNT'S FIRST MINUTE HOLDS ITS WORDS, NOT ITS COMMANDS (BUG-609, 2026-12-22). A command is
/// answered to the sender alone and never posted, so `/nick` works at once; words wait, a path and a
/// slash with nothing after it included, and a command still meets the length limit and the send
/// limiter.
///
/// Seen red 2026-12-22 with commands held to the wait as before: "a first /nick is answered at once";
/// and with every line starting with a slash let past it: "/home/me waits".
#[tokio::test]
async fn a_new_accounts_first_minute_holds_its_words_and_not_its_commands() {
    let state = Arc::new(RelayState::new(Storage::open_temp("chat_gate_first_minute")));
    crate::relay::default_channels::make_missing(&state.db, false);
    let key = "ef".repeat(32);
    state.db.register_name("Ada", &key).unwrap();
    let mut rx = state.broadcast_tx.subscribe();
    for words in ["Hello", "/home/me", "/", "/ nick Ada", "see /help"] {
        assert!(refused(&state, &key, "", "global", words, 1).await, "{words} waits");
        assert_eq!(waits(&mut rx), [("new_account_wait".to_string(), 60)], "{words}: how long, and no words beside it");
    }
    assert!(!refused(&state, &key, "", "global", "/nick Grok-Bot", 2).await, "a first /nick is answered at once");
    assert!(refusals(&mut rx).is_empty(), "and nothing is refused");
    assert!(refused(&state, &key, "", "global", "/users", 3).await, "a second one straight after meets the send limiter");
    assert!(matches!(rx.try_recv(), Ok(RelayMessage::Private { message, .. }) if message.contains("wait 5 more seconds")), "a command has no line to count down under");
    assert!(rx.try_recv().is_err());
    state.rate_limits.write().await.clear();
    assert!(refused(&state, &key, "", "global", &format!("/hello {}", "x".repeat(280)), 4).await, "past the role's limit");
    assert_eq!(refusals(&mut rx), vec![("too_long".to_string(), Some(280), false)]);
}

/// Every `chat_refused` whose line is taken later: (reason, in how many seconds). Nothing else may have been sent.
fn waits(rx: &mut tokio::sync::broadcast::Receiver<RelayMessage>) -> Vec<(String, u64)> {
    std::iter::from_fn(|| rx.try_recv().ok())
        .map(|m| match m {
            RelayMessage::ChatRefused { reason, wait_s: Some(wait), limit: None, .. } => (reason, wait),
            other => panic!("{other:?}"),
        })
        .collect()
}

/// A LINE THAT CAME TOO SOON IS TAKEN ONCE THE SECONDS NAMED ARE OVER (BUG-NEW): a newcomer's first words, and a
/// second line straight after another. Nothing but the seconds is said, as their app counts them down.
#[tokio::test]
async fn a_line_that_came_too_soon_is_told_when_it_will_be_taken_and_is_taken_then() {
    let state = Arc::new(RelayState::new(Storage::open_temp("chat_gate_wait_s")));
    crate::relay::default_channels::make_missing(&state.db, false);
    let key = "ab".repeat(32);
    state.db.register_name("Ben", &key).unwrap();
    let here_since = |seconds: i64| state.db.with_conn(|c| c.execute("UPDATE registered_names SET registered_at = registered_at - ?1", [seconds * 1_000])).unwrap();
    let mut rx = state.broadcast_tx.subscribe();
    here_since(20);
    assert!(refused(&state, &key, "", "global", "Hello", 1).await);
    let told = waits(&mut rx);
    assert!(matches!(&told[..], [(why, 39..=40)] if why == "new_account_wait"), "{told:?}");
    here_since(told[0].1 as i64);
    assert!(!refused(&state, &key, "", "global", "Hello", 1).await, "the same line, when the seconds are over");
    assert!(refused(&state, &key, "", "global", "And hello again", 2).await);
    let told = waits(&mut rx);
    assert!(matches!(&told[..], [(why, 4..=5)] if why == "too_fast"), "{told:?}");
    assert!(refused(&state, &key, "", "global", &"x".repeat(281), 3).await);
    assert!(waits_never(&mut rx), "a line past its limit never goes by itself");
}

fn waits_never(rx: &mut tokio::sync::broadcast::Receiver<RelayMessage>) -> bool {
    let all: Vec<_> = std::iter::from_fn(|| rx.try_recv().ok()).collect();
    !all.is_empty() && all.iter().all(|m| !matches!(m, RelayMessage::ChatRefused { wait_s: Some(_), .. }))
}

/// #FEEDBACK MADE BEFORE ROOMS HAD A LIMIT OF THEIR OWN TAKES THE FILE'S WHEN THE COLUMN COMES
/// (GitHub #85, BUG-602). A default channel's settings are set only when it is made, and the live
/// servers made #feedback before `max_chars` existed, so the column's one-time step gives it the
/// file's 10,000. Another channel keeps each poster's role limit, and a limit an admin sets
/// afterwards (here 0) survives the next start: the step runs only as the column comes.
/// tests/fixtures/relay/relay_v0_1456.sql is the live servers' database before the column.
///
/// Seen red 2026-12-21 with the step's UPDATE taken out: "#feedback takes the file's limit".
#[test]
fn bug_602_feedback_made_before_rooms_had_a_limit_takes_the_files_limit_when_the_column_comes() {
    let path = humanity_core::test_temp::db("chat_gate_feedback_column");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/relay/relay_v0_1456.sql"))).expect("the previous code's database loads from its dump");
        conn.execute_batch(
            "INSERT INTO channels (id, name, created_at, read_only, federated, position) VALUES ('feedback', 'feedback', 1, 0, 1, 11);
             INSERT INTO channels (id, name, created_at, read_only, position) VALUES ('lounge', 'lounge', 1, 0, 20);",
        )
        .unwrap();
    }
    let db = Storage::open(&path).expect("the live servers' database opens");
    assert_eq!(db.channel_max_chars("feedback"), 10_000, "#feedback takes the file's limit");
    assert_eq!(db.channel_max_chars("lounge"), 0, "another channel keeps each poster's role limit");
    assert!(db.set_channel_max_chars("feedback", 0).unwrap());
    drop(db);
    let db = Storage::open(&path).expect("and opens again");
    assert_eq!(db.channel_max_chars("feedback"), 0, "an admin's choice survives the next start");
}

/// AN EDIT IS HELD TO THE LIMIT A NEW LINE IS (GitHub #85, BUG-602, 2026-12-21). Before, an edit
/// took 1 to 2,000 bytes from anyone but an admin, whatever the room or the person's role allowed:
/// a newcomer's long review in #feedback could not be edited at all, and a newcomer limited to 280
/// characters could post a short line in #global and edit it to 2,000. Now an edit in #feedback
/// takes its own 10,000 and one in #global the role's 280, counted in characters; an empty edit is
/// refused, and each refusal says the limit.
///
/// Seen red 2026-12-21 with `edit_refused` holding every edit to the old rule (1 to 2,000, 10,000
/// for an admin): "a newcomer's review in #feedback can be edited".
#[test]
fn bug_602_an_edit_is_held_to_the_limit_a_new_line_is() {
    let state = Arc::new(RelayState::new(Storage::open_temp("chat_gate_edit")));
    crate::relay::default_channels::make_missing(&state.db, false);
    let key = "cd".repeat(32);
    let mut rx = state.broadcast_tx.subscribe();
    assert!(!edit_refused(&state, &key, "", "feedback", &"x".repeat(2_170)), "a newcomer's review in #feedback can be edited");
    assert!(!edit_refused(&state, &key, "", "global", &"é".repeat(280)), "280 characters in #global, counted as characters, not bytes");
    assert!(edit_refused(&state, &key, "", "global", &"x".repeat(281)), "past a newcomer's own 280 in #global, as a new line is");
    assert!(edit_refused(&state, &key, "", "feedback", ""), "an empty edit is refused");
    assert!(edit_refused(&state, &key, "", "feedback", &"x".repeat(10_001)), "past #feedback's own limit");
    let mut told = Vec::new();
    while let Ok(m) = rx.try_recv() {
        if let RelayMessage::Private { to, message } = m {
            assert_eq!(to, key);
            told.push(message);
        }
    }
    assert_eq!(
        told,
        ["Edit failed: message must be 1-280 characters.", "Edit failed: message must be 1-10000 characters.", "Edit failed: message must be 1-10000 characters."],
        "each refusal says the limit"
    );
    assert_eq!(line_limit(&state, "", "global"), 280, "a newcomer's line limit in #global is their role's");
}

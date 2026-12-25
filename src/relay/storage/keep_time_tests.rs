//! How long each room keeps its messages (keep_time.rs): each room goes by its own time, a pin
//! stays, what belongs to a message goes with it, and a server from before keeps what it had.

use rusqlite::params;

use super::*;
use crate::relay::relay::RelayMessage;
use crate::relay::storage::{now_millis, Storage};
use humanity_protocol::chat_access::{PostLevel, MAIN_CHANNEL};

const MINUTE: u64 = 60_000;
const DAY_MS: u64 = 1_440 * MINUTE;

/// The upload folders of one test, never the relay's real data/uploads (deleted when they drop).
struct Dirs([humanity_core::test_temp::TempPath; 4]);

impl Dirs {
    fn new(tag: &str) -> Self {
        Self(["up", "mem", "res", "wait"].map(|d| humanity_core::test_temp::dir(&format!("{tag}_{d}"))))
    }

    fn folders(&self) -> super::super::files::Folders<'_> {
        let [uploads, members, resume, waiting] = &self.0;
        super::super::files::Folders { uploads, members, resume, waiting }
    }
}

fn say(db: &Storage, who: &str, words: &str, at: u64, room: &str) {
    let line = RelayMessage::Chat {
        from: who.to_string(),
        from_name: Some(who.to_string()),
        content: words.to_string(),
        timestamp: at,
        signature: None,
        channel: room.to_string(),
        reply_to: None,
        thread_count: None,
        message_id: None,
    };
    db.store_message_in_channel(&line, room).unwrap();
}

/// A room with its own time in minutes, or none.
fn room(db: &Storage, id: &str, minutes: Option<i64>) {
    assert!(db.create_channel(id, id, None, "test", PostLevel::Members).unwrap());
    assert!(db.set_channel_keep_minutes(id, minutes.unwrap_or(keep_time::AS_SERVER)).unwrap());
}

/// What is left, oldest first.
fn left(db: &Storage) -> String {
    db.with_conn(|c| c.query_row("SELECT COALESCE(group_concat(content, ' | '), '') FROM (SELECT content FROM messages ORDER BY timestamp)", [], |r| r.get(0))).unwrap()
}

/// EACH ROOM GOES BY ITS OWN TIME (the operator, 2026-12-24: "Some people might want shorter. Even
/// minutes short."): on a server that keeps an hour, a room that keeps ten minutes loses what is
/// eleven minutes old and keeps what is nine, one that keeps everything loses nothing, one without a
/// time loses what is older than the hour, and what went is said a room at a time.
///
/// Seen red 2026-12-24 with a room's "forever" read as no time of its own: left: (10, 525600),
/// right: (10, 0).
#[test]
fn each_room_goes_by_its_own_time() {
    let db = Storage::open_temp("keep_each_room");
    let d = Dirs::new("keep_each_room");
    room(&db, "short", Some(10));
    room(&db, "always", Some(0));
    room(&db, "plain", None);
    let now = now_millis();
    for (words, ago, at) in [("always 1y", 525_600, "always"), ("plain 61", 61, "plain"), ("plain 59", 59, "plain"), ("short 11", 11, "short"), ("short 9", 9, "short")] {
        say(&db, "ann", words, now - ago * MINUTE, at);
    }
    let taken = db.expire_rooms_in(60, d.folders()).unwrap();
    assert_eq!(left(&db), "always 1y | plain 59 | short 9");
    let mut said: Vec<(&str, usize)> = taken.iter().map(|t| (t.room.as_str(), t.removed)).collect();
    said.sort();
    assert_eq!(said, [("", 1), ("short", 1)], "what went, a room at a time; \"\" is every room without a time");
    let short = taken.iter().find(|t| t.room == "short").unwrap();
    assert!((now - 10 * MINUTE..=now_millis() - 10 * MINUTE).contains(&short.before), "everything sent before ten minutes ago");
    assert_eq!((db.room_kept("short"), db.room_kept("always")), (10, 0));
    let mut s = db.get_server_settings().unwrap();
    s.message_keep_minutes = 60;
    db.set_server_settings(&s, "admin").unwrap();
    assert_eq!(db.room_kept("plain"), 60, "a room without a time follows the server");
    assert!(db.set_channel_keep_minutes("short", keep_time::AS_SERVER).unwrap());
    assert_eq!(db.room_kept("short"), 60, "and one whose time was taken away does again");
    assert!(!db.set_channel_keep_minutes("nowhere", 5).unwrap(), "no such room");
}

/// THE PASS THAT RUNS EVERY MINUTE LOOKS AT THE SHORT ROOMS ONLY: a room that keeps a day or less is
/// cleaned by it, one that keeps two days waits for the six-hour pass, and so do the rooms without a
/// time while the server keeps a year; on a server that keeps an hour they are cleaned too.
///
/// Seen red 2026-12-24 with every room counted as short: left: ["day", "two-days", ""].
#[test]
fn the_minute_pass_cleans_the_short_rooms() {
    let db = Storage::open_temp("keep_minute_pass");
    let d = Dirs::new("keep_minute_pass");
    room(&db, "day", Some(SHORT));
    room(&db, "two-days", Some(2 * SHORT));
    room(&db, "plain", None);
    let old = now_millis() - 400 * DAY_MS;
    for (i, at) in ["day", "two-days", "plain"].into_iter().enumerate() {
        say(&db, "ann", at, old + i as u64, at);
    }
    let taken = db.expire_short_rooms_in(d.folders()).unwrap();
    assert_eq!(taken.iter().map(|t| t.room.as_str()).collect::<Vec<_>>(), ["day"]);
    assert_eq!(left(&db), "two-days | plain");
    let mut s = db.get_server_settings().unwrap();
    s.message_keep_minutes = 60;
    db.set_server_settings(&s, "admin").unwrap();
    db.expire_short_rooms_in(d.folders()).unwrap();
    assert_eq!(left(&db), "two-days");
    assert!(db.expire_short_rooms_in(d.folders()).unwrap().is_empty(), "and says nothing when nothing went");
}

/// WHAT BELONGS TO A MESSAGE GOES WITH IT: its reactions, and its words in the log linked servers
/// catch up from, where the row and its number stay. A pinned message past its time stays with both,
/// and so does everything of a message still within its time.
///
/// Seen red 2026-12-24 with the reactions left behind: "and no reaction to it".
#[test]
fn what_belongs_to_a_message_goes_with_it() {
    let db = Storage::open_temp("keep_goes_with");
    let d = Dirs::new("keep_goes_with");
    room(&db, "short", Some(10));
    let now = now_millis();
    let (gone, pinned, fresh) = (now - 30 * MINUTE, now - 20 * MINUTE, now - MINUTE);
    for (words, at) in [("gone", gone), ("pinned", pinned), ("fresh", fresh)] {
        say(&db, "ann", words, at, "short");
        db.fed_outbox_append("chat", "ann", at, "", &format!("{{\"words\":\"{words}\"}}")).unwrap();
        db.toggle_reaction("ann", at, "👍", "ben", "Ben", "short").unwrap();
    }
    db.fed_outbox_append("edit", "ann", gone, "", "{\"words\":\"gone, edited\"}").unwrap();
    db.pin_message("short", "ann", "ann", "pinned", pinned, "admin").unwrap();
    db.expire_rooms_in(0, d.folders()).unwrap();
    assert_eq!(left(&db), "pinned | fresh");
    let log: Vec<(String, String)> = db.fed_outbox_after(0, 10).unwrap().into_iter().map(|r| (r.kind, r.frame)).collect();
    let row = |kind: &str, frame: &str| (kind.to_string(), frame.to_string());
    assert_eq!(log, [row("scrubbed", ""), row("chat", "{\"words\":\"pinned\"}"), row("chat", "{\"words\":\"fresh\"}"), row("scrubbed", "")], "no word of it in the linked servers' log");
    let mut hearts: Vec<u64> = db.load_channel_reactions("short", 10).unwrap().iter().map(|r| r.target_timestamp).collect();
    hearts.sort();
    assert_eq!(hearts, [pinned, fresh], "and no reaction to it");
}

/// A TRACE OF A COPY REMOVED HERE GOES BY ITS ROOM'S TIME, and a message whose time ran out leaves
/// none: in a room that keeps everything, a post a moderator removed long ago is still remembered, so
/// filling in that room's history does not bring it back.
///
/// Seen red 2026-12-24 with every trace going by the server's time: left: 0, right: 1.
#[test]
fn a_trace_goes_by_its_rooms_time() {
    let db = Storage::open_temp("keep_traces");
    let d = Dirs::new("keep_traces");
    room(&db, "short", Some(10));
    room(&db, "always", Some(0));
    let old = now_millis() - 400 * DAY_MS;
    let copy = |at: u64, to: &str| {
        db.store_federated_message(to, "Ann", "origin", "hello", at, r#"{"from_key":"ann"}"#, "origin").unwrap();
    };
    copy(old, "always");
    copy(old + 1, "short");
    copy(old + 2, "short");
    assert!(db.delete_message("origin", old).unwrap() && db.delete_message("origin", old + 1).unwrap(), "a moderator removes one in each");
    db.expire_rooms_in(keep_time::YEAR, d.folders()).unwrap();
    let known = db.fed_stamps_known("origin", "always", 0, u64::MAX, 16).unwrap();
    assert_eq!(known, std::collections::HashSet::from([(old, "ann".to_string())]), "only the one removed from the room that keeps everything");
    // One from before traces named their room may be of that very room: it stays too.
    db.with_conn(|c| c.execute("UPDATE fed_removed SET channel = ''", [])).unwrap();
    db.expire_rooms_in(keep_time::YEAR, d.folders()).unwrap();
    assert_eq!(db.fed_stamps_known("origin", "always", 0, u64::MAX, 16).unwrap().len(), 1);
}

/// A SERVER FROM BEFORE KEEPS WHAT IT HAD: opened by this version, #announcements is kept forever
/// (its posts are the front page's releases, and the first clean-up runs at that very start), every
/// other room follows the server, and a trace written from then on says its room. Its owner's own
/// number of days carries over; a release from before that ran here in between changes nothing.
///
/// Seen red 2026-12-24 with the upgrade giving the room no time: "#announcements forever, the others as
/// the server" (left: [None, None, None]).
#[test]
fn a_server_from_before_keeps_its_announcements() {
    let path = humanity_core::test_temp::db("keep_from_before");
    {
        let db = Storage::open(&path).expect("open");
        crate::relay::default_channels::make_missing(&db, true);
        room(&db, "garden", None);
        say(&db, "bot", "an old release", now_millis() - 800 * DAY_MS, "announcements");
        say(&db, "ann", "two years old", now_millis() - 730 * DAY_MS, "garden");
        say(&db, "ann", "a year and a half old", now_millis() - 500 * DAY_MS, "garden");
        let s = db.get_server_settings().unwrap();
        db.set_server_settings(&s, "the owner").unwrap();
    }
    {
        let conn = rusqlite::Connection::open(&path).expect("raw open");
        conn.execute_batch(
            "ALTER TABLE server_settings ADD COLUMN message_retention_days INTEGER NOT NULL DEFAULT 365;
             UPDATE server_settings SET message_retention_days = 600;
             ALTER TABLE server_settings DROP COLUMN message_keep_minutes;
             ALTER TABLE channels DROP COLUMN keep_minutes;
             DROP TRIGGER fed_copy_removed;
             ALTER TABLE fed_removed DROP COLUMN channel;",
        )
        .unwrap();
    }
    let db = Storage::open(&path).expect("the first start after the change");
    let own: Vec<Option<i64>> = ["announcements", "global", "garden"].iter().map(|id| db.channel_keep_minutes(id)).collect();
    assert_eq!(own, [Some(0), None, None], "#announcements forever, the others as the server");
    let d = Dirs::new("keep_from_before");
    db.run_expiry_sweeps_in(d.folders());
    assert_eq!(left(&db), "an old release | a year and a half old", "the first clean-up goes by the owner's 600 days");
    db.store_federated_message("garden", "Ann", "origin", "hello", 5, r#"{"from_key":"ann"}"#, "origin").unwrap();
    assert!(db.delete_message("origin", 5).unwrap());
    let said: String = db.with_conn(|c| c.query_row("SELECT channel FROM fed_removed WHERE stamp = 5", [], |r| r.get(0))).unwrap();
    assert_eq!(said, "garden");
    drop(db);
    rusqlite::Connection::open(&path).unwrap().execute_batch("ALTER TABLE server_settings ADD COLUMN message_retention_days INTEGER NOT NULL DEFAULT 365;").unwrap();
    let db = Storage::open(&path).expect("back from the release before");
    assert_eq!(db.get_server_settings().unwrap().message_keep_minutes, 600 * keep_time::DAY, "the owner's time stands");
    assert!(db.with_conn(|c| c.prepare("SELECT message_retention_days FROM server_settings").is_err()), "and the old number is gone");
}

/// A CATEGORY SOMEBODY MADE BY CHAT COMMAND BECOMES ITS ROOMS' HEADING (docs/design/chat-channels.md
/// section 10), and the table and the column that no app ever showed are gone; every other room has no
/// heading, and the default channels an admin already had get none either.
///
/// Seen red 2026-12-24 with the names not carried over (left: ["", "", ""]) and with an admin's spaces
/// kept as typed (left: "  The   ship").
#[test]
fn a_category_becomes_its_rooms_heading() {
    let path = humanity_core::test_temp::db("heading_from_before");
    {
        let db = Storage::open(&path).expect("open");
        crate::relay::default_channels::make_missing(&db, true);
        room(&db, "garden", None);
    }
    rusqlite::Connection::open(&path)
        .expect("raw open")
        .execute_batch(
            "ALTER TABLE channels DROP COLUMN heading;
             CREATE TABLE channel_categories (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL UNIQUE, position INTEGER DEFAULT 0);
             INSERT INTO channel_categories (id, name) VALUES (7, 'Outdoors');
             ALTER TABLE channels ADD COLUMN category_id INTEGER;
             UPDATE channels SET category_id = 7 WHERE id = 'garden';
             UPDATE channels SET category_id = 99 WHERE id = 'feedback';",
        )
        .unwrap();
    let db = Storage::open(&path).expect("the first start after the change");
    let headings: Vec<String> = ["garden", "feedback", "global"].iter().map(|id| db.channel_heading(id)).collect();
    assert_eq!(headings, ["Outdoors", "", ""]);
    assert!(db.with_conn(|c| c.prepare("SELECT category_id FROM channels").is_err() && c.prepare("SELECT 1 FROM channel_categories").is_err()), "the old table and column are gone");
    assert!(db.set_channel_heading("garden", "  The   ship \n").unwrap());
    assert_eq!(db.channel_heading("garden"), "The ship", "one line, its spaces single");
}

/// #ANNOUNCEMENTS WITHOUT ITS ROW KEEPS ITS POSTS: an admin deleted the channel, which takes only the
/// row, and the front page goes on showing its releases by the room's name. A room that never came
/// with a time of its own goes by the server's as it did.
///
/// Seen red 2026-12-24 with a default room asked for its time only while it has a row: left: "".
#[test]
fn a_default_room_that_is_gone_keeps_its_time() {
    let db = Storage::open_temp("keep_row_gone");
    let d = Dirs::new("keep_row_gone");
    crate::relay::default_channels::make_missing(&db, true);
    room(&db, "garden", None);
    let old = now_millis() - 400 * DAY_MS;
    say(&db, "bot", "an old release", old, "announcements");
    say(&db, "ann", "an old word", old + 1, "garden");
    assert!(db.delete_channel("announcements").unwrap() && db.delete_channel("garden").unwrap());
    db.run_expiry_sweeps_in(d.folders());
    assert_eq!(left(&db), "an old release");
}

/// ONE YEAR, AND WHAT STAYS (BUG-469): on a new server's own settings, the pass deletes an
/// ordinary message older than a year; a pinned one and a post in #announcements of the same
/// age stay (the front page and the Devlog read every release from there), and so does an
/// ordinary one 300 days old.
///
/// Seen red 2026-12-24 with #announcements not left out of the sweep: "only the ordinary message
/// older than a year goes / left: \"pinned | this year\"".
#[test]
fn a_year_old_message_goes_and_a_pin_and_an_announcement_stay() {
    let db = Storage::open_temp("keep_year");
    crate::relay::default_channels::make_missing(&db, true);
    let d = Dirs::new("keep_year");
    let days_ago = |n: u64| now_millis() - n * DAY_MS;
    say(&db, "alice", "ordinary", days_ago(400), "global");
    let pinned_at = days_ago(401);
    say(&db, "bob", "pinned", pinned_at, "global");
    say(&db, "bot_deploy_bot", "v0.4.2: release notes", days_ago(402), "announcements");
    say(&db, "carol", "this year", days_ago(300), "global");
    db.pin_message("global", "bob", "bob", "pinned", pinned_at, "admin").unwrap();
    let taken = db.run_expiry_sweeps_in(d.folders());
    assert_eq!(left(&db), "v0.4.2: release notes | pinned | this year", "only the ordinary message older than a year goes");
    assert_eq!(taken.iter().map(|t| t.removed).sum::<usize>(), 1, "and the apps are told of it");
}

/// 0 KEEPS EVERYTHING; a server's 30 days take an old message and leave a pinned one.
///
/// Seen red 2026-12-24 with 0 swept like any other time: "0 keeps everything".
#[test]
fn a_window_takes_the_old_and_a_pin_stays() {
    let db = Storage::open_temp("keep_window");
    let d = Dirs::new("keep_window");
    let now = now_millis();
    let old = now - 40 * DAY_MS;
    say(&db, "alice", "ancient", old, "global");
    say(&db, "bob", "ancient-but-pinned", old + 1, "global");
    say(&db, "carol", "recent", now - DAY_MS, "global");
    db.pin_message("global", "bob", "bob", "ancient-but-pinned", old + 1, "admin").unwrap();
    assert!(db.expire_rooms_in(0, d.folders()).unwrap().is_empty(), "0 keeps everything");
    assert_eq!(db.message_count().unwrap(), 3);
    let taken = db.expire_rooms_in(30 * keep_time::DAY, d.folders()).unwrap();
    assert_eq!(taken.iter().map(|t| t.removed).sum::<usize>(), 1, "only the un-pinned 40-day-old message goes");
    assert_eq!(left(&db), "ancient-but-pinned | recent");
}

/// A MESSAGE WITH NO AUTHOR STOPS NO CLEAN-UP. A System message (an admin's /lockdown,
/// `broadcast_and_store`) is stored with no author (`from_key` NULL). The sweep and both clears read
/// each departing message's author and words for its files (BUG-256); reading NULL as text made every
/// one of them fail on that row, for ever, since the row that stopped the sweep could never be swept.
/// Both survive it now: the sweep removes a backdated System row, and a clear of the main channel goes
/// through one.
///
/// Seen red 2026-11-06 against `departing` as it was (both columns read as String, and every
/// departing message read): "the sweep removes it" failed (it returned Err on the System row).
#[test]
fn expiry_and_wipes_survive_a_message_with_no_author() {
    let db = Storage::open_temp("keep_no_author");
    let d = Dirs::new("keep_no_author");
    db.store_message(&RelayMessage::System { message: "Lockdown is on.".into() }).unwrap();
    let old = now_millis() as i64 - 40 * DAY_MS as i64;
    db.with_conn(|c| c.execute("UPDATE messages SET timestamp = ?1 WHERE msg_type = 'system'", params![old])).unwrap();
    let taken = db.expire_rooms_in(30 * keep_time::DAY, d.folders()).expect("the sweep removes it");
    assert_eq!(taken.iter().map(|t| t.removed).sum::<usize>(), 1, "the old System row is swept");
    db.store_message(&RelayMessage::System { message: "Lockdown is off.".into() }).unwrap();
    let cleared = db.wipe_channel_messages_in(MAIN_CHANNEL, d.folders()).expect("the clear goes through");
    assert_eq!(cleared, 1);
    db.store_message(&RelayMessage::System { message: "Again.".into() }).unwrap();
    assert_eq!(db.wipe_messages_in(d.folders()).expect("so does clearing everything"), 1);
}

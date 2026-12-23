//! Changing the name a person goes by (2026-12-21, GitHub #87): what moves, what stays, what is
//! refused. Each refusal must leave every row as it was.

use rusqlite::params;

use super::{NameChange, NAMED_BY_KEY};
use crate::relay::relay::{RelayMessage, ReplyRef};
use crate::relay::storage::erased_accounts::NameRegistered;
use crate::relay::storage::Storage;

fn joined(db: &Storage, key: &str, name: &str) {
    db.register_name(name, key).unwrap();
    db.join_server(key, name).unwrap();
}

fn listed(db: &Storage) -> Vec<String> {
    db.list_all_users_with_keys().unwrap().into_iter().map(|u| u.0).collect()
}

fn count(db: &Storage, sql: &str, name: &str) -> i64 {
    db.with_read_conn(|c| c.query_row(sql, params![name], |r| r.get(0))).unwrap()
}

/// A room line as the relay keeps it, and answering `to` (its writer's key and name, and its time).
fn post(db: &Storage, key: &str, name: &str, content: &str, at: u64, to: Option<(&str, &str, u64)>) {
    let reply_to = to.map(|(from, from_name, timestamp)| ReplyRef { from: from.into(), from_name: from_name.into(), content: "hello".into(), timestamp });
    let line = RelayMessage::Chat {
        from: key.into(),
        from_name: Some(name.into()),
        content: content.into(),
        timestamp: at,
        signature: None,
        channel: "general".into(),
        reply_to,
        thread_count: None,
        message_id: None,
    };
    match to {
        Some((from, _, stamp)) => db.store_message_in_channel_with_reply(&line, "general", from, stamp).unwrap(),
        None => db.store_message_in_channel(&line, "general").unwrap(),
    };
}

/// The room as it is read back: each line's name, words, and the name in what it answers.
fn room(db: &Storage) -> Vec<(String, String, Option<String>)> {
    db.load_channel_messages("general", 50)
        .unwrap()
        .into_iter()
        .map(|m| match m {
            RelayMessage::Chat { from_name, content, reply_to, .. } => (from_name.unwrap_or_default(), content, reply_to.map(|r| r.from_name)),
            other => panic!("not a room line: {other:?}"),
        })
        .collect()
}

/// Seen red 2026-12-21 with the `CURRENT_ONLY` clause taken out of the list ("one person, once"
/// failed: both names listed), and with the profile's update taken out ("the profile came along").
#[test]
fn a_change_moves_the_person_whole_and_keeps_the_old_name_theirs() {
    let db = Storage::open_temp("names_moves");
    joined(&db, "ada_key", "QA-Tester");
    joined(&db, "bob_key", "Bob");
    db.save_profile("QA-Tester", "I test things", "{}").unwrap();
    post(&db, "ada_key", "QA-Tester", "hello", 1, None);
    post(&db, "bob_key", "Bob", "QA-Tester said hello", 2, Some(("ada_key", "QA-Tester", 1)));
    db.save_user_status("QA-Tester", "away", "tea").unwrap();
    db.with_conn(|c| c.execute("INSERT INTO streams (streamer_key, title, started_at) VALUES ('bob_key', 't', 1)", [])).unwrap();
    db.store_stream_chat(1, "hi", "QA-Tester", "humanity").unwrap();
    db.store_stream_chat(1, "hi", "QA-Tester", "twitch").unwrap();

    let done = db.change_name("ada_key", "Grok-Bot", 10).unwrap();
    assert_eq!(done, NameChange::Changed { was: "QA-Tester".into(), keys: vec!["ada_key".into()] });
    assert_eq!(db.current_name_for_key("ada_key").unwrap().as_deref(), Some("Grok-Bot"));
    assert_eq!(listed(&db), ["Bob", "Grok-Bot"], "one person, once, under the name they go by");
    assert_eq!(count(&db, "SELECT COUNT(*) FROM profiles WHERE name = ?1 AND bio = 'I test things'", "Grok-Bot"), 1, "the profile came along");
    assert_eq!(db.load_user_status("Grok-Bot").unwrap(), Some(("away".into(), "tea".into())), "and the status");
    let line = |name: &str, words: &str, to: Option<&str>| (name.to_string(), words.to_string(), to.map(str::to_string));
    assert_eq!(room(&db), [line("Grok-Bot", "hello", None), line("Bob", "QA-Tester said hello", Some("Grok-Bot"))], "the room read back says the new name, quotes too; what others typed is theirs");
    assert_eq!(count(&db, "SELECT COUNT(*) FROM messages WHERE from_name = ?1", "Grok-Bot"), 1, "and so does the row");
    assert_eq!(count(&db, "SELECT COUNT(*) FROM stream_chat WHERE from_name = ?1", "Grok-Bot"), 1, "a stream's chat too, and not someone of that name on another site");

    // The old name is still theirs: nobody else can take it, and looking it up finds them.
    assert_eq!(db.change_name("bob_key", "qa-tester", 10).unwrap(), NameChange::Taken);
    assert_eq!(db.current_name_for_key("bob_key").unwrap().as_deref(), Some("Bob"), "a refusal changes nothing");
    assert_eq!(db.name_now("qa-tester").unwrap().as_deref(), Some("Grok-Bot"));
    assert_eq!(db.name_now("nobody").unwrap(), None);

    // And they can go back to it.
    assert!(matches!(db.change_name("ada_key", "QA-Tester", 10).unwrap(), NameChange::Changed { .. }));
    assert_eq!(listed(&db), ["Bob", "QA-Tester"]);
    assert_eq!(db.change_name("ada_key", "QA-Tester", 10).unwrap(), NameChange::Same);
    // The same letters in another case are the same name, rewritten.
    assert!(matches!(db.change_name("ada_key", "qa-tester", 10).unwrap(), NameChange::Changed { .. }));
    assert_eq!(listed(&db), ["Bob", "qa-tester"]);
    assert_eq!(count(&db, "SELECT COUNT(*) FROM profiles WHERE name = ?1 AND bio = 'I test things'", "qa-tester"), 1, "through all of it, one profile");
}

/// A device with a key of its own under the same name (a link code) is the same person: it changes with
/// them, keeps what they called it, and a code made just before the change still links to them.
#[test]
fn a_linked_device_changes_with_the_person() {
    let db = Storage::open_temp("names_devices");
    joined(&db, "desk_key", "Ada");
    let code = db.create_link_code("Ada", "desk_key").unwrap().unwrap();
    joined(&db, "phone_key", "My-Phone");
    assert_eq!(db.redeem_link_code(&code, "phone_key").unwrap().as_deref(), Some("Ada"));
    assert_eq!(db.current_name_for_key("phone_key").unwrap().as_deref(), Some("Ada"), "here before under a name of its own, it goes by this one now");
    db.label_key("Ada", "phone_key", "Phone").unwrap();
    let code = db.create_link_code("Ada", "desk_key").unwrap().unwrap();

    let NameChange::Changed { keys, .. } = db.change_name("phone_key", "Lovelace", 10).unwrap() else { panic!("not changed") };
    assert_eq!(keys, ["desk_key", "phone_key"]);
    assert_eq!(db.current_name_for_key("desk_key").unwrap().as_deref(), Some("Lovelace"));
    let labels: Vec<Option<String>> = db.keys_for_name_detailed("Lovelace").unwrap().into_iter().map(|d| d.1).collect();
    assert_eq!(labels.iter().flatten().collect::<Vec<_>>(), ["Phone"], "still one account of two devices, each called what it was");
    assert_eq!(db.redeem_link_code(&code, "tablet_key").unwrap().as_deref(), Some("Lovelace"));
}

/// A device taken off the account is off every name of it: left holding a former one, it could sign in
/// as the person and take their name.
#[test]
fn a_revoked_device_holds_none_of_the_persons_names() {
    let db = Storage::open_temp("names_revoked");
    joined(&db, "desk_key", "Ada");
    joined(&db, "phone_key", "Ada");
    db.change_name("desk_key", "Lovelace", 10).unwrap();
    db.revoke_device("desk_key", "Lovelace", "phone_").unwrap();
    assert_eq!(db.current_name_for_key("phone_key").unwrap(), None, "not under the former name either");
    assert_eq!(db.change_name("phone_key", "Ada", 10).unwrap(), NameChange::NoName);
    assert_eq!(db.change_name("desk_key", "Ada", 10).unwrap(), NameChange::Changed { was: "Lovelace".into(), keys: vec!["desk_key".into()] });
}

/// Going back to a name whose profile is the only one the person has keeps it.
#[test]
fn a_change_that_brings_no_profile_takes_none() {
    let db = Storage::open_temp("names_only_profile");
    joined(&db, "ada_key", "Ada");
    db.save_profile("Ada", "the only one", "{}").unwrap();
    db.save_user_status("Ada", "away", "tea").unwrap();
    // As names changed before there was asking for one: signed in under another, the profile left behind.
    db.register_name("Bea", "ada_key").unwrap();
    db.with_conn(|c| c.execute("UPDATE server_members SET name = 'Bea' WHERE public_key = 'ada_key'", [])).unwrap();
    assert!(matches!(db.change_name("ada_key", "Ada", 10).unwrap(), NameChange::Changed { .. }));
    assert_eq!(count(&db, "SELECT COUNT(*) FROM profiles WHERE name = ?1 AND bio = 'the only one'", "Ada"), 1);
    assert_eq!(db.load_user_status("Ada").unwrap(), Some(("away".into(), "tea".into())));
}

/// A sign-in names only a member who has no name: one that began before a change does not undo it.
#[test]
fn signing_in_never_changes_a_name_the_member_holds() {
    let db = Storage::open_temp("names_sign_in");
    joined(&db, "ada_key", "Ada");
    db.change_name("ada_key", "Lovelace", 10).unwrap();
    db.name_member_without_one("ada_key", "Ada").unwrap();
    assert_eq!(db.current_name_for_key("ada_key").unwrap().as_deref(), Some("Lovelace"));
    db.release_name("Ada").unwrap();
    db.release_name("Lovelace").unwrap();
    db.register_name("Third", "ada_key").unwrap();
    db.name_member_without_one("ada_key", "Third").unwrap();
    assert_eq!(listed(&db), ["Third"], "with its names released, the one it signs in with");
}

/// A name an admin took from them today, one name too many, and someone with no name here.
#[test]
fn a_refusal_changes_nothing() {
    let db = Storage::open_temp("names_refused");
    joined(&db, "ada_key", "Ada");
    assert_eq!(db.change_name("nobody_key", "New", 10).unwrap(), NameChange::NoName);
    assert!(matches!(db.change_name("ada_key", "Second", 2).unwrap(), NameChange::Changed { .. }));
    assert_eq!(db.change_name("ada_key", "Third", 2).unwrap(), NameChange::TooMany);
    assert!(matches!(db.change_name("ada_key", "Ada", 2).unwrap(), NameChange::Changed { .. }), "one they hold is never one too many");
    db.release_name("Second").unwrap();
    assert_eq!(db.change_name("ada_key", "Second", 10).unwrap(), NameChange::ReleasedFromYou);
    assert_eq!(db.current_name_for_key("ada_key").unwrap().as_deref(), Some("Ada"));
    assert_eq!(listed(&db), ["Ada"]);
}

/// Every table that keeps a name beside a key is in the list the change rewrites, so a table added
/// later is not forgotten: found by its columns, a `*_name` beside a `*_key` of the same person. (Room
/// messages are rewritten on their own; the first test reads them back.)
#[test]
fn every_name_kept_beside_a_key_is_rewritten() {
    let db = Storage::open_temp("names_tables");
    let found: Vec<(String, String)> = db
        .with_read_conn(|c| {
            let mut stmt = c.prepare(
                "SELECT m.name, n.name FROM sqlite_master m JOIN pragma_table_info(m.name) n JOIN pragma_table_info(m.name) k
                 WHERE m.type = 'table' AND n.name LIKE '%\\_name' ESCAPE '\\' AND k.name = substr(n.name, 1, length(n.name) - 5) || '_key'
                 ORDER BY 1, 2",
            )?;
            let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect();
            rows
        })
        .unwrap();
    assert!(!found.is_empty(), "the query finds the tables");
    for (table, column) in found.iter().filter(|(t, _)| t != "messages") {
        assert!(NAMED_BY_KEY.iter().any(|(t, _, n)| t == table && n == column), "{table}.{column} keeps a person's name and a change of name does not reach it");
    }
}

/// The database's own compare knows capitals only from A to Z (2026-12-22, docs/design/names.md): a
/// name in another alphabet is still one name in all its capitals, wherever someone types it.
#[test]
fn a_name_in_any_alphabet_is_one_name_in_any_capitals() {
    let db = Storage::open_temp("names_capitals");
    joined(&db, "ada_key", "Ада");
    joined(&db, "bob_key", "Bob");
    for (name, bio) in [("Ада", "I count"), ("Bob", "")] {
        db.save_profile_extended(name, bio, "{}", "", "", "", "", "", r#"{"directory":"listed"}"#, None, None).unwrap();
    }
    db.with_conn(|c| c.execute("INSERT INTO project_tasks (title, assignee, created_by, created_at, updated_at) VALUES ('t', 'АДА', 'bob_key', 1, 1)", [])).unwrap();

    assert_eq!(db.keys_for_name("АДА").unwrap(), ["ada_key"]);
    assert_eq!(db.check_name("ада", "bob_key").unwrap(), Some(false), "somebody else's");
    assert_eq!(db.register_name_unless_erased("ада", "new_key").unwrap(), NameRegistered::Taken);
    assert_eq!(db.change_name("bob_key", "аДа", 10).unwrap(), NameChange::Taken);
    for search in ["ада", "ДА", "bob"] {
        assert_eq!((db.get_members(10, 0, Some(search)).unwrap().len(), db.get_member_count(Some(search)).unwrap()), (1, 1), "the member list searched for {search:?}");
    }

    // Its owner writes it in other capitals, then leaves it and comes back to it in others again.
    assert_eq!(db.change_name("ada_key", "АДА", 10).unwrap(), NameChange::Changed { was: "Ада".into(), keys: vec!["ada_key".into()] });
    assert!(matches!(db.change_name("ada_key", "小明", 10).unwrap(), NameChange::Changed { .. }));
    assert_eq!(db.name_now("ада").unwrap().as_deref(), Some("小明"), "a former name finds them");
    assert!(matches!(db.change_name("ada_key", "ада", 10).unwrap(), NameChange::Changed { .. }));
    assert_eq!(listed(&db), ["Bob", "ада"]);
    assert_eq!(count(&db, "SELECT COUNT(*) FROM registered_names WHERE public_key = 'ada_key' AND name <> ?1", "ада"), 1, "one row for each name, not for each spelling");
    assert_eq!(count(&db, "SELECT COUNT(*) FROM profiles WHERE name = ?1 AND bio = 'I count'", "ада"), 1, "through all of it, one profile");
    assert_eq!(count(&db, "SELECT COUNT(*) FROM project_tasks WHERE assignee = ?1", "ада"), 1, "and the task is still theirs");

    // Taken from them by an admin, in whatever capitals the admin typed, and held from them in any.
    assert_eq!(db.release_name("АДА").unwrap(), 1);
    assert!(matches!(db.register_name_unless_erased("Ада", "ada_key").unwrap(), NameRegistered::ReleasedFromYou { .. }));
    assert_eq!(db.lift_release_holds("аДА").unwrap(), 1);
    assert_eq!(db.register_name_unless_erased("Ада", "ada_key").unwrap(), NameRegistered::Registered);
}

/// A name that could be taken for one somebody else holds is not to be had, a first name or a new
/// one, and the answer says which; a person's own names may look alike.
#[test]
fn a_name_that_looks_like_anothers_is_refused() {
    let db = Storage::open_temp("names_alike");
    joined(&db, "cope_key", "Cope");
    joined(&db, "bob_key", "Bob");
    db.register_name("Deploy Bot", "bot_deploy_bot").unwrap();
    // Cyrillic, small letters for capitals, a digit for a letter, an accent, a dash for a bot's space.
    for (asked, theirs) in [("Соре", "Cope"), ("соре", "Cope"), ("C0pe", "Cope"), ("Copé", "Cope"), ("Deploy-Bot", "Deploy Bot"), ("DepIoy-Bot", "Deploy Bot")] {
        assert_eq!(db.change_name("bob_key", asked, 10).unwrap(), NameChange::Alike(theirs.into()), "{asked}");
        assert_eq!(db.register_name_unless_erased(asked, "new_key").unwrap(), NameRegistered::Alike(theirs.into()), "{asked}");
        assert!(db.is_anothers_name(asked, "bob_key").unwrap(), "{asked}");
    }
    assert_eq!(listed(&db), ["Bob", "Cope", "Deploy Bot"], "nothing was written");
    assert!(matches!(db.change_name("cope_key", "Соре", 10).unwrap(), NameChange::Changed { .. }), "but their own may");
    for free in ["Copes", "Bo"] {
        assert!(!db.is_anothers_name(free, "bob_key").unwrap(), "{free}");
    }
}

/// Two people whose names were alike before there was a rule both keep them: each signs in, writes the
/// name in other capitals, leaves it and comes back to it. Somebody new gets neither.
#[test]
fn names_alike_before_the_rule_stay_with_both() {
    let db = Storage::open_temp("names_both_keep");
    joined(&db, "jose_key", "Jose");
    joined(&db, "accent_key", "José");
    assert_eq!(db.register_name_unless_erased("José", "accent_key").unwrap(), NameRegistered::Registered);
    for name in ["JOSÉ", "Pepe", "José"] {
        assert!(matches!(db.change_name("accent_key", name, 10).unwrap(), NameChange::Changed { .. }), "{name}");
    }
    assert!(!db.is_anothers_name("José", "accent_key").unwrap());
    assert_eq!(db.change_name("jose_key", "José", 10).unwrap(), NameChange::Taken);
    assert_eq!(db.register_name_unless_erased("Josè", "new_key").unwrap(), NameRegistered::Alike("Jose".into()), "the one held longest is named");
}

/// A database made before names had looks gets them at the server's next start, and a look made by
/// another version of the table is made again.
#[test]
fn an_older_database_learns_its_names_looks() {
    let db = Storage::open_temp("names_older");
    joined(&db, "cope_key", "Cope");
    let columns = |c: &rusqlite::Connection| c.prepare("SELECT look, look_small FROM registered_names LIMIT 0").is_ok();
    db.with_conn(|c| {
        c.execute_batch(
            "DROP INDEX idx_registered_names_look; DROP INDEX idx_registered_names_look_small;
             ALTER TABLE registered_names DROP COLUMN look; ALTER TABLE registered_names DROP COLUMN look_small;",
        )?;
        assert!(!columns(c), "as it was before 2026-12-22");
        super::refresh_looks(c)
    })
    .unwrap();
    assert!(db.is_anothers_name("Соре", "new_key").unwrap());
    db.with_conn(|c| {
        c.execute("UPDATE registered_names SET look = 'old', look_small = 'old'", [])?;
        super::refresh_looks(c)
    })
    .unwrap();
    assert!(db.is_anothers_name("Соре", "new_key").unwrap());
}

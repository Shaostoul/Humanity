//! The default channels' tests (2026-11-02, docs/design/chat-channels.md section 4): the file is
//! whole, a new server makes the set, and a live server gains #feedback at its next start while
//! every channel its admin already set up keeps what they set.

use humanity_protocol::chat_access::{PostLevel, ReadLevel, MAIN_CHANNEL};

use super::*;

/// What a channel is on this server: its levels, place, voice, federation, local-only flag and
/// description.
fn shape(db: &Storage, id: &str) -> (ReadLevel, PostLevel, i64, bool, bool, bool, String) {
    let (read, post, _) = db.channel_access(id).unwrap_or_else(|| panic!("#{id} is there"));
    let (position, voice, description): (i64, bool, String) = db
        .with_conn(|c| {
            c.query_row(
                "SELECT position, COALESCE(voice_enabled, 1), COALESCE(description, '') FROM channels WHERE id = ?1",
                [id],
                |r| Ok((r.get(0)?, r.get::<_, i64>(1)? != 0, r.get(2)?)),
            )
        })
        .unwrap();
    (read, post, position, voice, db.is_channel_federated(id).unwrap(), db.is_channel_local_only(id).unwrap(), description)
}

fn ids(db: &Storage) -> Vec<String> {
    db.list_channels().unwrap().into_iter().map(|c| c.0).collect()
}

/// THE FILE IS WHOLE: it parses (it is built into the relay, so this is the check that a broken
/// file never reaches a server), every id is its own, #global is in it and made at every start, one
/// channel is the local room, every description is a word key en.json has, every level is a word
/// the levels know, and only a channel anyone may read is federated (only those ever travel,
/// relay/chat_access.rs `travels`). #feedback reads at Anyone and posts at Members, federated, so
/// feedback from every linked server gathers in one place.
///
/// Seen red 2026-11-02 with #feedback's federated set to false in a copy of the file: "#feedback
/// gathers from every linked server".
#[test]
fn the_default_channels_file_is_whole() {
    let all = all();
    let mut seen = std::collections::HashSet::new();
    for ch in all {
        assert!(seen.insert(ch.id.as_str()), "#{} is listed once", ch.id);
        assert_ne!(ch.words(), ch.description, "#{}: its description {} is a word key en.json has", ch.id, ch.description);
        assert!(ReadLevel::parse(&ch.read_level).is_some() && PostLevel::parse(&ch.post_level).is_some(), "#{}: its levels are words the levels know", ch.id);
        assert!(!ch.federated || ch.read() == ReadLevel::Anyone, "#{}: only a channel anyone reads is federated", ch.id);
        assert!(!(ch.federated && ch.local_only), "#{}: a local-only room is never federated", ch.id);
        let (key, pinned) = (ch.pinned.as_deref().unwrap_or_default(), ch.pinned_words());
        assert!(!pinned.is_empty() && pinned != key, "#{}: the text at its top is a word key en.json has: {key}", ch.id);
        assert!(pinned.chars().count() <= humanity_protocol::chat_access::PINNED_TEXT_CEILING, "#{}: short enough to be kept whole", ch.id);
        assert!(ch.heading.as_deref().is_none_or(|key| english(key) != key && english(key).chars().count() <= humanity_protocol::chat_access::HEADING_CEILING), "#{}: its heading is a word key en.json has, and fits", ch.id);
    }
    // #showcase's text names a button and a page: by the names they have (home-showcase.md).
    let showcase = get("showcase").expect("#showcase is a default channel").pinned_words();
    for name in ["home_look.walk", "nav.your_home"] {
        assert!(showcase.contains(english(name)), "#showcase's text says {name} as the app does");
    }
    let main = get(MAIN_CHANNEL).expect("#global is a default channel");
    assert_eq!((main.made, main.local_only), (Made::Always, false), "#global is made at every start");
    assert_eq!(all.iter().filter(|c| c.local_only).count(), 1, "one local room");
    let feedback = get("feedback").expect("#feedback is a default channel");
    assert_eq!((feedback.read(), feedback.post()), (ReadLevel::Anyone, PostLevel::Members), "#feedback: anyone reads, people with a name post");
    assert!(feedback.federated, "#feedback gathers from every linked server");
}

/// A NEW SERVER MAKES THE SET: #announcements (Anyone / Moderators and admins, no voice), #local
/// (Members, local only), #global (Anyone / Members, federated) and #feedback (Anyone / Members,
/// federated, no voice), in the list's order, each with its description in words.
///
/// Seen red 2026-11-02 with `make_missing` making nothing: "all four, the first time" (left: [],
/// right: ["announcements", "local", "global", "feedback"]); with #feedback's federated set to false in
/// the file, its shape (left: (.., false, ..), right: (.., true, ..)).
#[test]
fn a_new_server_makes_the_set() {
    let db = Storage::open_temp("default_channels_new");
    let made = make_missing(&db, true);
    let set = ["announcements", "local", "global", "feedback", "help", "showcase", "ship", "ring-1", "ring-2", "town-1"];
    assert_eq!(made, set, "all of them but #ama, the first time");
    let words = |id: &str| get(id).unwrap().words();
    assert_eq!(shape(&db, "announcements"), (ReadLevel::Anyone, PostLevel::Mods, 2, false, true, false, words("announcements")));
    assert_eq!(shape(&db, "local"), (ReadLevel::Members, PostLevel::Members, 3, true, false, true, words("local")));
    assert_eq!(shape(&db, "global"), (ReadLevel::Anyone, PostLevel::Members, 10, true, true, false, words("global")));
    assert_eq!(shape(&db, "feedback"), (ReadLevel::Anyone, PostLevel::Members, 11, false, true, false, words("feedback")));
    assert_eq!(shape(&db, "help"), (ReadLevel::Anyone, PostLevel::Members, 13, false, true, false, words("help")));
    assert_eq!(shape(&db, "ring-2"), (ReadLevel::Anyone, PostLevel::Members, 32, true, false, false, words("ring-2")), "a ship's room is its own server's");
    assert_eq!(ids(&db), set, "in the list's order");
    let keeps: Vec<&str> = made.iter().map(String::as_str).filter(|id| db.channel_keep_minutes(id).is_some()).collect();
    assert_eq!((keeps, db.channel_keep_minutes("announcements")), (vec!["announcements"], Some(0)), "#announcements keeps its posts forever, the others as long as the server says");
    let under: Vec<&str> = set.into_iter().filter(|id| db.channel_heading(id) == "The ship").collect();
    assert_eq!(under, ["ship", "ring-1", "ring-2", "town-1"], "the ship's rooms stand together");
    assert!(make_missing(&db, true).is_empty(), "a second start makes nothing");
}

/// A LIVE SERVER GAINS #FEEDBACK AT ITS NEXT START, and every channel its admin already set up keeps
/// what they set (here a #global moved to the top with words of its own, an #announcements whose
/// voice was turned on). #feedback, once deleted by an admin, stays deleted; #global, deleted by
/// hand in the database, comes back; #local comes back while the guaranteed local room is on, and
/// not when it is off; a #local that became ordinary while it was off is the local room again.
///
/// Seen red 2026-11-02 with `make_missing` making nothing: "a live server gains #feedback" (left: [],
/// right: ["feedback"]); with `once` channels not recorded as made: "a deleted #feedback stays
/// deleted" (left: ["feedback"], right: []); without the re-flag of an existing #local: "#local is
/// local only again" (the old relay/mod.rs block flagged it; the first version of this one did not).
#[test]
fn a_live_server_gains_feedback_and_keeps_what_its_admin_set() {
    let db = Storage::open_temp("default_channels_live");
    db.create_channel("announcements", "announcements", Some("Project updates and news"), "system", PostLevel::Mods).unwrap();
    db.set_channel_access("announcements", ReadLevel::Anyone, PostLevel::Mods).unwrap();
    db.set_channel_position("announcements", 2).unwrap();
    db.create_channel("local", "local", Some("This server only."), "system", PostLevel::Members).unwrap();
    db.set_channel_local_only("local", true).unwrap();
    db.create_channel("global", "global", Some("Talk here"), "system", PostLevel::Members).unwrap();
    db.set_channel_access("global", ReadLevel::Anyone, PostLevel::Members).unwrap();
    db.set_channel_position("global", 1).unwrap();
    let before = (shape(&db, "announcements"), shape(&db, "local"), shape(&db, "global"));

    assert_eq!(make_missing(&db, true), ["feedback", "help", "showcase", "ship", "ring-1", "ring-2", "town-1"], "a live server gains #feedback, and what came after it");
    assert_eq!(shape(&db, "feedback").0, ReadLevel::Anyone);
    assert_eq!((shape(&db, "announcements"), shape(&db, "local"), shape(&db, "global")), before, "and keeps what its admin set");

    db.delete_channel("feedback").unwrap();
    assert_eq!(make_missing(&db, true), Vec::<String>::new(), "a deleted #feedback stays deleted");
    db.delete_channel("global").unwrap();
    assert_eq!(make_missing(&db, true), vec!["global"], "#global, which every server has, comes back");
    db.delete_channel("local").unwrap();
    assert_eq!(make_missing(&db, false), Vec::<String>::new(), "with the guaranteed local room off, no #local");
    assert_eq!(make_missing(&db, true), vec!["local"], "with it on, #local comes back");
    // With the guarantee off an existing #local is an ordinary channel; turned back on, it is the
    // local room again rather than a second one.
    db.set_channel_local_only("local", false).unwrap();
    assert!(make_missing(&db, true).is_empty(), "no second local room");
    assert!(db.is_channel_local_only("local").unwrap(), "#local is local only again");
}

/// #AMA IS MADE BY AN ADMIN, NEVER BY ITSELF, since its text says who answers there; made by hand it
/// comes with the file's settings and text, as any default channel made again by hand does, and keeps
/// a description its admin wrote. A #local made by hand is an ordinary channel: the guarantee makes the
/// local room.
///
/// Seen red 2026-12-24 with an asked-for room made at the start like the others ("not by itself") and
/// with a #local made by hand flagged as the local room.
#[test]
fn a_default_channel_made_by_hand_comes_with_its_settings() {
    let db = Storage::open_temp("default_channels_by_hand");
    make_missing(&db, false);
    assert!(!db.channel_exists("ama").unwrap(), "not by itself");
    let by_hand = |id: &str, description: Option<&str>| {
        db.create_channel(id, id, description, "an admin", PostLevel::Members).unwrap();
        settle_if_default(&db, id);
    };
    by_hand("ama", None);
    assert_eq!(shape(&db, "ama"), (ReadLevel::Anyone, PostLevel::Members, 12, false, true, false, get("ama").unwrap().words()));
    assert_eq!(db.channel_pinned_text("ama"), get("ama").unwrap().pinned_words());
    db.delete_channel("ship").unwrap();
    by_hand("ship", Some("Our ship"));
    assert_eq!(shape(&db, "ship"), (ReadLevel::Anyone, PostLevel::Members, 30, true, false, false, "Our ship".to_string()));
    by_hand("local", None);
    assert!(!db.is_channel_local_only("local").unwrap());
    by_hand("garden", None);
    assert_eq!((db.channel_pinned_text("garden"), db.channel_heading("garden")), (String::new(), String::new()));
}

/// EVERY DEFAULT CHANNEL HAS ITS TEXT PINNED AT THE TOP (chat-channels.md section 8), on a new server
/// and on a live one that had the channel before there were such texts; one of ours that a release
/// changed is changed there too; an admin's own words stay, and so does a text they took away.
/// The apps know a text that is still ours (`pinned_key`), to show it in the reader's language.
#[test]
fn the_pinned_texts_reach_every_server_and_an_admins_words_stay() {
    let db = Storage::open_temp("default_channels_pinned");
    db.create_channel("global", "global", Some("Talk here"), "system", PostLevel::Members).unwrap();
    db.create_channel("garden", "garden", None, "system", PostLevel::Members).unwrap();
    make_missing(&db, true);
    let words = |id: &str| get(id).unwrap().pinned_words();
    for id in all().iter().filter(|c| c.made != Made::Asked).map(|c| c.id.as_str()) {
        assert_eq!(db.channel_pinned_text(id), words(id), "#{id}");
        assert_eq!(pinned_key(id, &words(id)), get(id).unwrap().pinned.as_deref(), "#{id}'s text is known as ours");
    }
    assert_eq!(db.channel_pinned_text("garden"), "", "an admin's channel has the text its admin gives it");
    let listed = crate::relay::handlers::broadcast::build_channel_list(&db);
    assert_eq!(listed.iter().find(|c| c.id == "global").unwrap().pinned_text, words("global"), "the channel list carries it");

    db.set_channel_pinned_text("global", "  Our own words.  ").unwrap();
    db.set_channel_pinned_text("feedback", "").unwrap();
    make_missing(&db, true);
    assert_eq!(db.channel_pinned_text("global"), "Our own words.", "an admin's words stay, trimmed");
    assert_eq!(pinned_key("global", "Our own words."), None, "and are not ours to translate");
    assert_eq!(db.channel_pinned_text("feedback"), "", "a text an admin took away stays away");

    // A release with a new text for #local: the server that still has ours gets it.
    keep_pinned_text(&db, "local", "A better text.");
    assert_eq!(db.channel_pinned_text("local"), "A better text.");
    keep_pinned_text(&db, "global", "A better text.");
    assert_eq!(db.channel_pinned_text("global"), "Our own words.", "and one with its own words does not");

    // #local deleted: made again at the next start, with its text; and #announcements made again by
    // hand keeps its posts forever, as it came.
    assert!(db.delete_channel("local").unwrap() && db.delete_channel("announcements").unwrap());
    assert_eq!(make_missing(&db, true), ["local"]);
    assert_eq!(db.channel_pinned_text("local"), words("local"));
    db.create_channel("announcements", "announcements", None, "an admin", PostLevel::Mods).unwrap();
    assert_eq!((db.channel_keep_minutes("announcements"), db.channel_keep_minutes("global")), (Some(0), None));

    let long = "ä".repeat(humanity_protocol::chat_access::PINNED_TEXT_CEILING + 50);
    db.set_channel_pinned_text("garden", &long).unwrap();
    assert_eq!(db.channel_pinned_text("garden").chars().count(), humanity_protocol::chat_access::PINNED_TEXT_CEILING, "cut between letters, never inside one");
    assert!(!db.set_channel_pinned_text("nowhere", "x").unwrap(), "no such channel");
}

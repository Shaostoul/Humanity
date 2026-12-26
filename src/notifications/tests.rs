//! The notification rule held to the shared cases (`scripts/tests/fixtures/notify-cases.json`, the
//! website's twin runs the same file), and the pieces around it: the words a notice shows, what
//! each platform is handed, the mutes, and the data file.

use serde_json::Value;

use super::data::File;
use super::decide::{clean, decide, is_mention, words, Candidate, Moment, Synced};
use super::mutes::Mutes;
use super::settings::{LocalSettings, Show};
use super::toast::{linux_args, mac_args, tag_for, toast_xml, Toast};

fn fixture() -> Value {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/notify-cases.json");
    serde_json::from_str(&std::fs::read_to_string(&path).expect("the shared cases")).expect("they parse")
}

fn shipped() -> File {
    File::parse(humanity_core::embedded_data::get_embedded("notifications/notifications.json").expect("built into the exe")).expect("it parses")
}

/// `over`'s keys replace `base`'s (a shallow merge of one part).
fn merge(base: &Value, over: Option<&Value>) -> Value {
    let mut out = base.clone();
    if let (Some(o), Some(map)) = (over.and_then(Value::as_object), out.as_object_mut()) {
        for (k, v) in o {
            map.insert(k.clone(), v.clone());
        }
    }
    out
}

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

fn b(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(false)
}

fn opt_i(v: &Value, k: &str) -> Option<i64> {
    v.get(k).and_then(Value::as_i64)
}

fn mutes_of(v: &Value) -> Mutes {
    let map = |k: &str| {
        v.get(k)
            .and_then(Value::as_object)
            .map(|o| o.iter().map(|(k, u)| (k.clone(), u.as_i64().unwrap_or(0))).collect())
            .unwrap_or_default()
    };
    Mutes { everything: opt_i(v, "everything"), servers: map("servers"), rooms: map("rooms"), people: map("people") }
}

fn strings_of(v: &Value) -> std::collections::BTreeMap<String, String> {
    v.as_object().map(|o| o.iter().map(|(k, x)| (k.clone(), x.as_str().unwrap_or("").to_string())).collect()).unwrap_or_default()
}

fn levels_of(v: &Value) -> std::collections::BTreeMap<String, super::Level> {
    v.as_object()
        .map(|o| o.iter().map(|(k, l)| (k.clone(), super::Level::from_id(l.as_str().unwrap_or("")))).collect())
        .unwrap_or_default()
}

/// EVERY SHARED CASE, as the website answers it too. Seen red 2026-10-30 with the mute checks
/// moved after quiet hours: "a muted server during quiet hours reports the mute" answered
/// quiet_hours, not server_muted (the website's twin went red on the same case). Rung 2
/// (2026-10-31) seen red here with the conversation mute skipped: "a DM in a muted conversation"
/// answered notify. The website's twin was seen red on these cases with each other new check
/// broken in turn: the room level skipped, the exceptions ignored, the friends exception granted
/// to anyone, and the list given only with the sound. Rung 3 (2026-11-01): the website's rung-2
/// twin answered 8 of the 26 new cases wrongly ("a task on a muted server", "a call from someone
/// always allowed rings through quiet hours", "a call 2 seconds after a DM", "a game event off by
/// default", "a kind whose sound is none", ...); here, seen red with the always-allow check left
/// out of `decide` ("a call from someone always allowed rings through quiet hours" answered
/// quiet_hours). Per-person controls (2026-11-03): seen red here and on the website with the
/// sender's level left out of `decide` ("a DM from someone set to nothing makes no notice"
/// answered notify). Organisations rung 3f (2026-12-14): seen red with `not_loaded` checked for
/// scope `device` too ("an event reminder before the synced switches arrive rings: ... why",
/// left "not_loaded", right "notify").
#[test]
fn every_shared_case_gets_the_same_answer() {
    let fx = fixture();
    let file = shipped();
    let base = &fx["base"];
    let cases = fx["cases"].as_array().expect("cases");
    assert!(cases.len() >= 70, "the shared cases shrank to {}", cases.len());
    for case in cases {
        let name = s(case, "name");
        let mut cand = base["candidate"].clone();
        if b(case, "mention") {
            cand = merge(&cand, Some(&fx["mention_room"]));
        }
        let cand = merge(&cand, case.get("candidate"));
        let synced = merge(&base["synced"], case.get("synced"));
        let local = merge(&base["local"], case.get("local"));
        let moment = merge(&base["moment"], case.get("moment"));
        let candidate = Candidate {
            kind: s(&cand, "kind"),
            from_me: b(&cand, "from_me"),
            server: s(&cand, "server"),
            room: cand.get("room").and_then(Value::as_str).map(str::to_string),
            conversation: s(&cand, "conversation"),
            sender: s(&cand, "sender"),
            room_name: s(&cand, "room_name"),
            text: s(&cand, "text"),
            from_friend: b(&cand, "from_friend"),
            commons: false,
            from_allowed: b(&cand, "from_allowed"),
            // Per-person controls: null when nothing was chosen; a word the rule does not know is
            // no choice, as on the website.
            from_level: match cand.get("from_level").and_then(Value::as_str) {
                Some("all") => Some(super::Level::All),
                Some("mentions") => Some(super::Level::Mentions),
                Some("nothing") => Some(super::Level::Nothing),
                _ => None,
            },
            event: s(&cand, "event"),
            count: cand.get("count").and_then(Value::as_u64).unwrap_or(0) as u32,
            variant: s(&cand, "variant"),
        };
        let qs = synced.get("quiet_start").and_then(Value::as_str).map(str::to_string);
        let qe = synced.get("quiet_end").and_then(Value::as_str).map(str::to_string);
        let sy = Synced {
            dm: b(&synced, "dm"),
            mentions: b(&synced, "mentions"),
            tasks: b(&synced, "tasks"),
            quiet_start: qs.as_deref(),
            quiet_end: qe.as_deref(),
            quiet_friends: b(&synced, "quiet_friends"),
            quiet_mentions: b(&synced, "quiet_mentions"),
            loaded: b(&synced, "loaded"),
        };
        let lo = LocalSettings {
            desktop: b(&local, "desktop"),
            show: Show::from_id(&s(&local, "show")),
            sound: b(&local, "sound"),
            mutes: mutes_of(&local["mutes"]),
            room_levels: levels_of(&local["levels"]),
            sounds: strings_of(&local["sounds"]),
            events: local["events"].as_object().map(|o| o.iter().map(|(k, v)| (k.clone(), v.as_bool().unwrap_or(false))).collect()).unwrap_or_default(),
            ..Default::default()
        };
        let at = Moment {
            now: opt_i(&moment, "now").unwrap(),
            minute: opt_i(&moment, "minute").unwrap() as u16,
            focused: b(&moment, "focused"),
            on_screen: b(&moment, "on_screen"),
            last_notice: opt_i(&moment, "last_notice"),
        };
        let got = decide(&file, &candidate, &sy, &lo, &at);
        let want = &case["expect"];
        assert_eq!(got.why.code(), s(want, "why"), "{name}: why");
        assert_eq!(got.toast, b(want, "toast"), "{name}: the notice");
        assert_eq!(got.sound, b(want, "sound"), "{name}: the sound");
        assert_eq!(got.list, b(want, "list"), "{name}: the in-app list");
    }
}

/// THE IN-APP LIST: a burst while the panel stays shut is one entry, opening the panel sees
/// everything, the oldest go past 100, and what was said is kept only when the person's setting
/// shows it. Seen red 2026-10-31 with the fold removed: "a burst is one entry" got two entries.
#[test]
fn the_in_app_list_folds_bursts_counts_unseen_and_keeps_text_only_by_choice() {
    use super::list::{List, KEPT};
    let mut l = List::default();
    let ben = dm("meet me at noon");
    l.add(&ben, Show::Name, 100);
    l.add(&Candidate { sender: "Ben".into(), ..ben.clone() }, Show::Name, 160);
    assert_eq!((l.len(), l.unseen()), (1, 1), "a burst is one entry");
    assert_eq!(l.entries().next().unwrap().at, 160, "with the latest time");
    assert!(l.entries().next().unwrap().text.is_none(), "who and when, never what, by default");
    let cy = Candidate { conversation: "dm:k2".into(), sender: "Cy".into(), ..dm("hi") };
    l.add(&cy, Show::NameAndText, 170);
    assert_eq!(l.entries().next().unwrap().text.as_deref(), Some("hi"), "kept: the person shows the message");
    assert_eq!(l.unseen(), 2);
    l.mark_seen();
    assert_eq!(l.unseen(), 0);
    l.add(&ben, Show::Name, 200);
    assert_eq!((l.len(), l.unseen()), (3, 1), "a seen entry is not folded into: a new one for the new message");
    for i in 0..KEPT + 5 {
        l.add(&Candidate { conversation: format!("dm:x{i}"), ..ben.clone() }, Show::Name, 300 + i as i64);
    }
    assert_eq!(l.len(), KEPT);
    assert_eq!(l.unseen(), KEPT, "the count follows what was dropped");
    l.clear();
    assert!(l.is_empty() && l.unseen() == 0);
}

/// THE TWO GROUPS THE BELL COUNTS APART (2026-12-25): the file has two, every kind says which it is in, the
/// game's notices alone are the game's; the list counts each, together with what it dropped, folded and saw.
/// Seen red 2026-12-25 with a dropped notice taken off the newest one's group.
#[test]
fn people_and_the_game_are_counted_apart() {
    use super::list::{List, KEPT};
    let file = shipped();
    let ids: Vec<&str> = file.groups.iter().map(|g| g.id.as_str()).collect();
    assert_eq!(ids, ["people", "game"], "above the bell, then below it");
    for k in &file.kinds {
        assert!(ids.contains(&k.group.as_str()), "{}: its group {:?} is one of the file's", k.id, k.group);
        assert_eq!(k.group == "game", k.scope == super::data::Scope::Game, "{}: only the game's own are the game's", k.id);
        assert_eq!(ids[file.group_of(&k.id)], k.group);
    }
    assert_eq!(file.group_of("a kind of a later version"), 0, "counted, not lost");
    let game = |i: usize| Candidate { kind: "game_event".into(), conversation: format!("game:{i}"), ..Default::default() };
    let mut l = List::default();
    l.add(&dm("hi"), Show::Name, 100);
    l.add(&game(0), Show::Name, 101);
    l.add(&game(0), Show::Name, 102);
    l.add(&game(1), Show::Name, 103);
    assert_eq!((l.unseen_by_group(), l.unseen()), ([1, 2], 3), "one from people, two of the game's (a burst is one)");
    for i in 2..KEPT + 1 {
        l.add(&game(i), Show::Name, 200 + i as i64);
    }
    assert_eq!((l.unseen_by_group(), l.len()), ([0, KEPT], KEPT), "the message was the oldest and went: its count with it");
    l.mark_seen();
    assert_eq!(l.unseen_by_group(), [0, 0]);
}

/// A conversation's mute is that person's, on every server, and leaves rooms alone; a room's level
/// is kept only when it is not the default. Seen red 2026-10-31 with `prune` leaving ended
/// conversation mutes ("ended").
#[test]
fn conversation_mutes_and_room_levels() {
    let mut m = Mutes::default();
    m.mute_person("dm:k1", 100, 3600);
    assert_eq!(m.person_muted("dm:k1", 200), Some(3700));
    assert!(m.person_muted("dm:k2", 200).is_none());
    assert!(!m.is_empty_at(200));
    assert!(m.prune(5000), "ended");
    assert!(m.people.is_empty());
    let mut s = LocalSettings::default();
    assert_eq!(s.room_level("https://a.example", "global"), super::Level::Mentions, "every room starts at mentions");
    s.set_room_level("https://a.example", "global", super::Level::All);
    assert_eq!(s.room_level("https://a.example", "global"), super::Level::All);
    assert_eq!(s.room_level("https://b.example", "global"), super::Level::Mentions, "the same room on another server");
    s.set_room_level("https://a.example", "global", super::Level::Mentions);
    assert!(s.room_levels.is_empty(), "the default is no entry");
    let back: LocalSettings = serde_json::from_str(r#"{"room_levels":{"s|r":"nothing"},"mutes":{"people":{"dm:k":0}}}"#).unwrap();
    assert_eq!(back.room_level("s", "r"), super::Level::Nothing);
    assert_eq!(back.mutes.person_muted("dm:k", 1), Some(0));
}

/// Seen red 2026-10-30 with the boundary check removed: "@Benjamin hi" mentioned Ben.
#[test]
fn mentions_as_the_website_reads_them() {
    let fx = fixture();
    for m in fx["mentions"].as_array().expect("mentions") {
        let others: Vec<String> = m["others"].as_array().into_iter().flatten().filter_map(Value::as_str).map(humanity_protocol::names::folded).collect();
        assert_eq!(is_mention(&s(m, "text"), &s(m, "name"), |n| others.iter().any(|o| o == n)), b(m, "mentioned"), "{:?} for {:?}", s(m, "text"), s(m, "name"));
    }
}

/// Seen red 2026-10-30 with the digits-only check removed: "+5" read as 05:00.
#[test]
fn quiet_hours_clocks_and_windows_as_the_website_reads_them() {
    let fx = fixture();
    for c in fx["clocks"].as_array().expect("clocks") {
        let want = c.get("minutes").and_then(Value::as_u64).map(|m| m as u16);
        assert_eq!(super::quiet::parse_clock(&s(c, "text")), want, "{:?}", s(c, "text"));
    }
    for q in fx["quiet"].as_array().expect("quiet") {
        let (st, en, mi) = (q["start"].as_u64().unwrap() as u16, q["end"].as_u64().unwrap() as u16, q["minute"].as_u64().unwrap() as u16);
        assert_eq!(super::quiet::in_quiet(st, en, mi), b(q, "quiet"), "{st}..{en} at {mi}");
    }
    assert_eq!(super::quiet::format_clock(1320), "22:00");
    assert_eq!(super::quiet::format_clock(425), "07:05");
}

fn dm(text: &str) -> Candidate {
    Candidate {
        kind: "dm".into(),
        server: "https://a.example".into(),
        conversation: "dm:k1".into(),
        sender: "Ben".into(),
        text: text.into(),
        ..Default::default()
    }
}

/// THE PRIVACY DEFAULT: a notice says who, never what, unless the person chose it. Seen red
/// 2026-10-30 with `Show::Name` given the text as its body: the default notice carried "meet me at
/// noon".
#[test]
fn a_notice_shows_the_message_only_when_the_person_chose_it() {
    let file = shipped();
    assert_eq!(LocalSettings::default().show, Show::Name, "the default shows who, not what");
    let c = dm("meet me at noon");
    let (title, body) = words(&file, &c, Show::default());
    assert_eq!(title, "Message from Ben");
    assert!(!body.contains("noon"), "the default body: {body}");
    let (title, body) = words(&file, &c, Show::Nothing);
    assert!(!title.contains("Ben") && !body.contains("Ben") && !body.contains("noon"), "nothing: {title} / {body}");
    let (_, body) = words(&file, &c, Show::NameAndText);
    assert_eq!(body, "meet me at noon");
    let mut m = dm("hey @me");
    m.kind = "mention".into();
    m.room_name = "global".into();
    assert_eq!(words(&file, &m, Show::Name).0, "Ben mentioned you in #global");
}

/// A notice is two short lines: control characters and new lines go, runs of spaces close up, and
/// the cut never splits a character. Seen red 2026-10-30 with runs left open: "a  b   c".
#[test]
fn notice_text_is_cleaned_and_cut_between_characters() {
    assert_eq!(clean("  a\n\tb\u{7}  c ", 80), "a b c");
    let long = "\u{e9}".repeat(300);
    let cut = clean(&long, 10);
    assert_eq!(cut.chars().count(), 10);
    assert!(cut.ends_with('\u{2026}'));
    assert_eq!(clean("", 10), "");
}

/// A name cannot add a button, a link or a second line to a Windows notice: every value is
/// escaped. Seen red 2026-10-30 with the title left unescaped: a name holding `</text><actions>`
/// reached the XML as markup.
#[test]
fn a_toast_cannot_be_made_into_something_else() {
    let t = Toast {
        title: "Eve</text><actions><action content=\"x\" arguments=\"https://evil\"/></actions><text>".into(),
        body: "a & b < c 'd' \"e\"".into(),
        tag: tag_for("dm:k1"),
        group: "dm".into(),
        launch: String::new(),
        expire_ms: super::toast::EXPIRE_MS,
        lock_screen_line: false,
        place: None,
    };
    let xml = toast_xml(&t);
    assert!(!xml.contains("<actions>"), "{xml}");
    assert!(xml.contains("Eve&lt;/text&gt;&lt;actions&gt;"), "{xml}");
    assert!(xml.contains("a &amp; b &lt; c &apos;d&apos; &quot;e&quot;"), "{xml}");
    assert!(xml.contains("<audio silent=\"true\"/>"), "the app plays its own sound: {xml}");
    let empty = Toast { body: String::new(), ..t.clone() };
    assert_eq!(toast_xml(&empty).matches("<text>").count(), 1, "no empty second line");

    let args = linux_args(&Toast { title: "-v".into(), body: "<b>hi</b>".into(), ..t.clone() });
    let dashdash = args.iter().position(|a| a == "--").expect("options end");
    assert_eq!(args[dashdash + 1], "-v", "a title starting with - is a title");
    assert_eq!(args[dashdash + 2], "&lt;b&gt;hi&lt;/b&gt;", "the body's markup is escaped");

    let mac = mac_args(&Toast { title: "-e".into(), body: "do shell script \"x\"".into(), ..t });
    let script: Vec<&str> = mac[..6].iter().map(String::as_str).collect();
    assert_eq!(
        script,
        ["-e", "on run argv", "-e", "display notification (item 2 of argv) with title (item 1 of argv)", "-e", "end run"],
        "the script is fixed: the words are never pasted into it"
    );
    assert_eq!(mac[mac.len() - 2], "\u{2060}-e", "a word starting with - is never an option");
    assert_eq!(mac[mac.len() - 1], "do shell script \"x\"", "the body is an argument, as it is");
}

/// The tag replaces a conversation's earlier notice: stable, short, and naming nothing. Seen red
/// 2026-10-30 with the conversation itself as its tag.
#[test]
fn a_notice_tag_is_stable_short_and_names_nothing() {
    let a = tag_for("dm:ab12cd34");
    assert_eq!(a, tag_for("dm:ab12cd34"));
    assert_ne!(a, tag_for("dm:ab12cd35"));
    assert_eq!(a.len(), 16);
    assert!(!a.contains("ab12"));
}

/// Mutes end by themselves, and the saved list drops what ended. Seen red 2026-10-30 with a mute
/// still on at its last second (`>=`).
#[test]
fn mutes_end_and_are_pruned() {
    let mut m = Mutes::default();
    m.mute_server("s", 100, 3600);
    m.mute_room("s", "global", 100, 0);
    m.mute_everything(100, 60);
    assert_eq!(m.server_muted("s", 200), Some(3700));
    assert_eq!(m.room_muted("s", "global", 1_000_000), Some(0), "until unmuted");
    assert!(m.room_muted("t", "global", 200).is_none(), "the same room on another server");
    assert_eq!(m.everything_muted(159), Some(160));
    assert!(m.everything_muted(160).is_none(), "ended on the second");
    assert!(m.prune(5000));
    assert!(m.servers.is_empty() && m.everything.is_none());
    assert_eq!(m.rooms.len(), 1, "until-unmuted stays");
    assert!(!m.prune(5000), "nothing more to drop");
    m.unmute_room("s", "global");
    assert!(m.is_empty_at(5000));
}

/// The data file built into the exe parses, and every word it names is in English, so no notice and
/// no Settings row ever shows a key. Seen red 2026-10-30 with one kind's `title_hidden` misspelt,
/// and 2026-10-31 with `reply` marked unbuilt.
#[test]
fn the_data_file_parses_and_every_word_it_names_is_in_english() {
    let file = shipped();
    assert!(file.kinds.iter().filter(|k| k.built).count() >= 5, "rung 2: DMs, mentions, replies, contact requests, every line");
    for id in ["dm", "mention", "reply", "contact_request", "room_line", "event_reminder"] {
        assert!(file.kind(id).is_some_and(|k| k.built), "{id} is built");
    }
    // Organisations rung 3f: a Calendar reminder is the device's own notice (scope device). Seen red
    // 2026-12-14 with Scope::Device left out of data.rs: every test reading the shipped file panicked
    // "it parses: unknown variant `device`, expected one of `person`, `room`, `server`, `game`".
    assert!(file.kind("event_reminder").is_some_and(|k| k.scope == super::data::Scope::Device), "a reminder is the device's own");
    // A room set to nothing never notifies: every room kind needs at least mentions.
    for k in file.kinds.iter().filter(|k| k.scope == super::data::Scope::Room) {
        assert!(k.level.unwrap_or_default() > super::Level::Nothing, "{} would notify in a room set to nothing", k.id);
    }
    let level_ids: Vec<super::Level> = file.levels.iter().map(|l| l.id).collect();
    assert_eq!(level_ids, [super::Level::All, super::Level::Mentions, super::Level::Nothing], "the right-click's choices");
    // Per-person controls: someone set to Nothing makes no notice of any kind, and the card offers
    // the three levels in order.
    for k in &file.kinds {
        assert!(k.person_level.unwrap_or(super::Level::All) > super::Level::Nothing, "{} would notify from someone set to nothing", k.id);
    }
    let person_ids: Vec<super::Level> = file.person_levels.iter().map(|l| l.id).collect();
    assert_eq!(person_ids, [super::Level::All, super::Level::Mentions, super::Level::Nothing], "the card's choices");
    let mut keys: Vec<&str> = Vec::new();
    for l in &file.person_levels {
        keys.extend([l.label.as_str(), l.hint.as_str()]);
    }
    for k in &file.kinds {
        keys.extend([k.label.as_str(), k.hint.as_str(), k.title.as_str(), k.title_hidden.as_str(), k.body_hidden.as_str()]);
    }
    for l in &file.levels {
        keys.extend([l.label.as_str(), l.hint.as_str()]);
    }
    for m in &file.mute_for {
        keys.extend([m.label.as_str(), m.hint.as_str()]);
    }
    for snd in &file.sounds {
        keys.push(snd.label.as_str());
    }
    for key in keys {
        assert!(humanity_core::i18n::has(key), "data/notifications/notifications.json names {key}, which en.json lacks");
    }
    assert!(file.mute_for.iter().any(|m| m.seconds == 0), "until I unmute");
    // Rung 3: every kind's default sound is one the file lists, and every game event's words exist.
    for k in &file.kinds {
        assert!(file.sounds.iter().any(|s| s.id == k.sound), "{}'s sound {} is listed", k.id, k.sound);
        for v in k.variants.values() {
            assert!(humanity_core::i18n::has(v), "{}'s variant title {v} is in en.json", k.id);
        }
    }
    assert!(!file.game_events.is_empty(), "the starting set of game events");
    for e in &file.game_events {
        for key in [e.label.as_str(), e.hint.as_str(), e.title.as_str()] {
            assert!(humanity_core::i18n::has(key), "{key} is in en.json");
        }
        for form in ["one", "other"] {
            assert!(humanity_core::i18n::has(&format!("{}.{form}", e.body)), "{}.{form} is in en.json", e.body);
        }
        assert!(e.every_secs > 0, "{} folds over an interval", e.id);
        assert!(e.opens.is_empty() || crate::gui::dispatch::page_from_id(&e.opens).is_some(), "{} opens a page that exists", e.id);
    }
    let disk = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/notifications/notifications.json")).unwrap();
    assert_eq!(disk, humanity_core::embedded_data::get_embedded("notifications/notifications.json").unwrap(), "the exe's copy is the data folder's");
}

/// This device's choices survive a restart, and a config.json from before them loads with the safe
/// defaults (nobody uses the app yet, so no other old shape is read). Seen red 2026-10-30 with an
/// unknown choice read as "who and the message".
#[test]
fn local_settings_survive_config_json() {
    let old: LocalSettings = serde_json::from_str("{}").unwrap();
    assert_eq!(old, LocalSettings::default());
    let mut s = LocalSettings { show: Show::NameAndText, desktop: false, ..Default::default() };
    s.mutes.mute_server("https://a.example", 10, 0);
    // Rung 3: a kind's sound, a game event's switch and the always-allow list, kept the same way.
    let file = shipped();
    s.set_sound(&file, "dm", super::settings::NO_SOUND);
    s.set_sound(&file, "call", "sfx.success");
    s.set_event(&file, "hungry", true);
    s.quiet_allow.entry("me".into()).or_default().apply("ann", true, 100);
    let back: LocalSettings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back, s);
    assert_eq!(back.sound_of(&file, "dm"), None, "none is no sound");
    assert_eq!(back.sound_of(&file, "call"), Some("sfx.success"));
    assert_eq!(back.sound_of(&file, "mention"), Some("sfx.chat_message"), "the kind's own by default");
    assert!(back.event_on(&file, "hungry") && back.event_on(&file, "crop_ripe") && !back.event_on(&file, "thirsty"));
    assert!(back.always_allows("me", "ANN") && !back.always_allows("someone else", "ann"), "a list is its identity's");
    s.set_sound(&file, "call", "sfx.notification");
    s.set_event(&file, "hungry", false);
    assert!(!s.sounds.contains_key("call") && s.events.is_empty(), "a default is kept as no entry");
    assert_eq!(Show::from_id("whatever"), Show::Name, "an unknown choice is the safe default");
    // The tray icon on (rung 2, part 2), and HumanityOS ending with the game unless the person keeps it
    // running in the background (base service piece 1e).
    assert!(old.tray && !old.background, "a config.json from before them: the icon shows, HumanityOS ends with the game");
}

// ── Rung 2, part 2 (2026-10-31): the tray, a click on a notice, the banner and the flash ────────
//
// Red first, 2026-10-31, each by breaking the code and watching the named assertion fail:
// the tray's menu offering the lengths while muted ("while muted: until when, then Unmute");
// `action` taking the muted line for Unmute ("the muted line does nothing"); the picture without
// its dot ("the dot is the unread colour"); `resolve` ignoring the run ("another run's token");
// `cues` flashing while hidden ("no flash while hidden"); the launch attribute left unescaped
// ("a token cannot add an attribute"); `linux_args_with_click` putting the action after `--`
// ("the action is an option").

use super::clicks::{cues, opacity_after, Click, Cues, Targets, Window};
use super::tray::{action, cut_units, picture, Action, Look, MarkColours, MenuLine, ICON_PX};

fn item_ids(lines: &[MenuLine]) -> Vec<(String, bool)> {
    lines
        .iter()
        .filter_map(|l| match l {
            MenuLine::Item { id, enabled, .. } => Some((id.clone(), *enabled)),
            _ => None,
        })
        .collect()
}

fn submenu(lines: &[MenuLine]) -> Vec<MenuLine> {
    lines.iter().find_map(|l| if let MenuLine::Submenu { lines, .. } = l { Some(lines.clone()) } else { None }).expect("Mute everything")
}

/// The tray's menu (the base service's since base service rung 1 piece 1e): Play Project Universe
/// (Show Project Universe while it runs), Open Chat, Lock or Unlock as the identity is, Mute
/// everything with the data file's lengths (Mute server's own), Quit; while muted, the muted line
/// that cannot be clicked and Unmute instead of the lengths. Every id comes back as what it asks
/// for, and the muted line asks for nothing.
#[test]
fn the_tray_menu_mutes_everything_and_says_until_when() {
    let file = shipped();
    let open = Look::default().menu(&file);
    let ids = |v: &[(String, bool)]| v.iter().map(|(id, _)| id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&item_ids(&open)), ["play", "open:chat", "lock", "quit"], "unlocked, no game");
    assert!(item_ids(&open).iter().all(|(_, on)| *on), "every line can be clicked");
    let locked = Look { locked: true, ..Look::default() }.menu(&file);
    assert_eq!(ids(&item_ids(&locked)), ["play", "open:chat", "unlock", "quit"], "locked: Unlock in place of Lock");
    let words = |look: Look| match &look.menu(&file)[0] {
        MenuLine::Item { text, .. } => text.clone(),
        other => panic!("the first line is Play: {other:?}"),
    };
    assert_eq!(words(Look::default()), humanity_core::i18n::t("base.tray_play"));
    assert_eq!(words(Look { playing: true, ..Look::default() }), humanity_core::i18n::t("base.tray_show_game"), "while the game runs it is brought forward");
    let lengths: Vec<String> = file.mute_for.iter().map(|m| format!("mute:{}", m.id)).collect();
    let sub = item_ids(&submenu(&open));
    assert_eq!(sub.iter().map(|(id, _)| id.clone()).collect::<Vec<_>>(), lengths, "the lengths Mute server offers");
    let muted = item_ids(&submenu(&Look { muted: Some(0), ..Look::default() }.menu(&file)));
    assert_eq!(muted, vec![("muted".to_string(), false), ("unmute".to_string(), true)], "while muted: until when, then Unmute");
    assert_eq!(action("play", &file), Some(Action::Play));
    assert_eq!(action("open:chat", &file), Some(Action::OpenChat));
    assert_eq!(action("unlock", &file), Some(Action::Unlock));
    assert_eq!(action("lock", &file), Some(Action::Lock));
    assert_eq!(action("quit", &file), Some(Action::Quit));
    assert_eq!(action("unmute", &file), Some(Action::Unmute));
    assert_eq!(action("mute:8h", &file), Some(Action::MuteFor(8 * 3600)));
    assert_eq!(action("mute:until_unmuted", &file), Some(Action::MuteFor(0)));
    assert_eq!(action("muted", &file), None, "the muted line does nothing");
    assert_eq!(action("mute:forever", &file), None, "a length the file does not have");
    assert_eq!(action("open", &file), None, "the game's old Open line is gone");
    // The menu is rebuilt only when what it shows changes: the count is the picture's and the tooltip's.
    let base = Look::default();
    assert!(!base.menu_differs(&Look { unread: 4, ..base }), "a new notice changes no menu line");
    for other in [Look { muted: Some(0), ..base }, Look { locked: true, ..base }, Look { playing: true, ..base }, Look { crashes: 1, ..base }] {
        assert!(base.menu_differs(&other), "{other:?}");
    }
    // The tray's Mute is Settings' Mute everything itself.
    let mut m = Mutes::default();
    m.mute_everything(100, 3600);
    assert_eq!(Look::of(&m, 2, 200), Look { muted: Some(3700), unread: 2, ..Look::default() });
    assert_eq!(Look::of(&m, 2, 3700).muted, None, "an ended mute is none");
}

/// After the game stopped unexpectedly (base service piece 1e, step 4): a line saying so that cannot be
/// clicked, Start Project Universe again and Open the crash log; after two crashes in a row, also
/// Start with the simplest settings and Report this crash; none of it while the game runs again. Seen
/// red 2026-12-15 with the menu ignoring `crashes` (the menu as it was): "one crash", left
/// `["play", "open:chat", "lock", "quit"]`.
#[test]
fn after_a_crash_the_tray_offers_to_start_again_and_after_two_more() {
    let file = shipped();
    let ids = |look: Look| item_ids(&look.menu(&file)).into_iter().map(|(id, _)| id).collect::<Vec<_>>();
    assert_eq!(ids(Look { crashes: 1, ..Look::default() }), ["crashed", "play", "crash:log", "open:chat", "lock", "quit"], "one crash");
    assert_eq!(ids(Look { crashes: 2, ..Look::default() }), ["crashed", "play", "play:simplest", "crash:log", "crash:report", "open:chat", "lock", "quit"], "two in a row");
    assert_eq!(ids(Look { crashes: 2, playing: true, ..Look::default() }), ["play", "open:chat", "lock", "quit"], "started again: the crash lines go");
    // Go back to the version before (2026-12-23): after two in a row, where there is one to go back to.
    let new = Look { can_go_back: true, ..Look::default() };
    assert!(!ids(Look { crashes: 1, ..new }).contains(&"crash:go_back".to_string()), "one crash offers to go back");
    assert_eq!(ids(Look { crashes: 2, ..new }), ["crashed", "play", "play:simplest", "crash:go_back", "crash:log", "crash:report", "open:chat", "lock", "quit"], "two in a row of a new version");
    assert!(!ids(new).contains(&"crash:go_back".to_string()), "a version that did not stop offers to go back");
    assert_eq!(action("crash:go_back", &file), Some(Action::GoBack));
    assert!(new.menu_differs(&Look::default()), "the menu would not be drawn again");
    let crashed = Look { crashes: 1, ..Look::default() }.menu(&file);
    assert!(matches!(&crashed[0], MenuLine::Item { enabled: false, .. }), "the line saying it stopped cannot be clicked");
    assert!(matches!(&crashed[1], MenuLine::Item { text, .. } if text == humanity_core::i18n::t("base.tray_play_again")), "Play reads Start Project Universe again");
    assert_eq!(action("play:simplest", &file), Some(Action::PlaySimplest));
    assert_eq!(action("crash:log", &file), Some(Action::CrashLog));
    assert_eq!(action("crash:report", &file), Some(Action::CrashReport));
    assert_eq!(action("crashed", &file), None, "the line saying it stopped does nothing");
    let tip = Look { crashes: 1, ..Look::default() }.tooltip();
    assert_eq!(tip.lines().nth(1), Some(humanity_core::i18n::t("base.tray_crashed")), "{tip}");
    assert_eq!(Look { crashes: 1, playing: true, ..Look::default() }.tooltip(), "HumanityOS", "running again: the tooltip no longer says it stopped");
}

/// The tooltip says the app's name, whether the identity is locked, until when everything is muted,
/// and how many notices wait, in at most what Windows shows.
#[test]
fn the_tray_tooltip_says_muted_and_waiting() {
    assert_eq!(Look::default().tooltip(), "HumanityOS");
    let t = Look { muted: Some(0), unread: 3, ..Look::default() }.tooltip();
    let lines: Vec<&str> = t.lines().collect();
    assert_eq!(lines.len(), 3, "{t}");
    assert!(lines[1].contains(humanity_core::i18n::t("notifications.muted_until_unmuted")), "{t}");
    assert!(lines[2].contains('3'), "{t}");
    let locked = Look { locked: true, ..Look::default() }.tooltip();
    assert_eq!(locked.lines().nth(1), Some(humanity_core::i18n::t("base.tray_locked")), "{locked}");
    assert_eq!(cut_units(&"\u{1F600}".repeat(100), 127).chars().count(), 63, "never inside a character");
}

/// The Linux tray host's answer, from each of the three D-Bus tools: yes only for a yes (the base
/// service asks it before staying in the background, src/base/tray.rs `icon_can_be_seen`). Seen
/// red 2026-10-31 with the parser reading busctl's form alone ("gdbus").
#[test]
fn the_tray_hosts_answer_is_read_from_each_tool() {
    use super::tray::sni_host_answer as yes;
    assert!(yes("b true\n"), "busctl");
    assert!(yes("(<true>,)\n"), "gdbus");
    assert!(yes("method return time=1 sender=:1.1 -> destination=:1.2 serial=3 reply_serial=2\n   variant       boolean true\n"), "dbus-send");
    for no in ["b false\n", "(<false>,)\n", "   variant       boolean false\n", "", "Error: no such name"] {
        assert!(!yes(no), "{no:?}");
    }
}

/// The picture: the dot in the unread colour at the top-right for notices waiting, the picture
/// dimmed with a bell at the bottom-right while muted, and nothing changed otherwise.
#[test]
fn the_tray_picture_marks_waiting_and_muted() {
    let n = ICON_PX as usize;
    let base: Vec<u8> = [200u8, 120, 40, 255].repeat(n * n);
    let c = MarkColours { dot: [255, 0, 0, 255], backing: [0, 0, 0, 255], bell: [255, 255, 255, 255] };
    let px = |img: &[u8], x: usize, y: usize| [img[(y * n + x) * 4], img[(y * n + x) * 4 + 1], img[(y * n + x) * 4 + 2], img[(y * n + x) * 4 + 3]];
    assert_eq!(picture(&base, ICON_PX, &Look::default(), &c), base, "nothing to say: the app's own picture");
    let waiting = picture(&base, ICON_PX, &Look { muted: None, unread: 1, ..Look::default() }, &c);
    assert_eq!(px(&waiting, n * 3 / 4, n / 4), [255, 0, 0, 255], "the dot is the unread colour");
    assert_eq!(px(&waiting, 2, n - 3), px(&base, 2, n - 3), "the rest is untouched");
    let muted = picture(&base, ICON_PX, &Look { muted: Some(0), unread: 0, ..Look::default() }, &c);
    let corner = px(&muted, 2, 2);
    assert!(corner[0] == corner[1] && corner[1] == corner[2] && corner[0] < 200, "dimmed and grey: {corner:?}");
    let marked = (n / 2..n).flat_map(|y| (n / 2..n).map(move |x| (x, y))).filter(|&(x, y)| px(&muted, x, y) == [255, 255, 255, 255]).count();
    assert!(marked > 10, "the bell is drawn in its corner ({marked} pixels)");
}

/// A click on a notice opens only what this run's token names: another run's token, one past the
/// kept, the window's own and anything else open only the window.
#[test]
fn a_click_on_a_notice_opens_only_this_runs_conversation() {
    let mut t = Targets::with_run("r1");
    let e = |conv: &str| super::list::Entry::of(&Candidate { kind: "dm".into(), server: "https://a.example".into(), conversation: conv.into(), sender: "Ben".into(), ..Default::default() }, None, 5);
    let first = t.token(e("dm:k1"));
    assert!(first.starts_with("hos1.r1.") && !first.contains("k1"), "the token names nothing: {first}");
    assert_eq!(t.resolve(&first), Click::Open(e("dm:k1")));
    assert_eq!(t.last_token().as_deref(), Some(first.as_str()));
    assert_eq!(t.resolve(&first.replace(".r1.", ".r9.")), Click::Window, "another run's token, though its number is kept here");
    assert_eq!(Targets::with_run("r2").resolve(&first), Click::Window, "another run");
    let window = t.window_token();
    assert_eq!(t.resolve(&window), Click::Window);
    for junk in ["", "hos1", "hos1.r1", "hos1.r1.x", "http://evil", "hos1.r1.99999"] {
        assert_eq!(t.resolve(junk), Click::Window, "{junk:?}");
    }
    for i in 0..super::clicks::KEPT {
        t.token(e(&format!("dm:{i}")));
    }
    assert_eq!(t.resolve(&first), Click::Window, "past the kept, gone with its list");
}

/// The cues: the banner in the world with the window in front, the flash with it behind, neither
/// while hidden in the tray; the banner fades over its last second.
#[test]
fn the_banner_shows_in_the_world_and_the_flash_behind() {
    let w = |focused, hidden, in_world| cues(Window { focused, hidden, in_world, broadcasting: false });
    assert_eq!(w(true, false, true), Cues { banner: true, flash: false });
    assert_eq!(w(true, false, false), Cues { banner: false, flash: false }, "a page in front: the bell and the list");
    assert_eq!(w(false, false, true), Cues { banner: false, flash: true });
    assert_eq!(w(false, true, false), Cues::default(), "no flash while hidden");
    assert_eq!((opacity_after(0.0), opacity_after(5.5), opacity_after(6.0), opacity_after(-1.0)), (1.0, 0.5, 0.0, 0.0));
}

/// No banner on a window being broadcast (Studio's Go Live captures what the window paints, so a
/// banner would show every viewer who wrote, and what). The taskbar flash is outside the window and
/// stays. Seen red 2026-10-31 on part 2 as merged, which had no broadcasting term (the critic's
/// finding): "no banner while broadcasting".
#[test]
fn no_banner_on_a_broadcast_window() {
    let live = Window { focused: true, hidden: false, in_world: true, broadcasting: true };
    assert_eq!(cues(live), Cues { banner: false, flash: false }, "no banner while broadcasting");
    assert_eq!(cues(Window { focused: false, ..live }), Cues { banner: false, flash: true }, "the flash is not in the picture");
}

/// A notice carries its click token, escaped, and Linux's click is an option before `--`.
#[test]
fn a_notice_carries_its_click_token() {
    let t = Toast { title: "Ben".into(), body: "hi".into(), tag: tag_for("dm:k1"), group: "dm".into(), launch: "hos1.r.1\" onclick=\"x".into(), expire_ms: super::toast::EXPIRE_MS, lock_screen_line: false, place: None };
    let xml = toast_xml(&t);
    assert!(xml.starts_with("<toast launch=\"hos1.r.1&quot; onclick=&quot;x\">"), "a token cannot add an attribute: {xml}");
    assert!(toast_xml(&Toast { launch: String::new(), ..t.clone() }).starts_with("<toast><visual>"));
    let args = super::toast::linux_args_with_click(&Toast { title: "-v".into(), ..t.clone() }, "Open");
    let dashdash = args.iter().position(|a| a == "--").expect("options end");
    let act = args.iter().position(|a| a == "--action=default=Open").expect("the default action");
    assert!(act < dashdash && args.iter().position(|a| a == "--wait").is_some_and(|w| w < dashdash), "the action is an option: {args:?}");
    assert_eq!(args[dashdash + 1], "-v");
    assert!(super::toast::linux_clicked("default\n") && !super::toast::linux_clicked("") && !super::toast::linux_clicked("closed"));
}

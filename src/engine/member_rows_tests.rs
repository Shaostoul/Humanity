//! What this app asks the server about who is here, and what it takes from the answers
//! (engine/member_rows.rs; the server's half is relay/handlers/member_list_tests.rs).

use super::*;
use crate::gui::{ChatDm, ChatMessage};
use crate::net::ws_client::WsClient;

const HERE: &str = "https://united-humanity.us";

/// The app of `me`, signed in on [`HERE`]; `sent` is what it says.
fn app(me: &str) -> (GuiState, std::sync::mpsc::Receiver<String>) {
    crate::config::keep_saves_off_disk();
    let mut gs = GuiState::default();
    gs.servers.server_url = HERE.into();
    gs.profile.profile_public_key = me.into();
    let (client, sent) = WsClient::recording();
    gs.chat.ws_client = Some(client);
    gs.chat.ws_identified = true;
    gs.chat.chat_active_channel = "global".into();
    gs.chat.chat_users = vec![ChatUser { name: "Me".into(), public_key: me.into(), role: String::new(), status: "online".into() }];
    signed_in(&mut gs, &json!({ "type": "peer_list", "total": 300, "online": 12 }));
    (gs, sent)
}

fn on_frame(gs: &mut GuiState, frame: Value) {
    let mut world = hecs::World::new();
    let mut out = Vec::new();
    crate::engine::frame_ws_poll::on_frame(gs, &mut world, &|_| true, &frame, "", 0.0, &mut out);
}

fn line_by(key: &str) -> ChatMessage {
    ChatMessage { sender_key: key.into(), sender_name: key.into(), channel: "global".into(), content: "hi".into(), ..Default::default() }
}

/// A row as the server sends it.
fn row(key: &str, name: &str, online: bool) -> Value {
    let mut row = json!({ "id": id_of(key), "name": name });
    if online {
        row["online"] = json!(true);
    }
    row
}

fn users(gs: &GuiState) -> Vec<String> {
    let mut rows: Vec<String> = gs.chat.chat_users.iter().map(|u| format!("{} {} {}", u.name, u.public_key, u.status)).collect();
    rows.sort();
    rows
}

fn names(rows: &[Row]) -> Vec<&str> {
    rows.iter().map(|r| r.name.as_str()).collect()
}

/// Half a second later each time, as the pump looks.
fn later(n: u64) -> Instant {
    Instant::now() + LOOK_EVERY * n as u32
}

/// ONLY THE PEOPLE IN FRONT OF THE PERSON ARE NAMED TO THE SERVER, each of them once: whoever wrote what the
/// open room shows, and then somebody new beside them. A room that is not open names nobody, and neither do I.
/// After the server said this socket missed something, everybody is asked about again, ten seconds later.
///
/// Seen red 2026-12-24 (GitHub, the branch claude/member-list-red) with `watch` naming everybody each time:
/// "nobody new, nothing said".
#[test]
fn only_the_people_in_front_of_me_are_named() {
    let (mut gs, _sent) = app("k_me");
    gs.chat.chat_messages = vec![line_by("k_ann"), line_by("k_me"), line_by("bot_deploy"), line_by("k_ann"), line_by("k_bob")];
    gs.chat.chat_messages.push(ChatMessage { channel: "crafts".into(), ..line_by("k_cy") });
    assert_eq!(frames(&mut gs, later(0)), [json!({ "type": "members_watch", "ids": [id_of("k_bob"), id_of("k_ann")] })], "the newest first, each once, no bot and not me");
    assert!(frames(&mut gs, later(1)).is_empty(), "nobody new, nothing said");
    gs.chat.chat_messages.push(line_by("k_dee"));
    assert_eq!(frames(&mut gs, later(2)), [json!({ "type": "members_watch", "ids": [id_of("k_dee")], "more": true })], "somebody new, beside the others");
    on_resync(&mut gs);
    assert!(frames(&mut gs, later(3)).is_empty(), "not at once: everybody missed it, and the answers would do it again");
    assert_eq!(frames(&mut gs, later(60)).len(), 1);
    assert!(frames(&mut gs, later(61)).is_empty());
}

/// PAST 399 PEOPLE THE SERVER IS TOLD WHOM TO WATCH INSTEAD, and what this app knew of the others is let go: nobody
/// would tell it when they leave. Itself and the owner stay.
#[test]
fn past_the_most_the_nearest_are_watched_and_the_rest_let_go() {
    let (mut gs, _sent) = app("k_me");
    let say = |gs: &mut GuiState, from: usize, to: usize| {
        gs.chat.chat_messages = (from..to).map(|n| line_by(&format!("k_{n}"))).collect();
        frames(gs, later(0))
    };
    gs.chat.chat_users.push(ChatUser { name: "Owner".into(), public_key: "k_owner".into(), role: "owner".into(), status: "offline".into() });
    for (n, from) in [0, 150].into_iter().enumerate() {
        gs.chat.members.looked_at = None;
        let said = say(&mut gs, from, from + 150);
        assert_eq!((said.len(), said[0]["more"].as_bool()), (1, (n > 0).then_some(true)));
    }
    on_members(&mut gs, &json!({ "type": "members", "rows": [row("k_3", "Three", true), row("k_299", "Last", true)], "total": 300, "online": 12 }));
    assert_eq!(gs.chat.chat_users.len(), 4);
    gs.chat.members.looked_at = None;
    let said = say(&mut gs, 299, 449);
    assert_eq!((said[0]["more"].as_bool(), said[0]["ids"].as_array().unwrap().len()), (None, 151), "these alone: the owner and 150 who wrote");
    assert_eq!(users(&gs), ["Last k_299 online", "Me k_me online", "Owner k_owner offline"], "Three wrote long ago");
}

/// A ROW TOUCHES ONLY WHOM IT NAMES, and only people this app has the key of are taken in: someone comes, takes a new
/// name, goes live, is gone. A person's second device (BUG-454) is asked about by its own key and answered
/// under its own id, so it never shows as the start of a key.
///
/// Seen red 2026-12-24 (claude/member-list-red) with `put` adding beside the old row: "Bea once, online".
#[test]
fn a_row_touches_only_whom_it_names() {
    let (mut gs, _sent) = app("k_me");
    gs.chat.chat_messages = vec![line_by("k_bea"), line_by("k_ann_phone")];
    frames(&mut gs, later(0));
    on_frame(&mut gs, json!({ "type": "members", "rows": [row("k_me", "Me", true), row("k_bea", "Bea", false), row("k_ann_phone", "Ann", true), row("k_zed", "Zed", true)], "gone": [], "total": 300, "online": 13 }));
    assert_eq!(users(&gs), ["Ann k_ann_phone online", "Bea k_bea offline", "Me k_me online"], "Zed's key is not known here");
    assert_eq!(counts(&gs), (300, 13));
    assert_eq!(crate::engine::dm::dm_display_name(&gs, "k_ann_phone"), "Ann");
    assert_eq!(crate::engine::reach::member_name(&gs, "k_ann_phone"), ("Ann".to_string(), true), "and a contact request's row names it");

    let mut live = row("k_bea", "Bea", true);
    live["live"] = json!(1_764_400_000_000u64);
    live["status"] = json!("busy");
    on_frame(&mut gs, json!({ "type": "members", "rows": [live], "total": 300, "online": 14 }));
    assert_eq!(users(&gs), ["Ann k_ann_phone online", "Bea k_bea busy", "Me k_me online"], "Bea once, online");
    assert_eq!(gs.chat.chat_live.get("k_bea"), Some(&1_764_400_000_000), "Bea is live");

    on_frame(&mut gs, json!({ "type": "members", "rows": [row("k_bea", "Beatrix", true)], "total": 300, "online": 14 }));
    assert_eq!(users(&gs), ["Ann k_ann_phone online", "Beatrix k_bea online", "Me k_me online"], "a new name is one person still");
    assert!(gs.chat.chat_live.is_empty(), "and live no more");

    on_frame(&mut gs, json!({ "type": "members", "rows": [], "gone": [id_of("k_bea")], "total": 299, "online": 13 }));
    assert_eq!(users(&gs), ["Ann k_ann_phone online", "Me k_me online"], "no longer a member");
}

/// THE LIST IS ASKED FOR ONLY WHILE IT IS ON THE SCREEN, a page at a time: opened when it is first drawn, the
/// next page when its end is near, a search once the typing rests, and closed when nobody has drawn it for a
/// while. What changes meanwhile takes its place in it.
///
/// Seen red 2026-12-24 (claude/member-list-red) with `list` asking whether or not it is drawn: "nobody looks:
/// nothing is asked".
#[test]
fn the_list_is_asked_for_only_while_it_is_shown() {
    let (mut gs, _sent) = app("k_me");
    let said = |gs: &mut GuiState, at: Instant| gs.chat.members.list(at);
    assert_eq!(said(&mut gs, later(0)), None, "nobody looks: nothing is asked");
    shows(&mut gs, "");
    assert_eq!(said(&mut gs, later(0)), Some(json!({ "type": "members_list", "open": true, "search": "", "from": 0 })));
    assert_eq!(names(&listed(&gs, "")), ["Me"], "until the answer is here: the people this app knows");
    assert_eq!(said(&mut gs, later(1)), None, "asked once");
    let page = |search: &str, from: usize, people: &[(&str, bool)], more: bool| {
        let rows: Vec<Value> = people.iter().map(|(name, online)| row(&format!("k_{}", name.to_lowercase()), name, *online)).collect();
        json!({ "type": "members_page", "search": search, "from": from, "rows": rows, "more": more, "total": 300, "online": 12 })
    };
    on_frame(&mut gs, page("", 0, &[("Ann", true), ("Me", true), ("Bob", false), ("Dee", false)], true));
    assert_eq!(names(&listed(&gs, "")), ["Ann", "Me", "Bob", "Dee"]);
    assert_eq!(listed(&gs, "")[1].key, "k_me", "whose key this app has, it has here too");
    assert_eq!(listed(&gs, "")[0].key, "", "and nobody else's");

    // What changes: Bob comes, Cy is new and belongs before Dee, Zoe belongs after the end of what is here.
    on_frame(&mut gs, json!({ "type": "members", "rows": [row("k_bob", "Bob", true), row("k_cy", "Cy", false), row("k_zoe", "Zoe", false)], "total": 302, "online": 13 }));
    assert_eq!(names(&listed(&gs, "")), ["Ann", "Bob", "Me", "Cy", "Dee"]);
    assert_eq!(said(&mut gs, later(2)), None, "the end is not on the screen");
    end_shown(&mut gs);
    assert_eq!(said(&mut gs, later(3)), Some(json!({ "type": "members_list", "open": true, "search": "", "from": 5 })), "the next page, from what is here");
    on_frame(&mut gs, page("", 5, &[("Dee", false), ("Zoe", false)], false));
    assert_eq!(names(&listed(&gs, "")), ["Ann", "Bob", "Me", "Cy", "Dee", "Zoe"], "nobody twice");

    // A search: at once from what is here, and the server's own once the typing rests.
    shows(&mut gs, "zo");
    assert_eq!(names(&listed(&gs, "zo")), ["Zoe"]);
    let typed = gs.chat.members.page.drawn.as_ref().unwrap().1;
    assert_eq!(said(&mut gs, typed), None, "still typing");
    assert!(waiting(&gs, "zo"));
    let asked = said(&mut gs, typed + TYPING_RESTS).unwrap();
    assert_eq!((&asked["search"], &asked["from"]), (&json!("zo"), &json!(0)));
    on_frame(&mut gs, page("", 0, &[("Late", true)], false));
    assert_eq!(names(&listed(&gs, "zo")), ["Zoe"], "an answer to the search before is not this one's");
    on_frame(&mut gs, page("zo", 0, &[("Lorenzo", true), ("Zoe", false)], false));
    assert_eq!(names(&listed(&gs, "zo")), ["Lorenzo", "Zoe"]);
    on_frame(&mut gs, json!({ "type": "members", "rows": [row("k_ann", "Ann", false), row("k_zoe", "Zoe", true)], "total": 302, "online": 13 }));
    assert_eq!(names(&listed(&gs, "zo")), ["Lorenzo", "Zoe"], "only whom the search finds");

    assert_eq!(said(&mut gs, Instant::now() + CLOSED_AFTER * 2), Some(json!({ "type": "members_list", "open": false })), "nobody has looked for a while");
    assert_eq!(said(&mut gs, Instant::now() + CLOSED_AFTER * 3), None);
}

/// A WHOLE KEY IS TAKEN ONLY WHEN IT IS THE ONE ASKED FOR: a click on somebody in the list asks for their key by their
/// id, and their card opens when it is here. A server that answers with another person's key, or gives one
/// nobody asked for, changes nothing.
///
/// Seen red 2026-12-24 (claude/member-list-red) with the id not compared: "another person's key opens nothing".
#[test]
fn a_key_is_taken_only_for_the_id_it_was_asked_for_by() {
    let (mut gs, sent) = app("k_me");
    shows(&mut gs, "");
    frames(&mut gs, later(0));
    on_frame(&mut gs, json!({ "type": "members_page", "search": "", "from": 0, "rows": [row("k_ann", "Ann", true)], "more": false, "total": 2, "online": 1 }));
    let ann = listed(&gs, "")[0].clone();
    open(&mut gs, &ann, For::Card);
    open(&mut gs, &ann, For::Card);
    let asked: Vec<Value> = sent.try_iter().map(|s| serde_json::from_str(&s).unwrap()).collect();
    assert_eq!(asked, [json!({ "type": "member_key", "id": id_of("k_ann") })], "asked once");
    assert!(!gs.chat.chat_user_modal_open);

    on_frame(&mut gs, json!({ "type": "member_key", "id": id_of("k_ann"), "public_key": "k_eve" }));
    assert!(!gs.chat.chat_user_modal_open && !users(&gs).iter().any(|u| u.contains("k_eve")), "another person's key opens nothing");
    on_frame(&mut gs, json!({ "type": "member_key", "id": id_of("k_eve"), "public_key": "k_eve" }));
    assert_eq!(users(&gs), ["Me k_me online"], "nor does one nobody asked for");

    open(&mut gs, &ann, For::Card);
    on_frame(&mut gs, json!({ "type": "member_key", "id": id_of("k_ann"), "public_key": "k_ann" }));
    assert!(gs.chat.chat_user_modal_open);
    assert_eq!((gs.chat.chat_user_modal_key.as_str(), gs.chat.chat_user_modal_name.as_str()), ("k_ann", "Ann"));
    assert_eq!(users(&gs), ["Ann k_ann online", "Me k_me online"]);
    assert_eq!(listed(&gs, "")[0].key, "k_ann", "and the list has it from now on");
}

/// SOMEBODY ELSE IS THE OWNER NOW: every device knows the owner by their key (engine/owner.rs takes an owner's
/// word from them alone), so a row that says so has its key asked for.
#[test]
fn a_new_owners_key_is_asked_for() {
    let (mut gs, sent) = app("k_me");
    let mut owner = row("k_new", "New", true);
    owner["role"] = json!("owner");
    on_frame(&mut gs, json!({ "type": "members", "rows": [owner], "total": 300, "online": 12 }));
    assert_eq!(sent.try_iter().collect::<Vec<_>>(), [json!({ "type": "member_key", "id": id_of("k_new") }).to_string()]);
    on_frame(&mut gs, json!({ "type": "member_key", "id": id_of("k_new"), "public_key": "k_new" }));
    assert!(gs.chat.chat_users.iter().any(|u| u.public_key == "k_new" && u.role == "owner"));
    assert!(!gs.chat.chat_user_modal_open, "and nothing opens");
}

/// A NAME IS LOOKED FOR AMONG ALL THE MEMBERS: one this app has not come across is asked about, once, and lights up
/// when the answer is here; a name being written is offered those it could be, a bot's spaces as dashes.
/// NOTHING OF A PRIVATE MESSAGE is asked about, drawn or being written: the server would learn a word of it.
///
/// Seen red 2026-12-24 (claude/member-list-red) without the check of `ask`: "a-secret" was in the question.
#[test]
fn a_name_is_looked_for_among_all_the_members() {
    let (mut gs, _sent) = app("k_me");
    let known = by_name(&gs);
    assert_eq!(called(&gs, &known, "me", true).map(|r| r.key), Some("k_me".into()));
    for _ in 0..3 {
        assert_eq!(called(&gs, &known, "ann", true), None);
        assert_eq!(called(&gs, &known, "nobody", true), None);
        assert_eq!(called(&gs, &known, "a-secret", false), None);
    }
    assert_eq!(gs.chat.members.ask_names(later(0)), Some(json!({ "type": "members_named", "names": ["ann", "nobody"], "start": "" })));
    assert_eq!(gs.chat.members.ask_names(later(1)), None, "asked once");
    on_frame(&mut gs, json!({ "type": "members_named", "start": "", "rows": [row("k_ann", "Ann", false)] }));
    let ann = called(&gs, &known, "ann", false).expect("found");
    assert_eq!((ann.name.as_str(), ann.key.as_str(), ann.id), ("Ann", "", id_of("k_ann")));

    assert_eq!(could_be(&mut gs, "a"), ["Ann"], "at once: whom this app knows of");
    assert_eq!(gs.chat.members.ask_names(later(2)), Some(json!({ "type": "members_named", "names": [], "start": "a" })));
    on_frame(&mut gs, json!({ "type": "members_named", "start": "a", "rows": [row("k_ann", "Ann", false), row("bot_air", "Air Watch", true)] }));
    assert_eq!(could_be(&mut gs, "A"), ["Air-Watch", "Ann"]);
    gs.chat.chat_active_channel = "dm:k_ann".into();
    assert_eq!(could_be(&mut gs, "an"), ["Ann"]);
    assert_eq!(gs.chat.members.ask_names(later(9)), None, "what is written in private stays here");
}

/// A FIRST MESSAGE IS ANNOUNCED BY NAME: the notice of somebody this app has not come across waits a moment for the
/// server to say who that is, and no longer than two seconds. The same on a server in the background.
///
/// Seen red 2026-12-24 (claude/member-list-red) with `when_named` letting every notice go: "it waits".
#[test]
fn a_first_message_is_announced_by_name() {
    let (mut gs, _sent) = app("k_me");
    let notice = |server: &str, from: &str| Candidate { kind: "dm".into(), server: server.into(), conversation: format!("dm:{from}"), sender: from.chars().take(8).collect(), ..Default::default() };
    gs.chat.chat_users.push(ChatUser { name: "Ann".into(), public_key: "k_ann_with_a_long_key".into(), role: String::new(), status: "online".into() });
    assert_eq!(when_named(&mut gs, notice(HERE, "k_ann_with_a_long_key")).map(|c| c.sender), Some("Ann".into()), "known: at once");

    let there = "https://public.guide";
    let (client, _sent_there) = WsClient::recording();
    gs.chat.connections.push(ServerConnection { url: there.into(), identified: true, ws: Some(client), ..Default::default() });
    for (server, from) in [(HERE, "k_bob_with_a_long_key"), (there, "k_cy_with_a_long_key")] {
        assert_eq!(when_named(&mut gs, notice(server, from)), None, "it waits");
    }
    assert!(named_by_now(&mut gs, Instant::now()).is_empty());
    assert_eq!(frames(&mut gs, later(0)), [json!({ "type": "members_watch", "ids": [id_of("k_bob_with_a_long_key")] })], "the server is asked who that is");
    let GuiState { chat, .. } = &mut gs;
    assert_eq!(frames_behind(&mut chat.connections[0], "k_me", &chat.unnamed_notices, later(0)), [json!({ "type": "members_watch", "ids": [id_of("k_cy_with_a_long_key")] })], "and the other its own");
    on_members(&mut gs, &json!({ "rows": [row("k_bob_with_a_long_key", "Bob", true)] }));
    on_members_of(&mut gs, 0, &json!({ "rows": [row("k_cy_with_a_long_key", "Cy", true)] }));
    assert_eq!(named_by_now(&mut gs, Instant::now()).into_iter().map(|c| c.sender).collect::<Vec<_>>(), ["Bob", "Cy"]);

    assert_eq!(when_named(&mut gs, notice(HERE, "k_dee_with_a_long_key")), None);
    assert!(next_due(&gs).is_some(), "a program that sleeps wakes for it");
    assert_eq!(named_by_now(&mut gs, Instant::now() + NAME_WITHIN).into_iter().map(|c| c.sender).collect::<Vec<_>>(), ["k_dee_wi"], "nobody said: as it is");
    assert_eq!(next_due(&gs), None);
}

/// A SERVER IN THE BACKGROUND is asked about whoever this person writes with there, and the list left open
/// on it is closed.
#[test]
fn a_server_in_the_background_is_asked_about_its_conversations_alone() {
    let mut conn = ServerConnection { url: "https://public.guide".into(), ..Default::default() };
    conn.dms = vec![ChatDm { user_name: "k_bea".into(), user_key: "k_bea".into(), last_message: String::new(), timestamp: String::new(), unread: false }];
    conn.members.page.open = Some(String::new());
    assert_eq!(frames_behind(&mut conn, "k_me", &[], later(0)), [json!({ "type": "members_watch", "ids": [id_of("k_bea")] }), json!({ "type": "members_list", "open": false })]);
    assert!(frames_behind(&mut conn, "k_me", &[], later(1)).is_empty());
    let mut gs = GuiState::default();
    gs.chat.connections.push(conn);
    on_members_of(&mut gs, 0, &json!({ "rows": [row("k_bea", "Bea", true)], "total": 9, "online": 3 }));
    let conn = &gs.chat.connections[0];
    assert_eq!((conn.users[0].name.as_str(), conn.dms[0].user_name.as_str(), conn.members.total), ("Bea", "Bea", 9));
}

// Child of pages/server_settings/members.rs: the list and the one picked, drawn headless and pressed as an admin or a
// moderator would.

use super::*;
use crate::gui::areas::servers::StatusLine;
use crate::gui::pages::apps::tests::{at, exact};
use crate::gui::pages::server_settings::contents::tests::{connected_as, frames, said, Shown};
use crate::gui::{ChatUser, GuiState};
use crate::relay::storage::{GameBan, MutedUser, RoleDef};

const TALL: Vec2 = Vec2::new(1600.0, 2200.0);
const PHONE: Vec2 = Vec2::new(412.0, 2200.0);

fn role(id: &str, label: &str) -> RoleDef {
    RoleDef { id: id.into(), label: label.into(), built_in: true, ..Default::default() }
}

/// Members, as somebody of this `role` who is called Me: with Ann, an ordinary member, Cy, a moderator, Bob, an
/// admin, and Zed, whose server it is.
fn at_members(as_role: &str, size: Vec2) -> (Shown, std::sync::mpsc::Receiver<String>) {
    let (mut p, sent) = connected_as(as_role, size);
    let user = |name: &str, key: &str, role: &str| ChatUser { name: name.into(), public_key: key.repeat(32), role: role.into(), status: "online".into() };
    p.state.chat.chat_users.extend([user("Ann", "a1", ""), user("Bob", "b0", "admin"), user("Cy", "c1", "mod"), user("Zed", "ed", "owner")]);
    p.state.chat.chat_roles = vec![role("unverified", "Unverified"), role("verified", "Verified"), role("mod", "Moderator"), role("admin", "Admin")];
    p.state.servers.server_settings_page.topic = "members".into();
    (p, sent)
}

fn named(key: &'static str, name: &str) -> String {
    tf(key, &[("name", &name)])
}

/// NOTHING HAPPENS TO WHOEVER IS FIRST: until somebody is pressed, the right side only says what can be done.
/// Seen red 2026-12-25 with an admin's settings left out of the page before anybody is picked.
#[test]
fn nobody_is_picked_until_somebody_is_pressed() {
    let (mut p, _sent) = at_members("admin", TALL);
    let out = p.settled();
    for words in ["Ann", "Bob", "Cy", "Zed", t("server_settings.members.pick"), t("server_settings.members.ban_about")] {
        assert!(exact(&out, words), "{words:?} is drawn: {:?}", said(&out));
    }
    p.press(t("server_settings.members.ban"));
    assert!(p.state.servers.server_settings_confirm_action.is_none() && p.asked("members.ban").is_empty(), "the word is no button yet");
    p.press("Ann");
    assert!(!exact(&p.settled(), t("server_settings.members.pick")), "and she is shown in its place");
}

/// WRITING IS A SWITCH THAT SAYS HOW IT STANDS, and what came of a press is said here: who was muted, or why the
/// server did not do it. Who is muted is asked for again.
/// Seen red 2026-12-25 with the switch always on.
#[test]
fn a_member_is_muted_by_a_switch_and_the_page_says_so() {
    let (mut p, _sent) = at_members("mod", TALL);
    p.press("Ann");
    assert!(exact(&p.settled(), t("server_settings.members.write_on")));
    p.press(t("server_settings.members.write"));
    assert_eq!(p.asked("members.mute"), [(json!({ "name": "Ann" }), None)]);
    assert_eq!(p.status(), &StatusLine::default(), "nothing is said before the server has answered");
    p.answer("members.mute", Ok(serde_json::Value::Null));
    assert_eq!(p.status(), &StatusLine::done(named("server_settings.members.now_muted", "Ann")));

    p.state.chat.chat_muted_users = vec![MutedUser { public_key: "a1".repeat(32), name: "Ann".into(), muted_at: 0 }];
    assert!(exact(&p.settled(), t("server_settings.members.write_off")));
    p.press(t("server_settings.members.write"));
    assert_eq!(p.asked("members.unmute"), [(json!({ "name": "Ann" }), None)]);
    p.answer("members.unmute", Err("Ann is not here."));
    assert_eq!(p.status(), &StatusLine::problem("Ann is not here."), "a refusal in the server's own words");
}

/// PLAYING IS A SWITCH OF ITS OWN, for admins only, and says by itself that somebody can't: what they write is
/// another matter, and stays as it is.
/// Seen red 2026-12-25 with the list not asked for again after somebody was kept out.
#[test]
fn an_admin_keeps_somebody_out_of_the_game_and_not_out_of_the_chat() {
    let (mut p, sent) = at_members("admin", TALL);
    p.press("Ann");
    p.settled();
    assert_eq!(frames(&sent, "game_banned_list_request").len(), 1, "the server is asked who can't play, once");
    p.press(t("server_settings.members.play"));
    assert_eq!(p.asked("members.game_ban"), [(json!({ "name": "Ann" }), None)]);
    assert!(p.asked("members.mute").is_empty());
    p.answer("members.game_ban", Ok(serde_json::Value::Null));
    assert_eq!(p.status(), &StatusLine::done(named("server_settings.members.now_not_playing", "Ann")));
    assert_eq!(frames(&sent, "game_banned_list_request").len(), 1, "and asked again after it");

    p.state.servers.game_bans = vec![GameBan { public_key: "a1".repeat(32), name: "Ann".into(), character_id: None, reason: String::new(), banned_by: String::new(), banned_at: 0 }];
    let out = p.settled();
    assert!(exact(&out, t("server_settings.members.play_off")) && exact(&out, t("server_settings.members.write_on")), "{:?}", said(&out));
    p.press(t("server_settings.members.play"));
    assert_eq!(p.asked("members.game_unban"), [(json!({ "name": "Ann" }), None)]);

    let (mut p, _sent) = at_members("mod", TALL);
    p.press("Ann");
    assert!(!exact(&p.settled(), t("server_settings.members.play")), "a moderator looks after the chat");
}

/// A BAN AND A FREED NAME ASK FIRST, each saying what is lost; "Leave it as it is" sends nothing.
/// Seen red 2026-12-25 with the first press doing it.
#[test]
fn a_ban_asks_first() {
    let (mut p, _sent) = at_members("admin", TALL);
    p.press("Ann");
    for (action, button, sure, yes) in [
        ("members.ban", "server_settings.members.ban", "server_settings.members.ban_sure", "server_settings.members.ban_yes"),
        ("members.name_release", "server_settings.members.free_name", "server_settings.members.free_name_sure", "server_settings.members.free_name_yes"),
    ] {
        let (button, sure, yes) = (humanity_core::i18n::t_dyn(button), named(sure, "Ann"), humanity_core::i18n::t_dyn(yes));
        p.press(button);
        let out = p.settled();
        assert!(exact(&out, &sure) && !exact(&out, button), "it asks: {:?}", said(&out));
        p.press(t("ask_first.leave"));
        assert!(!exact(&p.settled(), &sure) && p.asked(action).is_empty(), "nothing was sent");
        p.press(button);
        p.press(yes);
        assert_eq!(p.asked(action), [(json!({ "name": "Ann" }), None)]);
    }
}

/// A ROLE IS A PRESS, and an admin's asks first: they can do everything here.
/// Seen red 2026-12-25 with an admin's role given like any other.
#[test]
fn a_role_is_given_and_an_admins_asks_first() {
    let (mut p, _sent) = at_members("admin", TALL);
    p.press("Ann");
    let out = p.settled();
    assert!(exact(&out, t("server_settings.members.role_plain")), "what the one she has means: {:?}", said(&out));
    p.press(t("server_settings.page.role_moderator"));
    assert_eq!(p.asked("members.role"), [(json!({ "name": "Ann", "role": "mod" }), None)]);
    p.answer("members.role", Ok(serde_json::Value::Null));
    let now = tf("server_settings.members.role_given", &[("name", &"Ann"), ("role", &t("server_settings.page.role_moderator"))]);
    assert_eq!(p.status(), &StatusLine::done(now));

    p.press(t("server_settings.page.role_admin"));
    assert!(exact(&p.settled(), &named("server_settings.members.admin_sure", "Ann")) && p.asked("members.role").is_empty());
    p.press(t("server_settings.members.admin_yes"));
    assert_eq!(p.asked("members.role"), [(json!({ "name": "Ann", "role": "admin" }), None)]);
}

/// WHO HAS POWERS HERE, for admins: one press leaves only those in the list, a key nobody goes by the name of too. Of
/// that one only the role is offered, sent by the letters the server knows it by; once it is gone, the server is asked
/// again and they leave the page. A moderator has no such choice.
/// Seen red 2026-12-25 with the list not asked for again after a role was taken away.
#[test]
fn those_with_powers_can_be_seen_alone_and_a_nameless_key_loses_its_role() {
    let powers = t("server_settings.members.powers");
    let (mut p, _sent) = at_members("admin", TALL);
    p.press(powers);
    let out = p.settled();
    assert!(!exact(&out, "Ann") && !exact(&out, "Bob") && exact(&out, t("common.loading")), "nobody is named before the answer: {:?}", said(&out));
    assert_eq!(p.asked("members.powers").len(), 1, "asked once");
    let row = |name: &str, id: &str, role: &str| json!({ "name": name, "id": id, "role": role });
    p.answer("members.powers", Ok(json!({ "people": [row("Zed", "zed", "owner"), row("Bob", "bob", "admin"), row("", "Qm7x", "admin")] })));
    let out = p.settled();
    let nobody = t("server_settings.kept_out.no_name");
    assert!(exact(&out, "Zed") && exact(&out, "Bob") && exact(&out, nobody) && !exact(&out, "Ann"), "{:?}", said(&out));

    p.press(nobody);
    let out = p.settled();
    assert!(exact(&out, t("server_settings.members.nameless")) && exact(&out, t("server_settings.members.role")), "{:?}", said(&out));
    assert!(!exact(&out, t("server_settings.members.ban")) && !exact(&out, t("server_settings.members.write")), "what is done by a name is not offered");
    p.press(t("server_settings.page.role_member"));
    assert_eq!(p.asked("members.role"), [(json!({ "name": "Qm7x", "role": "unverified" }), None)]);
    p.answer("members.role", Ok(serde_json::Value::Null));
    assert_eq!(p.asked("members.powers").len(), 1, "who has powers is asked for again");
    p.answer("members.powers", Ok(json!({ "people": [row("Zed", "zed", "owner"), row("Bob", "bob", "admin")] })));
    let out = p.settled();
    assert!(!exact(&out, nobody) && exact(&out, t("server_settings.members.pick")), "gone from the list and the page: {:?}", said(&out));
    p.press(t("server_settings.members.everybody"));
    assert!(exact(&p.settled(), "Ann"), "and everybody again");

    let (mut p, _sent) = at_members("mod", TALL);
    assert!(!exact(&p.settled(), powers));
}

/// WHAT WOULD BE REFUSED IS NOT OFFERED: nothing to yourself or to the owner, nothing to an admin by a moderator, and
/// to a moderator only what moderators may do.
/// Seen red 2026-12-25 with a moderator told that everybody is an admin.
#[test]
fn only_what_may_be_done_is_offered() {
    let all = ["server_settings.members.write", "server_settings.members.out_now", "server_settings.members.role", "server_settings.members.ban", "server_settings.members.free_name"];
    let offered = |out: &egui::FullOutput| all.iter().filter(|k| exact(out, humanity_core::i18n::t_dyn(k))).count();
    for (viewer, who, why, how_many) in [
        ("admin", "Me", "server_settings.members.is_you", 0),
        ("admin", "Zed", "server_settings.members.is_owner", 0),
        ("mod", "Bob", "server_settings.members.is_admin", 0),
        ("admin", "Bob", "", 5),
        ("admin", "Ann", "", 5),
        ("mod", "Ann", "", 2),
    ] {
        let (mut p, _sent) = at_members(viewer, TALL);
        p.press(who);
        let out = p.settled();
        assert_eq!(offered(&out), how_many, "a {viewer} at {who}: {:?}", said(&out));
        assert!(why.is_empty() || exact(&out, humanity_core::i18n::t_dyn(why)), "and it says why: {:?}", said(&out));
    }
}

/// A NARROW WINDOW has the list, or the one picked with a way back to it.
/// Seen red 2026-12-25 with the page and the list the other way round.
#[test]
fn a_narrow_window_has_the_list_or_the_one_picked() {
    let (mut p, _sent) = at_members("admin", PHONE);
    let out = p.settled();
    assert!(exact(&out, "Bob") && !exact(&out, t("server_settings.members.pick")), "the list alone: {:?}", said(&out));
    p.press("Ann");
    let out = p.settled();
    assert!(exact(&out, t("server_settings.members.write")) && !exact(&out, "Bob"), "her page alone: {:?}", said(&out));
    p.press(t("server_settings.members.all"));
    assert!(exact(&p.settled(), "Bob"), "and back");
}

/// One headless frame of this part alone, tall enough for every row it draws.
fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), Vec2::new(1400.0, 6000.0))), ..Default::default() };
    drawn(ctx, theme, state, input)
}

fn drawn(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, input: egui::RawInput) -> egui::FullOutput {
    ctx.run_pass(input, |ctx| {
        ctx.root_ui(|root| {
            egui::CentralPanel::default().show(root, |ui| draw(ui, theme, state));
        });
    })
}

/// ANY MEMBER CAN BE REACHED (the 2026-10-10 review, item 3): the list goes on as its end comes near, a hundred at a
/// time, and its search has the server look through everybody, so "Erase their data" reaches the 9,000th member as it
/// does the first. (Until 2026-12-24 the app was sent everybody and drew the first 50.)
/// Seen red 2026-10-10 with the search ignored: "the search finds them" failed.
#[test]
fn the_member_list_finds_anyone_past_the_rows_it_draws() {
    use crate::engine::member_rows::{id_of, on_key, on_page, pump};
    let (mut p, sent) = connected_as("admin", TALL);
    p.state.profile.profile_public_key = "a".repeat(64);
    p.state.chat.chat_users[0].public_key = "a".repeat(64);
    p.state.chat.ws_identified = true;
    let Shown { ctx, theme, state, .. } = &mut p;
    let key = |i: u32| format!("{i:08x}").repeat(8);
    let page = |search: &str, from: usize, who: std::ops::Range<u32>, more: bool| {
        let rows: Vec<_> = who.map(|i| json!({ "id": id_of(&key(i)), "name": format!("Walker {i:04}") })).collect();
        json!({ "type": "members_page", "search": search, "from": from, "rows": rows, "more": more, "total": 9_001, "online": 1 })
    };
    // What the app asks of the list after a frame of it (its other questions left out).
    let asks = |state: &mut GuiState, at: std::time::Instant| -> Vec<(String, u64)> {
        pump(state, at);
        let said = sent.try_iter().map(|s| serde_json::from_str::<serde_json::Value>(&s).unwrap());
        said.filter(|m| m["type"] == "members_list").map(|m| (m["search"].as_str().unwrap().to_string(), m["from"].as_u64().unwrap())).collect()
    };
    let now = std::time::Instant::now;
    frame(ctx, theme, state);
    assert_eq!(asks(state, now()), [(String::new(), 0)]);
    on_page(state, &page("", 0, 0..100, true));
    let out = frame(ctx, theme, state);
    assert!(exact(&out, "Walker 0099"), "the hundred that came are drawn: {:?}", said(&out).len());
    assert_eq!(asks(state, now()), [(String::new(), 100)], "and with their end on the screen the next are asked for");

    state.identity.admin_erase.member_search = " walker 8999 ".into();
    frame(ctx, theme, state);
    assert_eq!(asks(state, now() + std::time::Duration::from_secs(1)), [("walker 8999".to_string(), 0)]);
    on_page(state, &page("walker 8999", 0, 8999..9000, false));
    let out = frame(ctx, theme, state);
    assert!(exact(&out, "Walker 8999") && !exact(&out, "Walker 0000"), "the search finds them, and only them: {:?}", said(&out));

    // Picked, their page has Erase their data. Their whole key is not here until it is needed: the press asks for it,
    // and the confirm opens with it.
    state.servers.server_settings_members.picked = member_rows::listed(state, "walker 8999").first().cloned();
    for _ in 0..3 {
        frame(ctx, theme, state);
    }
    let out = frame(ctx, theme, state);
    let action = at(&out, crate::net::admin_erase::action_label()).unwrap_or_else(|| panic!("the action is on their page: {:?}", said(&out))).center();
    let press = |pressed| egui::Event::PointerButton { pos: action, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    for events in [vec![egui::Event::PointerMoved(action)], vec![press(true)], vec![press(false)]] {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), Vec2::new(1400.0, 6000.0))), events, ..Default::default() };
        let _ = drawn(ctx, theme, state, input);
    }
    assert!(state.identity.admin_erase.confirm.is_none());
    on_key(state, &json!({ "type": "member_key", "id": id_of(&key(8999)), "public_key": key(8999) }));
    let confirm = state.identity.admin_erase.confirm.clone().expect("the confirm opens");
    assert_eq!((confirm.target, confirm.name.as_str()), (key(8999), "Walker 8999"));

    state.identity.admin_erase.member_search = "nobody".into();
    frame(ctx, theme, state);
    asks(state, now() + std::time::Duration::from_secs(1));
    on_page(state, &page("nobody", 0, 0..0, false));
    let out = frame(ctx, theme, state);
    assert!(exact(&out, t("server_settings.members.none_found")), "nothing found says so: {:?}", said(&out));
    assert!(exact(&out, "Walker 8999"), "and the one picked stays shown");
}

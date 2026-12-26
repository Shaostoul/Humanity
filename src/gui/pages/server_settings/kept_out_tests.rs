// Child of pages/server_settings/kept_out.rs: the two lists, and the way back for each in them.

use super::*;
use crate::gui::pages::apps::tests::exact;
use crate::gui::pages::server_settings::contents::tests::{connected_as, frames, said};
use crate::relay::storage::{BannedUser, GameBan, MutedUser};

/// EACH IS IN THE LIST WITH THEIR NAME AND SINCE WHEN, and one press gives it back, to that very key.
/// Seen red 2026-12-25 with the day written in numbers, and with a ban lifted by the message that unmutes.
#[test]
fn a_press_gives_it_back() {
    let (mut p, sent) = connected_as("admin", Vec2::new(1600.0, 1600.0));
    p.state.servers.server_settings_page.topic = "muted".into();
    let out = p.settled();
    assert!(exact(&out, t("server_settings.kept_out.muted_nobody")) && exact(&out, t("server_settings.kept_out.banned_nobody")), "{:?}", said(&out));
    assert_eq!(frames(&sent, "muted_list_request").len(), 1, "the server is asked who they are, once");

    let when = 1_760_000_000_000;
    p.state.chat.chat_muted_users = vec![MutedUser { public_key: "a1".into(), name: "Ann".into(), muted_at: when }];
    p.state.chat.chat_banned_users = vec![BannedUser { public_key: "b2".into(), name: String::new(), banned_at: 0 }];
    let out = p.settled();
    let since = tf("server_settings.kept_out.since", &[("when", &day(when))]);
    assert!(exact(&out, "Ann") && exact(&out, &since), "{:?}", said(&out));
    let nameless = t("server_settings.kept_out.no_name");
    assert!(exact(&out, nameless), "one from before the server kept names with a ban: {:?}", said(&out));

    p.press(t("server_settings.kept_out.unmute"));
    let told = frames(&sent, "unmute");
    assert_eq!((told.len(), told[0]["target"].as_str()), (1, Some("a1")));
    assert_eq!(p.status(), &StatusLine::done(tf("server_settings.kept_out.unmuted", &[("name", &"Ann")])));
    p.press(t("server_settings.kept_out.unban"));
    let told = frames(&sent, "unban");
    assert_eq!((told.len(), told[0]["target"].as_str()), (1, Some("b2")));

    p.state.chat.ws_client = None;
    p.press(t("server_settings.kept_out.unban"));
    assert_eq!(p.status(), &StatusLine::problem(t("server_settings.channels.offline")));
}

/// ONE ROW FOR A PERSON with a phone and a computer, and the press gives both back. Whoever may not play is in the list
/// too, with why.
/// Seen red 2026-12-25 with a row for each device whose name is written otherwise.
#[test]
fn somebody_with_two_devices_is_one_row() {
    let (mut p, sent) = connected_as("admin", Vec2::new(1600.0, 1600.0));
    p.state.servers.server_settings_page.topic = "muted".into();
    let out = p.settled();
    assert!(exact(&out, t("server_settings.kept_out.game_nobody")), "{:?}", said(&out));
    assert_eq!(frames(&sent, "game_banned_list_request").len(), 1);

    let ban = |key: &str, name: &str| GameBan { public_key: key.into(), name: name.into(), character_id: None, reason: "Took things".into(), banned_by: String::new(), banned_at: 0 };
    p.state.servers.game_bans = vec![ban("a1", "Ann"), ban("a2", "ann"), ban("c3", ""), ban("c4", "")];
    let out = p.settled();
    let times = |words: &str| said(&out).iter().filter(|w| w.as_str() == words).count();
    assert_eq!((times("Ann"), times("ann")), (1, 0), "{:?}", said(&out));
    assert_eq!(times(t("server_settings.kept_out.no_name")), 2, "nobody knows whether these two are one");
    assert_eq!(times("Took things"), 3);
    p.press(t("server_settings.kept_out.game_back"));
    let told: Vec<_> = frames(&sent, "game_unban").iter().map(|f| f["target"].as_str().unwrap_or_default().to_string()).collect();
    assert_eq!(told, ["a1", "a2"]);
}

/// A MODERATOR sees who is muted, and nothing of who is banned.
/// Seen red 2026-12-25 with a moderator shown who is banned.
#[test]
fn a_moderator_sees_who_is_muted() {
    let (mut p, _sent) = connected_as("mod", Vec2::new(1600.0, 1600.0));
    p.state.servers.server_settings_page.topic = "muted".into();
    let out = p.settled();
    assert!(exact(&out, t("server_settings.kept_out.muted_nobody")) && !exact(&out, t("server_settings.kept_out.banned_nobody")), "{:?}", said(&out));
}

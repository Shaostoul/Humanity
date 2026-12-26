// Child of pages/server_settings/kept_out.rs: the two lists, and the way back for each in them.

use super::*;
use crate::gui::pages::apps::tests::exact;
use crate::gui::pages::server_settings::contents::tests::{connected_as, frames, said};
use crate::relay::storage::{BannedUser, MutedUser};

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

/// A MODERATOR sees who is muted, and nothing of who is banned.
/// Seen red 2026-12-25 with a moderator shown who is banned.
#[test]
fn a_moderator_sees_who_is_muted() {
    let (mut p, _sent) = connected_as("mod", Vec2::new(1600.0, 1600.0));
    p.state.servers.server_settings_page.topic = "muted".into();
    let out = p.settled();
    assert!(exact(&out, t("server_settings.kept_out.muted_nobody")) && !exact(&out, t("server_settings.kept_out.banned_nobody")), "{:?}", said(&out));
}

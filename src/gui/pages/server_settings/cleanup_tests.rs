// Child of pages/server_settings/cleanup.rs: what empties a channel asks first, says which, and says what came of it.

use super::*;
use crate::gui::pages::apps::tests::exact;
use crate::gui::pages::server_settings::contents::tests::{connected_as, frames, said, Shown};
use egui::Vec2;

fn at_topic(role: &str, topic: &str) -> (Shown, std::sync::mpsc::Receiver<String>) {
    let (mut p, sent) = connected_as(role, Vec2::new(1600.0, 2200.0));
    p.state.chat.chat_active_channel = "garden".into();
    p.state.servers.server_settings_page.topic = topic.into();
    (p, sent)
}

/// ONE CHANNEL IS EMPTIED AFTER A YES, the one it names: the one open in Chat, until another is picked.
/// Seen red 2026-12-25 with the first press doing it.
#[test]
fn a_channel_is_emptied_after_a_yes() {
    let (mut p, _sent) = at_topic("admin", "cleanup");
    let empty = |name: &str| tf("server_settings.cleanup.one_button", &[("name", &name)]);
    p.press(&empty("garden"));
    let sure = tf("server_settings.cleanup.one_sure", &[("name", &"garden")]);
    assert!(exact(&p.settled(), &sure) && p.asked("maintenance.wipe").is_empty(), "it asks: {:?}", said(&p.settled()));

    // Another channel is picked: the question was about the other one.
    p.press("# garden");
    p.press("# global");
    let out = p.settled();
    assert!(!exact(&out, &sure) && exact(&out, &empty("global")), "{:?}", said(&out));
    p.press(&empty("global"));
    p.press(t("server_settings.cleanup.one_yes"));
    assert_eq!(p.asked("maintenance.wipe"), [(json!({ "channel": "global" }), Some("WIPE".into()))]);
    p.answer("maintenance.wipe", Ok(json!({ "gone": 41 })));
    assert_eq!(p.status(), &StatusLine::done(tn("server_settings.cleanup.one_done", 41, &[("name", &"global")])));
}

/// ALL OF THEM TOO, with the registry's own word; and names nobody uses, which says how many.
/// Seen red 2026-12-25 with no word for "none were unused".
#[test]
fn every_channel_and_the_unused_names() {
    let (mut p, _sent) = at_topic("admin", "cleanup");
    p.press(t("server_settings.cleanup.names_button"));
    assert_eq!(p.asked("maintenance.names_cleanup"), [(json!({}), None)]);
    p.answer("maintenance.names_cleanup", Ok(json!({ "freed": 0 })));
    assert_eq!(p.status(), &StatusLine::done(t("server_settings.cleanup.names_none")));
    p.press(t("server_settings.cleanup.names_button"));
    p.answer("maintenance.names_cleanup", Ok(json!({ "freed": 1 })));
    assert_eq!(p.status(), &StatusLine::done(tn("server_settings.cleanup.names_done", 1, &[])));

    p.state.servers.server_settings_confirm_action = Some("wipe-all".into());
    assert!(exact(&p.settled(), t("server_settings.cleanup.all_sure")));
    p.press(t("server_settings.cleanup.all_yes"));
    assert_eq!(p.asked("maintenance.wipe_all"), [(json!({}), Some("WIPE ALL".into()))]);
}

/// A MODERATOR PINS A CHANNEL'S NEWEST MESSAGE, in the channel they pick, and it says so; without a connection it says
/// that nothing was sent.
/// Seen red 2026-12-25 with a pin said to be done while nobody was connected.
#[test]
fn a_moderator_pins_the_newest_message() {
    let (mut p, sent) = at_topic("mod", "channels");
    p.press(t("server_settings.channels.pin_newest"));
    let told = frames(&sent, "chat");
    assert_eq!((told.len(), told[0]["content"].as_str(), told[0]["channel"].as_str()), (1, Some("/pin"), Some("garden")), "{told:?}");
    assert_eq!(p.status(), &StatusLine::done(tf("server_settings.channels.pin_asked", &[("name", &"garden")])));
    p.state.chat.ws_client = None;
    p.press(t("server_settings.channels.pin_newest"));
    assert_eq!(p.status(), &StatusLine::problem(t("server_settings.channels.offline")));
}

/// THE DECIDED REPORTS GO AFTER A YES.
/// Seen red 2026-12-25 with the first press doing it.
#[test]
fn the_decided_reports_go_after_a_yes() {
    let (mut p, _sent) = at_topic("admin", "reports");
    p.press(t("server_settings.cleanup.reports"));
    assert!(exact(&p.settled(), t("server_settings.cleanup.reports_sure")) && p.asked("members.reports_clear").is_empty());
    p.press(t("server_settings.cleanup.one_yes"));
    assert_eq!(p.asked("members.reports_clear").len(), 1);
    p.answer("members.reports_clear", Ok(json!({ "gone": 3 })));
    assert_eq!(p.status(), &StatusLine::done(tn("server_settings.cleanup.reports_done", 3, &[])));
}

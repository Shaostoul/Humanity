// Child of pages/server_settings/joining.rs: what Inviting people says of who may join, and the code, drawn headless and
// pressed as an admin or a moderator would. The choice itself is security_tests.rs'.

use super::*;
use crate::gui::areas::servers::StatusLine;
use crate::gui::pages::apps::tests::exact;
use crate::gui::pages::server_settings::contents::tests::{connected_as, said, Shown};
use egui::Vec2;

fn at_inviting(role: &str) -> Shown {
    let (mut p, _sent) = connected_as(role, Vec2::new(1600.0, 1200.0));
    p.state.servers.server_settings_page.topic = "inviting".into();
    p
}

/// WHO MAY JOIN IS SAID WHERE PEOPLE ARE INVITED, once the server has answered, and one press leads to where it is set.
/// Seen red 2026-12-25 with its button leading to Health.
#[test]
fn inviting_says_who_may_join_and_leads_there() {
    let mut p = at_inviting("admin");
    let out = p.settled();
    assert!(exact(&out, t("common.loading")) && !exact(&out, t("server_settings.joining.change")), "nothing is claimed before the answer: {:?}", said(&out));
    assert_eq!(p.asked("registration.status").len(), 1, "asked once");
    p.answer("registration.status", Ok(json!({ "open": true })));
    assert!(exact(&p.settled(), t("server_settings.security.joining.open")), "{:?}", said(&p.settled()));
    p.press(t("server_settings.joining.change"));
    assert_eq!(p.topic(), "security");
    assert!(exact(&p.settled(), t("server_settings.security.joining.name")));
}

/// HOW IT STANDS, IN WORDS: closed by somebody, closed by the server itself and why, and that a start of the server
/// opens it again.
/// Seen red 2026-12-25 with an open door said to have closed by itself.
#[test]
fn how_it_stands_is_said_whole() {
    let (open, closed) = (t("server_settings.security.joining.open"), t("server_settings.security.joining.closed"));
    let again = t("server_settings.security.joining.restart_opens");
    assert_eq!(says(&json!({ "open": true, "restart_opens": true })), open, "an open door says nothing of a start");
    assert_eq!(says(&json!({ "open": false, "by_itself": false, "restart_opens": false })), closed);
    let said = says(&json!({ "open": false, "by_itself": false, "restart_opens": true }));
    assert!(said.starts_with(closed) && said.ends_with(again), "{said}");
    assert_eq!(says(&json!({ "open": false, "by_itself": true })), t("server_settings.security.joining.by_itself"));
    assert!(!closed_itself(&json!({ "open": true, "by_itself": true })));
}

/// A MODERATOR MAKES A CODE AND SEES IT HERE, with how long it lasts; who may join is not theirs to set.
/// Seen red 2026-12-25 with the code read from another field.
#[test]
fn a_code_is_shown_where_it_was_asked_for() {
    let mut p = at_inviting("mod");
    assert!(!exact(&p.settled(), t("server_settings.joining.change")) && p.asked("registration.status").is_empty());
    p.press(t("server_settings.joining.make"));
    assert_eq!(p.asked("registration.invite"), [(json!({}), None)]);
    p.answer("registration.invite", Ok(json!({ "code": "FROG-42", "hours": 24 })));
    let out = p.settled();
    assert!(exact(&out, "FROG-42") && exact(&out, &tf("server_settings.joining.code_lasts", &[("hours", &24)])), "{:?}", said(&out));
    assert!(exact(&out, t("server_settings.joining.another")));
    p.press(t("server_settings.joining.another"));
    p.answer("registration.invite", Err("Wait a minute."));
    assert_eq!(p.status(), &StatusLine::problem("Wait a minute."));
}

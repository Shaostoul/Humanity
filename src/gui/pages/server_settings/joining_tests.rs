// Child of pages/server_settings/joining.rs: the switch and the code, drawn headless and pressed as an admin would.

use super::*;
use crate::gui::areas::servers::StatusLine;
use crate::gui::pages::apps::tests::exact;
use crate::gui::pages::server_settings::contents::tests::{connected_as, said, Shown};
use egui::Vec2;

fn at_joining(role: &str) -> Shown {
    let (mut p, _sent) = connected_as(role, Vec2::new(1600.0, 1200.0));
    p.state.servers.server_settings_page.topic = "joining".into();
    p
}

/// THE SWITCH SAYS HOW IT STANDS, which the server is asked first, and turns it over. It shows what the server has, not
/// what was pressed.
#[test]
fn the_switch_says_how_it_stands_and_turns_it_over() {
    let mut p = at_joining("admin");
    let out = p.settled();
    assert!(exact(&out, t("common.loading")) && !exact(&out, t("server_settings.joining.open")), "nothing is claimed before the answer: {:?}", said(&out));
    assert_eq!(p.asked("registration.status").len(), 1, "asked once");
    p.answer("registration.status", Ok(json!({ "open": true, "by_itself": false, "restart_opens": true })));
    let out = p.settled();
    assert!(exact(&out, t("server_settings.joining.on")) && !exact(&out, t("server_settings.joining.restart_opens")), "{:?}", said(&out));

    p.press(t("server_settings.joining.open"));
    assert_eq!(p.asked("registration.open"), [(json!({ "open": false }), None)]);
    assert!(exact(&p.settled(), t("server_settings.joining.on")), "still open until the server says otherwise");
    p.answer("registration.open", Ok(json!({ "open": false, "by_itself": false, "restart_opens": true })));
    let out = p.settled();
    assert!(exact(&out, t("server_settings.joining.off")) && exact(&out, t("server_settings.joining.restart_opens")), "{:?}", said(&out));
    assert_eq!(p.status(), &StatusLine::done(t("server_settings.joining.closed")));
}

/// WHEN THE SERVER CLOSED IT BY ITSELF, it says so and why.
#[test]
fn a_server_that_closed_by_itself_says_so() {
    let mut p = at_joining("admin");
    p.settled();
    p.answer("registration.status", Ok(json!({ "open": false, "by_itself": true, "restart_opens": false })));
    let out = p.settled();
    assert!(exact(&out, t("server_settings.joining.closed_by_itself")) && !exact(&out, t("server_settings.joining.off")), "{:?}", said(&out));
}

/// A MODERATOR MAKES A CODE AND SEES IT HERE, with how long it lasts; the switch is not theirs.
#[test]
fn a_code_is_shown_where_it_was_asked_for() {
    let mut p = at_joining("mod");
    assert!(!exact(&p.settled(), t("server_settings.joining.open")) && p.asked("registration.status").is_empty());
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

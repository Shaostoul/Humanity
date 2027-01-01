// Child of pages/server_settings/security.rs: the topic drawn headless on a server that has answered, and pressed as
// its owner or an admin would.

use egui::Vec2;

use super::*;
use crate::gui::widgets::icons;
use crate::gui::pages::apps::tests::{at, exact};
use crate::gui::pages::server_settings::contents::tests::{connected_as, said, Shown};
use crate::gui::pages::server_settings::topics::{self, Who};
use crate::gui::widgets::tint_section::texts_at;

const DESKTOP: Vec2 = Vec2::new(1800.0, 1400.0);
const PHONE: Vec2 = Vec2::new(412.0, 4000.0);

/// Somebody of this `role` at Security, on a server that has said nothing yet.
fn at_security(role: &str, size: Vec2) -> Shown {
    let (mut p, _sent) = connected_as(role, size);
    p.state.servers.server_settings_page.topic = "security".into();
    p.state.chat.reports.held.requested = true;
    p
}

fn person(name: &str, role: &str) -> Value {
    json!({ "name": name, "id": format!("id of {name}{role}"), "role": role, "online": false })
}

/// The same once it has answered: anybody may join, the protection wakes up by itself, nothing is linked, nobody is
/// kept out, everybody with powers has a name, and Ann takes over from the owner one day.
fn well(role: &str, size: Vec2) -> Shown {
    let mut p = at_security(role, size);
    p.settled();
    p.answer("registration.status", Ok(json!({ "open": true, "by_itself": false, "restart_opens": false })));
    p.answer("flood.status", Ok(flood_with("auto", false)));
    p.answer("federation.list", Ok(json!({ "peers": [], "channels": [] })));
    p.answer("members.powers", Ok(json!({ "people": [person("Zed", "owner"), person("Bob", "admin"), person("Cy", "mod"), person("Di", "moderator")] })));
    p.state.servers.admin_console.log = Some(Vec::new());
    p.state.chat.reports.held.list = Some(crate::net::held::HeldList { successor: Some(crate::net::owner::Successor { key: "a1".repeat(32), name: "Ann".into() }), ..Default::default() });
    p
}

fn flood_with(switch: &str, awake: bool) -> Value {
    json!({ "attack": { "on": awake, "why": "" }, "slots": {}, "counts": {}, "settings": { "attack": switch, "new_accounts_most_per_hour": 100, "allowances": {} } })
}

/// The one sentence on top.
fn on_top(p: &mut Shown) -> String {
    let out = p.settled();
    let all = ["well", "bare", "asking"].map(|k| t_dyn(&format!("server_settings.security.{k}")).to_string());
    let look = |n: i64| tn("server_settings.security.look", n, &[("n", &n)]);
    let found: Vec<String> = all.into_iter().chain((1..9).map(look)).filter(|w| exact(&out, w)).collect();
    assert_eq!(found.len(), 1, "one sentence on top: {found:?} of {:?}", said(&out));
    found[0].clone()
}

/// EVERY LINE OF THE DATA FILE SAYS HOW IT STANDS: it has its picture, its name and, with a button, the button's word;
/// once the server has answered it says something, and before that it claims nothing. Both halves are there, with what
/// they are about.
/// Seen red 2026-12-25 with "nobody is muted" said before the server was asked.
#[test]
fn every_line_says_how_it_stands() {
    let mut p = well("owner", DESKTOP);
    let out = p.settled();
    let fresh = at_security("owner", DESKTOP);
    let halves = topics::read().security;
    assert_eq!(halves.iter().map(|h| h.id.as_str()).collect::<Vec<_>>(), ["outside", "inside"]);
    for half in &halves {
        assert!(exact(&out, half.name()) && exact(&out, half.about()), "{}: {:?}", half.id, said(&out));
        for line in &half.lines {
            assert!(icons::named(&line.icon).is_some(), "{}: its picture", line.id);
            let words = now(&p.state, &line.id).unwrap_or_else(|why| panic!("{}: nothing is said: {why:?}", line.id)).1;
            assert!(!words.is_empty() && exact(&out, line.name()) && exact(&out, &words), "{}: {words:?} in {:?}", line.id, said(&out));
            assert!(line.topic.is_empty() || exact(&out, line.go()), "{}: its button", line.id);
            // (The settings have come: the page shows nothing at all before them.)
            if line.id != "files" {
                assert_eq!(now(&fresh.state, &line.id), Err(None), "{}: before the answer it claims nothing", line.id);
            }
        }
    }
    assert_eq!(now(&p.state, "powers"), Ok((Level::Good, "1 owner, 1 admin, 2 moderators".into())), "both spellings of moderator");
}

/// ONE SENTENCE ON TOP SAYS WHETHER ANYTHING WANTS A LOOK. It never says all is well before the server has answered,
/// nor while the protection is off, nor when something could not be read.
/// Seen red 2026-12-25 with the protection off counted among what wants a look.
#[test]
fn one_sentence_says_how_safe_it_is() {
    let one = tn("server_settings.security.look", 1, &[("n", &1)]);
    assert_eq!(on_top(&mut at_security("owner", DESKTOP)), t("server_settings.security.asking"));
    let mut p = well("owner", DESKTOP);
    assert_eq!(on_top(&mut p), t("server_settings.security.well"));

    p.state.chat.reports.held.list = Some(Default::default());
    assert_eq!(on_top(&mut p), one, "nobody would take over");
    assert_eq!(on_top(&mut well("admin", DESKTOP)), t("server_settings.security.well"), "an admin is not asked to choose somebody");
    p.answer("members.powers", Ok(json!({ "people": [person("Zed", "owner"), person("", "admin")] })));
    assert_eq!(on_top(&mut p), tn("server_settings.security.look", 2, &[("n", &2)]), "and somebody with powers has no name");

    p.answer("flood.status", Ok(flood_with("auto", true)));
    assert_eq!(now(&p.state, "attacks").map(|n| n.0), Ok(Level::Look), "awake now");
    p.answer("flood.status", Ok(flood_with("off", false)));
    assert_eq!(on_top(&mut p), t("server_settings.security.bare"));

    let mut p = well("admin", DESKTOP);
    p.state.servers.admin_console.federation = None;
    p.answer("federation.list", Err("The list could not be read."));
    let out = p.settled();
    assert!(exact(&out, &tf("server_settings.security.failed", &[("why", &"The list could not be read.")])), "{:?}", said(&out));
    assert!(!exact(&out, t("server_settings.security.well")));
}

/// WHO MAY JOIN AND THE PROTECTION ARE SET RIGHT HERE, each by a few choices. A press asks the server, and the line
/// changes when it has answered; what came of it is said under the topic.
/// Seen red 2026-12-25 with the two choices the other way round.
#[test]
fn a_choice_is_asked_of_the_server_and_said() {
    let mut p = well("admin", DESKTOP);
    p.asked("");
    p.press(t("server_settings.security.joining.invited"));
    assert_eq!(p.asked("registration.open"), [(json!({ "open": false }), None)]);
    assert!(exact(&p.settled(), t("server_settings.security.joining.open")), "still open until the server says otherwise");
    p.answer("registration.open", Ok(json!({ "open": false, "by_itself": false, "restart_opens": false })));
    assert!(exact(&p.settled(), t("server_settings.security.joining.closed")), "{:?}", said(&p.settled()));
    assert_eq!(p.status(), &crate::gui::areas::servers::StatusLine::done(t("server_settings.joining.closed")));

    p.press(t("flood.switch_off"));
    assert_eq!(p.asked("flood.attack"), [(json!({ "switch": "off" }), None)]);
    p.answer("flood.attack", Ok(flood_with("off", false)));
    assert!(exact(&p.settled(), t("server_settings.security.attacks.off")), "{:?}", said(&p.settled()));
    p.press(t("flood.switch_off"));
    assert!(p.asked("flood.attack").is_empty(), "the one that holds now asks for nothing");
}

/// EVERY BUTTON LEADS TO A PLACE ITS PERSON SEES, where the thing is set: its topic, and in it a part that names the
/// setting. "See and change" shows those with powers only.
/// Seen red 2026-12-25 with everybody listed where only those with powers should be.
#[test]
fn every_button_leads_to_where_it_is_set() {
    let file = topics::read();
    for line in file.security.iter().flat_map(|h| &h.lines).filter(|l| !l.topic.is_empty()) {
        let role = if line.who == Who::Owner { "owner" } else { "admin" };
        let seen = file.seen_by(role);
        let topic = seen.iter().flat_map(|(_, topics)| topics).find(|t| t.id == line.topic).unwrap_or_else(|| panic!("{}: a {role} sees {}", line.id, line.topic));
        if let Some((part, words)) = line.at() {
            assert!(topic.parts_for(role).any(|p| p.id == part && p.settings_for(role).any(|k| t_dyn(k) == words)), "{}: {part} names {words:?}", line.id);
        }
    }
    let mut p = well("admin", DESKTOP);
    p.press(t("server_settings.security.powers.go"));
    assert_eq!(p.topic(), "members");
    let out = p.settled();
    assert!(exact(&out, "Zed") && exact(&out, "Di") && !exact(&out, "Me"), "those with powers, and nobody else: {:?}", said(&out));
}

/// AN ADMIN HAS NO LINE ABOUT THE OWNER'S KEY, and a moderator no such topic at all.
/// Seen red 2026-12-25 with an admin shown the owner's line.
#[test]
fn everybody_has_their_own_lines() {
    let owners = t("server_settings.security.successor.name");
    assert!(exact(&well("owner", DESKTOP).settled(), owners));
    assert!(!exact(&well("admin", DESKTOP).settled(), owners));
    let mut p = at_security("mod", DESKTOP);
    let out = p.settled();
    assert!(!exact(&out, t("server_settings.topics.security.about")) && p.asked("members.powers").is_empty(), "{:?}", said(&out));
}

/// THE TWO HALVES stand beside each other where there is room, and on a phone under each other, each button under its
/// line's words and nothing past the window's edge.
/// Seen red 2026-12-25 with the halves under each other at every width.
#[test]
fn the_halves_share_a_wide_window_and_stack_on_a_phone() {
    let (outside, inside) = (t("server_settings.security.halves.outside.name"), t("server_settings.security.halves.inside.name"));
    let mut p = well("owner", DESKTOP);
    let out = p.settled();
    let place = |out: &egui::FullOutput, words: &str| at(out, words).unwrap_or_else(|| panic!("{words:?} is drawn: {:?}", said(out)));
    assert!(place(&out, inside).left() > place(&out, outside).right() && (place(&out, inside).top() - place(&out, outside).top()).abs() < 1.0);
    let mut p = well("owner", PHONE);
    let out = p.settled();
    assert!(place(&out, inside).top() > place(&out, t("server_settings.security.linked.name")).bottom(), "under the whole first half");
    let (go, words) = (place(&out, t("server_settings.security.powers.go")), place(&out, "1 owner, 1 admin, 2 moderators"));
    assert!(go.top() > words.bottom() && go.left() >= words.left(), "the button is under the words, and begins where they do: {go:?} {words:?}");
    for line in topics::read().security.iter().flat_map(|h| &h.lines) {
        for words in [line.name().to_string(), now(&p.state, &line.id).expect("answered").1] {
            for r in texts_at(&out, &words) {
                assert!(r.left() >= 0.0 && r.right() <= PHONE.x, "{}: {words:?} at {r:?}", line.id);
            }
        }
    }
}

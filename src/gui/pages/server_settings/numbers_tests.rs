// Child of pages/server_settings/numbers.rs: the numbers of the server's topics, typed and saved as an admin would.

use super::*;
use crate::gui::pages::apps::tests::exact;
use crate::gui::pages::server_settings::contents::tests::{connected_as, said, Shown};
use crate::gui::pages::server_settings::{flood, traffic, world_line};
use egui::Vec2;

/// Every form of numbers there is: the action its Save runs, and its numbers.
fn forms() -> [(&'static str, &'static [Number]); 5] {
    [("line.set", &world_line::PEOPLE), ("line.set", &world_line::MORE), ("flood.limits", &flood::LIMITS), ("flood.allowance", &flood::ALLOWANCE), ("traffic.set", &traffic::NUMBERS)]
}

/// Waiting line, with room for 200 people.
fn at_the_line() -> Shown {
    let (mut p, _sent) = connected_as("admin", Vec2::new(1600.0, 2200.0));
    p.state.servers.server_settings_page.topic = "line".into();
    p.state.servers.admin_console.line = Some(json!({ "in_world": 3, "waiting": 0, "rules": { "who": "verified", "people": 200, "turn_seconds": 60 } }));
    p
}

/// A NUMBER IS SAVED WITH ONE PRESS AND PUT BACK WITH ONE: only what was typed goes, the page says what is not saved
/// yet, and after the Save the old number is a press away.
/// Seen red 2026-12-25 with nothing kept from before the Save.
#[test]
fn only_what_was_typed_is_sent_and_one_press_takes_it_back() {
    let mut p = at_the_line();
    let out = p.settled();
    assert!(exact(&out, t("numbers.people")) && exact(&out, t("save_row.all_saved")), "what is counted, and nothing to save: {:?}", said(&out));
    p.type_at("200", "250");
    let out = p.settled();
    assert!(exact(&out, "250") && !exact(&out, t("save_row.all_saved")), "{:?}", said(&out));
    assert!(unsaved(&p.state, "line.set") && p.asked("line.set").is_empty(), "typing sends nothing");

    p.press(t("common.save"));
    assert_eq!(p.asked("line.set"), [(json!({ "people": 250 }), None)]);
    p.answer("line.set", Ok(json!({ "in_world": 3, "waiting": 0, "rules": { "people": 250, "turn_seconds": 60 } })));
    assert!(!unsaved(&p.state, "line.set"), "the server has it");

    p.press(t("save_row.put_back"));
    assert_eq!(p.asked("line.set"), [(json!({ "people": 200 }), None)], "as it was before the Save");
}

/// WHAT IS TYPED AND NOT SAVED IS DROPPED with the same button, and nothing is sent.
/// Seen red 2026-12-25 with what was typed kept after the server's answer.
#[test]
fn what_was_not_saved_is_dropped() {
    let mut p = at_the_line();
    p.type_at("200", "7");
    p.press(t("save_row.put_back"));
    let out = p.settled();
    assert!(exact(&out, "200") && !exact(&out, "7"), "{:?}", said(&out));
    assert!(p.asked("line.set").is_empty());
}

/// NO NUMBER IS TYPED THAT THE SERVER REFUSES: every box knows its least and its most from the registry, and one that
/// may be 0 says what 0 means there.
/// Seen red 2026-12-25 with a box one longer than the registry's.
#[test]
fn every_box_goes_as_far_as_the_registry_lets_it() {
    for (action, numbers) in forms() {
        let of = crate::relay::admin::find(action).unwrap_or_else(|| panic!("{action} is in the registry"));
        for n in numbers {
            let input = of.inputs.iter().find(|i| i.name == n.field).unwrap_or_else(|| panic!("{action} takes {}", n.field));
            assert!(input.min.is_some() && input.max.is_some(), "{action} {}: how far it goes", n.field);
            assert_eq!(bounds(action, n.field), (input.min.unwrap(), input.max.unwrap()));
            // A plain amount may be 0 without a word: gigabytes used so far, newcomers a minute.
            let plain = ["used_gb", "sign_ins_per_minute_per_address", "attack_sign_ins_per_minute"].contains(&n.field);
            assert!(input.min != Some(0) || !n.zero.is_empty() || plain, "{action} {}: 0 is allowed, and nothing says what it means", n.field);
        }
    }
    let mut p = at_the_line();
    p.type_at("200", "99999999");
    let most = bounds("line.set", "people").1;
    assert!(exact(&p.settled(), &most.to_string()), "it stops at {most}: {:?}", said(&p.settled()));
}

/// 0 IS SAID IN A WORD where it is no small number: "means no limit" stands there in place of "GB a month".
/// Seen red 2026-12-25 with 0 written as a number.
#[test]
fn nought_is_said_in_a_word() {
    let (mut p, _sent) = connected_as("admin", Vec2::new(1600.0, 2200.0));
    p.state.servers.server_settings_page.topic = "traffic".into();
    let month = |gb: i64| Some(json!({ "used_gb": 12.0, "ends": "2027-01-01", "rules": { "allowance_gb": gb, "begins_on": 1 } }));
    p.state.servers.admin_console.traffic = month(3000);
    let out = p.settled();
    assert!(exact(&out, t("numbers.gb_month")) && !exact(&out, t("numbers.no_limit")), "{:?}", said(&out));
    p.state.servers.admin_console.traffic = month(0);
    let out = p.settled();
    assert!(!exact(&out, t("numbers.gb_month")) && exact(&out, t("numbers.no_limit")), "{:?}", said(&out));
}

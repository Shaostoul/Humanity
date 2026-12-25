// Child of theme/people.rs (#[path]): the colours of people's names and pictures. Both seen red 2026-12-25 with
// names in the picture's own color, whatever they stand on.

use super::*;
use crate::gui::theme::share;

fn hex(text: &str) -> Color32 { Color32::from_hex(text).expect("a colour") }

/// THE APP AND THE WEBSITE DRAW THE SAME COLOURS: how light names are on each fixture's grounds, and the
/// names and pictures of eight hues, one step of 255 apart at most.
#[test]
fn names_and_pictures_are_the_websites() {
    let fx: serde_json::Value = serde_json::from_str(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/person-colors-v1.json"))).expect("the fixture");
    let drawn = fx["drawn"].as_array().expect("its cases");
    assert!(drawn.len() >= 6);
    for case in drawn {
        let what = &case["what"];
        let mut theme = Theme::as_shipped().clone();
        theme.person_strength = case["strength"].as_f64().expect("a number") as f32;
        theme.person_light = case["light"].as_f64().expect("a number") as f32;
        let grounds: Vec<Color32> = case["grounds"].as_array().expect("grounds").iter().map(|g| hex(g.as_str().expect("a colour"))).collect();
        let people = theme.people_on(&grounds);
        assert!((people.name - case["name_light"].as_f64().expect("a number")).abs() < 1e-6, "{what}: names are {} light", people.name);
        for k in 0..8usize {
            let hue = (k * 45) as u16;
            for (of, mine, theirs) in [("name", people.name(hue), &case["names"][k]), ("picture", people.picture(hue), &case["pictures"][k])] {
                let there = hex(theirs.as_str().expect("a colour"));
                let apart = mine.to_array().iter().zip(there.to_array()).map(|(a, b)| a.abs_diff(b)).max().unwrap_or(0);
                assert!(apart <= 1, "{what}: the {of} of hue {hue} is {mine:?}, the website's {there:?}");
            }
        }
    }
}

/// EVERY NAME CAN BE READ, IN EVERY READY-MADE THEME, light ones too: WCAG's 4.5 to 1 for all 360 hues, here and
/// offline, on everything a name stands on. And they are colours: no two of the eight round the circle look alike.
#[test]
fn every_name_can_be_read_in_every_theme() {
    let made = share::all();
    assert!(made.iter().any(|m| m.worn.look.is_light()) && made.len() >= 6);
    for one in made.iter() {
        let (id, look) = (&one.id, &one.worn.look);
        let page = [
            ("the page", look.bg_primary()), ("a striped row", look.row_stripe()), ("a window", look.bg_secondary()), ("what is pointed at", look.bg_tertiary()),
            ("a card", look.bg_card()), ("a panel", look.bg_panel()), ("the side", look.bg_sidebar()), ("the side's darker part", look.bg_sidebar_dark()),
        ];
        let rows = [("a direct message", look.dm_row_bg()), ("one pointed at", look.dm_row_hover())];
        for (people, grounds) in [(look.people(), &page[..]), (look.people_on(&[look.dm_row_bg(), look.dm_row_hover()]), &rows[..])] {
            for hue in 0..360 {
                for (ground, on) in grounds {
                    for (who, ink) in [("a name", people.name(hue)), ("somebody offline", people.away(hue))] {
                        let seen = Theme::contrast(ink, *on);
                        assert!(seen >= 4.5, "{id}: {who} of hue {hue} on {ground} is {seen:.2} to 1");
                    }
                }
                let letter = Theme::contrast(Theme::ink_on(people.picture(hue)), people.picture(hue));
                assert!(letter >= 4.5, "{id}: the letter on the picture of hue {hue} is {letter:.2} to 1");
            }
            for (a, b) in (0..8).flat_map(|a| (0..a).map(move |b| (a * 45, b * 45))) {
                let (x, y) = (people.name(a).to_array(), people.name(b).to_array());
                let apart: u32 = x.iter().zip(y).map(|(x, y)| u32::from(x.abs_diff(y))).sum();
                assert!(apart >= 40, "{id}: hues {a} and {b} are {x:?} and {y:?}");
            }
        }
    }
}

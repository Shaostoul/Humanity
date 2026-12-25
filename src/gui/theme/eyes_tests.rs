//! The sets of colours for colour-blind eyes (eyes.rs), and what becomes of one when a theme is put on.

use super::*;
use crate::gui::theme::share::{is_on, values_of};

fn file() -> Vec<Set> {
    parse(&std::fs::read(format!("{}/data/{FILE}", env!("HUMANITY_REPO_ROOT"))).expect("the sets")).expect("they read")
}

/// EVERY SET KEEPS ITS COLOURS APART TO THE EYES IT IS FOR, on a dark page and a light one: the eight of a
/// chart, all of them against each other, the four messages', the maps' lines, the map of homes and the Roadmap's path; and each stands out from
/// the page. Red and green look alike to the eyes they are named for, so the simulation does what it says.
#[test]
fn a_set_keeps_its_colours_apart_to_its_eyes() {
    let (red, green) = (Color32::from_rgb(0xc8, 0x50, 0x32), Color32::from_rgb(0x82, 0x78, 0x28)); // theme-exempt: two colours of the simulation's own check
    assert!(apart(red, green, Eyes::Full) > 3.0 * apart(red, green, Eyes::Deutan), "{} {}", apart(red, green, Eyes::Full), apart(red, green, Eyes::Deutan));
    assert_eq!(seen(red, Eyes::None).to_array()[..3].iter().collect::<std::collections::BTreeSet<_>>().len(), 1, "no colour is a grey");

    let sets = file();
    let covered: Vec<Eyes> = sets.iter().flat_map(|s| s.eyes.clone()).collect();
    assert!([Eyes::Protan, Eyes::Deutan, Eyes::Tritan, Eyes::None].iter().all(|e| covered.contains(e)), "every kind of eye has a set: {covered:?}");
    for set in &sets {
        let key = format!("theme_page.charts.sets.{}", set.id);
        assert_ne!(humanity_core::i18n::t_dyn(&key), key, "{} has its words", set.id);
        for light in [false, true] {
            let mut look = share::start(light);
            assert_eq!(look.put(set.values(light)), Vec::<String>::new(), "{}: all of it is used", set.id);
            let solid = |c: Color32| { let [r, g, b, _] = crate::gui::theme::unmultiplied(c); Color32::from_rgb(r, g, b) };
            let page = look.bg_panel();
            let messages = [look.success(), look.warning(), look.danger(), look.info()];
            let lines = [look.map_orbit_planet(), look.map_orbit_moon(), look.map_orbit_minor(), look.map_belt(), look.map_belt_outer(), look.map_reference()].map(solid);
            let homes = [look.map_home_free(), look.map_home_taken(), look.map_home_yours(), look.map_home_park(), look.map_home_shared(), look.map_reference()].map(solid);
            let road = [look.map_road_done(), look.map_road_now(), look.map_road_next(), look.map_road_later()].map(solid);
            for eyes in &set.eyes {
                let least = if *eyes == Eyes::None { 7.0 } else { 16.0 };
                for (what, colors) in [("chart", &look.chart_colors()[..]), ("messages", &messages[..]), ("map", &lines[..]), ("homes", &homes[..]), ("road", &road[..])] {
                    let (a, b, far) = closest(colors, *eyes).expect("some");
                    assert!(far >= least, "{} {what}, light {light}: {} and {} are {far:.1} apart to {eyes:?}", set.id, a + 1, b + 1);
                }
            }
            for color in look.chart_colors() {
                assert!(Theme::contrast(color, page) >= 3.0, "{}: {color:?} stands out from the page, light {light}", set.id);
            }
            for color in messages {
                assert!(Theme::contrast(color, page) >= 4.5, "{}: words in {color:?} can be read, light {light}", set.id);
            }
        }
    }
    let said = parse(br##"{"sets":[{"id":"a","eyes":["protan"],"dark":{"chart_9":"#ffffff"},"light":{}}]}"##).err().expect("refused");
    assert!(said.contains("chart_9") && said.contains("\"a\""), "{said}");
}

/// THE APP'S OWN CHART COLOURS are apart to eyes that see every colour, and the page warns the others.
#[test]
fn the_apps_own_chart_colours() {
    for light in [false, true] {
        let look = share::start(light);
        let (a, b, far) = closest(&look.chart_colors(), Eyes::Full).expect("some");
        assert!(far >= TOO_CLOSE, "light {light}: {} and {} are {far:.1} apart", a + 1, b + 1);
        for color in look.chart_colors() {
            assert!(Theme::contrast(color, look.bg_panel()) >= 1.9, "{color:?} shows on the page, light {light}");
        }
        assert!(closest(&look.chart_colors(), Eyes::Deutan).is_some_and(|c| c.2 < TOO_CLOSE), "why there are sets at all");
    }
}

/// A SET IS THE PERSON'S: it stays when they put on another theme, in the colours for that one's page; a
/// theme they send holds none of it, and the ready-made one they have on is still seen to be on. Taken off,
/// its colours are the app's again and nothing else moved.
#[test]
fn a_set_stays_when_a_theme_is_put_on() {
    let mut theme = Theme::as_shipped().clone();
    theme.put_color_set(Some("red_green"));
    assert_eq!(theme.color_set().as_deref(), Some("red_green"));
    assert_eq!(values_of(&theme), Map::new(), "no part of the theme they send");
    let neon = share::all().iter().find(|t| t.id == "neon").map(|t| t.worn.values.clone()).expect("a ready-made theme that names its own messages' colours");
    assert!(neon.contains_key("success"));
    theme.wear(&neon);
    assert_eq!(theme.color_set().as_deref(), Some("red_green"));
    assert!(is_on(&neon, &theme), "neon is on");
    let light = share::all().iter().find(|t| t.id == "light").map(|t| t.worn.values.clone()).expect("the light one");
    let dark = theme.chart_colors();
    theme.wear(&light);
    assert_eq!(theme.color_set().as_deref(), Some("red_green"), "in its colours for a light page");
    assert_ne!(theme.chart_colors(), dark);
    let accent = theme.accent;
    theme.put_color_set(None);
    assert_eq!((theme.color_set(), theme.accent, theme.chart_colors()), (None, accent, share::start(true).chart_colors()));
}

// Child of pages/roadmap.rs (#[path]): the Roadmap drawn and clicked headlessly, from the
// data/roadmap.json that ships: the path of worlds, and the list. No network: the newest three cards
// are put in place as an answer would put them, `started` set so nothing is asked.

use super::flight::{across, first, worlds, Part, Path, Road, World};
use super::list::passes;
use super::*;
use crate::gui::pages::test_clicks::Kit;
use crate::gui::widgets::update_card;
use egui::{pos2, vec2, Event, Key, Rect};
use humanity_core::i18n::t;

/// A state whose three update cards already arrived from the loopback server it names.
fn ready() -> GuiState {
    let mut state = GuiState::default();
    state.servers.server_url = "http://127.0.0.1:9".into();
    let card = |v: &str| update_card::Update { version: v.into(), title: format!("release {v}"), url: crate::relay::front_door::release_page(v), at: 1_797_292_800_000, signed: false };
    state.governance.roadmap.updates = DevlogState {
        cards: vec![card("0.3.0"), card("0.2.0"), card("0.1.0")],
        started: true,
        server: "http://127.0.0.1:9".into(),
        drawn_at: f64::MIN_POSITIVE,
        ..Default::default()
    };
    state
}

/// data/roadmap.json reads, and every status in it is one the filter offers. Seen red 2026-12-17
/// with "future" left out of STATUSES: `"future" is a status the filter knows`.
#[test]
fn the_shipped_roadmap_reads() {
    let map = roadmap().expect("data/roadmap.json reads");
    assert!(!map.themes.is_empty() && !map.now.is_empty(), "themes and the Right now queue");
    assert!(map.summary.total >= map.summary.done && map.summary.total > 0);
    for item in map.now.iter().chain(map.themes.iter().flat_map(|t| t.items.iter())) {
        assert!(STATUSES.contains(&item.status.as_str()), "{:?} is a status the filter knows (roadmap-to-json.js writes only these)", item.status);
        assert!(crate::gui::widgets::icons::named(&item.icon).is_some(), "{}: {:?} is an icon", item.id, item.icon);
        for which in ["name", "line"] {
            assert_ne!(words(&item.id, which), format!("roadmap.items.{}.{which}", item.id), "it has its words");
        }
    }
}

/// Seen red 2026-12-17 with Done letting every item through: `!passes("done", &item("next"))`
/// failed.
#[test]
fn the_filter_passes_only_its_status() {
    let item = |s: &str| Item { status: s.into(), ..Default::default() };
    assert!(passes("all", &item("future")));
    assert!(passes("done", &item("done")));
    assert!(!passes("done", &item("next")));
}

/// The list shows the file's themes, the Right now queue and Recently shipped, each item by its name; a
/// press opens its whole text; a filter hides the items of other statuses and Recently shipped (under
/// any but All and Done); a theme's header folds it; Every update opens the Devlog. Seen red 2026-12-17 against the first draft, whose theme header
/// gave the row's own response a click under its selectable title: "the header folds its theme"
/// failed (the press selected the title's text instead).
#[test]
fn the_list_shows_and_every_control_does_what_it_says() {
    let mut kit = Kit::new(draw);
    // Tall enough for every theme open and Recently shipped (about 200 lines in all): a line past
    // the window's foot is clipped away and could not be found.
    kit.size = egui::vec2(1400.0, 40_000.0);
    let mut state = ready();
    state.prefs.settings.roadmap_list = true;
    let map = roadmap().expect("data/roadmap.json reads");
    let first = &map.themes[0];
    assert!(kit.drawn(&mut state, t("roadmap.title")));
    assert!(kit.drawn(&mut state, &first.title), "the first theme");
    assert!(kit.drawn(&mut state, t("roadmap.now_title")), "Right now");
    assert!(kit.drawn(&mut state, t("roadmap.recent_title")), "Recently shipped under All");
    assert!(kit.drawn(&mut state, "v0.3.0"), "the newest update card");

    // Names that appear once in the whole file, so finding one on screen means this item.
    let all: Vec<&str> = map.now.iter().chain(map.themes.iter().flat_map(|t| t.items.iter())).map(|i| words(&i.id, "name")).collect();
    let once = |name: &str| all.iter().filter(|x| **x == name).count() == 1;
    let one = map.themes.iter().flat_map(|t| t.items.iter()).find(|i| i.status == "done" && once(words(&i.id, "name"))).expect("a done item");
    let done = words(&one.id, "name").to_string();
    assert!(kit.drawn(&mut state, &done) && kit.drawn(&mut state, words(&one.id, "line")) && !kit.drawn(&mut state, &one.text), "its name and its line, not its text");
    kit.click(&mut state, &done);
    assert!(kit.drawn(&mut state, &one.text), "pressed, the whole text");
    kit.click(&mut state, &done);
    assert!(!kit.drawn(&mut state, &one.text), "and folded away again");
    kit.click(&mut state, &status_word("next"));
    assert_eq!(state.governance.roadmap.filter, "next");
    assert!(!kit.drawn(&mut state, &done), "Next hides the done items");
    assert!(!kit.drawn(&mut state, t("roadmap.recent_title")), "and Recently shipped");
    kit.click(&mut state, t("roadmap.filter_all"));
    assert!(kit.drawn(&mut state, &done), "All shows them again");

    // Fold the first theme: its items go, its title stays.
    let item = words(&first.items.iter().find(|i| once(words(&i.id, "name"))).expect("an item of the first theme").id, "name").to_string();
    assert!(kit.drawn(&mut state, &item));
    kit.click(&mut state, &first.title);
    assert!(state.governance.roadmap.folded.contains(&0), "the header folds its theme");
    assert!(kit.drawn(&mut state, &first.title) && !kit.drawn(&mut state, &item), "folded: the title, not the items");
    kit.click(&mut state, &first.title);
    assert!(kit.drawn(&mut state, &item), "and opens it again");

    kit.click(&mut state, t("roadmap.every_update"));
    assert_eq!(state.shell.active_page, crate::gui::GuiPage::Devlog, "Every update opens the Devlog");
}

/// The operator's TV at Font Size 100%, half of it, and a phone: the rooms the path is drawn in.
const ROOMS: [(f32, f32); 5] = [(2464.0, 1130.0), (1920.0, 760.0), (1184.0, 450.0), (700.0, 500.0), (412.0, 580.0)];

/// EVERY WORLD STANDS ON THE PAGE, whatever the window: all of each place is in the room, no two stand on
/// each other, and the path goes from place to place in their order. One world a row on a phone, five at
/// the most on a wide screen.
///
/// Seen red 2026-12-25 with a world twice as large: "2464 x 1130: place 0 at [294.4 264.6], radius 180.79999".
#[test]
fn every_place_stands_clear_in_its_room() {
    for (w, h) in ROOMS {
        let room = Rect::from_min_size(pos2(48.0, 100.0), vec2(w, h));
        let path = Path::new(room, 16.5).unwrap_or_else(|| panic!("{w} x {h} has room"));
        assert_eq!(path.cols, if w < 446.0 { 1 } else { ((w / 222.75) as usize).min(5) }, "{w} wide");
        let at: Vec<_> = (0..path.n()).map(|i| path.place(i as f32).0).collect();
        for (i, p) in at.iter().enumerate() {
            // The one that is chosen is drawn 1.2 times as large.
            assert!(room.contains_rect(Rect::from_center_size(*p, egui::Vec2::splat(2.4 * path.radius))), "{w} x {h}: place {i} at {p:?}, radius {}", path.radius);
            let near = at.iter().skip(i + 1).map(|q| q.distance(*p)).fold(f32::INFINITY, f32::min);
            assert!(near > 2.4 * path.radius, "{w} x {h}: place {i} is {near} from the next");
            let half = path.place(i as f32 + 0.5).0;
            assert!(half.distance(*p) > 0.5 * path.radius, "{w} x {h}: the path goes on from place {i}");
        }
    }
    assert!(Path::new(Rect::from_min_size(pos2(0.0, 0.0), vec2(206.0, 300.0)), 16.5).is_none(), "a phone at 200% has no room");
}

/// THE WEBSITE HAS THE SAME PATH: scripts/tests/fixtures/roadmap-path.json holds the answers both give
/// (scripts/tests/roadmap-path-web.test.js writes and checks the same file).
///
/// Seen red 2026-12-25 with a phone's rows 7 words high, not 6.5: "412 x 580, left: (1, 4), right:
/// (1, 5)".
#[test]
fn the_website_has_the_same_path() {
    let file = concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/roadmap-path.json");
    let rooms: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(file).expect("the shared answers")).expect("JSON");
    let num = |v: &serde_json::Value| v.as_f64().expect("a number") as f32;
    for r in &rooms {
        let (w, h) = (num(&r["w"]), num(&r["h"]));
        let path = Path::new(Rect::from_min_size(pos2(0.0, 0.0), vec2(w, h)), num(&r["body"]));
        if r["none"] == true {
            assert!(path.is_none(), "{w} x {h}: the website has no path there");
            continue;
        }
        let path = path.unwrap_or_else(|| panic!("{w} x {h}: the website has a path there"));
        assert_eq!((path.cols as u64, path.rows as u64), (r["cols"].as_u64().unwrap_or(0), r["rows"].as_u64().unwrap_or(0)), "{w} x {h}");
        let near = |a: f32, b: f32| (a - b).abs() < 0.6;
        assert!(near(path.font, num(&r["font"])) && near(path.radius, num(&r["radius"])), "{w} x {h}: {} {}", path.font, path.radius);
        for p in r["places"].as_array().expect("places") {
            let (at, x, y) = (num(&p[0]), num(&p[1]), num(&p[2]));
            let here = path.place(at).0;
            assert!(near(here.x, x) && near(here.y, y), "{w} x {h}: place {at} is {here:?}, on the website {x} {y}");
        }
        for m in r["moves"].as_array().expect("moves") {
            let n = |i: usize| m[i].as_u64().expect("a world") as usize;
            let mut road = Road { at: n(0) as f32, to: n(0) as f32, ..Default::default() };
            road.show(n(1), &path, 131, true);
            assert_eq!((road.to as usize, path.window(n(1), path.rows / 2, 131)), (n(2), n(3)), "{w} x {h}: to world {} from {}", n(1), n(0));
        }
        for (at, s) in r["straight"].as_array().expect("straight").iter().enumerate() {
            let there = |down| across(&path, 40, at, down).map_or(-1, |i| i as i64);
            assert_eq!((Some(there(true)), Some(there(false))), (s[0].as_i64(), s[1].as_i64()), "{w} x {h}: below and above place {at}");
        }
    }
}

/// UP AND DOWN GO STRAIGHT: the world below is under the one above it, though the rows run to and fro; and
/// from the top row up, as far back as down goes on.
///
/// Seen red 2026-12-25 with down a row's worth of worlds on: "2464 x 1130: from place 0 to 5".
#[test]
fn down_goes_to_the_world_below() {
    for (w, h) in ROOMS {
        let path = Path::new(Rect::from_min_size(pos2(0.0, 0.0), vec2(w, h)), 16.5).expect("room");
        for at in 0..path.n() - path.cols {
            let below = across(&path, 40, at, true).expect("below") - 40;
            let (p, q) = (path.place(at as f32).0, path.place(below as f32).0);
            assert!(q.y > p.y + path.radius && (path.cols == 1 || (q.x - p.x).abs() < 1.0), "{w} x {h}: from place {at} to {below}");
            assert_eq!(across(&path, 40, below, false), Some(40 + at), "and back up");
        }
        assert!(across(&path, 40, 0, false).expect("above") < 40 && across(&path, 0, 0, false).is_none());
    }
}

/// THE PATH'S ORDER: what is done, the oldest first; then what is being built, what is next, what is later.
/// The count of what is done is the file's own.
///
/// Seen red 2026-12-25 with the themes' own order kept: "the parts in order".
#[test]
fn the_worlds_stand_in_the_order_they_come() {
    let map = roadmap().expect("data/roadmap.json reads");
    let all = worlds(&map);
    assert!(all.windows(2).all(|w| w[0].part <= w[1].part), "the parts in order");
    assert_eq!((first(&all, Part::Now), all.len()), (Some(map.summary.done), map.summary.total));
    let number = |w: &World| w.item.version.as_deref().and_then(|v| v.split("v0.").nth(1)).and_then(|v| v.split(|c: char| !c.is_ascii_digit()).next()).and_then(|v| v.parse::<u32>().ok());
    let done: Vec<u32> = all.iter().filter(|w| w.part == Part::Done).filter_map(number).collect();
    assert!(done.len() > 10 && done.windows(2).all(|w| w[0] <= w[1]), "the oldest first: {done:?}");
}

/// THE PATH GLIDES TO WHERE IT WAS SENT AND STOPS THERE; with Reduce motion it is there at once.
#[test]
fn the_path_glides_and_stops() {
    let mut road = Road::default();
    road.go(15, true);
    assert!(road.at == 15.0 && !road.glide(0.016), "there at once");
    road.go(30, false);
    assert_eq!(road.at, 15.0);
    let mut before = road.at;
    for _ in 0..240 {
        let moves = road.glide(1.0 / 60.0);
        assert!(road.at >= before && road.at <= 30.0, "on, never past it");
        before = road.at;
        if !moves {
            break;
        }
    }
    assert!(road.at == 30.0 && !road.glide(0.016), "it stopped, and asks for no more frames");
}

/// The path on the operator's TV at Font Size 200%, without motion.
fn on_the_path() -> (Kit, GuiState) {
    let mut kit = Kit::new(draw);
    kit.size = vec2(1184.0, 624.0);
    let mut state = ready();
    state.prefs.settings.reduce_motion = true;
    (kit, state)
}

fn chosen(state: &GuiState) -> &str {
    state.governance.roadmap.flight.chosen.as_deref().expect("a world is chosen")
}

/// THE PATH, PRESSED: it opens on what is being built; a world pressed is on the card with its plain line;
/// "Read more" opens the whole text in place and Close folds it; the four stretches fly there; "As a list"
/// is the list, kept for next time, and "As a path" leads back.
///
/// Seen red 2026-12-25 with a press on a world only taking the keyboard: "a world pressed is chosen,
/// left: "ship_air", right: "library_guides"".
#[test]
fn the_path_shows_and_every_control_does_what_it_says() {
    let (kit, mut state) = on_the_path();
    let map = roadmap().expect("data/roadmap.json reads");
    let all = worlds(&map);
    let now = first(&all, Part::Now).expect("something is being built");
    let named = |i: usize| words(&all[i].item.id, "name");
    assert!(kit.drawn(&mut state, words(&all[now].item.id, "line")), "the first that is being built, with its line");
    assert_eq!(chosen(&state), all[now].item.id);

    kit.click(&mut state, named(now + 1));
    assert_eq!(chosen(&state), all[now + 1].item.id, "a world pressed is chosen");
    assert!(kit.drawn(&mut state, words(&all[now + 1].item.id, "line")) && !kit.drawn(&mut state, &all[now + 1].item.text));
    kit.click(&mut state, t("roadmap.read_more"));
    assert!(kit.drawn(&mut state, &all[now + 1].item.text), "Read more opens its text");
    kit.click(&mut state, t("roadmap.read_less"));
    assert!(!kit.drawn(&mut state, &all[now + 1].item.text), "Close folds it");

    for (word, part) in [("roadmap.part_next", Part::Next), ("roadmap.part_later", Part::Later), ("roadmap.part_now", Part::Now)] {
        kit.click(&mut state, humanity_core::i18n::t_dyn(word));
        let i = first(&all, part).expect("each stretch has a world");
        assert_eq!(chosen(&state), all[i].item.id, "{word}");
        assert!(kit.drawn(&mut state, named(i)) && kit.drawn(&mut state, named(i + 1)), "{word}: they are on the page");
    }
    kit.click(&mut state, t("roadmap.part_done"));
    assert_eq!(chosen(&state), all[now - 1].item.id, "Done: the newest finished one");

    kit.click(&mut state, t("roadmap.as_list"));
    assert!(state.prefs.settings.roadmap_list && state.prefs.settings_dirty && kit.drawn(&mut state, t("roadmap.now_title")), "the list, and kept");
    kit.click(&mut state, t("roadmap.as_path"));
    assert!(!state.prefs.settings.roadmap_list && kit.drawn(&mut state, t("roadmap.fly_note")), "and the path again");
}

/// THE WHEEL AND THE KEYS: a notch of the wheel is one world, the arrow keys go from world to world and the
/// path follows, Home and End are its ends, Enter reads more and Escape folds it. Nothing moves, nothing is
/// drawn: once the path stands still no frame is asked for.
///
/// Seen red 2026-12-25 with the keys asked only once the path was pressed: "the next world, left:
/// "ship_air", right: "library_guides"".
#[test]
fn the_wheel_and_the_keys_fly_along() {
    let (kit, mut state) = on_the_path();
    kit.settled(&mut state);
    let map = roadmap().expect("data/roadmap.json reads");
    let all = worlds(&map);
    let now = first(&all, Part::Now).expect("something is being built");
    let press = |state: &mut GuiState, key: Key| {
        let one = |pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::default() };
        kit.frame(state, vec![one(true), one(false)]);
        kit.settled(state)
    };
    press(&mut state, Key::ArrowRight);
    assert_eq!(chosen(&state), all[now + 1].item.id, "the next world");
    press(&mut state, Key::ArrowLeft);
    press(&mut state, Key::ArrowLeft);
    assert_eq!(chosen(&state), all[now - 1].item.id, "and back");
    press(&mut state, Key::Enter);
    assert!(kit.drawn(&mut state, &all[now - 1].item.text), "Enter reads more");
    press(&mut state, Key::Escape);
    assert!(!kit.drawn(&mut state, &all[now - 1].item.text), "Escape folds it");
    press(&mut state, Key::End);
    assert_eq!(chosen(&state), all[all.len() - 1].item.id);
    press(&mut state, Key::ArrowDown);
    assert_eq!(chosen(&state), all[all.len() - 1].item.id, "no further than the end");
    press(&mut state, Key::Home);
    assert_eq!((chosen(&state), state.governance.roadmap.flight.road.to), (all[0].item.id.as_str(), 0.0));

    let notch = |down: f32| Event::MouseWheel { unit: egui::MouseWheelUnit::Line, delta: vec2(0.0, -down), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: Default::default() };
    kit.frame(&mut state, vec![Event::PointerMoved(pos2(600.0, 300.0))]);
    kit.frame(&mut state, Vec::new());
    for turns in 1..=3 {
        kit.frame(&mut state, vec![notch(1.0)]);
        assert_eq!(state.governance.roadmap.flight.road.to, turns as f32, "a world a notch");
    }
    kit.frame(&mut state, vec![notch(-9.0)]);
    assert_eq!(state.governance.roadmap.flight.road.to, 0.0, "and no further back than the first");

    // egui itself smooths a turn of the wheel out over a few frames more.
    for _ in 0..5 {
        kit.settled(&mut state);
    }
    let still = kit.settled(&mut state);
    let again = still.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
    assert!(again > std::time::Duration::from_secs(1), "nothing moves, and the next frame is asked for in {again:?}");
}

/// A WINDOW TOO SMALL FOR THE PATH SHOWS THE LIST, without a switch that would lead nowhere; made larger, it
/// is the path again.
///
/// Seen red 2026-12-25 with the list offering the path there: "nobody chose it, and nothing was kept".
#[test]
fn a_small_window_shows_the_list() {
    let (mut kit, mut state) = on_the_path();
    kit.size = vec2(206.0, 3000.0); // as narrow as a phone at 200%, and tall enough that all of the list's top is drawn
    assert!(kit.drawn(&mut state, t("roadmap.title")) && !kit.drawn(&mut state, t("roadmap.fly_note")));
    assert!(kit.drawn(&mut state, t("roadmap.filter_all")), "the list's filter");
    assert!(!kit.drawn(&mut state, t("roadmap.as_path")) && !state.prefs.settings.roadmap_list, "nobody chose it, and nothing was kept");
    kit.size = vec2(1184.0, 624.0);
    assert!(kit.drawn(&mut state, t("roadmap.fly_note")), "the path in a larger window");
}

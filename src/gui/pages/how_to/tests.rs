//! The How-to page's own tests: its words, and what it draws (headless, no GPU).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::gui::theme::load_theme;
use crate::gui::GuiState;
use crate::how_to::runs::{Run, RunStore};
use crate::how_to::view::View;

fn repo() -> PathBuf {
    PathBuf::from(env!("HUMANITY_REPO_ROOT"))
}

/// Every quoted literal in `text` written as `f("key"` or `f('key'`, for each call name in `calls`.
fn called_keys(text: &str, calls: &[&str]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for call in calls {
        for quote in ['"', '\''] {
            let open = format!("{call}({quote}");
            let mut rest = text;
            while let Some(i) = rest.find(&open) {
                // Only a whole call name: not the tail of a longer identifier.
                let before = rest[..i].chars().last();
                let after = &rest[i + open.len()..];
                if let Some(end) = after.find(quote) {
                    if !before.map(|c| c.is_alphanumeric() || c == '_').unwrap_or(false) {
                        out.insert(after[..end].to_string());
                    }
                }
                rest = &rest[i + open.len()..];
            }
        }
    }
    out
}

fn page_sources() -> Vec<(String, String)> {
    let mut out = Vec::new();
    let dir = repo().join("src/gui/pages/how_to");
    for e in std::fs::read_dir(&dir).unwrap().flatten() {
        let p = e.path();
        if p.extension().and_then(|x| x.to_str()) == Some("rs") && p.file_name().and_then(|n| n.to_str()) != Some("tests.rs") {
            out.push((p.display().to_string(), std::fs::read_to_string(&p).unwrap()));
        }
    }
    out.push(("src/gui/pages/how_to.rs".into(), std::fs::read_to_string(repo().join("src/gui/pages/how_to.rs")).unwrap()));
    out
}

/// THE PAGE'S WORDS ARE ALL IN data/how_to/words.json, AND IT HAS NONE THAT NEITHER APP USES. Both
/// apps read the one file (the desktop's w("key"), the website's W('key')), so a key one app adds
/// and the file lacks shows as a bare key on the page, and a word left in the file after both apps
/// stopped using it is a translation nobody needs. A key is used when either app's source names it
/// in quotes (some are picked from a list, `("view_short", ...)`).
#[test]
fn the_pages_words_are_all_in_the_words_file() {
    let words = super::words::parse(&std::fs::read_to_string(repo().join("data/how_to/words.json")).unwrap());
    let web = std::fs::read_to_string(repo().join("web/pages/how-to-app.js")).unwrap();
    let mut called = BTreeSet::new();
    let mut quoted = String::new();
    for (_, text) in page_sources() {
        called.extend(called_keys(&text, &["w", "wf"]));
        quoted.push_str(&text);
    }
    called.extend(called_keys(&web, &["W", "WF"]));
    quoted.push_str(&web);
    // (The top menu's How-to button took this file's "title" until 2026-11-03; its words are the
    // menu's own key now, nav.how_to in data/i18n/en.json, data/gui/navigation.json.)
    let missing: Vec<&String> = called.iter().filter(|k| !words.contains_key(*k)).collect();
    assert!(missing.is_empty(), "keys the page uses that data/how_to/words.json does not have: {missing:?}");
    let unused: Vec<&String> = words.keys().filter(|k| !quoted.contains(&format!("\"{k}\"")) && !quoted.contains(&format!("'{k}'"))).collect();
    assert!(unused.is_empty(), "words neither app uses (take them out of data/how_to/words.json): {unused:?}");
    assert!(called.len() > 30, "the scanner found the calls: {}", called.len());
}

fn ctx_and_state(view: View) -> (egui::Context, GuiState) {
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let mut state = GuiState::default();
    state.tools.how_to.store = RunStore::new(Path::new("target").join("no_such_how_to_runs_test"));
    state.tools.how_to.load_now(&repo().join("data"));
    state.prefs.settings.how_to_view = view;
    (ctx, state)
}

fn drawn(ctx: &egui::Context, state: &mut GuiState) -> Vec<egui::epaint::ClippedShape> {
    let theme = load_theme();
    theme.apply_to_egui(ctx);
    let mut shapes = Vec::new();
    for _ in 0..3 {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1600.0, 6000.0))), ..Default::default() };
        shapes = ctx.run_pass(input, |ctx| super::draw(ctx, &theme, state)).shapes;
    }
    shapes
}

fn has(shapes: &[egui::epaint::ClippedShape], text: &str) -> bool {
    crate::gui::screen_surface::find_text_in_shapes(shapes, text).is_some()
}

/// WHAT THE PAGE DRAWS FOR A LETHAL HOW-TO, IN BOTH VIEWS. The Stop and call box and every
/// serious or lethal safety line are on the page in Short as in Full; Short leaves out a step's
/// reasons and Full shows them.
#[test]
fn short_and_full_both_show_the_safety_and_only_full_the_reasons() {
    for view in [View::Short, View::Full] {
        let (ctx, mut state) = ctx_and_state(view);
        state.tools.how_to.open("mix_ors_packet");
        let shapes = drawn(&ctx, &mut state);
        assert!(has(&shapes, "Stop and call someone if"), "{view:?}: the stop box");
        assert!(has(&shapes, "Use exactly the amount of water the packet says."), "{view:?}: Short shows the lethal line at the step");
        assert!(has(&shapes, "Can kill you if done wrong"), "{view:?}: the hazard in words");
        let reason = "Packets are made for different amounts of water";
        assert_eq!(has(&shapes, reason), view == View::Full, "{view:?}: a step's reason is Full's alone");
    }
}

/// A RUN IN PROGRESS SHOWS WHERE IT IS: Doing now in the rail, "Step n of m", the current step's
/// text, and the problem a No pointed at. Nothing is written: the run is made in memory.
#[test]
fn a_run_in_progress_shows_where_it_is() {
    let (ctx, mut state) = ctx_and_state(View::Full);
    let lib = state.tools.how_to.lib.clone().unwrap();
    let l = lib.find("change_furnace_filter").unwrap();
    let mut run = Run::start(&l.how_to, &l.hash, 1_792_789_331_000);
    run.set_done("power_off", true, 1_792_789_340_000);
    run.answer(&l.how_to, "arrow", false, 1_792_789_350_000);
    state.tools.how_to.runs = vec![run];
    state.tools.how_to.open("change_furnace_filter");
    let shapes = drawn(&ctx, &mut state);
    assert!(has(&shapes, "Doing now"), "the rail lists the open run");
    assert!(has(&shapes, "Step 2 of"), "where the run is");
    assert!(has(&shapes, "No: see what to do"), "the check's answer");
    assert!(has(&shapes, "The arrow on the filter points away from the furnace (or, inside the furnace, away from the blower)."), "its problem");
}

/// NOBODY IS TOLD THEY ARE WHERE THEY ARE NOT (BUG-NEW, seen on the live website 2026-12-25). A guide's
/// stop box said "Where you are (Silverdale, Washington): Kitsap Public Health District", with its
/// telephone number, to every reader in the world. Until a place is chosen the box names the kind of office
/// and how to find it; the office shows to somebody whose place it serves, and to nobody else.
#[test]
fn an_office_shows_only_to_somebody_who_chose_its_place() {
    let (ctx, mut state) = ctx_and_state(View::Full);
    let lib = state.tools.how_to.lib.clone().unwrap();
    let role = |c: &crate::how_to::model::StopAndCall| c.who.as_deref().and_then(|w| w.strip_prefix("role:")).map(str::to_string);
    let calling: Vec<_> = lib.how_tos.iter().filter(|l| l.how_to.stop_and_call.iter().any(|c| role(c).is_some())).collect();
    assert!(calling.iter().any(|l| l.how_to.id == "boil_water_safe"), "the guide it was seen on still names an office");
    let laws = crate::gui::laws::install();
    let kitsap = "Kitsap Public Health District";
    for l in calling {
        state.tools.how_to.open(&l.how_to.id);
        for r in l.how_to.stop_and_call.iter().filter_map(role) {
            let words = lib.roles.get(&r).unwrap_or_else(|| panic!("data/how_to/words.json has no words for {r}"));
            for (place, serves) in [("", false), ("atlantis", false), ("earth", false), ("usa", false), ("wa", false), ("kitsap", true), ("silverdale", true)] {
                state.prefs.settings.place = place.into();
                let shapes = drawn(&ctx, &mut state);
                let office = lib.office(&r, &laws.path_to_root(place));
                assert!(has(&shapes, &words.name), "{place:?}: the office in plain words");
                assert_eq!(has(&shapes, &words.find), office.is_none(), "{place:?}: how to find it, until we know it");
                assert_eq!(has(&shapes, "Where you are ("), office.is_some(), "{place:?}: a place only when it was chosen");
                assert_eq!(has(&shapes, kitsap) && has(&shapes, "360-728-2235"), serves, "{place:?}: Kitsap's office and its number");
                assert!(serves || !(has(&shapes, "Kitsap") || has(&shapes, "Silverdale")), "{place:?}: no town they did not choose");
            }
        }
    }
}

/// The page's choices survive a restart: Short or Full, How this page works, the split, and the place.
#[test]
fn the_pages_settings_survive_a_restart() {
    let mut state = GuiState::default();
    state.prefs.settings.how_to_view = View::Short;
    state.prefs.settings.how_to_how_open = true;
    state.prefs.settings.how_to_layout = vec![0.3, 0.3, 0.4];
    assert_eq!(state.prefs.settings.place, "", "no place until one is chosen");
    state.prefs.settings.place = "kitsap".into();
    let saved = serde_json::to_string(&crate::config::AppConfig::from_gui_state(&state)).unwrap();
    let back: crate::config::AppConfig = serde_json::from_str(&saved).unwrap();
    let mut fresh = GuiState::default();
    back.apply_to_gui_state(&mut fresh);
    assert_eq!(fresh.prefs.settings.how_to_view, View::Short);
    assert!(fresh.prefs.settings.how_to_how_open);
    assert_eq!(fresh.prefs.settings.how_to_layout, vec![0.3, 0.3, 0.4]);
    assert_eq!(fresh.prefs.settings.place, "kitsap");
}

/// THE SEARCH READS PLAIN WORDS (2026-12-22): "diarrhea" found nothing here, because the guide says
/// "diarrhoea", while the website's front page found it. The first how-to listed for each line of
/// tests/fixtures/plain-search-cases.json, which the website's page is held to too.
#[test]
fn what_people_type_finds_the_how_to_for_it() {
    #[derive(serde::Deserialize)]
    struct Cases {
        how_to: Vec<Case>,
    }
    #[derive(serde::Deserialize)]
    struct Case {
        q: String,
        first: Option<String>,
    }
    let cases: Cases = serde_json::from_str(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/plain-search-cases.json"))).unwrap();
    let (_, mut state) = ctx_and_state(View::Full);
    state.tools.plain_words = humanity_core::plain_words::PlainWords::load(&humanity_core::storage::data_dir());
    let lib = state.tools.how_to.lib.clone().unwrap();
    for c in cases.how_to {
        state.tools.how_to.search = c.q.clone();
        let first = super::list::entries(&state, &lib, false).into_iter().find_map(|e| match e {
            super::list::Entry::Written(l) => Some(l.how_to.id.clone()),
            super::list::Entry::Planned(_) => None,
        });
        assert_eq!(first, c.first, "{}", c.q);
    }
}

/// A PERSON IN DANGER MEETS THE GUIDE, NOT "NOTHING HERE MATCHES" (BUG-738, Grok's issue 107): "I want
/// to die" has no how-to and has a guide in the Library, so that guide stands on this page, and a dying
/// basil does not set it off. Every search ends with the way to the whole Library, as the homepage's
/// does; with nothing typed there is nothing to hand over. And a source with no date of its own
/// reads "undated, read <day>", not "dated undated" (BUG-742, issue 113).
#[test]
fn a_search_offers_the_library_and_an_undated_source_reads_cleanly() {
    let (ctx, mut state) = ctx_and_state(View::Full);
    let data = repo().join("data");
    state.tools.library = crate::gui::load_library(&data).sections;
    state.tools.plain_words = humanity_core::plain_words::PlainWords::load(&data);
    let guide = "Mental Health Under Strain";
    let more = |q: &str| humanity_core::i18n::tf("front_door.search_more", &[("q", &q)]);
    assert!(!has(&drawn(&ctx, &mut state), &more("")), "nothing typed, nothing offered");
    state.tools.how_to.search = "I want to die".into();
    let shapes = drawn(&ctx, &mut state);
    assert!(has(&shapes, guide) && has(&shapes, &more("I want to die")), "the guide for it, and the way to the Library");
    assert!(!has(&shapes, super::w("list_empty")), "never 'nothing' beside a guide that answers");
    state.tools.how_to.search = "my basil is dying".into();
    let shapes = drawn(&ctx, &mut state);
    assert!(has(&shapes, "Watering and Irrigation") && !has(&shapes, guide), "a plant is not a person in danger");
    state.tools.how_to.search = "zzqx".into();
    let shapes = drawn(&ctx, &mut state);
    assert!(has(&shapes, super::w("list_empty")) && has(&shapes, &more("zzqx")), "nothing found is said, with the way on");
    state.tools.how_to.search = "jar".into();
    assert!(has(&drawn(&ctx, &mut state), &more("jar")), "offered under the how-tos found, too");
    state.tools.how_to.search.clear();
    state.tools.how_to.open("publish_your_servers_books");
    let shapes = drawn(&ctx, &mut state);
    assert!(has(&shapes, "undated, read 2026") && !has(&shapes, "dated undated"), "a source with no date says so once");
}

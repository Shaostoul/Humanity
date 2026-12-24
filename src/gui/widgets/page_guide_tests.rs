// Child of widgets/page_guide.rs (#[path]): where each page's guide stands, measured from what is drawn.
// Each test is to be seen red once; what it saw is at the test.

use super::*;
use crate::gui::pages::menu::prefs::TopBar;
use egui::{vec2, Rangef, Shape};

/// A window like the one the operator reads in, a common one and his whole screen.
const WIDTHS: [f32; 3] = [1280.0, 1920.0, 2560.0];

struct Shown {
    /// The page's room between the corners.
    room: Rangef,
    /// The guide's first heading, left to right; None when it is not drawn.
    guide: Option<Rangef>,
    place: Place,
}

fn texts(shape: &Shape, words: &str, found: &mut Option<Rangef>) {
    match shape {
        Shape::Vec(all) => all.iter().for_each(|s| texts(s, words, found)),
        Shape::Text(text) if text.galley.text() == words => *found = Some(shape.visual_bounding_rect().x_range()),
        _ => {}
    }
}

/// `page` between the four corners, `width` wide, after `act` was done to it.
fn shown(page: GuiPage, width: f32, act: impl Fn(&Context, &mut GuiState)) -> (Shown, GuiState) {
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let mut theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let mut state = GuiState::default();
    state.servers.server_url = "http://127.0.0.1:9".into(); // a closed port on this computer: no network
    state.governance.civ_stats_loaded = true;
    state.shell.nav.top_bar = Some(TopBar::Corners);
    state.shell.active_page = page;
    state.shell.help_registry = super::super::help_modal::load_help_registry(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
    let title = state.shell.help_registry.topics_for_page(&format!("{page:?}")).first().map(|t| t.title.clone()).expect("the page has a topic");
    let mut room = Rangef::NOTHING;
    let mut out = egui::FullOutput::default();
    for pass in 0..6 {
        if pass == 3 {
            act(&ctx, &mut state);
        }
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 1410.0))), ..Default::default() };
        out = ctx.run_pass(input, |ctx| {
            crate::gui::pages::escape_menu::draw_nav_bar(ctx, &mut theme, &mut state);
            room = ctx.root_ui(|root| root.available_rect_before_wrap().x_range());
            crate::gui::dispatch::draw_tool_page(ctx, page, &mut theme, &mut state);
        });
    }
    // The page's own title may be the same word: the guide's is the one furthest right.
    let mut guide: Option<Rangef> = None;
    for s in &out.shapes {
        let mut found = None;
        texts(&s.shape, &title, &mut found);
        if let Some(f) = found {
            guide = Some(guide.map_or(f, |g| if f.min > g.min { f } else { g }));
        }
    }
    let seen = ctx.data(|d| d.get_temp::<Seen>(Id::unique(SEEN))).expect("the guide was placed");
    (Shown { room, guide: guide.filter(|_| seen.place != Place::Folded), place: seen.place }, state)
}

/// The list of one-column pages here is docs/PAGES.md's.
#[test]
fn the_one_column_pages_are_the_listed_ones() {
    let doc = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/docs/PAGES.md")).expect("docs/PAGES.md");
    let part = doc.split("### The pages that are one column").nth(1).and_then(|s| s.split("\n### ").next()).expect("the table");
    let listed: Vec<&str> = part.lines().filter(|l| l.starts_with("| ")).filter_map(|l| l.split('|').nth(2)).map(|c| c.trim().trim_matches('`')).collect();
    for &page in crate::gui::dispatch::ALL_PAGES.iter() {
        let name = format!("{page:?}");
        assert_eq!(one_column(page), listed.contains(&name.as_str()), "{name}: one_column and docs/PAGES.md disagree");
    }
}

/// A ONE-COLUMN PAGE'S GUIDE STANDS RIGHT OF ITS COLUMN, inside the page's room, and folds in a window
/// with no strip for it.
#[test]
fn a_one_column_pages_guide_stands_in_the_empty_strip() {
    let column = crate::gui::theme::load_theme().column_width;
    for w in WIDTHS {
        let (s, _) = shown(GuiPage::Mission, w, |_, _| {});
        if w < 1500.0 {
            assert_eq!(s.place, Place::Folded, "at {w} there is no room beside the column");
            continue;
        }
        let guide = s.guide.unwrap_or_else(|| panic!("at {w} the guide is drawn"));
        assert!(guide.min >= s.room.center() + column * 0.5, "at {w} the guide starts at {:.0}, on the column", guide.min);
        assert!(guide.max <= s.room.max, "at {w} the guide ends at {:.0}, past the page's {:.0}", guide.max, s.room.max);
    }
}

/// A PAGE WITH THINGS SIDE BY SIDE GIVES ITS GUIDE A STRIP while it keeps the least width a page needs,
/// and the pages the file names start folded.
#[test]
fn a_wide_pages_guide_takes_a_side_strip_or_folds() {
    for (page, width, open) in [
        (GuiPage::Colony, 1280.0, false),
        (GuiPage::Colony, 1920.0, true),
        (GuiPage::Colony, 2560.0, true),
        (GuiPage::Chat, 2560.0, false),
    ] {
        let (s, _) = shown(page, width, |_, _| {});
        assert_eq!(s.place == Place::Side, open, "{page:?} at {width}: {:?}", s.place);
        assert_eq!(s.guide.is_some(), open, "{page:?} at {width}: the guide's words");
    }
}

/// THE PERSON'S CHOICE IS KEPT for the page where the guide stands beside it; a guide opened over a page
/// is for that visit only.
#[test]
fn a_press_folds_and_opens_and_only_a_guide_beside_the_page_is_kept() {
    let (s, state) = shown(GuiPage::Mission, 2560.0, |ctx, state| press(ctx, state, GuiPage::Mission));
    assert_eq!(s.place, Place::Folded, "a press folds it");
    assert_eq!(state.prefs.settings.page_guides.get("mission"), Some(&false), "and it stays folded");
    let (s, state) = shown(GuiPage::Mission, 1280.0, |ctx, state| press(ctx, state, GuiPage::Mission));
    assert!(matches!(s.place, Place::Over(_)), "with no strip a press opens it over the page: {:?}", s.place);
    assert!(state.prefs.settings.page_guides.is_empty(), "which is not kept");
}

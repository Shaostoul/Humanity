//! The pages at Settings > Basics > Font Size 200% on the operator's TV, with the four corners
//! (2026-12-25: he introduces the app with pictures at that size, and on several pages things ran
//! under the corners, over each other or off the screen). 2560 x 1440 at 200% is 1280 x 720 points,
//! so what holds here holds for any window that size. Each page is drawn as the app draws it: the
//! corners, the bottom strip, then the page. The tests read back what was painted; the snapshots
//! (`just snapshot large_text`) are the same pages as pictures.

use crate::gui::theme::Theme;
use crate::gui::ui_snapshots::{calendar_sample, demo_state, music_snapshot_state, render_page_png_at, strip_box_tint, wip_strip_frame};
use crate::gui::{GuiListing, GuiPage, GuiState};
use egui::{vec2, Pos2, Rect};
use humanity_core::i18n::{t, t_dyn};

const SCREEN: egui::Vec2 = vec2(1280.0, 720.0);

/// One page as a picture and as a test draws it: its name, and what is set before each frame.
type Page = (&'static str, GuiPage, fn(&mut GuiState));

/// The seven things for sale of the picture that showed the fault.
fn classifieds(state: &mut GuiState) {
    crate::gui::pages::market::show_classifieds();
    let one = |title: &str, category: &str, price: &str, description: &str, seller: &str| GuiListing {
        id: title.into(),
        title: title.into(),
        category: category.into(),
        price: price.into(),
        description: description.into(),
        seller_name: seller.into(),
        ..Default::default()
    };
    state.market.listings = vec![
        one("Goat cheese", "Food", "6 dollars", "Small rounds, plain or with herbs. Keep it cold.", "Elin"),
        one("Math help, any grade", "Education", "10 dollars an hour", "At the library or by call. The first hour is free.", "Tomas"),
        one("Bicycle repair", "Repair", "", "Brakes, chains and flat tires. Bring it in the morning and it is done by the evening.", "Sam"),
        one("Fuse box check", "Services", "30 dollars", "One hour. I look, explain what I see and write it down for you.", "Mei"),
        one("Sourdough loaf, baked Saturday", "Food", "5 dollars", "Rye and wheat, baked in a wood oven.", "Ravi"),
        one("Child's coat, warm", "Clothing", "8 dollars", "Fits about seven years. One button is new.", "Lena"),
        one("Tomato and bean seedlings", "Food", "Free", "Four kinds, grown on my window sill. I will tell you which one likes the shade.", "Ana"),
    ];
}

fn music(state: &mut GuiState, tab: crate::gui::pages::music::Tab, plays: bool) {
    music_snapshot_state(state, tab);
    if !plays {
        state.tools.music_dev.readout.playing = None;
        state.tools.music_dev.readout.score = None;
    }
}

fn calendar(state: &mut GuiState) {
    if !crate::gui::calendar_mine::ready(state) {
        calendar_sample(state);
    }
}

/// One note open, its title as long as the picture's.
fn notes(state: &mut GuiState) {
    if state.identity.identity_keys.is_none() {
        state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
        state.profile.profile_public_key = "ab12cd34".into();
        crate::gui::notes_store::sync(state);
    }
    if let Some(n) = state.tools.notes.first_mut() {
        n.title = NOTE.into();
        state.tools.notes_selected = Some(n.id);
    }
}
const NOTE: &str = "Greenhouse day, Saturday";

fn governance(state: &mut GuiState) {
    state.servers.server_connected = true;
    state.governance.governance_fetched_for = state.servers.server_url.trim_end_matches('/').to_string();
}

/// The map on a fixed day, as its own snapshots draw it.
fn map(state: &mut GuiState, view: crate::gui::pages::maps::MapView) {
    crate::gui::pages::maps::set_clock_for_snapshot(Some(843_782_400.0));
    state.tools.maps.view = view;
}

/// The Solar System's map as the app opens it from the game: on your ship, following it.
fn map_on_ship(state: &mut GuiState) {
    map(state, crate::gui::pages::maps::MapView::System);
    let maps = &mut state.tools.maps;
    if maps.me.is_none() {
        let me = crate::gui::pages::maps::camera::tests::feed_at(843_782_400.0, glam::DVec3::ZERO);
        maps.camera.open_on_me(Some(&me));
        maps.me = Some(me);
    }
}

const PAGES: [Page; 15] = [
    ("title", GuiPage::Title, |_| {}),
    ("market_classifieds", GuiPage::Market, classifieds),
    ("music_now_playing", GuiPage::Music, |s| music(s, crate::gui::pages::music::Tab::NowPlaying, true)),
    ("music_now_quiet", GuiPage::Music, |s| music(s, crate::gui::pages::music::Tab::NowPlaying, false)),
    ("music_explore", GuiPage::Music, |s| music(s, crate::gui::pages::music::Tab::Explore, true)),
    ("music_yours", GuiPage::Music, |s| music(s, crate::gui::pages::music::Tab::Yours, false)),
    ("music_written", GuiPage::Music, |s| music(s, crate::gui::pages::music::Tab::Written, true)),
    ("calendar", GuiPage::Calendar, calendar),
    ("notes", GuiPage::Notes, notes),
    ("governance", GuiPage::Governance, governance),
    ("your_home", GuiPage::YourHome, |s| crate::gui::pages::your_home::tests::fill_operator_state(s, false)),
    ("roadmap", GuiPage::Roadmap, |_| {}),
    ("maps_solar", GuiPage::Maps, |s| map(s, crate::gui::pages::maps::MapView::System)),
    ("maps_ship", GuiPage::Maps, map_on_ship),
    ("maps_night", GuiPage::Maps, |s| map(s, crate::gui::pages::maps::MapView::NightSky)),
];

fn draw(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, page: GuiPage, set: fn(&mut GuiState)) {
    state.shell.onboarding_complete = true;
    state.shell.nav.top_bar = Some(crate::gui::pages::menu::prefs::TopBar::Corners);
    set(state);
    if page == GuiPage::Title {
        state.shell.active_page = page;
        strip_box_tint(ctx, theme, state);
        crate::gui::pages::title::draw(ctx, theme, state);
    } else {
        wip_strip_frame(ctx, theme, state, page);
    }
}

/// One text painted on a page: its words, the ink of all of it, the part of that which is seen, and the
/// middle of its line (the ink's own middle hangs on its letters: "Today" reaches lower than ">").
struct Word {
    text: String,
    all: Rect,
    seen: Rect,
    middle: f32,
}

/// The page's settled frame at `size` points, filled as its picture is: each text painted.
fn seen(name: &str, size: egui::Vec2) -> Vec<Word> {
    let (_, page, set) = *PAGES.iter().find(|p| p.0 == name).expect("a page of the list");
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let mut theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
    let mut state = demo_state();
    let mut out = None;
    for i in 0..4 {
        let mut input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), time: Some(i as f64 / 60.0), ..Default::default() };
        input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(2.0);
        out = Some(ctx.run_pass(input, |c| draw(c, &mut theme, &mut state, page, set)));
    }
    fn walk(shape: &egui::Shape, clip: Rect, found: &mut Vec<Word>) {
        match shape {
            // Words along a band's slant (the top bar's, navigation-redesign.md 13.32) reach past each other's
            // upright boxes without touching; size_button_tests.rs holds each inside its own band.
            egui::Shape::Text(t) if t.angle == 0.0 && !t.galley.text().trim().is_empty() => {
                let mut all = t.visual_bounding_rect();
                let seen = all.intersect(clip);
                // Cut short with "...": how wide it would be is not known.
                if t.galley.elided {
                    all.max.x = f32::INFINITY;
                }
                if seen.is_positive() {
                    found.push(Word { text: t.galley.text().to_string(), all, seen, middle: t.pos.y + t.galley.rect.center().y });
                }
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    out.expect("a frame").shapes.iter().for_each(|c| walk(&c.shape, c.clip_rect, &mut found));
    found
}

/// No page writes words over other words, and none cuts a line off at its right side.
///
/// Seen red 2026-12-25 on the pages as they were: 21 places, among them "market_classifieds: \"10 dollars
/// an hour\" is cut at the right, 168 of 206" and "music_now_playing: \"Sound settings\" is over \"Show\"".
#[test]
fn no_words_are_over_others_or_cut_at_the_side() {
    let mut wrong = Vec::new();
    for (name, ..) in PAGES {
        let words = seen(name, SCREEN);
        assert!(words.len() > 10, "{name} draws its words: {}", words.len());
        for (i, a) in words.iter().enumerate() {
            // Shortened with "..." is a page's own choice (the whole shows on hover).
            if a.all.is_finite() && a.all.right() - a.seen.right() > 2.0 {
                wrong.push(format!("{name}: {:?} is cut at the right, {:.0} of {:.0}", a.text, a.seen.width(), a.all.width()));
            }
            for b in &words[i + 1..] {
                // The same words a point or so aside are one name with its dark outline (the map's).
                let outline = a.text == b.text && (a.seen.center() - b.seen.center()).length() < 3.0;
                let both = a.seen.intersect(b.seen);
                if !outline && both.width() > 3.0 && both.height() > 3.0 {
                    wrong.push(format!("{name}: {:?} is over {:?}", b.text, a.text));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} places:\n{}", wrong.len(), wrong.join("\n"));
}

/// The Classifieds stand in as many columns as fit, every card's View in reach: two and more on this
/// screen (three until each name stood under its icon in the columns beside it, 2026-12-28), one where two do not fit.
///
/// Seen red 2026-12-25 with three cards in a row whatever the width: "1280: every listing's View, left: 3,
/// right: 7" (the other four were under the right side).
#[test]
fn every_listing_has_its_view_in_reach() {
    let columns = |width: f32| {
        let mut left: Vec<i32> = seen("market_classifieds", vec2(width, 3000.0)).iter().filter(|w| w.text == t("market.view") && w.all.right() <= w.seen.right() + 0.5).map(|w| w.all.left() as i32).collect();
        assert_eq!(left.len(), 7, "{width}: every listing's View");
        left.sort();
        left.dedup();
        left.len()
    };
    assert_eq!((columns(1280.0), columns(760.0)), (2, 1));
}

/// What stands beside what in one row stands level with it: the calendar's "<" and ">", governance's
/// two rows of filters and its buttons (BUG-760).
///
/// Seen red 2026-12-25 on the pages as they were: "calendar: \"<\" at 78.2, its row at 86.0" and
/// "governance: \"Open\" at 203.9, its row at 199.7".
#[test]
fn what_is_in_one_row_stands_level() {
    let mut wrong = Vec::new();
    for (page, row) in [
        ("calendar", vec!["<", ">", t("calendar.today")]),
        ("governance", vec![t("governance.scope_all"), t("governance.tab_local"), t("governance.filter_open"), t("governance.new_proposal"), t("common.refresh")]),
    ] {
        let words = seen(page, SCREEN);
        let middle = |word: &str| words.iter().find(|w| w.text == word).map_or(f32::NAN, |w| w.middle);
        let first = middle(row[1]);
        for word in row {
            if !((middle(word) - first).abs() < 1.6) {
                wrong.push(format!("{page}: {word:?} at {:.1}, its row at {first:.1}", middle(word)));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// A note's title and a tile's name are whole (BUG-760).
///
/// Seen red 2026-12-25 on the pages as they were: "notes: 292 points of \"Greenhouse day, Saturday\" are
/// seen of 300" and "your_home: 226 points of \"How your home closes its loops\" are seen of inf".
#[test]
fn a_notes_title_and_a_tiles_name_are_whole() {
    let mut wrong = Vec::new();
    for (page, words) in [("notes", NOTE), ("your_home", t("your_home.loops"))] {
        // The note's name is in the list too, wrapped; the title's box is the widest.
        let shown = seen(page, SCREEN).into_iter().filter(|w| w.text == words).max_by(|a, b| a.all.width().total_cmp(&b.all.width())).unwrap_or_else(|| panic!("{page} shows {words:?}"));
        if shown.all.width() - shown.seen.width() >= 1.0 {
            wrong.push(format!("{page}: {:.0} points of {words:?} are seen of {:.0}", shown.seen.width(), shown.all.width()));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// On the Solar System's map the switches stand clear of the row over them (BUG-762).
///
/// Seen red 2026-12-25 on the map as it was: "1280: [[578.3 218.5] - [623.8 262.5]] over
/// [[869.3 249.0] - [938.8 261.0]]", the words on two lines.
#[test]
fn the_maps_rows_stand_clear_of_each_other() {
    for width in [1280.0, 1000.0] {
        let words = seen("maps_ship", vec2(width, 720.0));
        let at = |word: &str| words.iter().find(|w| w.text == word).unwrap_or_else(|| panic!("{word:?} is on the map")).all;
        let (above, below) = (at(t("maps.follow.open_where_left")), at(t("maps.diagram.off")));
        assert!(above.bottom() <= below.top(), "{width}: {above:?} over {below:?}");
    }
}

/// The title screen's four corners are all on it at once, each page's name whole.
///
/// Seen red 2026-12-25 with the title at its usual spacing: "not on the screen: [\"Avatar\", \"Your home\",
/// \"Workshop\", ... \"Watch\", \"Chat\", \"Quit\"]", every page of Play and Society.
#[test]
fn the_title_holds_all_four_corners() {
    let words = seen("title", SCREEN);
    let whole = |name: &str| words.iter().any(|w| w.text == name && (w.all.size() - w.seen.size()).length() < 1.0);
    let menu = crate::gui::navigation::menu();
    let missing: Vec<&str> = menu.realms.iter().flat_map(|r| std::iter::once(t_dyn(&r.label)).chain(r.groups.iter().flat_map(|g| g.items.iter().map(|b| t_dyn(&b.label))))).chain([t("title.enter_world"), t("title.quit")]).filter(|n| !whole(n)).collect();
    assert!(missing.is_empty(), "not on the screen: {missing:?}");
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_large_text() {
    for (name, page, set) in PAGES {
        render_page_png_at(&format!("large_text_{name}"), 2560, 1440, 200.0, |ctx, theme, state| draw(ctx, theme, state, page, set));
    }
}

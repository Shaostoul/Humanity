//! What giving goes to, as the Donate page says it (giving.rs), drawn without a window from the lists that ship.

use super::*;
use crate::gui::screen_surface::find_text_in_shapes;
use humanity_core::i18n::has;

fn day(text: &str) -> i64 {
    parse_date(text).unwrap()
}

fn shipped() -> GuiState {
    let mut state = GuiState::default();
    state.governance.donate_giving = crate::gui::load_donate_giving(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
    state
}

/// The three parts on `today`, `width` wide; `opened` is a step whose costs are open, `strong` the strongest servers.
fn drawn(state: &mut GuiState, width: f32, today: &str, opened: Option<&str>, strong: bool) -> Vec<egui::epaint::ClippedShape> {
    let theme = crate::gui::theme::load_theme();
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    theme.apply_to_egui(&ctx);
    if let Some(step) = opened {
        cards::set_fold_open(&ctx, ("giving_step", step), true);
    }
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("giving_servers_strong"), usize::from(strong)));
    let mut shapes = Vec::new();
    for _ in 0..2 {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 6000.0))), ..Default::default() };
        shapes = ctx
            .run_pass(input, |ctx| {
                ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw(ui, &theme, state, day(today))));
            })
            .shapes;
    }
    shapes
}

/// The card says what the bills are today and what they will be from April, by itself; when April comes it
/// says the new amount and nothing more. The costs can be opened and add up to what the card says.
#[test]
fn a_step_says_its_amount_and_the_change_that_is_known() {
    let mut state = shipped();
    let says = |shapes: &[egui::epaint::ClippedShape], words: &str| find_text_in_shapes(shapes, words).is_some();
    let now = drawn(&mut state, 1000.0, "2027-01-01", Some("one-person"), false);
    for words in ["About $400 a month", "About $440 from April 2027", "About $5,010 a month", "About $5,050 from April 2027", "Figures from August 2026 to January 2027.", "Figures from February 2026."] {
        assert!(says(&now, words), "{words}");
    }
    // The opened step: a cost by the year, its own sum by the month, and the sum with the step before it.
    for words in ["$19,057 a year", "$4,609.58 a month", "$5,010.58 a month", "Living wage data sourced from the Living Wage Institute", "a university"] {
        assert!(says(&now, words), "{words}");
    }
    assert!(!says(&now, "$41 a month"), "the first step is closed");
    // Seen 2027-01-01 in the picture donate_opened, the amounts 9 points above their names.
    let top = |words: &str| find_text_in_shapes(&now, words).map_or(0.0, |f| f.rect.top());
    assert!((top("A place to live") - top("$19,057 a year")).abs() < 2.0, "an amount stands beside its name: {} and {}", top("A place to live"), top("$19,057 a year"));
    assert!(!says(&now, "From February 2026."), "one month for them all is said once, on the card");
    let april = drawn(&mut state, 1000.0, "2027-04-01", Some("bills"), false);
    assert!(says(&april, "About $440 a month") && !says(&april, "April 2027"), "April's price is the price");
    let steps = crate::gui::giving::steps(&state);
    let grok = &steps[0].lines[1];
    assert_eq!(line_words(grok, false, day("2027-01-01")), ("$160 a month".into(), "From January 2027. $200 from April 2027.".into()));
    assert_eq!(line_words(grok, true, day("2027-01-01")).1, "$200 from April 2027.");
    assert_eq!(line_words(grok, false, day("2027-04-01")).0, "$200 a month");
}

/// What comes in is said only where the server's books say it: without them there is no bar and no words.
#[test]
fn what_comes_in_is_said_only_when_the_books_say_it() {
    let mut state = shipped();
    let says = |shapes: &[egui::epaint::ClippedShape]| find_text_in_shapes(shapes, "comes in now").map_or(0, |f| f.matches);
    assert_eq!(says(&drawn(&mut state, 1000.0, "2027-01-01", None, false)), 0);
    let books = crate::gui::pages::money::tests::sample();
    assert!(ordinary_month(&books).0 > 0, "the sample has income");
    state.governance.books.show_for_test("", books, 1);
    assert_eq!(says(&drawn(&mut state, 1000.0, "2027-01-01", None, false)), 2, "once on each step");
}

/// The wishlist: needs and wants are told apart, a price is said with its day and never made up, and what
/// has come stands last with its thank-you. On a phone every wish is inside the screen.
#[test]
fn the_wishlist_says_what_would_help() {
    let mut state = shipped();
    for width in [1000.0, 412.0] {
        let shapes = drawn(&mut state, width, "2027-01-01", None, false);
        for w in &state.governance.donate_giving.wishes {
            let at = find_text_in_shapes(&shapes, &w.name).unwrap_or_else(|| panic!("no {} at {width}", w.name)).rect;
            assert!(at.left() >= 0.0 && at.right() <= width, "{} at {width}: {at:?}", w.name);
        }
        let unpriced = state.governance.donate_giving.wishes.iter().filter(|w| w.usd.is_empty() && w.parts.is_empty()).count();
        assert!(unpriced > 0, "the shipped list has a wish without a price");
        assert_eq!(find_text_in_shapes(&shapes, t("donate_goal.price_unknown")).unwrap().matches, unpriced, "no price is made up");
    }
    state.governance.giving.take(&serde_json::json!({ "wishes": [
        { "id": "a", "name": "An old phone", "kind": "need", "got": "2027-02-03", "thanks": "Thank you!" },
        { "id": "b", "name": "A second screen", "kind": "want", "usd": "180", "usd_read": "2027-01-31" },
    ] }));
    let shapes = drawn(&mut state, 1000.0, "2027-03-01", None, false);
    let at = |words: &str| find_text_in_shapes(&shapes, words).unwrap_or_else(|| panic!("no {words}")).rect;
    assert!(at("A second screen").left() < at("An old phone").left(), "what has come stands last");
    assert!(at("Thank you!").top() > at("An old phone").top());
    at("$180, read on");
}

/// A server near you: each part of the world once, with its price and what that is for each person; the
/// larger computers say how many more they could hold, and that this is an estimate.
#[test]
fn a_server_near_you_says_what_is_measured_and_what_is_estimated() {
    let mut state = shipped();
    let now = drawn(&mut state, 1000.0, "2027-01-01", None, false);
    let says = |shapes: &[egui::epaint::ClippedShape], words: &str| find_text_in_shapes(shapes, words).map_or(0, |f| f.matches);
    let servers = state.governance.donate_giving.servers.clone();
    for s in &servers {
        let region = format!("donate_goal.region_{}", s.region.replace('-', "_"));
        assert!(has(&region), "{region}");
        assert_eq!(says(&now, t_dyn(&region)), 1, "{region}");
        assert!(s.source.starts_with("https://") && parse_date(&s.read).is_some(), "{s:?}");
    }
    assert_eq!(says(&now, "Our estimate"), 0, "nothing is promised of the computers for today");
    assert!(says(&now, "For 10,000 people it takes 8.") == 1 && says(&now, "None of these servers is rented yet") == 1);
    let strong = drawn(&mut state, 1000.0, "2027-01-01", None, true);
    let priced = servers.iter().filter(|s| s.size == "strong" && s.full_today_usd.is_some()).count();
    assert!(priced > 5 && says(&strong, "Our estimate") == priced, "each of them says it is an estimate");
    let tokyo = servers.iter().find(|s| s.region == "japan" && s.size == "strong").unwrap();
    assert!(planned_words(tokyo).unwrap().contains("from $1,951"), "its host does not promise the price of its traffic");
    assert_eq!(each_words(325.0, 1400), "23 cents a person");
    assert_eq!(each_words(1446.0, 1400), "$1.03 a person");
}

/// Every picture the lists name is one the app has.
#[test]
fn every_picture_is_there() {
    let g = shipped().governance.donate_giving;
    for icon in g.icons.iter().chain(g.wishes.iter().map(|w| &w.icon)).chain(g.steps.iter().map(|s| &s.icon)) {
        assert!(icons::named(icon).is_some(), "{icon}");
    }
}

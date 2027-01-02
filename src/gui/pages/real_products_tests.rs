//! The Market's shelf of real products (real_products.rs), drawn without a window from the files that ship.

use super::*;
use crate::gui::screen_surface::find_text_in_shapes;

fn data() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The app with the shelf that ships, and the group `label` chosen.
fn on_the_shelf(label: &str) -> GuiState {
    let mut state = GuiState::default();
    state.market.shelf = load(&data());
    state.prefs.market_categories = crate::gui::load_market_categories(&data());
    state.market.listing_filter_category = label.to_string();
    state
}

/// The Market page's middle, `width` wide, with the group `label` chosen.
fn drawn(width: f32, label: &str) -> Vec<egui::epaint::ClippedShape> {
    let mut state = on_the_shelf(label);
    let theme = crate::gui::theme::load_theme();
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    theme.apply_to_egui(&ctx);
    let mut shapes = Vec::new();
    for _ in 0..2 {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 8000.0))), ..Default::default() };
        shapes = ctx
            .run_pass(input, |ctx| {
                ctx.root_ui(|root| {
                    egui::CentralPanel::default().show(root, |ui| draw(ui, &theme, &mut state))
                });
            })
            .shapes;
    }
    shapes
}

/// Every product that ships: its maker's file is there, the makers stand from A to Z, its picture can be drawn and says
/// whose it is, its group is one of the Market's, its size is a size, and its page is the maker's own and a safe one.
#[test]
fn every_product_is_whole_and_the_makers_stand_from_a_to_z() {
    let shelf = load(&data());
    let makers: Vec<&str> = shelf.products.iter().map(|(_, p)| p.maker.as_str()).collect();
    assert!(makers.len() >= 6 && makers.windows(2).all(|w| w[0].to_lowercase() <= w[1].to_lowercase()), "{makers:?}");
    let groups = crate::gui::load_market_categories(&data());
    let ctx = crate::gui::headless::context();
    for (name, p) in &shelf.products {
        assert!(drawing::drawn(&ctx, &p.picture.file, Vec2::new(300.0, 285.0)).is_some(), "{name}: its picture");
        assert!(!p.picture.by.is_empty() && !p.picture.license.is_empty(), "{name}: whose picture it is");
        assert!(groups.iter().any(|c| c.id == p.category), "{name}: {}", p.category);
        assert!(p.mm.iter().all(|mm| (1.0..5000.0).contains(mm)), "{name}: {:?}", p.mm);
        assert!(p.link.starts_with("https://"), "{name}: {}", p.link);
        assert!(humanity_protocol::calendar::parse_date(&p.read).is_some(), "{name}: the day it was read");
        assert!(p.facts.iter().all(|f| f.is.is_empty() != f.mm.is_none()), "{name}: a fact is a text or a length");
        assert!(shelf.product(name).is_some());
    }
}

/// The shelf says what it is, and each card its maker, its name, its size, its facts and the way to its maker's page, on
/// a computer and a phone. A group without products says so.
#[test]
fn the_shelf_shows_every_product_and_says_what_it_is() {
    let shelf = load(&data());
    for width in [1100.0, 390.0] {
        let shapes = drawn(width, "");
        let mut said = vec![t("market.real.title").to_string(), t("market.real.line").to_string()];
        for (_, p) in &shelf.products {
            said.extend([tf("market.real.by", &[("maker", &p.maker)]), p.name.clone(), p.line.clone(), tf("market.real.open", &[("maker", &p.maker)])]);
            said.extend(p.facts.iter().map(|f| f.name.clone()));
        }
        for words in said {
            assert!(find_text_in_shapes(&shapes, &words).is_some(), "{width}: {words}");
        }
        assert!(find_text_in_shapes(&shapes, t("market.real.none")).is_none());
    }
    let food = drawn(1100.0, "Food");
    assert!(find_text_in_shapes(&food, t("market.real.none")).is_some());
    assert!(find_text_in_shapes(&food, &shelf.products[0].1.name).is_none());
}

/// To the millimeter, and no tenth where there is none.
#[test]
fn a_length_is_never_rounded_to_a_centimeter() {
    assert_eq!([cm(15.9), cm(185.0), cm(296.6), cm(60.0), cm(599.6)], ["1.6", "18.5", "29.7", "6", "60"]);
}

/// Red with the number left behind, and with the Stuff page not opened.
#[test]
fn i_own_one_puts_the_product_on_the_stuff_list_with_its_number() {
    let mut state = on_the_shelf("");
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
    state.profile.profile_public_key = "ab12cd34".into();
    state.servers.server_url.clear();
    let (name, model) = state.market.shelf.products.iter().find_map(|(_, p)| Some((p.name.clone(), p.models.first()?.clone()))).unwrap();
    // The button of the first product whose number we know: the n-th one from the top left, as the cards stand.
    let nth = state.market.shelf.products.iter().position(|(_, p)| p.name == name).unwrap();
    let theme = crate::gui::theme::load_theme();
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    theme.apply_to_egui(&ctx);
    let frame = |state: &mut GuiState, events: Vec<egui::Event>| {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(360.0, 9000.0))), events, ..Default::default() };
        ctx.run_pass(input, |ctx| {
            if state.shell.active_page == GuiPage::Stuff {
                crate::gui::pages::stuff::draw(ctx, &theme, state);
            } else {
                ctx.root_ui(|root| {
                    egui::CentralPanel::default().show(root, |ui| draw(ui, &theme, state));
                });
            }
        })
        .shapes
    };
    state.shell.active_page = GuiPage::Market;
    frame(&mut state, vec![]);
    let shapes = frame(&mut state, vec![]);
    let own = t("market.real.own");
    let mut buttons: Vec<egui::Pos2> = shapes.iter().filter_map(|s| find_text_in_shapes(std::slice::from_ref(s), own)).map(|r| r.rect.center()).collect();
    buttons.sort_by(|a, b| a.y.total_cmp(&b.y));
    let at = buttons[nth]; // one card to a row on so narrow a page
    let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    frame(&mut state, vec![egui::Event::PointerMoved(at)]);
    frame(&mut state, vec![press(true)]);
    frame(&mut state, vec![press(false)]);
    assert_eq!(state.shell.active_page, GuiPage::Stuff);
    frame(&mut state, vec![]);
    let things: Vec<(&str, &str)> = state.tools.stuff.items.iter().map(|i| (i.name.as_str(), i.model.as_str())).collect();
    assert_eq!(things, [(name.as_str(), model.as_str())]);
}

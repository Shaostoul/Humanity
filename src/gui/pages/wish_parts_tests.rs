//! A wish opened into its parts (wish_parts.rs), drawn without a window from the lists that ship.

use super::*;
use crate::gui::screen_surface::find_text_in_shapes;
use crate::gui::GuiState;

fn given() -> DonateGiving {
    crate::gui::load_donate_giving(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"))
}

/// The Donate page's lists, `width` wide, with the parts of `open` open.
fn drawn(state: &mut GuiState, width: f32, open: Option<&str>) -> Vec<egui::epaint::ClippedShape> {
    let theme = crate::gui::theme::load_theme();
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    theme.apply_to_egui(&ctx);
    set_opened(&ctx, open);
    let mut shapes = Vec::new();
    for _ in 0..2 {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 16000.0))), ..Default::default() };
        shapes = ctx
            .run_pass(input, |ctx| {
                ctx.root_ui(|root| {
                    egui::CentralPanel::default().show(root, |ui| crate::gui::pages::giving::draw(ui, &theme, state, crate::gui::server_books::today()))
                });
            })
            .shapes;
    }
    shapes
}

/// Every list of parts that ships: its pictures are in the folder and can be drawn, each price has its shop and its
/// page, every link is a safe one, and the cheaper choices are cheaper, one by one and together.
#[test]
fn every_part_has_a_price_somebody_read_and_a_cheaper_choice() {
    let given = given();
    assert!(!given.parts.is_empty(), "the shipped wishlist has a wish that opens");
    for (id, list) in &given.parts {
        let ctx = egui::Context::default();
        let pictures = std::iter::once(&list.picture).chain(list.parts.iter().map(|p| &p.picture)).chain(list.cases.iter().map(|c| &c.of.picture.file));
        for name in pictures {
            assert!(drawing::drawn(&ctx, name, Vec2::new(300.0, 140.0)).is_some(), "{id}: {name}");
        }
        for c in &list.changes {
            assert!(icons::named(&c.icon).is_some(), "{id}: {}", c.icon);
        }
        assert!(humanity_protocol::calendar::parse_date(&list.read).is_some(), "{id}: the day the prices were read");
        for p in &list.parts {
            let all: Vec<i64> = std::iter::once(&p.price).chain(p.less.iter().map(|l| &l.price)).map(|p| p.cents().expect("a price")).collect();
            assert!(all.len() > 1 && all.windows(2).all(|w| 0 < w[1] && w[1] < w[0]), "{id}, {}: each cheaper than the one before it: {all:?}", p.part);
        }
        let prices = list.parts.iter().flat_map(|p| std::iter::once(&p.price).chain(p.less.iter().map(|l| &l.price))).chain(list.cases.iter().map(|c| &c.price));
        for p in prices.filter(|p| !p.usd.is_empty()) {
            assert!(!p.shop.is_empty() && p.shop_link.starts_with("https://"), "{id}: {p:?}");
        }
        for url in list.parts.iter().map(|p| &p.link).chain(list.cases.iter().map(|c| &c.of.link)) {
            assert!(url.starts_with("https://"), "{id}: {url}");
        }
        let all = list.sum(Take::Top);
        assert_eq!(all, list.parts.iter().map(|p| cents(&p.price.usd).unwrap() * p.price.count).sum::<i64>(), "four drives count four times");
        let middle = list.sum(Take::Middle);
        assert!(list.sum(Take::Least) < middle && middle < all, "{id}: {middle}");
        assert_eq!(list.big(), list.sum(list.sums[0].take), "{id}: the first stands in big letters");
    }
}

/// Shut, the card says what it all comes to and nothing of the parts; opened, every part, every sum, the cases and
/// the way to say something about it, on a computer and on a phone, nothing past the edge.
#[test]
fn a_wish_opens_into_its_parts() {
    let mut state = GuiState::default();
    state.governance.donate_giving = given();
    let list = state.governance.donate_giving.parts["dream-pc"].clone();
    let price = tf("donate_goal.price", &[("amount", &dollars(list.big())), ("day", &day_words(&list.read))]);

    let shut = drawn(&mut state, 1200.0, None);
    assert!(find_text_in_shapes(&shut, &price).is_some(), "the card says what its parts add up to: {price}");
    assert!(find_text_in_shapes(&shut, t("wish_parts.open")).is_some());
    assert!(find_text_in_shapes(&shut, &list.parts[0].name).is_none(), "shut");

    for width in [1200.0_f32, 412.0] {
        let open = drawn(&mut state, width, Some("dream-pc"));
        let mut said: Vec<String> = list.sums.iter().map(|s| tf("wish_parts.sum", &[("amount", &dollars(list.sum(s.take))), ("line", &s.line)])).collect();
        said.extend(["wish_parts.ask_button", "wish_parts.real"].map(|key| t(key).to_string()));
        said.extend(list.parts.iter().map(|p| tf("wish_parts.real_part", &[("part", &p.part)])));
        let names = list.parts.iter().flat_map(|p| [&p.name, &p.why].into_iter().chain(p.less.iter().flat_map(|l| [&l.name, &l.loses]))).chain(list.cases.iter().map(|c| &c.of.name)).chain(list.checks.iter().map(|c| &c.line));
        for text in names.chain(&said) {
            let at = find_text_in_shapes(&open, text).unwrap_or_else(|| panic!("no {text} at {width}")).rect;
            assert!(at.left() >= 0.0 && at.right() <= width, "{text} at {width}: {at:?}");
        }
    }
    let none = drawn(&mut state, 1200.0, Some("no-such-list"));
    assert!(find_text_in_shapes(&none, t("wish_parts.ask")).is_none(), "a list this app does not have opens nothing");
}

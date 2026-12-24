use egui::{Pos2, Rect, Vec2};

use super::*;
use crate::gui::screen_surface::find_text_in_shapes;
use crate::gui::GuiItemSlot;

fn frame(ctx: &egui::Context, theme: &Theme, gs: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 900.0))), events, ..Default::default() };
    ctx.run_pass(input, |ctx| draw(ctx, theme, gs))
}

/// Click at `pos`.
fn click_at(ctx: &egui::Context, theme: &Theme, gs: &mut GuiState, pos: Pos2) {
    let m = egui::Modifiers::default();
    frame(ctx, theme, gs, vec![egui::Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(ctx, theme, gs, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: m }]);
    }
}

/// Click the word `label` that is drawn furthest down.
fn click(ctx: &egui::Context, theme: &Theme, gs: &mut GuiState, label: &str) {
    let out = frame(ctx, theme, gs, Vec::new());
    let pos = find_text_in_shapes(&out.shapes, label).unwrap_or_else(|| panic!("{label:?} is drawn")).rect.center();
    click_at(ctx, theme, gs, pos);
}

/// Ada's card, for somebody with a hammer in the hand and twelve beads in the backpack.
fn adas() -> (egui::Context, Theme, GuiState) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let mut gs = GuiState::default();
    gs.world.giving.person = Some(PersonCard { key: "ada".into(), name: "Ada".into(), ..Default::default() });
    gs.player.outfit.put_on("grip_r", "hammer".into(), 40, 2);
    gs.world.inventory_items = vec![None, Some(GuiItemSlot { item_id: "beads".into(), name: "Beads".into(), quantity: 12, wear: 0, quality: 0, age_s: 0.0 })];
    frame(&ctx, &theme, &mut gs, Vec::new());
    (ctx, theme, gs)
}

/// WHAT IS IN THE HAND STANDS FIRST, and its button holds that out to the person whose card it is, and closes the card.
///
/// RED 2026-12-23 with whichever hand.
#[test]
fn what_is_in_the_hand_is_held_out() {
    let (ctx, theme, mut gs) = adas();
    let out = frame(&ctx, &theme, &mut gs, Vec::new());
    let y = |w: &str| find_text_in_shapes(&out.shapes, w).unwrap_or_else(|| panic!("{w} is drawn")).rect.center().y;
    assert!(y("Ada") < y("hammer") && y("hammer") < y(t("giving.card.in_hand")) && y(t("giving.card.in_hand")) < y("Beads"));
    click(&ctx, &theme, &mut gs, t("giving.card.give"));
    let ada = Some(("ada".to_string(), "Ada".to_string()));
    assert_eq!(gs.world.giving.ask, Some(PutDownAsk { from: Source::Hand(Some("grip_r")), to: ada }));
    assert_eq!(gs.world.giving.person, None, "and the card is closed");
}

/// OF A STACK, AS MANY AS WERE CHOSEN: all of it, until another amount is typed.
///
/// RED 2026-12-23 with each of: always the whole stack; more than there are.
#[test]
fn as_many_of_a_stack_as_were_chosen() {
    for (there, chosen, given) in [(12, None, 12), (12, Some(5), 5), (12, Some(99), 12), (1, Some(5), 1)] {
        let (ctx, theme, mut gs) = adas();
        gs.player.outfit.take_off("grip_r");
        gs.world.inventory_items[1].as_mut().unwrap().quantity = there;
        gs.world.giving.person.as_mut().unwrap().amounts.extend(chosen.map(|n| (1, n)));
        click(&ctx, &theme, &mut gs, t("giving.card.give"));
        let beads = Goods { item: "beads".into(), qty: given, ..Default::default() };
        assert_eq!(gs.world.giving.ask.map(|a| a.from), Some(Source::Pack(beads)), "{chosen:?} of {there}");
    }
}

/// IT CLOSES with its button, with Esc and with a click beside it, and nothing is held out then. A click on the card itself leaves it.
/// While it is open the keys are the card's.
///
/// RED 2026-12-23 with each of: the card stays open; any click closes it; the keys walk on; esc leaves it.
#[test]
fn it_closes_and_nothing_is_held_out() {
    let (ctx, theme, mut gs) = adas();
    click(&ctx, &theme, &mut gs, "Beads");
    assert!(gs.world.giving.person.is_some(), "a click on the card leaves it");
    click(&ctx, &theme, &mut gs, t("giving.card.close"));
    assert!(gs.world.giving.person.is_none() && gs.world.giving.ask.is_none());
    let (ctx, theme, mut gs) = adas();
    click_at(&ctx, &theme, &mut gs, Pos2::new(20.0, 880.0));
    assert!(gs.world.giving.person.is_none() && gs.world.giving.ask.is_none());
    let (_, _, mut gs) = adas();
    assert!(gs.in_world_modal_open());
    gs.close_in_world_modals();
    assert!(!gs.in_world_modal_open() && gs.world.giving.person.is_none());
}

/// WITH NOTHING ON THEM it says so, and there is no Give; Trade opens Play's Market.
///
/// RED 2026-12-23 with each of: nothing to give, and not said; trade goes nowhere.
#[test]
fn with_nothing_it_says_so_and_a_trade_is_still_there() {
    let (ctx, theme, mut gs) = adas();
    gs.player.outfit = Default::default();
    gs.world.inventory_items.clear();
    let out = frame(&ctx, &theme, &mut gs, Vec::new());
    assert!(find_text_in_shapes(&out.shapes, t("giving.card.nothing")).is_some() && find_text_in_shapes(&out.shapes, t("giving.card.give")).is_none_or(|f| f.text != t("giving.card.give")));
    click(&ctx, &theme, &mut gs, t("giving.card.trade"));
    assert_eq!(gs.shell.active_page, crate::gui::GuiPage::GameMarket);
    assert!(gs.world.giving.person.is_none());
}

// The merged Market (2026-11-27, the Trade page joined it; docs/design/page-audit-2026-11-24.md
// section 5 item 1): headless frames of the whole Market page, read from the shapes it draws.
//
// - The Market draws your trades in progress at its top (each in words from your side), counts the
//   finished ones in a folded history, and still draws its listings below.
// - A trade starts from a listing: Make an offer on someone else's listing sends a trade request to
//   the seller naming the listing, and the trade opens in place of the listings when the relay
//   sends it back; with one already under way, the listing opens that trade instead.
//
// SEEN RED (2026-11-27), the breaks made together in one build and put back (lib-tests, each
// failure confirmed alone):
// - draw_band listing every trade as a card (no `in_progress` partition): the first test failed at
//   "a finished trade is not a card in the band (the history is folded)".
// - the listing detail without its Trade card: the second test failed at "Make an offer sends a
//   trade request" (the click found only the band's empty-state sentence, which names the button).
// - (skills_mirror_tests, the same build) `sheet_drawn` reading only the main screen: "a wall
//   screen's Profile page on the Skills part".

use crate::gui::pages::market;
use crate::gui::screen_surface::find_text_in_shapes;
use crate::gui::theme::Theme;
use crate::gui::{GuiListing, GuiState, GuiTrade, GuiTradeItem};

const ME: &str = "me-key-0000000000000000";
const ANN: &str = "ann-key-1111111111111111";
const CY: &str = "cy-key-2222222222222222";

fn ctx_and_theme() -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
    (ctx, theme)
}

/// One frame of the Market, `later` seconds after the last. A click's press and release go out in
/// frames with no time between them: egui takes a press held longer than its click time as a drag.
fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, later: f64, events: Vec<egui::Event>) -> egui::FullOutput {
    let time = Some(ctx.input(|i| i.time) + later);
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400.0, 1400.0))),
        time,
        events,
        ..Default::default()
    };
    ctx.run_pass(input, |ctx| market::draw(ctx, theme, state))
}

fn settled(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) -> egui::FullOutput {
    for _ in 0..3 {
        frame(ctx, theme, state, 0.0, Vec::new());
    }
    frame(ctx, theme, state, 0.0, Vec::new())
}

fn drawn(out: &egui::FullOutput, text: &str) -> bool {
    find_text_in_shapes(&out.shapes, text).is_some()
}

fn click(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, text: &str) {
    let out = settled(ctx, theme, state);
    let pos = find_text_in_shapes(&out.shapes, text).unwrap_or_else(|| panic!("{text:?} is drawn")).rect.center();
    let m = egui::Modifiers::default();
    // A second after the last click, as a person clicks (two clicks closer are a double-click).
    frame(ctx, theme, state, 1.0, vec![egui::Event::PointerMoved(pos)]);
    frame(ctx, theme, state, 0.0, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    frame(ctx, theme, state, 0.0, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
}

fn trade(id: &str, from: &str, to: &str, status: &str) -> GuiTrade {
    GuiTrade { id: id.into(), initiator_key: from.into(), recipient_key: to.into(), status: status.into(), ..Default::default() }
}

fn listing(id: &str, title: &str, seller: &str) -> GuiListing {
    GuiListing { id: id.into(), title: title.into(), seller_key: seller.into(), seller_name: "Ann".into(), category: "Tools".into(), status: "active".into(), ..Default::default() }
}

fn market_state() -> GuiState {
    let mut gs = GuiState::default();
    gs.profile.profile_public_key = ME.into();
    gs
}

#[test]
fn the_market_draws_your_trades_in_progress_and_its_listings() {
    let (ctx, theme) = ctx_and_theme();
    let mut gs = market_state();
    let mut asked = trade("t-asked", ANN, ME, "pending");
    asked.message = "Your axe for my seeds?".into();
    let mut making = trade("t-making", ME, ANN, "active");
    making.initiator_items = vec![GuiTradeItem { name: "Wheat".into(), quantity: 20, ..Default::default() }];
    let done = trade("t-done", ME, CY, "completed");
    gs.market.trades = vec![asked, making, done];
    gs.market.listings = vec![listing("l-axe", "Felling axe", ANN)];

    let out = settled(&ctx, &theme, &mut gs);
    assert!(drawn(&out, "Your trades"), "the band's heading is drawn");
    assert!(drawn(&out, "Asks to trade with you"), "a request to me, in words from my side");
    assert!(drawn(&out, "Making offers"), "a trade under way");
    assert!(drawn(&out, "You give 1, you get 0"), "what each side offers, from my side");
    assert!(drawn(&out, "Accept"), "a request to me is answered from its card");
    assert!(drawn(&out, "Your trade history (1)"), "the finished trade is counted in the history");
    assert!(!drawn(&out, "With cy-key-2"), "a finished trade is not a card in the band (the history is folded)");
    assert!(drawn(&out, "With ann-key-1"), "the trades in progress name who with");
    assert!(drawn(&out, "Trade with someone"), "the one button that starts a trade with a person");

    // The listings are still the page: the Classifieds draw the listing.
    click(&ctx, &theme, &mut gs, "Classifieds");
    let out = settled(&ctx, &theme, &mut gs);
    assert!(drawn(&out, "Felling axe"), "the listings draw below the trades");
    assert!(drawn(&out, "Your trades"), "with the trades still at the top");
}

#[test]
fn a_trade_starts_from_a_listing_and_opens_when_it_arrives() {
    let (ctx, theme) = ctx_and_theme();
    let mut gs = market_state();
    let (client, sent) = crate::net::ws_client::WsClient::recording();
    gs.chat.ws_client = Some(client);
    gs.market.listings_synced = true;
    gs.market.trades_synced = true;
    gs.market.listings = vec![listing("l-axe", "Felling axe", ANN)];

    click(&ctx, &theme, &mut gs, "Classifieds");
    click(&ctx, &theme, &mut gs, "View");
    while sent.try_recv().is_ok() {}
    click(&ctx, &theme, &mut gs, "Make an offer");
    let frames: Vec<serde_json::Value> = sent.try_iter().filter_map(|s| serde_json::from_str(&s).ok()).collect();
    let req = frames.iter().find(|f| f["type"] == "trade_request").expect("Make an offer sends a trade request");
    assert_eq!(req["target_key"], ANN, "to the seller");
    assert_eq!(req["message"], "An offer on your listing: Felling axe", "naming the listing");
    assert_eq!(frames.iter().filter(|f| f["type"] == "trade_request").count(), 1, "one request");

    // The relay sends the trade back: it opens in place of the listings.
    gs.market.trades.insert(0, trade("t-offer", ME, ANN, "pending"));
    let out = settled(&ctx, &theme, &mut gs);
    assert!(drawn(&out, "Waiting for them to accept."), "the new trade opens in place of the listings");
    assert!(drawn(&out, "Back to the market"), "with the way back");
    click(&ctx, &theme, &mut gs, "Back to the market");
    let out = settled(&ctx, &theme, &mut gs);
    assert!(!drawn(&out, "Waiting for them to accept."), "Back closes it");

    // With a trade under way with Ann, her listing opens that trade instead of a second offer.
    click(&ctx, &theme, &mut gs, "View");
    let out = settled(&ctx, &theme, &mut gs);
    assert!(drawn(&out, "Open the trade") && !drawn(&out, "Make an offer"), "Open the trade, not a second offer");
}

#[test]
fn an_offer_note_names_the_listing_in_one_short_line() {
    let note = super::market_trades::offer_note("Hand-forged felling axe, hickory handle, sharpened and oiled, with a leather sheath");
    assert!(note.chars().count() <= 80, "cut to the relay's one short line: {note}");
    assert!(note.starts_with("An offer on your listing: Hand-forged") && note.ends_with("..."), "{note}");
    assert_eq!(super::market_trades::offer_note("Spade"), "An offer on your listing: Spade");
}

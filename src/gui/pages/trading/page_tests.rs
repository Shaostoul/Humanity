// Trading on Colony, and Life's Market without it (docs/design/top-menu-and-game-pages.md section 11):
// headless frames of both pages, read from the shapes they draw. One Market held both until 2026-12-20;
// under the two-realities rule the real listings stayed on Life's, and the game's trading went to a page of
// Play's, then to Colony on 2026-12-24.
//
// - Colony's card draws how a trade works, your trades in progress (each in words from your side),
//   counts the finished ones in a folded history, and the sell orders below.
// - A trade starts with Trade with someone: the request goes to the key typed, and the trade opens
//   in place of the sell orders when the relay sends it back, until Back.
// - Life's Market draws its listings and none of the game's trading: no trades, no offer on a
//   listing, and a line saying where game items are traded.
//
// SEEN RED (2026-11-27), the breaks made together in one build and put back (lib-tests, each
// failure confirmed alone):
// - draw_band listing every trade as a card (no `in_progress` partition): the first test failed at
//   "a finished trade is not a card in the band (the history is folded)".
// - (skills_mirror_tests, the same build) `sheet_drawn` reading only the main screen: "a wall
//   screen's Profile page on the Skills part".

use crate::gui::pages::{colony, market};
use crate::gui::screen_surface::find_text_in_shapes;
use crate::gui::theme::Theme;
use crate::gui::{GuiListing, GuiState, GuiTrade, GuiTradeItem};

const ME: &str = "me-key-0000000000000000";
const ANN: &str = "ann-key-1111111111111111";
const CY: &str = "cy-key-2222222222222222";

/// Tall enough for the whole of Colony at once.
const SCREEN: egui::Vec2 = egui::vec2(1400.0, 3600.0);

/// Which page a frame draws.
#[derive(Clone, Copy)]
enum Page {
    Colony,
    Life,
}

fn ctx_and_theme() -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
    (ctx, theme)
}

/// One frame of a page, `later` seconds after the last. A click's press and release go out in
/// frames with no time between them: egui takes a press held longer than its click time as a drag.
fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, page: Page, later: f64, events: Vec<egui::Event>) -> egui::FullOutput {
    let time = Some(ctx.input(|i| i.time) + later);
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
        time,
        events,
        ..Default::default()
    };
    ctx.run_pass(input, |ctx| match page {
        Page::Colony => colony::draw(ctx, theme, state),
        Page::Life => market::draw(ctx, theme, state),
    })
}

fn settled(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, page: Page) -> egui::FullOutput {
    for _ in 0..3 {
        frame(ctx, theme, state, page, 0.0, Vec::new());
    }
    frame(ctx, theme, state, page, 0.0, Vec::new())
}

fn drawn(out: &egui::FullOutput, text: &str) -> bool {
    find_text_in_shapes(&out.shapes, text).is_some()
}

fn click(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, page: Page, text: &str) {
    let out = settled(ctx, theme, state, page);
    let pos = find_text_in_shapes(&out.shapes, text).unwrap_or_else(|| panic!("{text:?} is drawn")).rect.center();
    let m = egui::Modifiers::default();
    // A second after the last click, as a person clicks (two clicks closer are a double-click).
    frame(ctx, theme, state, page, 1.0, vec![egui::Event::PointerMoved(pos)]);
    frame(ctx, theme, state, page, 0.0, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    frame(ctx, theme, state, page, 0.0, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
}

/// Type `text` into the field focused by the last click.
fn type_text(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, page: Page, text: &str) {
    frame(ctx, theme, state, page, 0.0, vec![egui::Event::Text(text.to_string())]);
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
fn colony_draws_how_to_trade_your_trades_and_the_sell_orders() {
    let (ctx, theme) = ctx_and_theme();
    let mut gs = market_state();
    let mut asked = trade("t-asked", ANN, ME, "pending");
    asked.message = "Your axe for my seeds?".into();
    let mut making = trade("t-making", ME, ANN, "active");
    making.initiator_items = vec![GuiTradeItem { name: "Wheat".into(), quantity: 20, ..Default::default() }];
    let done = trade("t-done", ME, CY, "completed");
    gs.market.trades = vec![asked, making, done];

    let out = settled(&ctx, &theme, &mut gs, Page::Colony);
    assert!(drawn(&out, "Trading between players"), "the card's heading");
    assert!(drawn(&out, "How a trade works"), "how two players trade, first");
    assert!(drawn(&out, "Your trades"), "the band's heading is drawn");
    assert!(drawn(&out, "Asks to trade with you"), "a request to me, in words from my side");
    assert!(drawn(&out, "Making offers"), "a trade under way");
    assert!(drawn(&out, "You give 1, you get 0"), "what each side offers, from my side");
    assert!(drawn(&out, "Accept"), "a request to me is answered from its card");
    assert!(drawn(&out, "Your trade history (1)"), "the finished trade is counted in the history");
    assert!(!drawn(&out, "With cy-key-2"), "a finished trade is not a card in the band (the history is folded)");
    assert!(drawn(&out, "With ann-key-1"), "the trades in progress name who with");
    assert!(drawn(&out, "Trade with someone"), "the one button that starts a trade with a person");
    assert!(drawn(&out, "Sell orders"), "the sell orders under the trades");
    assert!(drawn(&out, "Search"), "found by item type");
}

#[test]
fn a_trade_with_someone_opens_when_it_arrives() {
    let (ctx, theme) = ctx_and_theme();
    let mut gs = market_state();
    let (client, sent) = crate::net::ws_client::WsClient::recording();
    gs.chat.ws_client = Some(client);
    gs.market.trades_synced = true;

    click(&ctx, &theme, &mut gs, Page::Colony, "Trade with someone");
    click(&ctx, &theme, &mut gs, Page::Colony, "Paste the other person's public key");
    type_text(&ctx, &theme, &mut gs, Page::Colony, ANN);
    while sent.try_recv().is_ok() {}
    click(&ctx, &theme, &mut gs, Page::Colony, "Send request");
    let frames: Vec<serde_json::Value> = sent.try_iter().filter_map(|s| serde_json::from_str(&s).ok()).collect();
    let req = frames.iter().find(|f| f["type"] == "trade_request").expect("Send request sends a trade request");
    assert_eq!(req["target_key"], ANN, "to the key typed");
    assert_eq!(frames.iter().filter(|f| f["type"] == "trade_request").count(), 1, "one request");

    // The relay sends the trade back: it opens in place of the sell orders.
    gs.market.trades.insert(0, trade("t-ask", ME, ANN, "pending"));
    let out = settled(&ctx, &theme, &mut gs, Page::Colony);
    assert!(drawn(&out, "Waiting for them to accept."), "the new trade opens by itself");
    assert!(!drawn(&out, "Sell orders"), "in place of the sell orders");
    assert!(drawn(&out, "Back to the sell orders"), "with the way back");
    click(&ctx, &theme, &mut gs, Page::Colony, "Back to the sell orders");
    let out = settled(&ctx, &theme, &mut gs, Page::Colony);
    assert!(!drawn(&out, "Waiting for them to accept.") && drawn(&out, "Sell orders"), "Back closes it");
}

#[test]
fn lifes_market_draws_its_listings_and_none_of_the_games_trading() {
    let (ctx, theme) = ctx_and_theme();
    let mut gs = market_state();
    let (client, _sent) = crate::net::ws_client::WsClient::recording();
    gs.chat.ws_client = Some(client);
    gs.market.listings_synced = true;
    gs.market.trades = vec![trade("t-making", ME, ANN, "active")];
    gs.market.listings = vec![listing("l-axe", "Felling axe", ANN)];

    let out = settled(&ctx, &theme, &mut gs, Page::Life);
    assert!(!drawn(&out, "Your trades") && !drawn(&out, "Trade with someone"), "no trades on Life's Market");
    assert!(drawn(&out, "Trading game items with other players is on Colony, under Play."), "it says where they are");
    click(&ctx, &theme, &mut gs, Page::Life, "Classifieds");
    let out = settled(&ctx, &theme, &mut gs, Page::Life);
    assert!(drawn(&out, "Felling axe"), "the listings draw");
    click(&ctx, &theme, &mut gs, Page::Life, "View");
    let out = settled(&ctx, &theme, &mut gs, Page::Life);
    assert!(!drawn(&out, "Make an offer") && !drawn(&out, "Open the trade"), "a real listing carries no game-item offer");
}

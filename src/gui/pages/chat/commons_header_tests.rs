//! A Commons room says what it is about (BUG-565, 2026-12-19). The operator, on v0.1594.0 with
//! the Commons room #crypto open: "It appears channels aren't displaying the description anywhere.
//! I see where it is linked from but, not description." Every room he had open was a Commons room
//! (all four are bridged by both of his servers), and a Commons room's header named only the
//! servers that carry it: the description each server's list holds for the room was never read.
//! Drawn for real under a headless context, on a desktop and on a phone; each test was seen red
//! once before the fix, and what it saw is at the test.

use super::*;
use crate::gui::{ChatChannel, ServerConnection};

const DESKTOP: egui::Vec2 = egui::vec2(1280.0, 800.0);
const PHONE: egui::Vec2 = egui::vec2(412.0, 915.0);
const ACTIVE: &str = "https://united-humanity.us";
const PARKED: &str = "https://public.guide";

fn headless(phone: bool) -> (egui::Context, Theme) {
    humanity_core::platform::device::set_phone_preview_here(Some(phone));
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
    (ctx, theme)
}

/// A few headless frames (no GPU) of `draw` on a `screen`; the last frame's output.
fn frames(ctx: &egui::Context, screen: egui::Vec2, mut draw: impl FnMut(&egui::Context)) -> egui::FullOutput {
    let mut out = None;
    for _ in 0..4 {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, screen)), ..Default::default() };
        out = Some(ctx.run_pass(input, |ctx| draw(ctx)));
    }
    out.expect("frames ran")
}

/// Whether a drawn text holds `words`.
fn drawn(out: &egui::FullOutput, words: &str) -> bool {
    crate::gui::screen_surface::find_text_in_shapes(&out.shapes, words).is_some()
}

/// The operator's two servers, linked both ways, each listing #crypto as a bridged room with the
/// description given (empty: that server's list has none), and the Commons room #crypto open.
fn crypto_on_both(active_desc: &str, parked_desc: &str) -> GuiState {
    crate::config::keep_saves_off_disk();
    let crypto = |desc: &str| ChatChannel { id: "crypto".into(), name: "crypto".into(), description: desc.into(), federated: true, ..Default::default() };
    let mut state = GuiState::default();
    state.shell.onboarding_complete = true;
    state.servers.server_url = ACTIVE.into();
    state.chat.connected_server_url = ACTIVE.into();
    state.chat.ws_client = Some(crate::net::ws_client::WsClient::recording().0);
    state.chat.chat_channels = vec![crypto(active_desc)];
    let mut pg = ServerConnection { url: PARKED.into(), identified: true, channels: vec![crypto(parked_desc)], ..Default::default() };
    pg.ws = Some(crate::net::ws_client::WsClient::recording().0);
    state.chat.connections.push(pg);
    state.chat.federation_links.link_for_tests(ACTIVE, PARKED);
    state.chat.federation_links.link_for_tests(PARKED, ACTIVE);
    state.chat.chat_active_channel = "commons:crypto".into();
    assert!(commons_carriers(&state, "crypto").is_commons(), "the test's #crypto is a Commons room");
    state
}

/// The words a Commons room's carriers are named by somewhere on the screen: "Commons: ..." with
/// the servers signed in.
fn commons_words() -> String {
    humanity_core::i18n::tf("chat.phone.commons", &[("servers", &"")]).trim().to_string()
}

/// A COMMONS ROOM'S HEADER SAYS WHAT THE ROOM IS ABOUT, beside where it is linked from: the
/// description its servers' lists hold, the active server's first; and when the active server's
/// list has none, a description another carrier's list holds.
///
/// Seen red 2026-12-19 before the fix: "the Commons room's header draws the description the active
/// server's list holds" (the header held "# crypto" and "|  Commons: united-humanity.us +
/// public.guide" and nothing else).
#[test]
fn a_commons_rooms_header_draws_its_description() {
    let (ctx, theme) = headless(false);
    let mut state = crypto_on_both("Prices, wallets and keeping your keys safe", "");
    let out = frames(&ctx, DESKTOP, |ctx| draw(ctx, &theme, &mut state));
    assert!(drawn(&out, "Prices, wallets and keeping your keys safe"), "the Commons room's header draws the description the active server's list holds");
    assert!(drawn(&out, &commons_words()), "the header still names where the room is linked from");

    let (ctx, theme) = headless(false);
    let mut state = crypto_on_both("", "Talk about coins and how they work");
    let out = frames(&ctx, DESKTOP, |ctx| draw(ctx, &theme, &mut state));
    assert!(drawn(&out, "Talk about coins and how they work"), "with none on the active server, the header draws another carrier's description");
}

/// The active server's description comes first; a carrier's list with none is passed over; a
/// server that is not one of the room's carriers is never asked.
///
/// Seen red 2026-12-19 before the fix: it did not compile, there being nothing that read a
/// Commons room's description (`commons_description`).
#[test]
fn a_commons_rooms_description_is_its_carriers_first_one() {
    let state = crypto_on_both("From this server", "From the other");
    assert_eq!(super::commons::commons_description(&state, "crypto"), "From this server");
    let state = crypto_on_both("  ", "From the other");
    assert_eq!(super::commons::commons_description(&state, "crypto"), "From the other", "a blank description is none");
    let mut state = crypto_on_both("", "");
    // A third server of mine lists #crypto too, with a description, but bridges with neither.
    state.chat.connections.push(ServerConnection {
        url: "http://127.0.0.1:3210".into(),
        identified: true,
        channels: vec![ChatChannel { id: "crypto".into(), name: "crypto".into(), description: "Not this room".into(), federated: true, ..Default::default() }],
        ..Default::default()
    });
    assert_eq!(super::commons::commons_description(&state, "crypto"), "", "a server linked to neither carrier is not asked");
}

/// ON A PHONE, a Commons room's line under its title is its description, and About this room holds
/// the description under Description, with where it is linked from under Server (before, both
/// held "Commons: ...", so About said nothing about the room).
///
/// Seen red 2026-12-19 before the fix: "a phone's header draws the Commons room's description"; and
/// with the header fixed but About this room not yet: "the description is drawn in the header and
/// in About this room, not 1 time(s)" (About held the carriers under Description).
#[test]
fn a_phone_shows_a_commons_rooms_description_and_about_this_room_holds_it() {
    let (ctx, theme) = headless(true);
    let mut state = crypto_on_both("Coins and keys", "");
    let header = frames(&ctx, PHONE, |ctx| {
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique("chat_phone_shows_rooms"), false));
        super::phone::columns(ctx, &theme, &mut state);
    });
    assert!(drawn(&header, "Coins and keys"), "a phone's header draws the Commons room's description");

    let about = frames(&ctx, PHONE, |ctx| {
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique("chat_phone_shows_rooms"), false));
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique("chat_phone_room_info_open"), true));
        super::phone::columns(ctx, &theme, &mut state);
    });
    assert!(drawn(&about, humanity_core::i18n::t("chat.phone.info_about")), "About this room is open");
    let times = crate::gui::screen_surface::find_text_in_shapes(&about.shapes, "Coins and keys").map_or(0, |f| f.matches);
    assert!(times >= 2, "the description is drawn in the header and in About this room, not {times} time(s)");
    assert!(!drawn(&about, humanity_core::i18n::t("chat.phone.info_none")), "About this room does not say the room has no description");
    assert!(drawn(&about, &commons_words()), "About this room names where the room is linked from");
}

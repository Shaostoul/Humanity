//! Title screen / onboarding screen.
//!
//! First-run: walks user through the language (title_language.rs), welcome, server connection,
//! identity setup.
//! Returning user: shows the main hub with quick-access buttons.

use egui::{Align2, RichText, Vec2};
use crate::gui::widgets::TouchField;
use crate::gui::{connect_target, GuiPage, GuiState, OFFICIAL_SERVER, VERSION};
use crate::gui::pages::own_name::first_run;
use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::widgets::Hint;
use humanity_core::i18n::{t, tf};
use crate::gui::widgets::window_fit::Fitted as _; // every window fits a phone (2026-11-23)

#[cfg(test)]
thread_local! {
    /// Test-only stand-in for the build version. The menu prints it, so its
    /// snapshot changed on every release and could never be a baseline.
    /// `set_version_for_snapshot` pins it for the calling thread, the way
    /// `maps::set_clock_for_snapshot` pins that page's clock.
    static TEST_VERSION: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}

/// Test-only: pin (or with `None`, release) the version this menu shows, for
/// the calling thread.
#[cfg(test)]
pub(crate) fn set_version_for_snapshot(version: Option<&'static str>) {
    TEST_VERSION.with(|c| c.set(version));
}

/// The version the menu prints: the build's own, except under a snapshot pin.
fn shown_version() -> &'static str {
    #[cfg(test)]
    if let Some(v) = TEST_VERSION.with(|c| c.get()) {
        return v;
    }
    VERSION
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // Full-screen dark backdrop — derived from theme.bg_primary with 94% alpha
    // so the 3D world (if rendered behind) shows through faintly.
    // Over what the panels leave free, not the whole screen: the unfinished-software strip
    // (gui/bottom_strip.rs) is a panel on the same background layer, drawn first, and a
    // whole-screen fill here darkened it to near black (seen in the wip_strip_title snapshot).
    let bg = theme.bg_primary();
    let screen = ctx.root_ui(|r| r.available_rect_before_wrap());
    let painter = ctx.layer_painter(egui::LayerId::background());
    painter.rect_filled(screen, 0.0, crate::gui::theme::translucent(bg, 240));

    // The language comes first of all (2026-12-08, gap C10 (b) of docs/design/mobile-pilot.md):
    // a person who cannot read the next screens' words cannot choose anything on them. Before the
    // storage chooser too, which it leaves undecided (the language is kept in memory until the
    // settings are saved).
    if !state.shell.onboarding_complete && state.shell.onboarding_step == language::STEP {
        draw_onboarding(ctx, theme, state);
        return;
    }

    // First-boot storage chooser (v0.707, operator design): on a truly fresh
    // machine (nothing beside the exe, nothing in the OS dir) the user picks
    // WHERE HumanityOS keeps their files BEFORE anything is written -- ahead
    // of identity creation, so the encrypted identity lands in the chosen
    // place. Existing installs never see this (they detect Installed /
    // LegacyBesideExe / Portable from what's already on disk).
    if humanity_core::storage::mode() == humanity_core::storage::StorageMode::Undecided
        && !state.shell.onboarding_complete
    {
        draw_storage_chooser(ctx, theme);
        return;
    }

    if !state.shell.onboarding_complete {
        draw_onboarding(ctx, theme, state);
    } else {
        draw_hub(ctx, theme, state);
    }
}

/// The first-boot "where should HumanityOS keep your files?" step. Two clear
/// choices; nothing is written to disk until one is made. GUI-first rule:
/// this is an in-app step, never an installer-only or CLI decision.
fn draw_storage_chooser(ctx: &egui::Context, theme: &Theme) {
    // The title screen's own windows are its page (layer 40, gui/layers.rs): the warning's details
    // popup covers them.
    crate::gui::layers::window(ctx, egui::Id::unique("storage_chooser"), "storage_chooser", crate::gui::layers::Layer::PageFloat)
        .title_bar(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .fixed_size(Vec2::new(520.0, 0.0))
        .frame(egui::Frame::window(&ctx.global_style()).fill(theme.bg_card()))
        .show_fitted(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(24.0);
                ui.label(RichText::new(t("onboarding.welcome_to")).size(16.0).color(theme.text_secondary()));
                ui.label(RichText::new("HumanityOS").size(32.0).color(theme.accent())); // i18n-exempt: the name
                ui.add_space(18.0);
                ui.label(
                    RichText::new(t("onboarding.files.title"))
                        .size(17.0)
                        .strong()
                        .color(theme.text_primary()),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(t("onboarding.files.body"))
                        .size(13.0)
                        .color(theme.text_muted()),
                );
                ui.add_space(18.0);

                if widgets::Button::primary(t("onboarding.files.user_folder")).show(ui, theme) {
                    humanity_core::storage::choose_installed();
                }
                ui.label(
                    RichText::new(t("onboarding.files.user_folder_note"))
                    .size(12.5)
                    .color(theme.text_secondary()),
                );
                ui.add_space(14.0);

                if widgets::Button::secondary(t("onboarding.files.portable")).show(ui, theme) {
                    humanity_core::storage::choose_portable();
                }
                ui.label(
                    RichText::new(t("onboarding.files.portable_note"))
                    .size(12.5)
                    .color(theme.text_secondary()),
                );
                ui.add_space(22.0);
            });
        });
}

/// First-run onboarding flow.
fn draw_onboarding(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let frame = egui::Frame::window(&ctx.global_style()).fill(theme.bg_card());
    // The part of the window a person can see (on a phone, the window less its bars and the
    // on-screen keyboard: gui/visible_area.rs). The card is never wider than that, and its steps
    // scroll inside it when they are taller, so the recovery phrase box can be brought above the
    // keyboard (2026-11-22; before, the card was 500 points wide on a 412-point phone and had no
    // scroll, so the keyboard covered the box with no way to reach it).
    // And only the part above the unfinished-software warning (2026-12-28): centred on the whole
    // window, a step nearly as tall as the window lay over the warning's words (the language step
    // in Spanish at 1280 x 720, once there were twelve languages; translation_fit_tests.rs).
    let card = egui::Id::unique("onboarding");
    let room = crate::gui::bottom_strip::room_above(ctx);
    let chrome = frame.total_margin().sum();
    let widest = if state.shell.onboarding_step == language::STEP { language::CARD_WIDTH } else { 500.0 };
    let width = (room.width() - chrome.x - 8.0).clamp(200.0, widest);
    let body_max_h = (room.height() - chrome.y - 8.0).max(120.0);
    let body_id = egui::Id::unique("onboarding_body");
    let body_h = crate::gui::visible_area::body_height(ctx, body_id, body_max_h);
    // On a phone or any small screen the card's body is fitted and scrolls by itself
    // (widgets/window_fit.rs, 2026-11-23); its own scrolling body stays for a desktop.
    let fitted = crate::gui::widgets::window_fit::small(ctx);
    crate::gui::layers::window(ctx, card, "onboarding", crate::gui::layers::Layer::PageFloat)
        .title_bar(false)
        .resizable(false)
        // Centred in that room, as the app's dialogs are (widgets/dialog.rs).
        .constrain_to(crate::gui::widgets::window_fit::constrain_rect(ctx, card, room))
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        // Width fixed, height from the content (the storage chooser's
        // pattern). A fixed 520 px height clipped the identity step, which is
        // taller once the 24 words are showing: the Back button under Finish
        // Setup was cut in half (2026-09-27 snapshot review).
        // As tall as the step, scrolling when the visible area is shorter (visible_area.rs).
        .fixed_size(Vec2::new(width, if fitted { 0.0 } else { body_h }))
        .frame(frame)
        .show_fitted(ctx, |ui| {
            let mut steps = |ui: &mut egui::Ui| match state.shell.onboarding_step {
                language::STEP => language::draw(ui, theme, state),
                0 => draw_step_welcome(ui, theme, state),
                1 => draw_step_server(ui, theme, state),
                2 => draw_step_identity(ui, theme, state),
                stay::STEP => stay::draw(ui, theme, state),
                _ => draw_step_ready(ui, theme, state),
            };
            if fitted {
                steps(ui);
            } else {
                crate::gui::visible_area::scrolling_body(ui, body_id, body_h, body_max_h, steps);
            }
        });
}

/// The Library slug of docs/user/what_is_protected.md, "What is protected, and what is not" (gap F3
/// of docs/design/mobile-pilot.md; `gui/loaders.rs` `library_slug_of_file`), which the welcome step
/// and Settings > Safety open. A test keeps it shipped.
pub(crate) const PROTECTED_SLUG: &str = "what-is-protected";

/// Step 0: Welcome
fn draw_step_welcome(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.vertical_centered(|ui| {
        ui.add_space(30.0);
        ui.label(RichText::new(t("onboarding.welcome_to")).size(18.0).color(theme.text_secondary()));
        ui.add_space(4.0);
        ui.label(RichText::new("HumanityOS").size(36.0).color(theme.accent())); // i18n-exempt: the name
        ui.add_space(8.0);
        ui.label(RichText::new(t("humanity.mission")).size(14.0).color(theme.text_secondary()));
        ui.add_space(30.0);

        ui.label(RichText::new(t("onboarding.what_it_is")).size(14.0).color(theme.text_primary()));

        ui.add_space(12.0);

        ui.label(RichText::new(t("onboarding.identity_is")).size(13.0).color(theme.text_muted()));

        ui.add_space(30.0);

        if widgets::primary_button(ui, theme, &format!("   {}   ", t("onboarding.get_started"))) {
            state.shell.onboarding_step = 1;
        }
        ui.add_space(8.0);
        if crate::gui::widgets::touch::small_button(ui, t("onboarding.skip_setup")).clicked() {
            skip_setup(state);
            state.save_settings();
        }
        ui.add_space(4.0);
        // Back to the language step, which comes first (2026-12-08).
        if crate::gui::widgets::touch::small_button(ui, t("onboarding.back")).hint("onboarding.welcome_back_hint").clicked() {
            state.shell.onboarding_step = language::STEP;
        }
        ui.add_space(12.0);
        // What is protected, and what is not (2026-12-08, gap F3 of docs/design/mobile-pilot.md):
        // the short page in plain words, in a window over the setup (bottom_strip.rs
        // `open_library_doc`), so it is read without leaving the setup.
        if crate::gui::widgets::touch::link(ui, RichText::new(t("onboarding.protected_link")).size(13.0).color(theme.accent()).underline())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .hint("onboarding.protected_link_hint")
            .clicked()
        {
            let ctx = ui.ctx().clone();
            crate::gui::bottom_strip::open_library_doc(&ctx, state, PROTECTED_SLUG, "protected_page.body");
        }

        ui.add_space(16.0);
        ui.label(RichText::new(format!("v{}", shown_version())).size(11.0).color(theme.text_muted()));
    });
}

/// `<server_url>/health` -- the same endpoint every relay instance exposes
/// (`GET /health`, see src/relay/mod.rs), used here purely as a lightweight
/// reachability probe. Mirrors `chat::derive_ws_url`'s normalization but
/// keeps the http(s) scheme instead of converting to ws(s).
fn derive_health_url(url: &str) -> String {
    let base = url.trim_end_matches('/');
    if base.ends_with("/health") {
        base.to_string()
    } else {
        format!("{base}/health")
    }
}

/// The server step's Connect, as the Chat page's: it checks the server the Chat page's Connect
/// dials for this field (`connect_target`, the official server for an empty field), and the
/// field then holds it, so the ready step names that server and the app dials it once setup is
/// done; the address is chosen now, no longer being typed. Returns the address of its
/// `/health`. Before BUG-160's follow-up an empty field was checked as "/health", which fails,
/// while the step said the official server was the default.
fn choose_server_to_check(state: &mut GuiState) -> String {
    state.servers.server_url = connect_target(&state.servers.server_url).to_string();
    state.servers.server_field_draft = false;
    derive_health_url(&state.servers.server_url)
}

/// What the server step says under its field: the empty field's suggestion is the official
/// server, which Connect uses, the way the Chat page's connect form shows it (`connect_target`).
/// It used to say "Default: united-humanity.us", and a new player who cleared the field and
/// pressed Skip ended with no server, as an empty field means (BUG-160).
fn empty_field_note() -> String {
    let host = OFFICIAL_SERVER.trim_start_matches("https://");
    tf("onboarding.server.empty_note", &[("host", &host)])
}

#[cfg(test)]
thread_local! {
    /// Test-only: the `/health` addresses the server step's Connect checked on this thread. A
    /// test build records them instead of sending the request, so a test can press Connect
    /// without reaching any server (BUG-160 was rigs reaching the live one).
    static CHECKS_STARTED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Poll the in-flight reachability check (if any) started by the "Connect"
/// button below, applying its result to `server_connected`/
/// `server_check_error` once it arrives. A no-op while idle or still
/// checking. Extracted so the receive-and-apply logic is unit-testable
/// without a real network call or a real egui frame.
fn poll_server_check(state: &mut GuiState) {
    let Some(rx) = state.servers.server_check_rx.as_ref() else { return };
    match rx.try_recv() {
        Ok(Ok(())) => {
            state.servers.server_connected = true;
            state.servers.server_check_error.clear();
            state.servers.server_check_rx = None;
        }
        Ok(Err(e)) => {
            state.servers.server_connected = false;
            state.servers.server_check_error = e;
            state.servers.server_check_rx = None;
        }
        Err(std::sync::mpsc::TryRecvError::Empty) => {} // still checking
        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
            state.servers.server_connected = false;
            state.servers.server_check_error = t("onboarding.server.check_died").to_string();
            state.servers.server_check_rx = None;
        }
    }
}

/// Step 1: Server connection
fn draw_step_server(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    poll_server_check(state);
    ui.vertical_centered(|ui| {
        ui.add_space(20.0);
        ui.label(RichText::new(t("onboarding.server.title")).size(24.0).color(theme.accent()));
        ui.add_space(8.0);
        ui.label(RichText::new(t("onboarding.server.body")).size(13.0).color(theme.text_secondary()));
        ui.add_space(24.0);
    });

    ui.horizontal(|ui| {
        ui.add_space(side_pad(ui));
        ui.label(RichText::new(t("onboarding.server.address")).size(14.0).color(theme.text_primary()));
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.add_space(side_pad(ui));
        let response = ui.add_sized(
            Vec2::new(field_width(ui), 30.0),
            egui::TextEdit::singleline(&mut state.servers.server_url).touch(ui)
                .hint_text(OFFICIAL_SERVER),
        );
        // Above a phone's keyboard once it opens (gui/visible_area.rs).
        crate::gui::visible_area::keep_in_view(ui, &response);
        if response.changed() {
            // The URL changed -- any in-flight or previous check result is
            // for a different address now, so drop it rather than apply a
            // stale outcome to the newly-typed URL.
            state.servers.server_connected = false;
            state.servers.server_check_error.clear();
            state.servers.server_check_rx = None;
            // As on the Chat page, an address typed here is dialled by Connect, never by
            // itself once setup is done (BUG-160): Skip leaves it undialled.
            state.hold_dialling_until_connect();
        }
    });

    ui.add_space(8.0);
    // Wrapped to the card (a plain label in a row ran past a phone's edge, 2026-11-27).
    indented_note(ui, RichText::new(empty_field_note()).size(11.0).color(theme.text_muted()));

    ui.add_space(16.0);

    if state.servers.server_connected {
        ui.horizontal(|ui| {
            ui.add_space(side_pad(ui));
            ui.label(RichText::new(t("onboarding.server.reachable")).size(14.0).color(theme.success()));
        });
    } else if state.servers.server_check_rx.is_some() {
        ui.horizontal(|ui| {
            ui.add_space(side_pad(ui));
            ui.label(RichText::new(t("onboarding.server.checking")).size(14.0).color(theme.text_muted()));
        });
    } else if !state.servers.server_check_error.is_empty() {
        ui.horizontal(|ui| {
            ui.add_space(side_pad(ui));
            ui.label(RichText::new(&state.servers.server_check_error).size(12.0).color(theme.danger()));
        });
    }

    ui.add_space(20.0);
    ui.vertical_centered(|ui| {
        if !state.servers.server_connected {
            let checking = state.servers.server_check_rx.is_some();
            if widgets::primary_button(ui, theme, &format!("  {}  ", t(if checking { "onboarding.server.checking" } else { "chat.left_panel.connect" }))) && !checking {
                // A real lightweight reachability probe (GET .../health, the
                // same endpoint every relay exposes) on a background thread --
                // see poll_server_check's doc comment for why this isn't the
                // full WS identify handshake (that genuinely can't happen
                // until onboarding completes and identity exists).
                let (tx, rx) = std::sync::mpsc::channel();
                state.servers.server_check_rx = Some(rx);
                state.servers.server_check_error.clear();
                let health_url = choose_server_to_check(state);
                #[cfg(test)]
                CHECKS_STARTED.with(|checks| checks.borrow_mut().push(health_url.clone()));
                if !cfg!(test) {
                    std::thread::spawn(move || {
                        let result = crate::net::http::get(&health_url)
                            .call()
                            .map(|_| ())
                            .map_err(|e| tf("server_settings.page.health_unreachable", &[("path", &health_url), ("error", &e)]));
                        let _ = tx.send(result);
                    });
                }
            }
        } else {
            if widgets::primary_button(ui, theme, &format!("  {}  ", t("onboarding.language_continue"))) {
                state.shell.onboarding_step = 2;
            }
        }
        ui.add_space(8.0);
        if crate::gui::widgets::touch::small_button(ui, t("onboarding.server.skip")).clicked() {
            skip_server_step(state);
        }
        ui.add_space(4.0);
        if crate::gui::widgets::touch::small_button(ui, t("onboarding.back")).clicked() {
            state.shell.onboarding_step = 0;
        }
    });
}

#[cfg(test)]
mod server_check_tests {
    use super::{derive_health_url, poll_server_check};
    use crate::gui::GuiState;

    #[test]
    fn derive_health_url_appends_the_endpoint() {
        assert_eq!(derive_health_url("https://united-humanity.us"), "https://united-humanity.us/health");
        assert_eq!(derive_health_url("https://united-humanity.us/"), "https://united-humanity.us/health");
    }

    #[test]
    fn derive_health_url_is_idempotent() {
        // Must not double-append if it's somehow already there.
        assert_eq!(
            derive_health_url("https://united-humanity.us/health"),
            "https://united-humanity.us/health"
        );
    }

    #[test]
    fn poll_is_a_no_op_when_idle() {
        let mut state = GuiState::default();
        assert!(state.servers.server_check_rx.is_none());
        poll_server_check(&mut state);
        assert!(!state.servers.server_connected);
        assert!(state.servers.server_check_error.is_empty());
    }

    #[test]
    fn poll_applies_a_success_result() {
        let mut state = GuiState::default();
        let (tx, rx) = std::sync::mpsc::channel();
        state.servers.server_check_rx = Some(rx);
        state.servers.server_check_error = "stale error from a previous check".to_string();
        tx.send(Ok(())).unwrap();
        poll_server_check(&mut state);
        assert!(state.servers.server_connected);
        assert!(state.servers.server_check_error.is_empty(), "a fresh success must clear a stale error");
        assert!(state.servers.server_check_rx.is_none(), "the receiver is consumed once the result lands");
    }

    #[test]
    fn poll_applies_a_failure_result_without_faking_connected() {
        let mut state = GuiState::default();
        let (tx, rx) = std::sync::mpsc::channel();
        state.servers.server_check_rx = Some(rx);
        tx.send(Err("Could not reach https://bad.example/health: timeout".to_string())).unwrap();
        poll_server_check(&mut state);
        assert!(!state.servers.server_connected, "a failed reachability check must never flip server_connected true");
        assert_eq!(state.servers.server_check_error, "Could not reach https://bad.example/health: timeout");
        assert!(state.servers.server_check_rx.is_none());
    }

    #[test]
    fn poll_leaves_state_untouched_while_still_checking() {
        let mut state = GuiState::default();
        let (_tx, rx) = std::sync::mpsc::channel(); // sender kept alive, nothing sent yet
        state.servers.server_check_rx = Some(rx);
        poll_server_check(&mut state);
        assert!(!state.servers.server_connected);
        assert!(state.servers.server_check_rx.is_some(), "still checking -- must not clear the receiver early");
    }

    #[test]
    fn poll_handles_a_dropped_sender_without_fabricating_success() {
        let mut state = GuiState::default();
        let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
        state.servers.server_check_rx = Some(rx);
        drop(tx); // simulates the background thread dying without sending
        poll_server_check(&mut state);
        assert!(!state.servers.server_connected, "a dead checker thread must never be reported as reachable");
        assert!(!state.servers.server_check_error.is_empty());
        assert!(state.servers.server_check_rx.is_none());
    }
}

/// BUG-160's follow-up (the review of its completion, item 10): the onboarding's server step
/// keeps the Chat page's rule for its field. An empty field is no server, its suggestion is the
/// official server, Connect checks and takes `connect_target`, and an address typed and never
/// connected is not dialled by itself. Drawn, clicked and typed into headlessly; Connect's
/// request is recorded, never sent.
#[cfg(test)]
mod server_step_tests {
    use super::{draw_step_server, empty_field_note, finish_onboarding, skip_server_step, CHECKS_STARTED};
    use crate::gui::screen_surface::find_text_in_shapes;
    use crate::gui::theme::Theme;
    use crate::gui::{GuiState, OFFICIAL_SERVER};

    fn headless() -> (egui::Context, Theme) {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        (ctx, theme)
    }

    /// One headless frame (no GPU) of the server step, with `events`.
    fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(900.0, 700.0))),
            events,
            ..Default::default()
        };
        ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_step_server(ui, theme, state)));
        })
    }

    /// Where the text drawn is exactly `text`. The button reads "  Connect  ", and
    /// `find_text_in_shapes` trims what it looks for, so it finds the heading "Connect to a
    /// Server" first.
    fn exactly(shapes: &[egui::epaint::ClippedShape], text: &str) -> Option<egui::Rect> {
        fn walk(shape: &egui::Shape, text: &str, found: &mut Option<egui::Rect>) {
            match shape {
                egui::Shape::Text(t) if t.galley.text() == text => *found = Some(t.galley.rect.translate(t.pos.to_vec2())),
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, text, found)),
                _ => {}
            }
        }
        let mut found = None;
        shapes.iter().for_each(|cs| walk(&cs.shape, text, &mut found));
        found
    }

    /// Press and release the pointer at `pos`, the way a person clicks.
    fn click_at(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, pos: egui::Pos2) {
        let m = egui::Modifiers::default();
        frame(ctx, theme, state, vec![egui::Event::PointerMoved(pos)]);
        frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
        frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
    }

    /// A new player who cleared the field presses Connect: the step checks the official server,
    /// the server the Chat page's Connect dials for an empty field (`connect_target`), and the
    /// field then holds it, so the ready step names it and the app dials it once setup is done.
    ///
    /// Seen red 2026-10-05 with the step's Connect as on 347c8f77b: "the server step's Connect
    /// checked [\"/health\"] for an empty field".
    #[test]
    fn the_server_steps_connect_with_an_empty_field_uses_the_official_server() {
        CHECKS_STARTED.with(|checks| checks.borrow_mut().clear());
        let mut state = GuiState::default();
        state.servers.server_url.clear();
        let (ctx, theme) = headless();
        let out = frame(&ctx, &theme, &mut state, Vec::new());
        let connect = exactly(&out.shapes, "  Connect  ").expect("the Connect button is drawn");
        click_at(&ctx, &theme, &mut state, connect.center());
        let checked = CHECKS_STARTED.with(|checks| checks.borrow().clone());
        assert_eq!(checked, vec![format!("{OFFICIAL_SERVER}/health")], "the server step's Connect checked {checked:?} for an empty field");
        assert_eq!(state.servers.server_url, OFFICIAL_SERVER, "the field does not hold the server Connect checked");
    }

    /// The step says what an empty field means the way the Chat page's connect form shows it:
    /// the official server is the empty field's suggestion, which Connect uses. It said
    /// "Default: united-humanity.us", and a new player who cleared the field and pressed Skip
    /// ended with no server, which is what an empty field means (BUG-160).
    ///
    /// Seen red 2026-10-05 with the step as on 347c8f77b: "the step still calls the official
    /// server a default".
    #[test]
    fn the_server_step_says_what_an_empty_field_means_as_the_chat_page_does() {
        let mut state = GuiState::default();
        state.servers.server_url.clear();
        let (ctx, theme) = headless();
        let out = frame(&ctx, &theme, &mut state, Vec::new());
        assert!(find_text_in_shapes(&out.shapes, "Default:").is_none(), "the step still calls the official server a default");
        assert!(exactly(&out.shapes, OFFICIAL_SERVER).is_some(), "the empty field does not suggest the official server");
        assert!(exactly(&out.shapes, &empty_field_note()).is_some(), "the step does not say what Connect does with an empty field");
        assert!(empty_field_note().contains(OFFICIAL_SERVER.trim_start_matches("https://")), "the note does not name the official server");
    }

    /// The Chat page's typing hold, on this step too: an address typed here and not checked with
    /// Connect is not dialled by itself once setup is done (the button says "stay offline"), as an
    /// address typed into the Chat page's field waits for its Connect. The address the step
    /// starts with, never edited, is dialled as before: chat connects by itself (first-hour audit).
    ///
    /// Seen red 2026-10-05 with the step's field as on 347c8f77b: "an address typed on the server
    /// step and skipped was dialled once setup was done".
    #[test]
    fn an_address_typed_on_the_server_step_and_skipped_is_not_dialled() {
        let skip_and_finish = |state: &mut GuiState| {
            skip_server_step(state);
            state.profile.user_name = "Ada".to_string();
            state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
            finish_onboarding(state);
        };
        let mut untouched = GuiState::default();
        skip_and_finish(&mut untouched);
        assert!(untouched.may_auto_connect(), "the setup itself must allow a connect");

        let mut state = GuiState::default();
        let (ctx, theme) = headless();
        let out = frame(&ctx, &theme, &mut state, Vec::new());
        let field = exactly(&out.shapes, OFFICIAL_SERVER).expect("the field holds the official server");
        click_at(&ctx, &theme, &mut state, field.center());
        let select_all = egui::Event::Key { key: egui::Key::A, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::COMMAND };
        frame(&ctx, &theme, &mut state, vec![select_all]);
        frame(&ctx, &theme, &mut state, vec![egui::Event::Text("https://my.server".into())]);
        assert_eq!(state.servers.server_url, "https://my.server", "the address did not reach the field");
        skip_and_finish(&mut state);
        assert!(!state.may_auto_connect(), "an address typed on the server step and skipped was dialled once setup was done");
    }
}

/// Step 2: Identity / display name
/// A note indented 40 px like the rest of the identity step, WRAPPING inside
/// the window with the same 40 px margin on the right. A plain label in a
/// `ui.horizontal` does not wrap: the long recovery-phrase warning stretched the
/// 500 px window to about 975 px (2026-09-27 snapshot review).
/// The recovery phrase box's id on the first-run identity step (the tests find it by this).
pub(crate) const PHRASE_BOX_ID: &str = "first_run_phrase_box";

/// The space before a setup field: 40 points on a window with room for it, none on a phone's width
/// (2026-11-22: the 40 points and a 380-point field ran past the side of a 412-point phone).
fn side_pad(ui: &egui::Ui) -> f32 {
    if ui.available_width() < 460.0 { 0.0 } else { 40.0 }
}

/// A setup field's width: 380 points, or what the row has left on a phone.
fn field_width(ui: &egui::Ui) -> f32 {
    ui.available_width().clamp(120.0, 380.0)
}

fn indented_note(ui: &mut egui::Ui, text: RichText) {
    ui.horizontal(|ui| {
        let pad = side_pad(ui);
        ui.add_space(pad);
        let w = (ui.available_width() - pad).max(120.0);
        ui.scope(|ui| {
            ui.set_max_width(w);
            ui.add(egui::Label::new(text).wrap());
        });
    });
}

/// The button that closes the first-run backup card once the words are written down.
pub(crate) const FIRST_RUN_DONE: &str = "onboarding.identity.wrote_them";

fn draw_step_identity(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.vertical_centered(|ui| {
        ui.add_space(20.0);
        ui.label(RichText::new(t("onboarding.identity.title")).size(24.0).color(theme.accent()));
        ui.add_space(8.0);
        ui.label(RichText::new(t("onboarding.identity.body")).size(13.0).color(theme.text_secondary()));
        ui.add_space(16.0);
    });

    ui.horizontal(|ui| {
        ui.add_space(side_pad(ui));
        ui.label(RichText::new(t("onboarding.identity.name")).size(14.0).color(theme.text_primary()));
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.add_space(side_pad(ui));
        // A name may hold emoji: drawn as the pack's pictures (docs/design/emoji.md rung 5).
        let size = Vec2::new(field_width(ui), 30.0);
        let name = widgets::emoji::text_box::show_sized(
            egui::TextEdit::singleline(&mut state.profile.user_name).touch(ui)
                .hint_text(t("onboarding.identity.name_box"))
                .layouter(&mut widgets::emoji::text_box::one_line),
            ui,
            size,
        ).response;
        crate::gui::visible_area::keep_in_view(ui, &name);
    });
    // What the name itself, or somebody who goes by it on the server, has against it, while the box
    // is still here to change it (2027-01-01).
    let word = first_run::word(state, ui.input(|i| i.time));
    let said = match &word {
        first_run::Word::Fine => None,
        first_run::Word::Asking => Some((t("names.asking"), theme.text_muted())),
        first_run::Word::Note(why) => Some((why.as_str(), theme.text_secondary())),
        first_run::Word::No(why) => Some((why.as_str(), theme.danger())),
    };
    if let Some((why, colour)) = said {
        ui.add_space(4.0);
        indented_note(ui, RichText::new(why).size(12.0).color(colour));
    }
    if word == first_run::Word::Asking {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
    }
    // How old one must be, as at every way in (data/rules/page.json; GitHub #285).
    ui.add_space(4.0);
    indented_note(ui, RichText::new(t("rules.age_line")).size(12.0).color(theme.text_secondary()));

    ui.add_space(12.0);

    // ── Generate a New Identity ──
    // The onboarding header promises the PQ identity is "generated
    // automatically" — but nothing actually created it (Finish Setup
    // only advanced the step), so new users ended up identity-less.
    // This button is that missing primitive.
    if state.identity.identity_keys.is_none() {
        ui.horizontal(|ui| {
            ui.add_space(side_pad(ui));
            if widgets::primary_button(ui, theme, &format!("  {}  ", t("settings.account.generate"))) {
                let seed = crate::net::identity::generate_new_seed();
                state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&seed);
                state.apply_pq_identity(); // derive Dilithium+Kyber + connect
                state.identity.identity_recovered = true;
                // Show the 24 recovery words RIGHT HERE (below) instead of
                // sending a brand-new user hunting through Settings for the
                // only backup of their account (first-run friction pass).
                state.prefs.settings.seed_phrase_visible = true;
                state.prefs.settings.seed_phrase_recovery_status =
                    t("onboarding.identity.created").to_string();
                state.identity.passphrase_needed = true;
                state.identity.passphrase_mode = crate::gui::PassphraseMode::SetNew;
            }
        });
        ui.add_space(4.0);
        indented_note(
            ui,
            RichText::new(t("onboarding.identity.create_note"))
                .size(11.0)
                .color(theme.text_secondary()),
        );
        ui.add_space(8.0);
    }

    // ── First-run seed backup, shown IN PLACE (the 24-word moment is the
    // scariest step in the whole funnel for a non-technical person -- the
    // words appear here with plain instructions the moment the identity is
    // created, not behind a Settings page they have never opened) ──
    if state.prefs.settings.seed_phrase_visible {
        if let Some(words) = state
            .identity.identity_keys
            .as_ref()
            .map(|keys| keys.recovery_phrase())
        {
            ui.add_space(10.0);
            indented_note(
                ui,
                RichText::new(t("onboarding.identity.write_words"))
                    .size(13.0)
                    .strong()
                    .color(theme.warning()),
            );
            indented_note(
                ui,
                RichText::new(t("onboarding.identity.write_words_why"))
                .size(11.0)
                .color(theme.text_secondary()),
            );
            // What a lost or wiped device keeps and loses (gap C11 (a) of
            // docs/design/mobile-pilot.md): the server holds direct messages for
            // `dm_mailbox_ttl_days` (src/relay/storage/dms.rs, 30 by default), older ones live only
            // here, and deleting the app's data (an uninstall on a phone, android/README.md) takes
            // the key with it.
            indented_note(ui, RichText::new(t("onboarding.lost_device")).size(11.0).color(theme.text_secondary()));
            ui.add_space(8.0);
            // Covered until the person shows them (widgets/phrase_cover.rs): a streamer showing
            // people what first run looks like must not put their words on screen by accident.
            ui.horizontal(|ui| {
                ui.add_space(side_pad(ui));
                ui.vertical(|ui| widgets::phrase_cover::words(ui, theme, "first_run_phrase", &words));
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add_space(side_pad(ui));
                if widgets::secondary_button(ui, theme, t(FIRST_RUN_DONE)) {
                    state.prefs.settings.seed_phrase_visible = false;
                    // The tour's first step (gui/first_minutes.rs) is already done.
                    state.shell.first_minutes.phrase_written = true;
                    state.prefs.settings.seed_phrase_recovery_status =
                        t("onboarding.identity.keep_paper").to_string();
                }
            });
            ui.add_space(8.0);
        }
    }

    // ── Restore from Recovery Phrase ──
    ui.horizontal(|ui| {
        ui.add_space(side_pad(ui));
        if crate::gui::widgets::touch::small_button(
            ui,
            t(if state.prefs.settings.seed_phrase_show_recover { "onboarding.identity.cancel_restore" } else { "onboarding.identity.restore" }),
        ).clicked() {
            state.prefs.settings.seed_phrase_show_recover = !state.prefs.settings.seed_phrase_show_recover;
            state.prefs.settings.seed_phrase_recovery_status.clear();
        }
    });
    // ── Or scan the code another device of yours shows (2026-12-08, the village pilot's gap
    // C11 (c)): its device-link code becomes this account through recover_from_seed, the path the
    // words take. On a desktop the scanner says scanning is on the phone and takes the pasted code.
    ui.horizontal(|ui| {
        ui.add_space(side_pad(ui));
        if widgets::Button::secondary(t("scan.this_account")).hint("scan.this_account_hint").show(ui, theme) {
            let now = ui.ctx().input(|i| i.time);
            crate::gui::scan::open(state, crate::gui::scan::ScanFor::ThisAccount, now);
        }
    });

    if state.prefs.settings.seed_phrase_show_recover {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.add_space(side_pad(ui));
            ui.vertical(|ui| {
                let phrase_box = ui.add(egui::TextEdit::multiline(&mut state.prefs.settings.seed_phrase_input).touch(ui)
                    .id(egui::Id::unique(PHRASE_BOX_ID))
                    .font(egui::FontId::monospace(theme.font_size_body)) // read letter by letter, as Settings' box (BUG-624)
                    .desired_width(field_width(ui))
                    .desired_rows(2)
                    .hint_text(t("onboarding.identity.phrase_box")));
                // On a phone, a keyboard with no suggestions that learns nothing (BUG-461).
                crate::gui::text_input::mark_private(ui.ctx(), phrase_box.id);
                // On a phone, kept above the keyboard with the line being typed showing, and the
                // words numbered under it to check against the paper (2026-11-22).
                crate::gui::visible_area::keep_in_view(ui, &phrase_box);
                widgets::phrase_typed::numbered(ui, theme, "first_run_restore", &state.prefs.settings.seed_phrase_input);
                ui.add_space(4.0);
                if widgets::primary_button(ui, theme, t("onboarding.identity.recover")) {
                    let phrase = state.prefs.settings.seed_phrase_input.trim().to_string();
                    match crate::net::identity::seed_from_phrase(&phrase).map(|s| s.to_vec()) {
                        // Restoring from the words means they are on paper already.
                        Ok(privkey_bytes) => recover_from_seed(state, privkey_bytes, true),
                        Err(e) => {
                            state.prefs.settings.seed_phrase_recovery_status = tf("settings.account.recover_error", &[("reason", &e)]);
                        }
                    }
                }
                if !state.prefs.settings.seed_phrase_recovery_status.is_empty() {
                    let color = if crate::gui::pages::settings::recover_failed(&state.prefs.settings.seed_phrase_recovery_status) {
                        theme.danger()
                    } else {
                        theme.success()
                    };
                    ui.label(RichText::new(&state.prefs.settings.seed_phrase_recovery_status).color(color).size(11.0));
                }
            });
        });
    }

    // Show current public key if set
    if !state.profile.profile_public_key.is_empty() {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.add_space(side_pad(ui));
            let key = &state.profile.profile_public_key;
            let short = if key.len() > 16 {
                format!("{}...{}", humanity_core::text::prefix(&key, 8), humanity_core::text::suffix(&key, 8))
            } else {
                key.clone()
            };
            ui.label(RichText::new(tf("onboarding.identity.key", &[("key", &short)])).size(11.0).color(theme.success()));
        });
    }

    ui.add_space(16.0);
    ui.vertical_centered(|ui| {
        let has_identity = state.identity.identity_keys.is_some();
        if has_identity {
            let chosen = matches!(word, first_run::Word::Fine | first_run::Word::Note(_));
            let finish = |ui: &mut egui::Ui| widgets::primary_button(ui, theme, &format!("  {}  ", t("onboarding.identity.finish")));
            if ui.add_enabled_ui(chosen, finish).inner {
                // Step F's recovery-phrase guard on the display name (it is sent whenever the app
                // connects): holding the phrase, setup stops there and the field goes back to the
                // name last saved.
                let typed = state.profile.user_name.clone();
                if crate::engine::warnings::guard_stops(state, &[&typed]) {
                    state.profile.user_name = crate::config::AppConfig::load().user_name;
                } else {
                    // On a phone with a server chosen, the offer of staying connected comes first.
                    state.shell.onboarding_step = stay::after_identity(state);
                }
            }
        } else {
            // Cannot finish without an identity — that was the ghost-
            // account bug. Force Generate or Recover first.
            ui.label(RichText::new(t("onboarding.identity.need_one"))
                .size(12.0).color(theme.warning()));
        }
        ui.add_space(4.0);
        if crate::gui::widgets::touch::small_button(ui, t("onboarding.back")).clicked() {
            state.shell.onboarding_step = 1;
        }
    });
}

/// Become the account whose 32-byte seed is `seed` (the first run's restore): from the recovery
/// phrase typed above, or, since 2026-12-08, from the device-link code another device of the
/// person's shows, scanned or pasted on this one (gui/scan/mod.rs, the village pilot's gap C11 (c)).
/// ONE path for both, so a scanned account is restored exactly as typed words are. `on_paper`: the
/// words were typed from paper, so the first minutes' "write your words down" is done; a scanned
/// code says nothing about paper, and the tour still asks.
pub(crate) fn recover_from_seed(state: &mut GuiState, privkey_bytes: Vec<u8>, on_paper: bool) {
    // Full-PQ: the chat identity is Dilithium3, derived
    // from the 32 bytes byte-identically to web (the
    // wallet's key is derived under its own label).
    // The key holder first (src/net/keys.rs): the identity is asked of it, never derived here.
    let Some(keys) = crate::net::keys::IdentityKeys::from_seed(&privkey_bytes) else {
        state.prefs.settings.seed_phrase_recovery_status = tf("settings.account.recover_error", &[("reason", &"not a 32-byte key")]);
        return;
    };
    match keys.pq_identity() {
        Ok(pq) => {
            if on_paper {
                state.shell.first_minutes.phrase_written = true;
            }
            state.prefs.settings.seed_phrase_recovery_status = tf(
                "onboarding.identity.recovered",
                &[("key", &format!("{}...{}", humanity_core::text::prefix(&pq.dilithium_hex, 8), humanity_core::text::suffix(&pq.dilithium_hex, 8)))],
            );
            state.identity.identity_keys = Some(keys);
            // Canonical: derive Dilithium+Kyber and
            // force the reconnect that sends our key
            // card (same path as unlock).
            state.apply_pq_identity();
            first_run::brought(state);
            state.identity.identity_recovered = true;
            state.prefs.settings.seed_phrase_input.clear();
            state.prefs.settings.seed_phrase_show_recover = false;
            // Prompt for a passphrase to encrypt the seed.
            state.identity.passphrase_needed = true;
            state.identity.passphrase_mode = crate::gui::PassphraseMode::SetNew;
        }
        Err(e) => {
            state.prefs.settings.seed_phrase_recovery_status = tf("settings.account.recover_error", &[("reason", &e)]);
        }
    }
}

/// Step 3: Ready
fn draw_step_ready(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.vertical_centered(|ui| {
        ui.add_space(side_pad(ui));
        ui.label(RichText::new(t("onboarding.ready.title")).size(28.0).color(theme.accent()));
        ui.add_space(16.0);

        let name_display = if state.profile.user_name.is_empty() {
            t("onboarding.ready.no_name").to_string()
        } else {
            state.profile.user_name.clone()
        };
        ui.label(RichText::new(tf("onboarding.ready.welcome", &[("name", &name_display)])).size(16.0).color(theme.text_primary()));

        ui.add_space(8.0);

        let server_status = if state.servers.server_connected {
            tf("onboarding.ready.connected", &[("server", &state.servers.server_url)])
        } else {
            t("onboarding.ready.offline").to_string()
        };
        ui.label(RichText::new(server_status).size(13.0).color(theme.text_secondary()));
        ui.add_space(8.0);
        ui.label(RichText::new(where_you_start(state)).size(13.0).color(theme.text_secondary()));

        ui.add_space(side_pad(ui));

        if widgets::primary_button(ui, theme, &format!("  {}  ", t("onboarding.ready.enter"))) {
            finish_onboarding(state);
            state.save_settings();
        }

        ui.add_space(30.0);
        // The keys are the 3D world's: a phone has neither the world nor the keys
        // (docs/design/phone-tester-path.md).
        if humanity_core::platform::device::has(humanity_core::platform::device::Capability::World3d) {
            ui.label(RichText::new(t("onboarding.ready.keys")).size(12.0).color(theme.text_muted()));
        }
    });
}

/// The welcome step's "Skip setup (offline mode)": onboarding done with no identity, into the
/// player's own home, alone (`GuiState::start_at_home_alone`), so an identity made later in
/// Settings does not quietly join a shared world either. The caller saves the config.
pub(crate) fn skip_setup(state: &mut GuiState) {
    state.shell.onboarding_complete = true;
    // A phone has no 3D world (Android rung A1): skipping lands on the pages, as Finish Setup does
    // there (docs/design/phone-tester-path.md; before 2026-11-27 it entered a world a phone never builds).
    if !humanity_core::platform::device::has(humanity_core::platform::device::Capability::World3d) {
        state.go(GuiPage::Chat, crate::gui::How::Beside);
        return;
    }
    state.start_at_home_alone();
    state.enter_world();
}

/// The server step's "Skip (stay offline)": the player chose not to use the server, so a
/// reachability check that already succeeded (or is still running) is dropped, and Enter does
/// not take it for a choice of that server's world (`finish_onboarding`).
pub(crate) fn skip_server_step(state: &mut GuiState) {
    state.servers.server_connected = false;
    state.servers.server_check_rx = None;
    state.servers.server_check_error.clear();
    state.shell.onboarding_step = 2;
}

/// The ready step's "Enter HumanityOS" (first-hour audit 2026-10-04, Blocker 1). A player who
/// connected to a server on the server step and pressed Continue chose it: Chat opens, and that
/// server's shared world is where their character goes, as before. Everyone else starts in
/// their own home, alone (`GuiState::start_at_home_alone`): chat still connects by itself, but
/// joining a server's WORLD is one deliberate pick in Characters. The caller saves the config
/// (a test never writes the real one).
pub(crate) fn finish_onboarding(state: &mut GuiState) {
    state.shell.onboarding_complete = true;
    // The first five minutes begin (gui/first_minutes.rs): the tour card shows on the
    // next page opened, and Esc in the world opens one.
    if !state.shell.first_minutes.started {
        state.shell.first_minutes.start();
    }
    // A phone has no 3D world yet (Android rung A1): its pages start on Chat.
    let world = humanity_core::platform::device::has(humanity_core::platform::device::Capability::World3d);
    if state.servers.server_connected || !world {
        state.go(GuiPage::Chat, crate::gui::How::Beside);
    } else {
        state.start_at_home_alone();
        state.enter_world(); // Enter the 3D world
    }
}

/// Where Enter puts the player, said on the ready step before they press it (first-hour audit
/// 2026-10-04, Blocker 1: the shared world used to be joined without a word).
fn where_you_start(state: &GuiState) -> &'static str {
    // A phone has no 3D world yet: Finish Setup opens the Chat page there (finish_onboarding).
    if !humanity_core::platform::device::has(humanity_core::platform::device::Capability::World3d) {
        return t("onboarding.phone_start");
    }
    if state.servers.server_connected {
        t("onboarding.ready.shared_world")
    } else {
        t("onboarding.ready.own_home")
    }
}

/// THE TITLE SCREEN, a returning player's (after onboarding is complete): a table of contents of
/// the whole app (2026-12-10, operator: "Let's see what it'd look like if it were like a table of
/// contents with organized buttons to all the pages").
///
/// - **The top:** the name, the motto, Online or Offline, and Enter World. Where the 3D world cannot
///   run (a phone, or a computer whose graphics draw only the pages), Enter World stays in its place
///   greyed with a lock, and opens to say why (`widgets::unavailable`): on the pointer over it, a tap
///   or the keyboard on it.
/// - **The chapters:** every page of the app, read from data/gui/navigation.json, the file the top
///   menu and the Menu page draw from, so a page added there is here too. Each category is a
///   chapter: its heading is the button for its own page, its colour bar beside it, and its pages
///   are listed under it, each its icon (as "How buttons show" says) and its name, its hint by key.
///   The chapters fill columns side by side in the file's order, as many as the width holds at the
///   theme's sidebar width, up to the file's `title_columns`, each at most the dialog width; a phone
///   has one column the screen's width. An entry into the world (Characters) is greyed the same way
///   where the world cannot run.
/// - **With the four corners** (docs/design/navigation-redesign.md 13.20, the operator, 2026-12-18:
///   "We should make the title menu match the four corners menu"): the chapters are the four realms
///   of the file's `realms`, the same ones the corners and the Menu page draw, in the corners' places
///   where two columns fit (Life top left, System top right, Play bottom left, Society bottom right,
///   each row as tall as its taller realm, so the screen reads as a map of the corners), each realm's
///   groups across its side's share of the file's columns (two a realm on the TV), one column in the
///   same order otherwise. Each realm's heading, its colour bar beside it, opens what its
///   corner does: the realm's own page (13.22, 2026-12-21; menu/realm_buttons.rs `opens`), or its
///   table of contents with the words slanted; its groups follow A to Z as
///   sub-headings over a thin line in its colour, each with its pages A to Z, as the Menu page lists
///   them. Enter World, Quit and the version stay where they are. The two rows and the one-row bar keep
///   the categories (a phone never has the corners: `corners::on`). On a screen too low for it all
///   (his TV with the text at 200%: 720 points), the same page stands closer together, with Quit
///   beside Enter World, so all four are on it at once (`corners_height`, 2026-12-25).
/// - **The bottom:** Quit and the version.
///
/// Every word by key; one scroll, which a flick keeps going unless Reduce motion is on.
fn draw_hub(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    use humanity_core::platform::device::{self, Capability};
    let menu = crate::gui::navigation::menu();
    let world = device::has(Capability::World3d);
    let show_icon = state.shell.nav.display.show_icon();
    let server_connected = state.servers.server_connected;
    let reduce = state.prefs.settings.reduce_motion;
    // The four realms in place of the categories, with the corners (13.20).
    let realms = crate::gui::pages::menu::corners::on(state);
    let mut chosen: Option<crate::gui::navigation::NavButton> = None;
    let mut realm_chosen: Option<String> = None;
    let mut enter = false;
    let mut quit = false;
    // Its height on the pass before, to stand it in the middle of a screen taller than it (the TV),
    // with the pass it was measured on; measured again every pass, so never more than a pass old. A
    // pass with no such height (the title just opened, or opened again after the window changed size
    // while it was away) lays it out without showing it: shown, it would stand at the top, or where
    // the old size put it, and move to the middle on the next pass (the orchestrator, 2026-12-19: "so
    // it opens where it settles"). Laid out hidden, the next pass, a moment later, has its height.
    let height_id = egui::Id::unique("title_hub_height");
    let pass = ctx.cumulative_pass_nr();
    let last_height = ctx.data(|d| d.get_temp::<(f32, u64)>(height_id)).and_then(|(h, at)| (at + 1 == pass).then_some(h));
    let mut height = 0.0;
    ctx.root_ui(|root| egui::CentralPanel::default().frame(egui::Frame::NONE.inner_margin(theme.spacing_md)).show(root, |ui| {
        if last_height.is_none() {
            // Not painted and not pressable this pass (egui's `set_invisible` disables it too).
            ui.set_invisible();
        }
        let room = ui.available_height();
        let gap = theme.spacing_xl;
        let (cols, col_w) = toc_columns(ui.available_width(), gap, theme.sidebar_width, theme.modal_width, menu.file.menu.title_columns);
        // With the corners: the realms two a side where two columns fit, each realm's groups across
        // its side's share of the columns (13.20); the columns used set the width either way.
        let (sides, per_side) = if realms { corner_split(cols) } else { (cols, 1) };
        // The four corners' lists where the screen is too low for them: closer together.
        let close = realms && sides == CORNER_SIDES && corners_height(ui, theme, &menu.realms, per_side) > room;
        let closer = close.then(|| Theme { spacing_xl: theme.spacing_xs * 2.0, spacing_md: theme.spacing_xs * 2.0, spacing_sm: theme.spacing_xs, ..theme.clone() });
        let theme = closer.as_ref().unwrap_or(theme);
        let area = egui::ScrollArea::vertical().auto_shrink([false, false]);
        crate::gui::widgets::fling::vertical(ui, "title_hub_scroll", reduce, area, |ui| {
            if close {
                ui.spacing_mut().item_spacing.y = 0.0;
            }
            if let Some(h) = last_height {
                ui.add_space(((room - h) * 0.5).max(0.0));
            }
            let avail = ui.available_width();
            let used = sides * per_side;
            let w = col_w * used as f32 + gap * used.saturating_sub(1) as f32;
            let side_w = col_w * per_side as f32 + gap * per_side.saturating_sub(1) as f32;
            let block = theme.modal_width.min(w);
            height = centred(ui, avail, w, |ui| {
                ui.add_space(theme.spacing_xl);
                ui.vertical_centered(|ui| {
                    // The game's title (base service piece 1e; the operator's answer 5).
                    ui.label(RichText::new(t("base.game_title")).size(theme.font_size_title).color(theme.accent()));
                    ui.add_space(theme.spacing_sm);
                    ui.label(RichText::new(t("humanity.mission")).size(theme.font_size_body).color(theme.text_secondary()));
                    ui.add_space(theme.spacing_sm);
                    let status = if server_connected { t("title.online") } else { t("title.offline") };
                    ui.label(RichText::new(status).size(theme.font_size_small).color(theme.text_muted()));
                });
                ui.add_space(if close { theme.spacing_md } else { theme.spacing_lg });
                // Enter World goes in with the home the start loaded, not Play's pairing (the "three
                // doors into the world" of docs/design/top-menu-and-game-pages.md section 3), so it
                // keeps its own words and hint rather than Play's "Enter the world".
                let mut enter_world = |ui: &mut egui::Ui| {
                    if world {
                        // Centred, so the button's words sit in its middle.
                        ui.vertical_centered(|ui| {
                            enter = widgets::Button::primary(t("title.enter_world")).size(widgets::ButtonSize::Large).full_width().hint("title.enter_world_hint").show(ui, theme);
                        });
                    } else {
                        let reason = t(device::notice_key(Capability::World3d));
                        widgets::unavailable::show(ui, theme, "title_enter_world", t("title.enter_world"), reason, theme.font_size_heading, widgets::unavailable::Look::Button);
                    }
                };
                let mut quit_button = |ui: &mut egui::Ui| {
                    ui.vertical_centered(|ui| {
                        quit = widgets::Button::danger(t("title.quit")).size(widgets::ButtonSize::Large).full_width().hint("title.quit_hint").show(ui, theme);
                    });
                };
                if close {
                    centred(ui, w, (2.0 * block).min(w), |ui| ui.columns(2, |c| {
                        enter_world(&mut c[0]);
                        quit_button(&mut c[1]);
                    }));
                } else {
                    centred(ui, w, block, &mut enter_world);
                }
                ui.add_space(theme.spacing_xl);
                if realms {
                    // A row per pair of corners, top then bottom (one realm a row in one column), each
                    // row as tall as its taller realm.
                    for row in by_corner(&menu.realms).chunks(sides) {
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            for r in row {
                                ui.vertical(|ui| {
                                    ui.set_width(side_w);
                                    if realm_block(ui, theme, r, (per_side, col_w, gap), show_icon, world, &mut chosen) {
                                        realm_chosen = Some(r.id.clone());
                                    }
                                });
                            }
                        });
                    }
                } else {
                    let weights: Vec<usize> = menu.desktop.iter().map(|c| c.items.len() + 2).collect();
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for range in split_columns(&weights, cols) {
                            ui.vertical(|ui| {
                                ui.set_width(col_w);
                                for cat in &menu.desktop[range] {
                                    let colour = crate::gui::pages::escape_menu::colour(theme, cat);
                                    if let Some(b) = toc_entry(ui, theme, &cat.button, Some(colour), show_icon, world) {
                                        chosen = Some(b);
                                    }
                                    for b in &cat.items {
                                        if let Some(b) = toc_entry(ui, theme, b, None, show_icon, world) {
                                            chosen = Some(b);
                                        }
                                    }
                                    ui.add_space(theme.spacing_lg);
                                }
                            });
                        }
                    });
                }
                if !close {
                    ui.add_space(theme.spacing_md);
                    centred(ui, w, block, &mut quit_button);
                    ui.add_space(theme.spacing_md);
                }
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(format!("v{}", shown_version())).size(theme.font_size_small).color(theme.text_muted()));
                });
                ui.add_space(theme.spacing_xl);
            })
            .height();
        });
    }));
    ctx.data_mut(|d| d.insert_temp(height_id, (height, pass)));
    if last_height.is_none_or(|h| (h - height).abs() > 0.5) {
        ctx.request_repaint();
    }
    if enter {
        state.enter_world();
    }
    if quit {
        state.shell.quit_requested = true;
    }
    if let Some(b) = chosen {
        crate::gui::pages::escape_menu::open(state, &b);
    }
    if let Some(id) = realm_chosen {
        // As the realm's corner (13.22): its own page, whose pages are all listed under the heading.
        use crate::gui::pages::menu::realm_buttons::{opens, Opens};
        match menu.realms.iter().find(|r| r.id == id).map(|r| opens(&menu, r)) {
            Some(Opens::Page(b)) => crate::gui::pages::escape_menu::open(state, b),
            _ => crate::gui::pages::menu::corners::open_realm(state, &id),
        }
    }
}

/// The corners' two sides, left and right (13.20). Not a setting: four corners stand two a side, and
/// each corner holds one realm (navigation.rs refuses two).
const CORNER_SIDES: usize = 2;

/// The title's `cols` columns shared between the corners' sides (13.20): two sides where two columns
/// fit, each with an even share of them for its realm's groups (the TV's four: two a realm), else one
/// side of one column.
fn corner_split(cols: usize) -> (usize, usize) {
    if cols >= CORNER_SIDES {
        (CORNER_SIDES, cols / CORNER_SIDES)
    } else {
        (1, 1)
    }
}

/// The realms in the corners' reading order (top left, top right, bottom left, bottom right), so
/// two columns put each where its corner is and one column reads them in the same order.
fn by_corner(realms: &[crate::gui::navigation::NavRealm]) -> Vec<&crate::gui::navigation::NavRealm> {
    crate::gui::navigation::Corner::ALL.iter().filter_map(|c| realms.iter().find(|r| r.corner == *c)).collect()
}

/// How tall the title is with the four corners' realms two a side, `per_side` columns of groups each, at
/// the theme's own spacing: whether that fits the screen is known before anything is drawn, so the page
/// opens the way it stays. Names on one line, as the shipped ones are (a wrapped one only makes the page
/// scroll a line sooner).
fn corners_height(ui: &egui::Ui, theme: &Theme, realms: &[crate::gui::navigation::NavRealm], per_side: usize) -> f32 {
    let line = |size: f32| ui.fonts_mut(|f| f.row_height(&egui::FontId::proportional(size)));
    let (between, body, small, heading) = (ui.spacing().item_spacing.y, line(theme.font_size_body), line(theme.font_size_small), line(theme.font_size_heading));
    let (sm, md, lg, xl) = (theme.spacing_sm, theme.spacing_md, theme.spacing_lg, theme.spacing_xl);
    let row = body + 2.0 * sm + between;
    let group = md + body + sm + between;
    let realm = |r: &crate::gui::navigation::NavRealm| {
        let weights: Vec<usize> = crate::gui::pages::menu::corners::sorted(r).iter().map(|(_, items)| items.len() + 1).collect();
        let columns = split_columns(&weights, per_side).into_iter().map(|c| c.len() as f32 * group + (weights[c.clone()].iter().sum::<usize>() - c.len()) as f32 * row);
        heading + 2.0 * sm + between + columns.fold(0.0, f32::max) + between + lg
    };
    let rows: f32 = by_corner(realms).chunks(CORNER_SIDES).map(|pair| pair.iter().map(|r| realm(r)).fold(0.0, f32::max) + between).sum();
    let button = heading + 2.0 * sm + between;
    let top = xl + line(theme.font_size_title) + sm + body + sm + small + 3.0 * between + lg + button + xl;
    top + rows + md + button + md + small + between + xl
}

/// One realm's block of the title's table of contents (13.20): its heading across the block, the
/// button for its own page (13.22), its colour bar beside it; then its groups A to Z under the Menu
/// page's group headings, each with its pages A to Z (`corners::sorted`), filling `columns` (how many,
/// how wide, the gap) down one, then the next. True when its heading was pressed; a page pressed goes
/// in `chosen`.
fn realm_block(ui: &mut egui::Ui, theme: &Theme, r: &crate::gui::navigation::NavRealm, columns: (usize, f32, f32), show_icon: bool, world: bool, chosen: &mut Option<crate::gui::navigation::NavButton>) -> bool {
    use crate::gui::pages::menu::corners;
    let colour = corners::colour(theme, r);
    let hint = crate::gui::pages::menu::realm_buttons::hint(&crate::gui::navigation::menu(), r);
    let opened = toc_row(ui, theme, egui::Id::unique(("title_toc_realm", r.id.as_str())), &r.id, &r.label, hint, &r.icon, false, Some(colour), show_icon, world);
    let (count, col_w, gap) = columns;
    let groups = corners::sorted(r);
    let weights: Vec<usize> = groups.iter().map(|(_, items)| items.len() + 1).collect();
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for range in split_columns(&weights, count) {
            ui.vertical(|ui| {
                ui.set_width(col_w);
                for (words, items) in &groups[range] {
                    crate::gui::pages::menu::group_heading(ui, theme, words, colour);
                    for b in items {
                        if let Some(b) = toc_entry(ui, theme, b, None, show_icon, world) {
                            *chosen = Some(b);
                        }
                    }
                }
            });
        }
    });
    ui.add_space(theme.spacing_lg);
    opened
}

/// How many chapter columns the table of contents has in `avail` points, and how wide each is: as
/// many as fit at `least` wide with `gap` between, at most `most_columns` (the menu file's
/// `title_columns`; at least one), each at most `widest`; one column takes the whole width (a
/// phone's).
fn toc_columns(avail: f32, gap: f32, least: f32, widest: f32, most_columns: usize) -> (usize, f32) {
    let fit = ((avail + gap) / (least + gap)).floor().max(1.0) as usize;
    let cols = fit.min(most_columns.max(1));
    if cols == 1 {
        return (1, avail);
    }
    (cols, ((avail - gap * (cols - 1) as f32) / cols as f32).min(widest))
}

/// The chapters into `cols` columns, in order (a table of contents reads down one column, then the
/// next): each chapter's `weights` (its rows), each column filled until it would pass an even
/// share by more than it would fall short of it. Never more ranges than `cols`, never an empty one.
fn split_columns(weights: &[usize], cols: usize) -> Vec<std::ops::Range<usize>> {
    let total: usize = weights.iter().sum();
    let mut out = Vec::new();
    let mut start = 0;
    let mut sum = 0;
    for (i, w) in weights.iter().enumerate() {
        let left = cols.saturating_sub(out.len() + 1);
        let share = (total as f32 - out_sum(weights, &out) as f32) / (left + 1) as f32;
        if i > start && left > 0 && (sum + w) as f32 - share > share - sum as f32 {
            out.push(start..i);
            start = i;
            sum = 0;
        }
        sum += w;
    }
    if start < weights.len() {
        out.push(start..weights.len());
    }
    out
}

/// The weight the ranges already made hold.
fn out_sum(weights: &[usize], ranges: &[std::ops::Range<usize>]) -> usize {
    ranges.iter().map(|r| weights[r.clone()].iter().sum::<usize>()).sum()
}

/// `add` in a block `inner` wide, centred in `outer`; where the block landed.
fn centred(ui: &mut egui::Ui, outer: f32, inner: f32, add: impl FnOnce(&mut egui::Ui)) -> egui::Rect {
    ui.horizontal(|ui| {
        ui.add_space(((outer - inner) * 0.5).max(0.0));
        ui.vertical(|ui| {
            ui.set_width(inner);
            add(ui);
        });
    })
    .response
    .rect
}

/// One entry of the table of contents, the column's width and at least a finger tall on a phone: a
/// chapter's heading (`colour`, its bar beside it, the words at the heading size) or a page (its
/// icon when `show_icon`, its name at the body size, set in under the heading). Its hint by key.
/// An entry into the world where the world cannot run is greyed and opens to say why. The entry
/// pressed, if it was.
fn toc_entry(ui: &mut egui::Ui, theme: &Theme, b: &crate::gui::navigation::NavButton, colour: Option<egui::Color32>, show_icon: bool, world: bool) -> Option<crate::gui::navigation::NavButton> {
    toc_row(ui, theme, egui::Id::unique(("title_toc", b.id.as_str())), &b.id, &b.label, &b.hint, &b.icon, b.page == GuiPage::None, colour, show_icon, world).then(|| b.clone())
}

/// One row of the table of contents, a page's or a heading's: `id` its egui id, `name_id` the id
/// its greyed form is known by, `label` and `hint` keys, `icon` a name (widgets/icons.rs `named`),
/// `needs_world` for an entry into the 3D world (greyed where it cannot run). True when pressed.
#[allow(clippy::too_many_arguments)]
fn toc_row(ui: &mut egui::Ui, theme: &Theme, id: egui::Id, name_id: &str, label: &str, hint: &str, icon_name: &str, needs_world: bool, colour: Option<egui::Color32>, show_icon: bool, world: bool) -> bool {
    use egui::{CornerRadius, FontId, Rect, Sense};
    use humanity_core::i18n::{t, t_dyn};
    use humanity_core::platform::device::{self, Capability};
    let heading = colour.is_some();
    let size = if heading { theme.font_size_heading } else { theme.font_size_body };
    let name = t_dyn(label);
    let pad = theme.spacing_sm;
    let bar = if heading { theme.spacing_xs * 2.0 } else { 0.0 };
    let indent = if heading { bar + pad } else { theme.spacing_lg };
    if needs_world && !world {
        let reason = t(device::notice_key(Capability::World3d));
        widgets::unavailable::show(ui, theme, &format!("title_toc_{name_id}"), name, reason, size, widgets::unavailable::Look::Row { indent });
        return false;
    }
    let width = ui.available_width();
    let icon = theme.nav_icon_size;
    // A page's words start in one place whether or not it has a picture, so a column reads straight
    // down; the place is kept only while "How buttons show" shows icons.
    let icon_column = show_icon && !heading;
    let picture = if icon_column { widgets::icons::named(icon_name) } else { None };
    let text_x = indent + if icon_column { icon + pad } else { 0.0 };
    let ink = if heading { theme.text_strong() } else { theme.text_primary() };
    let g = ui.painter().layout(name.to_string(), FontId::proportional(size), ink, (width - text_x - pad).max(40.0));
    let h = (g.size().y + 2.0 * pad).max(widgets::touch::min(ui).y);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    let resp = ui.interact(rect, id, Sense::click()).hint_dyn(hint);
    let p = ui.painter();
    if resp.hovered() || resp.has_focus() {
        p.rect_filled(rect, CornerRadius::same(theme.border_radius as u8), theme.bg_tertiary());
    }
    if let Some(c) = colour {
        p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(bar, rect.height())), CornerRadius::same(2), c);
    }
    if let Some(picture) = picture {
        picture.paint(p, Rect::from_min_size(egui::pos2(rect.left() + indent, rect.center().y - icon * 0.5), Vec2::splat(icon)), theme.text_secondary());
    }
    p.galley(egui::pos2(rect.left() + text_x, rect.center().y - g.size().y * 0.5), g, ink);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    widgets::focus_ring(ui, theme, &resp);
    resp.clicked()
}

#[cfg(test)]
#[path = "title_restore_tests.rs"]
mod restore_tests;

#[cfg(test)]
#[path = "title_toc_tests.rs"]
mod toc_tests;

// The phone's offer of staying connected while closed, between the identity and ready steps
// (2026-11-30, gap C1 of docs/design/mobile-pilot.md).
#[path = "title_stay.rs"]
pub(crate) mod stay;

// The language step, first of all (2026-12-08, gap C10 (b) of docs/design/mobile-pilot.md).
#[path = "title_language.rs"]
pub(crate) mod language;

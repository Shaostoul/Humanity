//! THE IDENTITY IS KEPT BY THE BASE SERVICE (docs/design/base-service.md, rung 1 piece 1f step 2,
//! 2026-12-16).
//!
//! On a desktop the identity's own pages are drawn by the base service, in a window of its own (the
//! Identity window), never by the game: making an identity, restoring one from its recovery phrase
//! or from another device's code, showing the recovery phrase, linking a device, replacing it, how it
//! unlocks, recovery through trusted people, and a kept copy offered back. A recovery phrase IS the
//! key, so it is typed and shown only there, where no game, mod or page drawn beside the world ever
//! has it. The game's Settings > Account and its first run show a card in their place whose button
//! opens that window ([`card`]).
//!
//! WHO KEEPS IT ([`kept_by_base`]). A desktop game marks the identity as the base service's when it
//! starts its line to it (engine/base_line.rs, [`keep_in_base`]), whether or not the line is up yet:
//! every desktop game has a base service (piece 1f step 1), and one that cannot be reached is said
//! under the button. The phone is one program and draws the pages itself, and so does the base
//! service's own window: neither marks it.
//!
//! THE WINDOW ([`draw_window`]) draws the very functions Settings draws
//! (`settings::draw_identity_keys`, `settings::draw_identity_security`): one piece of code. Over them,
//! while this computer has no identity yet, the kept-copy offer and the scanner that takes another
//! device's code. An identity action there writes identity.json, and the base service tells the game
//! (`FromBase::IdentityChanged`), which takes the identity as its start would (`config::take_identity`).

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::GuiState;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// The base service's page name for the Identity window (src/base/tool_window.rs).
pub const PAGE: &str = "identity";

/// Set once in a desktop game (the module notes).
static IN_BASE: AtomicBool = AtomicBool::new(false);

/// Why the last ask to open the window failed, shown under its button; None while none failed.
static OPEN_FAILED: Mutex<Option<String>> = Mutex::new(None);

/// This program is a desktop game: the identity's pages are the base service's (the module notes).
pub fn keep_in_base() {
    IN_BASE.store(true, Ordering::SeqCst);
}

/// Are the identity's pages the base service's, not this program's (the module notes)?
pub fn kept_by_base() -> bool {
    IN_BASE.load(Ordering::SeqCst)
}

/// Ask the base service to open the Identity window in front. On a thread: the frame never waits on
/// the pipe. A failure is kept for the card to say.
pub fn open_window() {
    *OPEN_FAILED.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let spawned = std::thread::Builder::new().name("identity-window".into()).spawn(|| {
        if let Err(why) = ask_open() {
            log::warn!("[BaseLine] the Identity window did not open: {why}");
            *OPEN_FAILED.lock().unwrap_or_else(|e| e.into_inner()) = Some(why);
        }
    });
    if let Err(e) = spawned {
        *OPEN_FAILED.lock().unwrap_or_else(|e| e.into_inner()) = Some(e.to_string());
    }
}

/// One ask on a connection of its own: the base service at this program's folder opens the window,
/// or brings it forward when it is open.
fn ask_open() -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        Err("a phone runs no base service".to_string())
    }
    #[cfg(not(target_os = "android"))]
    {
        use crate::net::local_pipe;
        use humanity_protocol::pipe::{FromBase, Show, ToBase};
        let config = crate::config::AppConfig::config_path();
        let folder = config.parent().map(|p| p.to_path_buf()).unwrap_or(config);
        let addr = local_pipe::address_for(&folder).map_err(|e| e.to_string())?;
        let mut client = local_pipe::Client::connect(&addr, env!("CARGO_PKG_VERSION")).map_err(|e| e.to_string())?;
        // The person just clicked in this game, so it may let the base service's window come forward.
        local_pipe::allow_foreground();
        match client.ask(&ToBase::Open { page: PAGE.to_string(), show: Show::Focus }) {
            Ok(FromBase::Opened { .. }) => Ok(()),
            Ok(FromBase::Refused { why }) => Err(why),
            Ok(other) => Err(format!("the base service answered {other:?}")),
            Err(e) => Err(e.to_string()),
        }
    }
}

/// The card in the identity's pages' place in a desktop game (Settings > Account, the first run):
/// where the identity is kept, and the button that opens its window: `button` and `hint` are its
/// words' and its hint's keys.
pub fn card(ui: &mut egui::Ui, theme: &Theme, button: &'static str, hint: &'static str) {
    use humanity_core::i18n::{t, t_marked, tf};
    widgets::glossary_words(ui, theme, t_marked("identity.kept_note"), theme.font_size_small, theme.text_muted());
    ui.add_space(theme.spacing_sm);
    if widgets::Button::primary(t(button)).hint(hint).show(ui, theme) {
        open_window();
    }
    let failed = OPEN_FAILED.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if let Some(why) = failed {
        ui.add_space(theme.spacing_xs);
        ui.label(egui::RichText::new(tf("identity.open_failed", &[("reason", &why)])).color(theme.danger()).size(theme.font_size_small));
    }
}

/// The Identity window's page, drawn by the base service (src/base/tool_window.rs).
pub fn draw_window(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    use humanity_core::i18n::t_marked;
    read_stores(state);
    let none = crate::gui::pages::settings::identity_on_device(state) == crate::gui::pages::settings::IdentityOnDevice::None;
    ctx.root_ui(|root| {
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(theme.bg_primary()).inner_margin(theme.spacing_lg)).show(root, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                widgets::glossary_words(ui, theme, t_marked("identity.window_intro"), theme.font_size_small, theme.text_muted());
                ui.add_space(theme.spacing_md);
                widgets::card(ui, theme, |ui| {
                    crate::gui::pages::settings::draw_identity_keys(ui, theme, state);
                    // With no identity yet, another device's code can bring the person's account here
                    // (the first run's scanner, gui/scan/: on a desktop it takes the pasted code).
                    if none {
                        ui.add_space(theme.spacing_sm);
                        if widgets::Button::secondary(humanity_core::i18n::t("scan.this_account")).hint("scan.this_account_hint").show(ui, theme) {
                            let now = ui.ctx().input(|i| i.time);
                            crate::gui::scan::open(state, crate::gui::scan::ScanFor::ThisAccount, now);
                        }
                    }
                });
                crate::gui::pages::settings::draw_identity_security(ui, theme, state);
            });
        });
    });
    // A kept identity offered back, and the scanner, over the page as the app draws them.
    if none {
        crate::gui::widgets::identity_restore::draw(ctx, theme, state);
    }
    crate::gui::scan::draw(ctx, theme, state);
}

/// Recovery through trusted people lists the person's friends from their message store and seals
/// to the keys pinned from their key cards: both are read here, for the identity unlocked now, and
/// never written by this window (no message arrives in it). A store read for another identity (one
/// replaced in this window) goes, so the new identity is never shown the old one's friends.
fn read_stores(state: &mut GuiState) {
    if state.identity.identity_keys.is_none() {
        return;
    }
    if state.chat.dm_store.as_ref().is_some_and(|s| s.me() != state.profile.profile_public_key) {
        state.chat.dm_store = None;
    }
    crate::engine::key_cards::ensure_pins(state);
    crate::engine::dm::ensure_dm_store(state);
}

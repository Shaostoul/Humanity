//! THE START SCREEN OFFERS A KEPT IDENTITY BACK (2026-12-01, after BUG-443).
//!
//! When the app starts with no identity on this device but a kept copy is there (an
//! `identity.kept-<n>.json` an identity action kept, or the `config.identity-kept.json` a settings
//! save kept: config/identity_file.rs and config/identity_kept.rs), the first screen says so in
//! plain words with the date it was kept and offers two buttons: Restore my identity (the copy
//! goes back into identity.json, and the passphrase window asks for its passphrase, as an unlock
//! always does) and Start fresh (the offer is hidden for that copy and older ones; the copy stays
//! on the device). On 2026-12-01 the operator's identity was emptied by a stray save and he had
//! to type his recovery phrase back in; with a kept copy and this offer it is one click and his
//! passphrase.
//!
//! A full-screen popup that asks for a decision (layers::Close::Decide): only its buttons end it.

use egui::{Align2, CornerRadius, Frame, RichText, Stroke};
use humanity_core::i18n::{t, tf};

use crate::config::identity_file::{self, Read};
use crate::gui::layers;
use crate::gui::theme::Theme;
use crate::gui::widgets::window_fit::Fitted as _;
use crate::gui::widgets::Button;
use crate::gui::{GuiState, PassphraseMode};

/// The popup's id.
const ID: &str = "identity_restore";

/// A kept copy the start screen offers back.
#[derive(Debug, Clone, PartialEq)]
pub struct Offer {
    /// The kept copy.
    pub path: std::path::PathBuf,
    /// When it was kept, ms since 1970 (the copy's file time).
    pub kept_ms: u64,
}

/// At start: offer the newest kept copy in the folder config.json lives in when the app holds no
/// identity (engine/engine_boot.rs, after the settings and the identity have loaded).
pub fn on_start(state: &mut GuiState) {
    let config = crate::config::AppConfig::config_path();
    if let Some(dir) = config.parent() {
        on_start_in(state, dir);
    }
}

/// [`on_start`] for the folder `dir`.
pub fn on_start_in(state: &mut GuiState, dir: &std::path::Path) {
    let holds = !state.identity.encrypted_private_key.is_empty() || !state.identity.pin_encrypted_seed.is_empty() || state.identity.identity_keys.is_some();
    state.identity.identity_restore = if holds {
        None
    } else {
        identity_file::offer(dir, state.identity.identity_restore_dismissed_ms).map(|(path, kept_ms)| Offer { path, kept_ms })
    };
}

/// Draw the offer while there is one.
pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let Some(offer) = state.identity.identity_restore.clone() else { return };
    let id = egui::Id::unique(ID);
    let shade = layers::shade(ctx, id, layers::Close::Decide, Theme::c32(&theme.bg_modal));
    // As wide as the passphrase window, or the visible width less the margins on a phone.
    let w = (ctx.content_rect().width() - 56.0).clamp(200.0, 420.0);
    let now = ctx.input(|i| i.time);
    let date = crate::gui::pages::chat::format_date_minute(offer.kept_ms);
    let window = layers::window(ctx, id, t("identity_restore.title"), layers::Layer::PopupWindow)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .fixed_size(egui::vec2(w, 0.0))
        .frame(Frame::window(&ctx.global_style())
            .fill(theme.bg_card())
            .corner_radius(CornerRadius::same(8))
            .stroke(Stroke::new(1.0_f32, theme.accent()))
            .inner_margin(20.0))
        .show_fitted(ctx, |ui| {
            ui.label(RichText::new(tf("identity_restore.body", &[("date", &date)])).size(theme.font_size_body).color(theme.text_primary()));
            ui.add_space(theme.spacing_md);
            // Wrapped: on a phone the second button goes under the first.
            ui.horizontal_wrapped(|ui| {
                if Button::primary(t("identity_restore.restore")).hint("identity_restore.restore_hint").show(ui, theme) {
                    restore(state, &offer, now);
                }
                if Button::secondary(t("identity_restore.fresh")).hint("identity_restore.fresh_hint").show(ui, theme) {
                    start_fresh(state, &offer);
                }
            });
        });
    if let Some(w) = window {
        layers::seat(ctx, &shade, w.response.layer_id);
    }
}

/// Restore my identity: the kept copy into the app and into identity.json (an identity action),
/// then the passphrase window to unlock it.
pub(crate) fn restore(state: &mut GuiState, offer: &Offer, now: f64) {
    match identity_file::read_at(&offer.path) {
        Read::Held(id) if id.holds() => {
            id.lay_into_state(state);
            identity_file::save_from_state(state, "restored from a kept copy");
            state.identity.identity_restore = None;
            state.identity.passphrase_mode = PassphraseMode::Unlock;
            state.identity.passphrase_status.clear();
            state.identity.passphrase_needed = true;
        }
        _ => {
            state.identity.identity_restore = None;
            state.notice(t("identity_restore.failed"), now);
        }
    }
}

/// Start fresh: hide the offer for this copy and older ones (a setting, saved), keeping the copy.
pub(crate) fn start_fresh(state: &mut GuiState, offer: &Offer) {
    state.identity.identity_restore_dismissed_ms = offer.kept_ms;
    state.identity.identity_restore = None;
    state.save_settings();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::identity_file::Identity;

    /// THE OFFER APPEARS WHEN ONLY A KEPT COPY EXISTS: a device with no identity.json and no
    /// identity in the app, and one kept copy, gets the offer for that copy, and its window draws
    /// the Restore button; Restore puts the identity back (and into identity.json) and asks for
    /// the passphrase; with an identity in the app, or after Start fresh, there is no offer.
    ///
    /// Seen RED 2026-12-01 with `identity_file::offer` answering None: "no offer with only a kept
    /// copy on the device".
    #[test]
    fn the_restore_offer_appears_when_only_a_kept_copy_exists() {
        crate::config::keep_saves_off_disk();
        let dir = humanity_core::test_temp::dir("identity_restore");
        let kept = Identity {
            public_key_hex: "abcd".into(),
            encrypted_private_key: "dmF1bHQ=".into(),
            key_salt: "c2FsdA==".into(),
            key_iterations: 600_000,
            ..Default::default()
        };
        std::fs::write(dir.join(format!("{}1.json", identity_file::KEPT_PREFIX)), serde_json::to_string(&kept).unwrap()).unwrap();

        let mut state = GuiState::default();
        on_start_in(&mut state, &dir);
        let offer = state.identity.identity_restore.clone().expect("no offer with only a kept copy on the device");

        // Its window draws the Restore button.
        fn words(shape: &egui::Shape, out: &mut Vec<(String, egui::Rect)>) {
            match shape {
                egui::Shape::Text(t) => out.push((t.galley.job.text.clone(), egui::Rect::from_min_size(t.pos, t.galley.size()))),
                egui::Shape::Vec(v) => v.iter().for_each(|s| words(s, out)),
                _ => {}
            }
        }
        let ctx = crate::gui::headless::context();
        let theme = crate::gui::theme::load_theme();
        // A phone's screen (the OnePlus 9 Pro the pilot tests on, 412 x 915 points), and two
        // frames: a window lays itself out on its first.
        let phone = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(412.0, 915.0));
        let input = || egui::RawInput { screen_rect: Some(phone), ..Default::default() };
        let _ = ctx.run_pass(input(), |ctx| draw(ctx, &theme, &mut state));
        let out = ctx.run_pass(input(), |ctx| draw(ctx, &theme, &mut state));
        let mut drawn = Vec::new();
        out.shapes.iter().for_each(|c| words(&c.shape, &mut drawn));
        for key in ["identity_restore.restore", "identity_restore.fresh"] {
            let (_, at) = drawn.iter().find(|(w, _)| w.contains(t(key))).unwrap_or_else(|| panic!("the offer's window does not draw {key}: {drawn:?}"));
            assert!(phone.contains_rect(*at), "{key} runs past a phone's screen: {at:?}");
        }

        restore(&mut state, &offer, 0.0);
        assert_eq!(state.identity.encrypted_private_key, kept.encrypted_private_key, "Restore did not put the identity back");
        assert!(state.identity.passphrase_needed && state.identity.passphrase_mode == PassphraseMode::Unlock, "Restore did not ask for the passphrase");

        // With an identity in the app: no offer.
        on_start_in(&mut state, &dir);
        assert!(state.identity.identity_restore.is_none(), "an offer while the app holds an identity");

        // Start fresh hides that copy.
        let mut fresh = GuiState::default();
        on_start_in(&mut fresh, &dir);
        let offer = fresh.identity.identity_restore.clone().expect("the offer");
        start_fresh(&mut fresh, &offer);
        on_start_in(&mut fresh, &dir);
        assert!(fresh.identity.identity_restore.is_none(), "Start fresh did not hide the copy it was shown");
    }
}

//! Settings > Updates, "Hold back a release" (2026-11-28; src/updater/hold.rs; docs/ai/release.md,
//! "When a bad release ships"): the project's safety net for a bad release, since Android cannot roll
//! an app back and phones install updates by themselves.
//!
//! SHOWN ONLY ON THE COMPUTER THAT HOLDS THE RELEASE KEY (the passphrase-locked `release-signing-key.enc`
//! beside the source, `release_update::release_key_here`): everywhere else there is nothing it could
//! do. GUI-first (CLAUDE.md): the in-app way to do what `just hold-release` does underneath.
//!
//! - **Version**: a release from the list the updater read (the newest first), or typed.
//! - **Why**: optional, one line, shown on every app's update line ("held back: <why>"), so people
//!   see what is wrong instead of a missing update.
//! - **Passphrase**: the release key's, typed here each time, in a box that hides it (the secret
//!   field); taken out of the form the moment the job starts (the form's copy zeroed, the box's undo
//!   history dropped, `secret_field::forget`), never saved. Copies egui or the operating system made
//!   while it was typed are out of reach, and the words do not claim otherwise.
//! - **Hold back** signs the statement (`release-hold.json`, held) with the key and uploads it beside
//!   the release's signed manifest with `gh`; **Lift the hold** does the same with a newer statement
//!   saying it is lifted, for a release held by mistake. What happened is said under the buttons.
//!
//! Words by key (`release_hold.*`), each control with its hint; theme colours only.

use egui::RichText;

use humanity_core::i18n::{t, tf};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::GuiState;

/// The passphrase box's name (its egui state is forgotten when a job starts).
const PASSPHRASE_BOX: &str = "release_hold_passphrase";

pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let Some(vault) = crate::release_update::release_key_here() else { return };
    let form = &mut state.updater.hold_form;
    form.poll();
    let versions: Vec<String> = state.updater.available_releases.iter().filter(|r| !r.draft && r.tag_name.starts_with('v')).map(|r| r.tag_name.clone()).take(12).collect();
    ui.add_space(theme.spacing_md);
    widgets::card_with_header(ui, theme, t("release_hold.title"), |ui| {
        ui.label(RichText::new(t("release_hold.intro")).size(theme.font_size_small).color(theme.text_muted()));
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("release_hold.version")).color(theme.text_secondary()));
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut form.version).desired_width(140.0).hint_text("v0.0.0")).hint("release_hold.version_hint");
            for v in &versions {
                if ui.selectable_label(form.version == *v, RichText::new(v).size(theme.font_size_small)).hint("release_hold.pick_hint").clicked() {
                    form.version = v.clone();
                }
            }
        });
        ui.add_space(theme.spacing_xs);
        ui.label(RichText::new(t("release_hold.reason")).color(theme.text_secondary()));
        ui.add(egui::TextEdit::singleline(&mut form.reason).char_limit(humanity_protocol::release_hold::REASON_MAX_CHARS).desired_width(f32::INFINITY))
            .hint("release_hold.reason_hint");
        ui.add_space(theme.spacing_xs);
        ui.label(RichText::new(t("release_hold.passphrase")).color(theme.text_secondary()));
        widgets::secret_field::SecretField::new(PASSPHRASE_BOX, &mut form.passphrase).show(ui, theme);
        ui.add_space(theme.spacing_sm);
        let ready = form.job.is_none() && humanity_protocol::release_signature::is_plain_version(form.version.trim().trim_start_matches('v')) && !form.passphrase.is_empty();
        ui.horizontal_wrapped(|ui| {
            ui.add_enabled_ui(ready, |ui| {
                if widgets::Button::primary(t("release_hold.hold")).hint("release_hold.hold_hint").show(ui, theme) {
                    form.start(true, vault.clone());
                    // The box's own undo history goes too (egui keeps plain-text snapshots).
                    widgets::secret_field::forget(ui.ctx(), PASSPHRASE_BOX);
                }
                if widgets::Button::secondary(t("release_hold.lift")).hint("release_hold.lift_hint").show(ui, theme) {
                    form.start(false, vault.clone());
                    widgets::secret_field::forget(ui.ctx(), PASSPHRASE_BOX);
                }
            });
        });
        if form.job.is_some() {
            ui.label(RichText::new(t("release_hold.working")).size(theme.font_size_small).color(theme.text_secondary()));
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
        }
        match &form.last {
            Some(Ok(done)) => {
                ui.label(RichText::new(tf("release_hold.done", &[("what", done)])).size(theme.font_size_small).color(theme.success()));
            }
            Some(Err(why)) => {
                ui.label(RichText::new(tf("release_hold.failed", &[("why", why)])).size(theme.font_size_small).color(theme.danger()));
            }
            None => {}
        }
    });
}

//! The update line (2026-11-27): a new version of HumanityOS offered at the bottom of every app
//! page, on a desktop and on the phone alike, never in a window that interrupts.
//!
//! The operator asked on 2026-11-22 how to update the phone app; the answer was a release page a
//! person new to tech had to find. Now the updater notices a new release (src/updater.rs, the same
//! check on both: at start and once an hour while "Look for updates" is on) and this line says so,
//! with the version and its size, and Download. Then it shows the download's progress, then on a
//! phone Install (Android asks the person to confirm, src/updater/phone.rs) and on a desktop
//! Restart to apply; a download that stopped says why and offers Try again. Not now hides that
//! step of the line until the next start (an offer, a version waiting for Install, a stopped
//! download; Settings > Updates still has it). A failed check does not show here: a phone that
//! started offline is not news on every page (Settings says it). The desktop's world view keeps its
//! own small notice (pages/hud.rs, the same words by key); the line is for the pages.
//!
//! BY ITSELF (2026-11-28, src/updater.rs `InstallMode`): with "Install by itself" (the phone's
//! default), on mobile data the line offers the update with its size and Download, since it downloads
//! on its own only on Wi-Fi unless the person allowed mobile data; the downloading line names the size
//! too; the line says the version waiting installs when they leave the app; when it falls
//! back to asking (the release check did not pass, Android wants the person, or this Android cannot
//! install without them) it says why, naming Android's rule as Google's, the platform holder's; and
//! after a start an update made, it says "Updated to v..." once, with Close.
//!
//! A HOLD AFTER THE SWAP (2026-11-29, the critic's third look): a desktop's Restart to apply shows only
//! while the version waiting may be installed (no hold of it, none waiting to be read); a version held
//! back while it already ran says so, the version before it back in its place, with Restart to go back
//! to it now; and when an update's files replaced files the person had edited, the line says once
//! where their copies are kept.
//!
//! WHERE: in the bottom strip (bottom_strip.rs), above the unfinished-software warning and below
//! the chat footer, so it never covers either and its height counts in [`super::height`]. On a phone
//! it steps aside while a text box is typed in, as the warning and the folded chat footer do
//! (2026-11-28): sideways with the keyboard up the line took room the box needed.
//!
//! THE WORDS are the same keys Settings > Updates shows (`app_update.*`, data/i18n/en.json):
//! [`sentence`] and [`actions`] are shared, so the line and the page never say different things.
//! They keep their glossary marks (`[[checksum]]`) and are drawn through `widgets::glossary_words`,
//! so a marked word opens its card on both. The website has no line: a page served by the website is
//! always the newest, and its Download page says the phone app updates itself.
//!
//! COST: nothing when there is nothing to offer (one match on the updater's state). The line
//! hands the frame's context to the updater, so a background check or download wakes a phone that
//! draws only on change (engine/redraw.rs).
//!
//! Colours are theme tokens: the card ground (`bg_card`), its top edge in `accent`, the words in
//! `text_primary`, a stopped download in `warning`, its detail in `text_muted`.

use egui::{RichText, Stroke};

use humanity_core::i18n::{fill, t, t_marked};
use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::GuiState;
use crate::updater::{UpdateState, UpdateTarget, Updater};

/// The line's panel, by id.
const PANEL: &str = "hos_update_offer";

/// Draw the line when the updater has something to say ([`Updater::offer_shown`]), unless `aside`
/// (a phone with a text box typed in: bottom_strip.rs `draw_at`). Returns its height in points, 0
/// when it did not draw.
pub(super) fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, aside: bool) -> f32 {
    state.updates.updater.set_waker(ctx);
    draw_whats_new(ctx, theme, state);
    let (main, left_out) = (state.updates.updater.offer_shown(), state.updates.updater.left_out_on_line());
    if !(main || left_out) {
        return 0.0;
    }
    if aside {
        // Stepped aside, it still counts as one panel for the widgets after it (bottom_strip.rs
        // `step_aside`).
        super::step_aside(ctx);
        return 0.0;
    }
    let panel = ctx.root_ui(|root| egui::Panel::bottom(PANEL)
        .frame(egui::Frame::NONE.fill(theme.bg_card()).inner_margin(egui::Margin::symmetric(8, 4)))
        // Its own edge in the accent colour, not the panel's grey separator.
        .show_separator_line(false)
        .resizable(false)
        .show(root, |ui| {
            let edge = ui.max_rect().expand2(egui::vec2(8.0, 4.0));
            ui.painter().hline(edge.x_range(), edge.top() + 0.5, Stroke::new(1.0_f32, theme.accent()));
            if main {
                // The words, then the buttons; on a narrow phone the buttons wrap under the words.
                ui.horizontal_wrapped(|ui| {
                    let color = if matches!(state.updates.updater.state, UpdateState::Failed { .. }) { theme.warning() } else { theme.text_primary() };
                    widgets::glossary_words(ui, theme, &line_sentence(&state.updates.updater), theme.font_size_body, color);
                    actions(ui, theme, state, true);
                });
                if let Some(d) = detail(&state.updates.updater) {
                    ui.label(RichText::new(d).size(theme.font_size_small).color(theme.text_muted()));
                }
                if let UpdateState::Downloading { progress, .. } = state.updates.updater.state {
                    widgets::progress_bar(ui, theme, progress, None);
                }
            }
            if left_out {
                left_out_row(ui, theme, state);
            }
        }));
    panel.response.rect.height()
}

/// Whether the line has nothing of the update's own to say, only "Updated to" after a start an
/// update made ([`Updater::updated_to`]).
fn only_updated(u: &Updater) -> Option<&str> {
    match u.state {
        UpdateState::Idle | UpdateState::Checking | UpdateState::UpToDate | UpdateState::Error(_) => u.updated_to.as_deref(),
        _ => None,
    }
}

/// Whether the line has this to say before anything else (a download under way aside): the version
/// running was held back by the project, and the version before it is back in its place
/// ([`Updater::rolled_back`]).
fn only_rolled_back(u: &Updater) -> Option<&str> {
    match u.state {
        UpdateState::Downloading { .. } => None,
        _ => u.rolled_back.as_deref(),
    }
}

/// Whether the line has only this to say: the last move of an update's files kept the person's own
/// edits of files it replaced, and where ([`Updater::files_kept`]).
fn only_kept(u: &Updater) -> Option<String> {
    match u.state {
        UpdateState::Idle | UpdateState::Checking | UpdateState::UpToDate | UpdateState::Error(_) => {
            u.files_kept.as_ref().map(|(count, folder)| fill(t_marked("app_update.files_kept"), &[("count", count), ("folder", folder)]))
        }
        _ => None,
    }
}

/// Whether the line has nothing of the update's own to say, only that a newer version was held back
/// by the project (2026-11-28, src/updater/hold.rs): the version, and why when a reason was given.
fn only_held(u: &Updater) -> Option<String> {
    match u.state {
        UpdateState::Idle | UpdateState::Checking | UpdateState::UpToDate | UpdateState::Error(_) => u.held_shown().map(held_words),
        _ => None,
    }
}

/// "v0.X was held back by the HumanityOS project, so it will not be installed: why" (or, with no reason
/// given, that a fixed version follows).
pub(crate) fn held_words(h: &humanity_protocol::release_hold::ReleaseHold) -> String {
    let version = format!("v{}", h.version);
    if h.reason.is_empty() {
        fill(t_marked("app_update.held_no_reason"), &[("version", &version)])
    } else {
        fill(t_marked("app_update.held"), &[("version", &version), ("reason", &h.reason)])
    }
}

/// The line's words: [`sentence`], or "Updated to v..." once after a start an update made, or that a
/// newer version was held back.
fn line_sentence(u: &Updater) -> String {
    if let Some(version) = only_rolled_back(u) {
        return fill(t_marked("app_update.held_running"), &[("version", &format!("v{}", version.trim_start_matches('v')))]);
    }
    match (only_updated(u), only_unfinished(u), only_held(u), only_kept(u)) {
        (Some(version), _, _, _) => fill(t_marked("app_update.updated"), &[("version", &version)]),
        (None, true, _, _) => t_marked("app_update.files_unfinished").to_string(),
        (None, false, _, Some(kept)) => kept,
        (None, false, Some(held), None) => held,
        (None, false, None, None) => sentence(u),
    }
}

/// Whether the line has only this to say: this start put an update's files back because not every one
/// could be moved in (2026-11-29, src/updater/data_sync.rs `move_in`).
fn only_unfinished(u: &Updater) -> bool {
    matches!(u.state, UpdateState::Idle | UpdateState::Checking | UpdateState::UpToDate | UpdateState::Error(_)) && u.files_unfinished.is_some()
}

/// What the updater has to say, in the person's words, with their glossary marks (draw them with
/// `widgets::glossary_words`): the offer with its version and size, the download's progress, Install
/// or Restart (on a phone choosing "Install by itself", that it installs when the person leaves, or
/// why it asks this time), why a download stopped, or (in Settings) whether it has looked.
pub(crate) fn sentence(u: &Updater) -> String {
    match &u.state {
        UpdateState::Idle => t_marked("app_update.status_idle").to_string(),
        UpdateState::Checking => t_marked("app_update.status_checking").to_string(),
        UpdateState::UpToDate => t_marked("app_update.status_up_to_date").to_string(),
        UpdateState::Error(_) => t_marked("app_update.status_check_failed").to_string(),
        UpdateState::Available { version, .. } => {
            // On "Install by itself", why this one waits for the person: mobile data, or the
            // release check (both name the size, so a person paying for data sees it first). The
            // size is what the download really is: only what changed, when the release offers that
            // (2026-11-28, src/updater/data_sync.rs), else the whole APK.
            // Before a download plans the smaller update, the size is the most it can be: "up to" the
            // whole APK's (2026-12-04, BUG-460).
            let plain = if u.offer_is_smaller() { "app_update.offer_smaller" } else { "app_update.offer" };
            let key = u.note_shown().map_or(plain, |(key, _)| key);
            let size = widgets::file_browser::human_size(u.offer_size());
            let size = if u.offer_up_to() { fill(t("app_update.size_up_to"), &[("size", &size)]) } else { size };
            fill(t_marked(key), &[("version", version), ("size", &size)])
        }
        UpdateState::Downloading { version, progress } => {
            let percent = (progress.clamp(0.0, 1.0) * 100.0).round() as i32;
            let size = widgets::file_browser::human_size(u.download_size());
            fill(t_marked("app_update.downloading"), &[("version", version), ("size", &size), ("percent", &percent)])
        }
        UpdateState::Ready { version } => {
            let key = match (u.target, u.note_shown()) {
                // A hold of it waiting to be read: no Restart until it is (actions).
                (UpdateTarget::Desktop, _) if !u.may_install(version) => "app_update.hold_unreadable",
                // Its changed files could not come: they stay as they were.
                (UpdateTarget::Desktop, Some((note, _))) => note,
                (UpdateTarget::Desktop, None) => "app_update.ready_desktop",
                // A release of files only: nothing to install, used from the next start.
                (UpdateTarget::Phone, _) if u.waiting_files_only() => "app_update.ready_files",
                (UpdateTarget::Phone, Some((note, _))) => note,
                // "Only while charging": it installs by itself on the charger.
                (UpdateTarget::Phone, None) if u.installs_without_asking(version) && u.charging_only => "app_update.ready_by_itself_charging",
                (UpdateTarget::Phone, None) if u.installs_without_asking(version) => "app_update.ready_by_itself",
                (UpdateTarget::Phone, None) => "app_update.ready_phone",
            };
            fill(t_marked(key), &[("version", version)])
        }
        UpdateState::Failed { key, .. } => t_marked(key).to_string(),
    }
}

/// The technical part under the sentence, when there is one: why a check, a download, the release
/// check or Android's installer failed.
pub(crate) fn detail(u: &Updater) -> Option<&str> {
    match &u.state {
        UpdateState::Error(e) => Some(e.as_str()),
        UpdateState::Failed { detail, .. } if !detail.is_empty() => Some(detail.as_str()),
        UpdateState::Ready { .. } => u.note_shown().map(|(_, d)| d).filter(|d| !d.is_empty()),
        // On a phone taking the whole APK, why, in plain words (2026-12-04, BUG-460).
        UpdateState::Available { .. } => u.note_shown().map(|(_, d)| d).filter(|d| !d.is_empty()).or_else(|| u.whole_reason().map(t)),
        // The smaller route could not be fetched from this network: the whole version is downloading
        // instead, and the line says so (2026-11-29, src/updater.rs `SmallerFailed`).
        UpdateState::Downloading { version, .. } if u.smaller_fell_back.as_ref().is_some_and(|(v, _)| v == version) => Some(t("app_update.smaller_fell_back")),
        UpdateState::Downloading { .. } => u.whole_reason().map(t),
        _ => None,
    }
}

/// The buttons for the updater's state: Download for an offer, Install on a phone or Restart to
/// apply on a desktop once it is downloaded, Try again after a stop, and on the line Not now beside
/// each of those (and Close after "Updated to"). Settings > Updates draws the same ones beside its
/// Check now (`on_line` false).
pub(crate) fn actions(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, on_line: bool) {
    let phone = state.updates.updater.target == UpdateTarget::Phone;
    if on_line && only_rolled_back(&state.updates.updater).is_some() {
        if widgets::Button::primary(t("app_update.restart")).hint("app_update.restart_back_hint").show(ui, theme) {
            state.updates.updater.restart_into_update();
            state.shell.quit_requested = true;
        }
        if widgets::Button::ghost(t("common.close")).hint("app_update.held_running_close_hint").show(ui, theme) {
            state.updates.updater.dismiss_rolled_back();
        }
        return;
    }
    if on_line && only_updated(&state.updates.updater).is_some() {
        // What's new (2026-11-29, src/updater/whats_new.rs): the release's notes, in a window.
        if state.updates.updater.whats_new.as_ref().is_some_and(|w| !w.notes.is_empty())
            && widgets::Button::primary(t("app_update.whats_new")).hint("app_update.whats_new_hint").show(ui, theme)
        {
            state.updates.updater.whats_new_open = true;
        }
        if widgets::Button::ghost(t("common.close")).hint("app_update.updated_close_hint").show(ui, theme) {
            state.updates.updater.dismiss_updated();
        }
        return;
    }
    if on_line && only_unfinished(&state.updates.updater) {
        if widgets::Button::ghost(t("common.close")).hint("app_update.files_unfinished_close_hint").show(ui, theme) {
            state.updates.updater.dismiss_unfinished();
        }
        return;
    }
    if on_line && only_kept(&state.updates.updater).is_some() {
        if widgets::Button::ghost(t("common.close")).hint("app_update.files_kept_close_hint").show(ui, theme) {
            state.updates.updater.dismiss_kept();
        }
        return;
    }
    if on_line && only_held(&state.updates.updater).is_some() {
        if widgets::Button::ghost(t("common.close")).hint("app_update.held_close_hint").show(ui, theme) {
            state.updates.updater.dismiss_held();
        }
        return;
    }
    match state.updates.updater.state.clone() {
        UpdateState::Available { version, .. } => {
            let hint = if phone { "app_update.download_hint_phone" } else { "app_update.download_hint_desktop" };
            if widgets::Button::primary(t("app_update.download")).hint(hint).show(ui, theme) {
                state.updates.updater.download_version(&version);
            }
        }
        // A release of files only: nothing to install (Not now still hides the line).
        UpdateState::Ready { .. } if phone && state.updates.updater.waiting_files_only() => {}
        UpdateState::Ready { version } if phone => {
            let hint = if state.updates.updater.installs_without_asking(&version) { "app_update.install_now_hint" } else { "app_update.install_hint" };
            if widgets::Button::primary(t("app_update.install")).hint(hint).show(ui, theme) {
                state.updates.updater.install_downloaded();
            }
        }
        // A desktop's swap is done, but its version starts only when it may be installed: no Restart
        // while a hold of it waits to be read (the critic's third look, 2026-11-29).
        UpdateState::Ready { version } if !state.updates.updater.may_install(&version) => {}
        UpdateState::Ready { .. } => {
            if widgets::Button::primary(t("app_update.restart")).hint("app_update.restart_hint").show(ui, theme) {
                state.updates.updater.restart_into_update();
                state.shell.quit_requested = true;
            }
        }
        UpdateState::Failed { version, .. } if !version.is_empty() => {
            if widgets::Button::primary(t("app_update.try_again")).hint("app_update.try_again_hint").show(ui, theme) {
                state.updates.updater.download_version(&version);
            }
        }
        _ => return,
    }
    if on_line && widgets::Button::ghost(t("app_update.not_now")).hint("app_update.not_now_hint").show(ui, theme) {
        state.updates.updater.hide_offer();
    }
}

/// The files an update left out because the install never had them (the operator, 2026-11-29: a bare
/// program's first update would otherwise fetch about 557 MB by itself), on their own row of the line,
/// under whatever else it says: the question with their size, Download and Not now; then the download's
/// progress; then that it is done, or why it stopped, with Close. Never in the way of the program's own
/// update, which goes on whatever is answered here.
fn left_out_row(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use crate::updater::LeftOutStep;
    let size = state.updates.updater.left_out.as_ref().map(|lo| widgets::file_browser::human_size(lo.bytes)).unwrap_or_default();
    ui.horizontal_wrapped(|ui| match state.updates.updater.left_out_step.clone() {
        LeftOutStep::Idle => {
            widgets::glossary_words(ui, theme, &fill(t_marked("app_update.left_out_offer"), &[("size", &size)]), theme.font_size_body, theme.text_primary());
            if widgets::Button::primary(t("app_update.download")).hint("app_update.left_out_download_hint").show(ui, theme) {
                state.updates.updater.download_left_out();
            }
            if widgets::Button::ghost(t("app_update.not_now")).hint("app_update.left_out_not_now_hint").show(ui, theme) {
                state.updates.updater.not_now_left_out();
            }
        }
        LeftOutStep::Downloading(p) => {
            let percent = (p.clamp(0.0, 1.0) * 100.0).round() as i32;
            widgets::glossary_words(ui, theme, &fill(t_marked("app_update.left_out_downloading"), &[("size", &size), ("percent", &percent)]), theme.font_size_body, theme.text_primary());
        }
        LeftOutStep::Done => {
            widgets::glossary_words(ui, theme, t_marked("app_update.left_out_done"), theme.font_size_body, theme.text_primary());
            if widgets::Button::ghost(t("common.close")).hint("app_update.left_out_close_hint").show(ui, theme) {
                state.updates.updater.close_left_out();
            }
        }
        LeftOutStep::Failed(why) => {
            widgets::glossary_words(ui, theme, t_marked("app_update.left_out_failed"), theme.font_size_body, theme.warning());
            if widgets::Button::primary(t("app_update.try_again")).hint("app_update.left_out_download_hint").show(ui, theme) {
                state.updates.updater.download_left_out();
            }
            if widgets::Button::ghost(t("common.close")).hint("app_update.left_out_close_hint").show(ui, theme) {
                state.updates.updater.close_left_out();
            }
            ui.label(RichText::new(why).size(theme.font_size_small).color(theme.text_muted()));
        }
    });
    if let crate::updater::LeftOutStep::Downloading(p) = state.updates.updater.left_out_step {
        widgets::progress_bar(ui, theme, p, None);
    }
}

/// The What's new window (2026-11-29, src/updater/whats_new.rs), opened from the "Updated to" line or
/// Settings > Updates: the release's notes as plain text (their links not followed), and whether they
/// are the signed ones or the release page's.
pub(crate) fn draw_whats_new(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    if !state.updates.updater.whats_new_open {
        return;
    }
    let Some(kept) = state.updates.updater.whats_new.clone() else {
        state.updates.updater.whats_new_open = false;
        return;
    };
    let title = humanity_core::i18n::tf("app_update.whats_new_title", &[("version", &format!("v{}", kept.version))]);
    let mut open = true;
    widgets::dialog_scrolling(ctx, theme, "hos_whats_new", &title, &mut open, |ui| {
        let source = if kept.signed { "app_update.whats_new_signed" } else { "app_update.whats_new_unsigned" };
        ui.label(RichText::new(t(source)).size(theme.font_size_small).color(theme.text_muted()));
        ui.add_space(theme.spacing_sm);
        widgets::markdown::render_markdown(ui, theme, &kept.notes);
        ui.add_space(theme.spacing_sm);
        if widgets::Button::secondary(t("common.close")).hint("app_update.whats_new_close_hint").show(ui, theme) {
            state.updates.updater.whats_new_open = false;
        }
    });
    if !open {
        state.updates.updater.whats_new_open = false;
    }
}

#[cfg(test)]
#[path = "update_offer_tests.rs"]
mod tests;

//! Device-to-device big files in the conversation (docs/design/files-showcase.md, "Device-to-device
//! big files: the shapes, exact", part 6): one row per transfer with the other person, at the top of
//! the DM, on both sides. Each row: the file's name and size, the words for where it stands
//! (engine/file_transfer.rs `status_words`), a progress bar while it goes, Pause, Resume and Cancel,
//! and the line saying whose app has to stay open.
//!
//! An offer to this person asks in the order the spec gives: "Files in messages" first (a sender
//! this person does not accept files from gets the one-file card, and only its Accept leads on),
//! then "Ann wants to send you clip.mp4 (2.3 GB). Accept?" with Accept and Decline
//! (net/file_offer.rs `question`). Under the protected setup a non-friend's offer is left out.
//!
//! Buttons only record what was pressed; the actions run after the rows are drawn.
//!
//! Takes `use super::*` like the page's other children.

use super::*;
use crate::engine::file_transfer as ft;
use crate::net::file_offer::{self as fo, OfferRecord, Question, Stage};
use humanity_core::i18n::{t, tf};

/// Ended rows shown per conversation at most (the newest); older ones stay in the store.
const ENDED_SHOWN: usize = 5;
/// The most the rows take of the conversation's height before they scroll.
const MAX_HEIGHT: f32 = 240.0;

/// What a row's button asked for.
enum Act {
    Accept(String, String),
    LetIn(String),
    Decline(String),
    Cancel(String),
    Pause(String),
    Resume(String),
    Remove(String),
    StopPreparing(String),
}

/// The rows of the conversation with `peer`, drawn above its messages; nothing when there are none.
pub(super) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, peer: &str) {
    let mut records: Vec<OfferRecord> = state
        .chat.dm_store
        .as_ref()
        .map(|s| s.file_offers().iter().filter(|r| r.peer == peer).cloned().collect())
        .unwrap_or_default();
    let preparing: Vec<(String, String, u64, u64)> = state
        .tools.files_flow
        .transfers
        .preparing
        .iter()
        .filter(|p| p.peer == peer)
        .map(|p| (p.id.clone(), p.name.clone(), p.size, p.done.load(std::sync::atomic::Ordering::Relaxed)))
        .collect();
    if records.is_empty() && preparing.is_empty() {
        return;
    }
    records.sort_by(|a, b| b.at.cmp(&a.at));
    let mut ended_seen = 0;
    records.retain(|r| {
        if r.stage.ended() {
            ended_seen += 1;
            ended_seen <= ENDED_SHOWN
        } else {
            true
        }
    });
    let name = crate::engine::dm::dm_display_name(state, peer);
    let online = state.chat.chat_users.iter().any(|u| u.public_key == peer && u.status != "offline");
    let mut acts = Vec::new();
    egui::ScrollArea::vertical().id_salt("dm_transfer_rows").max_height(MAX_HEIGHT).show(ui, |ui| {
        for (id, file, size, done) in &preparing {
            card(ui, theme, |ui| {
                title(ui, theme, &crate::net::file_risk::file_type(file, None), file, *size);
                let pct = if *size > 0 { (*done as f64 / *size as f64 * 100.0).min(100.0) } else { 0.0 };
                muted(ui, theme, &tf("chat.transfer_rows.preparing", &[("file", file), ("percent", &format!("{pct:.0}"))]));
                widgets::progress_bar(ui, theme, (pct / 100.0) as f32, None);
                if widgets::Button::secondary(t("common.cancel")).size(widgets::ButtonSize::Small).hint("chat.transfer_rows.stop_preparing_hint").show(ui, theme) {
                    acts.push(Act::StopPreparing(id.clone()));
                }
            });
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
        }
        for r in &records {
            let live = state.tools.files_flow.transfers.live.get(&r.offer.id);
            card(ui, theme, |ui| draw_row(ui, theme, state, r, live, &name, online, &mut acts));
        }
    });
    if records.iter().any(|r| !r.stage.ended()) {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
    }
    for act in acts {
        match act {
            Act::Accept(id, file) => {
                let dir = crate::gui::widgets::image_cache::default_downloads_dir();
                ft::accept(state, &id, &dir, &super::attach_view::save_name(&file));
            }
            Act::LetIn(id) => ft::let_in(state, &id),
            Act::Decline(id) => {
                ft::decline(state, &id);
            }
            Act::Cancel(id) => ft::cancel(state, &id),
            Act::Pause(id) => ft::pause(state, &id),
            Act::Resume(id) => ft::resume(state, &id),
            Act::Remove(id) => ft::remove(state, &id),
            Act::StopPreparing(id) => ft::stop_preparing(state, &id),
        }
    }
}

/// One transfer's row.
#[allow(clippy::too_many_arguments)]
fn draw_row(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, r: &OfferRecord, live: Option<&ft::Live>, name: &str, online: bool, acts: &mut Vec<Act>) {
    let id = r.offer.id.clone();
    // The word of caution about a file coming to this person (net/file_risk.rs, 2026-10-17): by its
    // name while they decide, then by what is inside once it is saved here. It never passes the
    // server, so this is the only check it gets. Its type is shown first, always (the badge).
    let saved_here = (!r.outgoing && r.here && r.stage == Stage::Done && !r.path.is_empty()).then(|| std::path::PathBuf::from(&r.path));
    let file_type = match &saved_here {
        Some(path) => crate::net::file_risk::file_type_saved(&r.offer.name, path),
        None => crate::net::file_risk::file_type(&r.offer.name, None),
    };
    title(ui, theme, &file_type, &r.offer.name, r.offer.size);
    if !r.outgoing {
        let caution = match &saved_here {
            Some(path) => crate::net::file_risk::assess_saved(&r.offer.name, path),
            None => crate::net::file_risk::assess(&r.offer.name, None),
        };
        if let Some(caution) = caution {
            widgets::file_caution::show(ui, theme, &caution);
        }
    }
    if !r.outgoing && r.stage == Stage::Offered && !r.here {
        let prefs = &state.prefs.settings.files_in_messages;
        let friend = crate::engine::protected::picture_friend(state, &r.peer);
        let hides = crate::engine::protected::hides_pictures_from(state, &r.peer);
        // What the sender's profile card chose for files from them (per-person controls 3.2).
        let mine = state.prefs.settings.person_controls.get(&state.profile.profile_public_key, &r.peer);
        let person = crate::net::person_controls::file_verdict(&mine, r.offer.size, crate::engine::protected::is_on(state));
        let q = fo::question(prefs.accept_from, friend, hides, r.let_in, person, name, &r.offer.name, r.offer.size);
        match q {
            Question::LeftOut | Question::Refused(_) => {
                // Left out without an answer: the sender's row keeps waiting until the offer runs out.
                // Never, from their profile card, is the same in its own words.
                let line = if let Question::Refused(line) = &q { line.as_str() } else { fo::left_out_line() };
                muted(ui, theme, line);
                if row_button(ui, theme, t("chat.transfer_rows.remove"), "chat.transfer_rows.remove_offer_hint") {
                    acts.push(Act::Remove(id));
                }
            }
            Question::NotAccepted(line) => {
                ui.label(RichText::new(line).size(theme.font_size_small).color(theme.text_primary()));
                ui.horizontal(|ui| {
                    if widgets::Button::primary(t("chat.transfer_rows.accept_this_one")).size(widgets::ButtonSize::Small).hint("chat.transfer_rows.accept_this_one_hint").show(ui, theme) {
                        acts.push(Act::LetIn(id.clone()));
                    }
                    if row_button(ui, theme, t("chat.transfer_rows.decline"), "chat.transfer_rows.decline_hint") {
                        acts.push(Act::Decline(id.clone()));
                    }
                });
            }
            Question::Ask(q) => {
                ui.label(RichText::new(q).size(theme.font_size_small).color(theme.text_primary()));
                muted(ui, theme, &tf("chat.transfer_rows.comes_straight", &[("name", &name)]));
                ui.horizontal(|ui| {
                    if widgets::Button::primary(t("chat.transfer_rows.accept")).size(widgets::ButtonSize::Small).hint("chat.transfer_rows.accept_hint").show(ui, theme) {
                        acts.push(Act::Accept(id.clone(), r.offer.name.clone()));
                    }
                    if row_button(ui, theme, t("chat.transfer_rows.decline"), "chat.transfer_rows.decline_hint") {
                        acts.push(Act::Decline(id.clone()));
                    }
                });
            }
        }
        return;
    }
    let phase = state.tools.files_flow.transfers.phase(&r.peer);
    let not_set_up = matches!(phase, ft::Phase::NotSetUp(_));
    let words = ft::status_words(r, live, phase, name, online);
    let color = match &r.stage {
        Stage::Done => theme.success(),
        Stage::Failed(_) => theme.danger(),
        Stage::Accepted if not_set_up => theme.warning(),
        _ => theme.text_secondary(),
    };
    ui.label(RichText::new(words).size(theme.font_size_small).color(color));
    let progress = live.map(|l| l.progress).unwrap_or(0);
    if r.here && r.stage == Stage::Accepted && r.offer.pieces > 0 && (progress > 0 || live.is_some_and(|l| l.open)) {
        let frac = progress as f32 / r.offer.pieces as f32;
        let have = (progress.saturating_mul(fo::PIECE_SIZE)).min(r.offer.size);
        let label = tf("chat.transfer_rows.progress", &[("done", &fo::size_words(have)), ("total", &fo::size_words(r.offer.size))]);
        widgets::progress_bar(ui, theme, frac, Some(&label));
    }
    if let Some(line) = ft::online_line(r, name) {
        muted(ui, theme, &line);
    }
    ui.horizontal(|ui| {
        if let Some(path) = saved_here.as_ref().filter(|p| p.is_file()) {
            if row_button(ui, theme, t("chat.transfer_rows.show_in_folder"), "chat.transfer_rows.show_in_folder_hint") {
                crate::gui::widgets::file_caution::show_in_folder(path);
            }
        }
        if r.stage.ended() {
            if row_button(ui, theme, t("chat.transfer_rows.remove"), "chat.transfer_rows.remove_hint") {
                acts.push(Act::Remove(id.clone()));
            }
            return;
        }
        if !r.here {
            return; // it is another of this person's devices' to run
        }
        if r.stage == Stage::Accepted {
            if r.paused {
                if widgets::Button::primary(t("chat.transfer_rows.resume")).size(widgets::ButtonSize::Small).hint("chat.transfer_rows.resume_hint").show(ui, theme) {
                    acts.push(Act::Resume(id.clone()));
                }
            } else if row_button(ui, theme, t("chat.transfer_rows.pause"), "chat.transfer_rows.pause_hint") {
                acts.push(Act::Pause(id.clone()));
            }
            if not_set_up && !r.paused && !r.outgoing && row_button(ui, theme, t("chat.transfer_rows.try_again"), "chat.transfer_rows.try_again_hint") {
                acts.push(Act::Resume(id.clone()));
            }
        }
        if widgets::Button::danger(t("common.cancel")).size(widgets::ButtonSize::Small).hint("chat.transfer_rows.cancel_hint").show(ui, theme) {
            acts.push(Act::Cancel(id.clone()));
        }
    });
}

fn card(ui: &mut egui::Ui, theme: &Theme, add: impl FnOnce(&mut egui::Ui)) {
    Frame::NONE
        .fill(theme.bg_card())
        .stroke(Stroke::new(1.0_f32, theme.border()))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().item_spacing = Vec2::new(theme.spacing_sm, theme.spacing_xs);
            add(ui);
        });
    ui.add_space(theme.spacing_xs);
}

fn title(ui: &mut egui::Ui, theme: &Theme, file_type: &crate::net::file_risk::FileType, name: &str, size: u64) {
    ui.horizontal(|ui| {
        widgets::file_badge::show(ui, theme, file_type);
        ui.label(RichText::new(name).size(theme.font_size_body).color(theme.text_primary()).strong());
        ui.label(RichText::new(fo::size_words(size)).size(theme.font_size_small).color(theme.text_muted()));
    });
}

fn muted(ui: &mut egui::Ui, theme: &Theme, text: &str) {
    ui.label(RichText::new(text).size(theme.font_size_small).color(theme.text_muted()));
}

/// A row's small secondary button, with its hint by key. (Not named `small`: the words lint reads
/// a call by its name, and egui's `small` is a text call.)
fn row_button(ui: &mut egui::Ui, theme: &Theme, label: &str, hint: &'static str) -> bool {
    widgets::Button::secondary(label).size(widgets::ButtonSize::Small).hint(hint).show(ui, theme)
}

//! "Offer your work to the project" (2026-12-11, docs/design/contributions.md): a person sends code,
//! a tool, art or data to the people who look after HumanityOS from inside the app, with no GitHub
//! account, and the project gets what it needs to review the work and take it in.
//!
//! WHY. Until now the only way in was a GitHub pull request (CONTRIBUTING.md), which shuts out
//! everyone without an account or the know-how, the people this project is for. The operator,
//! 2026-12-11: "I would like him to be able to submit the source code through HumanityOS for me and
//! you to be able to see/review it and then incorporate it. Then through our official system log
//! the addition and contribution."
//!
//! WHAT GOES. One file (a .zip of the folder is best), in the person's direct messages with whoever
//! they choose, through the chat's own sealed path (chat/attach_send.rs `send_offer_to_dm`):
//! encrypted on this device, uploaded as ciphertext, its key sealed inside the direct message. The
//! file's marker also carries the offer (net/dm_pq.rs `Offer`): its name, what it does, how the
//! person wants to be credited, which agreement they ticked (`OFFER_AGREEMENT`) and the BLAKE3 of
//! the exact bytes sent, taken on the upload's worker over the bytes it encrypts. So the agreement
//! and the work arrive in ONE message signed by the sender's identity (sealed-sender v2 signs the
//! inner text): the record of who agreed to what, for which file, is the message itself.
//!
//! The receiving app shows the offer under the file's card and writes it beside the file on Save
//! (`<file>.offer.json`, chat/attach_view.rs); `just intake <file>` unpacks it for review into a
//! folder nothing runs from and checks the fingerprint (scripts/intake-contribution.js). Once the
//! work is in, `just intake --accept` logs it in data/contributions.json, which Settings > Credits
//! shows as "People who built it".
//!
//! THE AGREEMENT. One box, nothing goes without it. Its words (`offer_work.agreement`) are the
//! folder licences of LICENSING.md stated as inbound = outbound, plus the record being public; the
//! sources and why: docs/reference/findings/2026-12-11-contributions-outside-pull-requests.md.
//!
//! CREDIT. The person's profile name to start with, any name they type, or "Do not name me"; the
//! panel says a name in the project's history stays there for good, as CREDITS.md does.
//!
//! WEB: not mirrored yet (the dual-UI parity rule asks that this be said). The website's chat sends
//! a file in a direct message encrypted the same way, so a person on the website can send the .zip
//! there and write the agreement in their own words; `just intake` then reports the agreement as
//! missing and the maintainer asks for it. The web form is rung 2 of the design.

#[cfg(test)]
#[path = "offer_work_tests.rs"]
mod tests;

use crate::gui::theme::Theme;
use crate::gui::widgets::file_browser::{file_picker_modal, FilePickerResult, FilePickerState};
use crate::gui::widgets::{self, hint, Button, Hint, TouchField};
use crate::gui::GuiState;
use crate::net::dm_pq::{Offer, OFFER_ABOUT_MAX, OFFER_AGREEMENT, OFFER_CREDIT_MAX, OFFER_TITLE_MAX};
use egui::RichText;
use humanity_core::i18n::{t, t_marked, tf};
use std::path::PathBuf;

/// The file chosen: where it is, its name and its size when chosen.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Chosen {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
}

/// The panel's state: what the person typed and chose, kept while the app runs.
#[derive(Default)]
pub(crate) struct Panel {
    pub open: bool,
    pub title: String,
    pub about: String,
    /// The name to credit; filled with the profile name the first time the panel opens.
    pub credit: String,
    pub credit_filled: bool,
    pub unnamed: bool,
    pub agreed: bool,
    pub file: Option<Chosen>,
    picker: Option<FilePickerState>,
    /// "Send to..." is showing its list.
    pub picking: bool,
    /// The person chosen under "Send to...": their key.
    pub to: Option<String>,
    /// Why the last Send did not go.
    pub note: String,
}

fn with_panel<R>(f: impl FnOnce(&mut Panel) -> R) -> R {
    thread_local! {
        static PANEL: std::cell::RefCell<Panel> = std::cell::RefCell::new(Panel::default());
    }
    PANEL.with(|p| f(&mut p.borrow_mut()))
}

/// What is missing before the offer can go, as the line to show; None: it can go.
pub(crate) fn missing(p: &Panel) -> Option<&'static str> {
    if p.title.trim().is_empty() {
        Some(t("offer_work.need_title"))
    } else if p.file.is_none() {
        Some(t("offer_work.need_file"))
    } else if !p.unnamed && p.credit.trim().is_empty() {
        Some(t("offer_work.need_credit"))
    } else if !p.agreed {
        Some(t("offer_work.need_agree"))
    } else {
        None
    }
}

/// The offer the panel sends, its fingerprint still to be taken over the bytes on the upload's
/// worker (chat/attach_send.rs `read_and_offer`).
pub(crate) fn offer_of(p: &Panel) -> Offer {
    fn cut(s: &str, max: usize) -> String {
        s.trim().chars().take(max).collect()
    }
    Offer {
        agreed: OFFER_AGREEMENT.to_string(),
        title: cut(&p.title, OFFER_TITLE_MAX),
        about: cut(&p.about, OFFER_ABOUT_MAX),
        credit: if p.unnamed { String::new() } else { cut(&p.credit, OFFER_CREDIT_MAX) },
        blake3: String::new(),
    }
}

/// The most a file offered here may be: the person's private file limit on this server.
fn limit_here(state: &GuiState) -> u64 {
    use crate::gui::pages::chat::attach_send::{limit_for, Destination, Limits};
    limit_for(Limits::of(state), Destination::DirectMessage)
}

/// What a press in the panel asked for (acted on after drawing, when the app state is free).
#[derive(Debug, Clone, PartialEq)]
enum Asked {
    Open,
    Close,
    Choose,
    /// Send to this person: their key and their name.
    Send(String, String),
}

/// The block: its title, one line of what it is for, and the button that opens the panel, or the
/// panel itself. Drawn by the Bugs page, under "Send my log".
pub(crate) fn draw_block(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let people: Vec<(String, String)> = state.chat_dms.iter().map(|d| (d.user_key.clone(), shown_name(&d.user_name, &d.user_key))).collect();
    let signed_in = crate::gui::pages::chat::upload_token_here(state).is_some();
    let limit = limit_here(state);
    let profile_name = state.profile_name.clone();
    let asked = with_panel(|p| {
        if !p.credit_filled {
            p.credit = profile_name.chars().take(OFFER_CREDIT_MAX).collect();
            p.credit_filled = true;
        }
        draw(ui, theme, p, &people, signed_in, limit)
    });
    match asked {
        Some(Asked::Open) => with_panel(|p| p.open = true),
        Some(Asked::Close) => with_panel(|p| {
            p.open = false;
            p.picker = None;
        }),
        Some(Asked::Choose) => with_panel(|p| p.picker = Some(FilePickerState::new(&[], limit).with_pick_verb(t("offer_work.pick_verb")))),
        Some(Asked::Send(key, name)) => send(state, &key, &name),
        None => {}
    }
    draw_picker(ui.ctx(), theme, limit);
}

/// The file picker, while open (drawn over the page).
fn draw_picker(ctx: &egui::Context, theme: &Theme, limit: u64) {
    let Some(mut picker) = with_panel(|p| p.picker.take()) else { return };
    match file_picker_modal(ctx, theme, &mut picker, t("offer_work.picker_title")) {
        FilePickerResult::Open => with_panel(|p| p.picker = Some(picker)),
        FilePickerResult::Cancelled => {}
        FilePickerResult::Picked(paths) => {
            if let Some(path) = paths.into_iter().next() {
                with_panel(|p| choose(p, path, limit));
            }
        }
    }
}

/// Take `path` as the file to offer, or say why not (gone, or over the limit).
pub(crate) fn choose(p: &mut Panel, path: PathBuf, limit: u64) {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file").to_string();
    match std::fs::metadata(&path) {
        Ok(m) if m.len() > limit => {
            let human = widgets::file_browser::human_size;
            p.note = tf("offer_work.too_big", &[("name", &name), ("size", &human(m.len())), ("max", &human(limit))]);
        }
        Ok(m) => {
            p.file = Some(Chosen { path, name, size: m.len() });
            p.note.clear();
        }
        Err(e) => p.note = tf("offer_work.cannot_read", &[("name", &name), ("why", &e)]),
    }
}

/// Send the offer to `key`, or leave the reason in the panel.
fn send(state: &mut GuiState, key: &str, name: &str) {
    let ready = with_panel(|p| match missing(p) {
        Some(why) => {
            p.note = why.to_string();
            None
        }
        None => p.file.clone().map(|f| (f, offer_of(p))),
    });
    let Some((file, offer)) = ready else { return };
    if crate::gui::pages::chat::upload_token_here(state).is_none() {
        with_panel(|p| p.note = t("offer_work.not_signed_in").to_string());
        return;
    }
    if state.clipboard_upload.is_some() {
        with_panel(|p| p.note = t("offer_work.busy").to_string());
        return;
    }
    // The recovery-phrase guard on everything typed (the person's own phrase, four words in order).
    if crate::engine::warnings::guard_stops(state, &[&offer.title, &offer.about, &offer.credit, &file.name]) {
        with_panel(|p| p.note = crate::net::warnings::GUARD_LINE.to_string());
        return;
    }
    if crate::gui::pages::chat::attach_send::send_offer_to_dm(state, key, name, &file.path, offer) {
        // A fresh form, its credit filled again from the profile name at the next draw.
        with_panel(|p| *p = Panel::default());
        state.pending_notices.push(tf("offer_work.on_its_way", &[("name", &name)]));
        if state.active_page != crate::gui::GuiPage::Chat {
            state.go(crate::gui::GuiPage::Chat, crate::gui::How::From);
        }
    } else {
        // The attach path said why in the chat's status line (too large for this server, say).
        let why = state.ws_status.clone();
        with_panel(|p| p.note = why);
    }
}

/// The longest name drawn on a person's button, in characters, so it fits a phone's width.
const NAME_CHARS: usize = 28;

/// A person's name for the list: their name, or the start of their key when they have none.
fn shown_name(name: &str, key: &str) -> String {
    let name = name.trim();
    if name.is_empty() {
        return key.chars().take(12).collect();
    }
    if name.chars().count() <= NAME_CHARS {
        return name.to_string();
    }
    let mut s: String = name.chars().take(NAME_CHARS - 3).collect();
    s.push_str("...");
    s
}

fn small(ui: &mut egui::Ui, theme: &Theme, text: &str, color: egui::Color32) {
    ui.label(RichText::new(text).size(theme.font_size_small).color(color));
}

fn label(ui: &mut egui::Ui, theme: &Theme, text: &str) {
    ui.label(RichText::new(text).color(theme.text_secondary()));
}

/// A box and its words on one row, the box finger-sized on a phone; the words name it for a screen
/// reader too. Whether it changed.
fn tick(ui: &mut egui::Ui, theme: &Theme, on: &mut bool, words: &str, hint_key: &'static str) -> bool {
    hint::with_hint(ui, hint_key, |ui| {
        hint::with_name(ui, words, |ui| {
            ui.horizontal(|ui| {
                let changed = widgets::custom_checkbox(ui, theme, on);
                ui.label(RichText::new(words).color(theme.text_secondary()));
                changed
            })
            .inner
        })
    })
}

/// Draw the block for `p` and return what was pressed. Apart from the drawing it reads only what it
/// is handed, so a test can draw any state of the panel.
fn draw(ui: &mut egui::Ui, theme: &Theme, p: &mut Panel, people: &[(String, String)], signed_in: bool, limit: u64) -> Option<Asked> {
    let mut asked = None;
    let human = widgets::file_browser::human_size;
    ui.label(RichText::new(t("offer_work.title")).color(theme.text_secondary()).strong());
    ui.add_space(theme.spacing_xs);
    small(ui, theme, t("offer_work.intro"), theme.text_muted());
    ui.add_space(theme.spacing_xs);
    if !p.open {
        if Button::secondary(t("offer_work.open")).hint("offer_work.open_hint").show(ui, theme) {
            asked = Some(Asked::Open);
        }
        return asked;
    }

    // What is it, and what does it do.
    label(ui, theme, t("offer_work.what_label"));
    let title_box = egui::TextEdit::singleline(&mut p.title)
        .touch(ui)
        .char_limit(OFFER_TITLE_MAX)
        .desired_width(f32::INFINITY)
        .hint_text(t("offer_work.what_placeholder"))
        .show(ui)
        .response
        .response
        .hint("offer_work.what_hint");
    crate::gui::visible_area::keep_in_view(ui, &title_box);
    ui.add_space(theme.spacing_xs);
    label(ui, theme, t("offer_work.about_label"));
    let about_box = egui::TextEdit::multiline(&mut p.about)
        .touch(ui)
        .char_limit(OFFER_ABOUT_MAX)
        .desired_width(f32::INFINITY)
        .desired_rows(4)
        .hint_text(t("offer_work.about_placeholder"))
        .show(ui)
        .response
        .response
        .hint("offer_work.about_hint");
    crate::gui::visible_area::keep_in_view(ui, &about_box);
    ui.add_space(theme.spacing_sm);

    // The file.
    label(ui, theme, t("offer_work.file_label"));
    small(ui, theme, &tf("offer_work.file_line", &[("max", &human(limit))]), theme.text_muted());
    ui.horizontal_wrapped(|ui| {
        if Button::secondary(t("offer_work.choose")).hint("offer_work.choose_hint").show(ui, theme) {
            asked = Some(Asked::Choose);
        }
        if let Some(f) = &p.file {
            ui.label(RichText::new(tf("offer_work.chosen", &[("name", &f.name), ("size", &human(f.size))])).color(theme.text_primary()));
        }
    });
    // Its jargon word marked for the glossary card (the ELI5 mandate).
    widgets::glossary_words(ui, theme, t_marked("offer_work.encrypted"), theme.font_size_small, theme.text_muted());
    ui.add_space(theme.spacing_sm);

    // How to credit them.
    label(ui, theme, t("offer_work.credit_label"));
    ui.add_enabled_ui(!p.unnamed, |ui| {
        let credit_box = egui::TextEdit::singleline(&mut p.credit)
            .touch(ui)
            .char_limit(OFFER_CREDIT_MAX)
            .desired_width(f32::INFINITY)
            .hint_text(t("offer_work.credit_placeholder"))
            .show(ui)
            .response
            .response
            .hint("offer_work.credit_hint");
        crate::gui::visible_area::keep_in_view(ui, &credit_box);
    });
    tick(ui, theme, &mut p.unnamed, t("offer_work.unnamed"), "offer_work.unnamed_hint");
    small(ui, theme, t("offer_work.credit_note"), theme.text_muted());
    ui.add_space(theme.spacing_sm);

    // The agreement: the words in full, then the box.
    egui::Frame::NONE.fill(theme.bg_card()).inner_margin(theme.spacing_sm).corner_radius(theme.border_radius).show(ui, |ui| {
        ui.set_width(ui.available_width());
        widgets::glossary_words(ui, theme, t_marked("offer_work.agreement"), theme.font_size_small, theme.text_primary());
    });
    ui.add_space(theme.spacing_xs);
    tick(ui, theme, &mut p.agreed, t("offer_work.agree"), "offer_work.agree_hint");
    ui.add_space(theme.spacing_sm);

    // Send to... and Close; one button to a line where they do not fit side by side (a phone).
    ui.horizontal_wrapped(|ui| {
        if Button::primary(t("offer_work.send_to")).hint("offer_work.send_to_hint").show(ui, theme) {
            p.picking = !p.picking;
        }
        if Button::secondary(t("offer_work.close")).hint("offer_work.close_hint").show(ui, theme) {
            asked = Some(Asked::Close);
        }
    });
    if p.picking {
        ui.add_space(theme.spacing_sm);
        if !signed_in {
            small(ui, theme, t("offer_work.not_signed_in"), theme.warning());
        } else if people.is_empty() {
            small(ui, theme, t("offer_work.no_people"), theme.warning());
        } else {
            small(ui, theme, t("offer_work.pick"), theme.text_secondary());
            ui.add_space(theme.spacing_xs);
            ui.horizontal_wrapped(|ui| {
                for (key, name) in people {
                    let chosen = p.to.as_deref() == Some(key.as_str());
                    if Button::secondary(name).active(chosen).hint("offer_work.person_hint").show(ui, theme) {
                        p.to = Some(key.clone());
                        p.note.clear();
                    }
                }
            });
            if let Some((key, name)) = p.to.as_ref().and_then(|to| people.iter().find(|(k, _)| k == to)) {
                ui.add_space(theme.spacing_xs);
                if let Some(why) = missing(p) {
                    small(ui, theme, why, theme.text_muted());
                }
                let ready = missing(p).is_none();
                if ui.add_enabled_ui(ready, |ui| Button::primary(&tf("offer_work.send", &[("name", name)])).hint("offer_work.send_hint").show(ui, theme)).inner {
                    asked = Some(Asked::Send(key.clone(), name.clone()));
                }
            }
        }
    }
    if !p.note.is_empty() {
        ui.add_space(theme.spacing_xs);
        small(ui, theme, &p.note, theme.warning());
    }
    asked
}

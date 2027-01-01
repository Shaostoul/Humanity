//! "Project Universe stopped unexpectedly": why, what to do, and a report to send or copy (docs/design/crash-window.md; the operator,
//! 2026-12-30: "Can we do like a warning popup for when things crash and why including a submit feedback button and copy for pasting button").
//!
//! ONE PIECE OF CODE, TWO PLACES. The base service draws it in a window of its own the moment the game stops ([`draw_window`];
//! src/base/mod.rs), since the program that died can draw nothing. Where no base service saw it, on a phone for one, the game draws it over its
//! first page at the next start ([`on_start`], [`draw_over`]). What is said comes from the run's log (src/crash.rs).
//!
//! NOTHING IS SENT BY ITSELF. Send feedback shows the exact text first, says who will see it, and sends it to the Bugs page with no name
//! and no key. Without a connection it is kept on this computer and offered at the next start.

use crate::crash::{Crash, End, Reasons};
use crate::gui::theme::Theme;
use crate::gui::widgets::hint::Hint as _;
use crate::gui::widgets::{self, dialog, Button, TouchField as _};
use crate::gui::GuiState;
use egui::{RichText, Ui};
use humanity_core::i18n::{t, tf};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::path::Path;
use std::sync::mpsc::{Receiver, TryRecvError};

/// A report that could not be sent, beside config.json.
const KEPT: &str = "crash-report.json";
/// When the crash was that somebody has been told of, beside the logs.
const TOLD: &str = "crash-told.txt";
/// The server takes 10,000 bytes of a report.
const MOST_BYTES: usize = 9_000;
/// So long the Copy button says that it did.
const COPIED_S: f64 = 3.0;

/// What a person asked for that the page cannot do itself: the base service does it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Asked {
    StartAgain,
    StartSimplest,
    GoBack,
    Close,
}

/// A report as it waits for a connection.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Report {
    crash: Crash,
    doing: String,
}

struct Window {
    report: Report,
    /// Stopped so many times in a row.
    times: u8,
    can_go_back: bool,
    /// Drawn by the game at its next start: it runs, so there is nothing to start.
    in_game: bool,
    /// It was written before and could not be sent.
    kept: bool,
    writing: bool,
    sending: Option<Receiver<Result<i64, String>>>,
    said: Option<Result<i64, String>>,
    copied_at: Option<f64>,
    asked: Option<Asked>,
}

thread_local! {
    static OPEN: RefCell<Option<Window>> = const { RefCell::new(None) };
}

/// Show `crash`, the `times`th in a row.
pub(crate) fn open(crash: Crash, times: u8, can_go_back: bool) {
    put(Report { crash, doing: String::new() }, times, can_go_back, false, false);
}

fn put(report: Report, times: u8, can_go_back: bool, in_game: bool, kept: bool) {
    let window = Window { report, times, can_go_back, in_game, kept, writing: kept, sending: None, said: None, copied_at: None, asked: None };
    OPEN.with(|o| *o.borrow_mut() = Some(window));
}

/// What was asked for since it was last looked.
pub(crate) fn asked() -> Option<Asked> {
    OPEN.with(|o| o.borrow_mut().as_mut().and_then(|w| w.asked.take()))
}

/// Words typed into a report that is neither sent nor kept yet (src/gui/drafts.rs).
pub(crate) fn unsent() -> bool {
    OPEN.with(|o| o.borrow().as_ref().is_some_and(|w| w.said.is_none() && !w.report.doing.trim().is_empty()))
}

/// Somebody was told of this crash, so the next start says nothing of it.
pub(crate) fn told(logs: &Path, crash: &Crash) {
    if let Err(e) = std::fs::write(logs.join(TOLD), &crash.at) {
        log::warn!("The crash window: that it was shown could not be written: {e}");
    }
}

/// At the game's start: the last run stopped unexpectedly and nobody was told, or a report of then still waits.
pub(crate) fn on_start(state: &GuiState) {
    look_back(state, &crate::log_files::log_dir(), &folder());
}

/// `logs` holds the last run's log under its new name; `folder` is config.json's.
fn look_back(state: &GuiState, logs: &Path, folder: &Path) {
    let last = std::fs::read(logs.join(crate::log_files::PREVIOUS)).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let reasons = Reasons::read(&humanity_core::storage::data_dir()).map_err(|e| log::error!("data/crash_reasons.ron: {e}"));
    let crash = reasons.ok().and_then(|r| Crash::of(&last, End::Unseen, &r, &names(state)));
    let known = std::fs::read_to_string(logs.join(TOLD)).unwrap_or_default();
    if let Some(crash) = crash.filter(|c| c.at != known.trim()) {
        told(logs, &crash);
        return put(Report { crash, doing: String::new() }, 1, false, true, false);
    }
    let waits = std::fs::read(folder.join(KEPT)).ok().and_then(|b| serde_json::from_slice(&b).ok());
    if let Some(report) = waits {
        put(report, 0, false, true, true);
    }
}

/// The person's own names, which a report never holds.
pub(crate) fn names(state: &GuiState) -> Vec<String> {
    vec![state.profile.profile_name.clone(), state.profile.user_name.clone()]
}

/// The base service's window.
pub(crate) fn draw_window(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    ctx.root_ui(|root| {
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(theme.bg_primary()).inner_margin(theme.spacing_lg)).show(root, |ui| {
            let all = egui::ScrollArea::vertical().auto_shrink([false, false]);
            widgets::fling::vertical(ui, "crash_window", state.prefs.settings.reduce_motion, all, |ui| with(|w| body(ui, theme, state, w)));
        });
    });
}

/// Over the game's first page, while there is something to say.
pub(crate) fn draw_over(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let Some(title) = with(|w| t(if w.kept { "crash.title_kept" } else { "crash.title_last_time" })) else { return };
    let mut open = true;
    dialog::dialog_scrolling(ctx, theme, "crash_window", title, &mut open, |ui| {
        with(|w| body(ui, theme, state, w));
    });
    if !open || asked() == Some(Asked::Close) {
        OPEN.with(|o| *o.borrow_mut() = None);
    }
}

fn with<R>(f: impl FnOnce(&mut Window) -> R) -> Option<R> {
    OPEN.with(|o| o.borrow_mut().as_mut().map(f))
}

fn body(ui: &mut Ui, theme: &Theme, state: &GuiState, w: &mut Window) {
    follow(ui, w);
    let body = |words: &str| RichText::new(words).size(theme.font_size_body).color(theme.text_primary());
    let small = |words: &str| RichText::new(words).size(theme.font_size_small).color(theme.text_secondary());
    if !w.in_game {
        ui.label(RichText::new(t("crash.title")).size(theme.font_size_heading).strong().color(theme.text_primary()));
        ui.add_space(theme.spacing_sm);
    }
    ui.label(body(&w.report.crash.why()));
    ui.add_space(theme.spacing_sm);
    ui.label(body(&w.report.crash.todo()));
    ui.add_space(theme.spacing_sm);
    if let Some(at) = w.report.crash.saved_at.as_deref().and_then(local) {
        ui.label(small(&tf("crash.saved_at", &[("time", &at)])));
    }
    ui.add_space(theme.spacing_md);
    ui.horizontal_wrapped(|ui| {
        if !w.in_game && Button::primary(t("crash.start_again")).hint("crash.start_again_hint").show(ui, theme) {
            w.asked = Some(Asked::StartAgain);
        }
        if !w.writing && Button::secondary(t("crash.send_feedback")).hint("crash.send_feedback_hint").show(ui, theme) {
            w.writing = true;
        }
        let now = ui.input(|i| i.time);
        let copied = w.copied_at.is_some_and(|at| now - at < COPIED_S);
        if Button::secondary(t(if copied { "crash.copied" } else { "crash.copy" })).hint("crash.copy_hint").show(ui, theme) {
            ui.ctx().copy_text(text_of(&w.report));
            w.copied_at = Some(now);
            ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(COPIED_S));
        }
        if w.kept {
            if Button::secondary(t("crash.delete")).hint("crash.delete_hint").show(ui, theme) {
                forget(&folder());
                w.asked = Some(Asked::Close);
            }
        } else if Button::secondary(t("crash.close")).hint("crash.close_hint").show(ui, theme) {
            w.asked = Some(Asked::Close);
        }
    });
    if !w.in_game && w.times > 1 {
        ui.add_space(theme.spacing_sm);
        ui.label(small(&tf("crash.again", &[("times", &w.times)])));
        ui.horizontal_wrapped(|ui| {
            if Button::secondary(t("base.tray_play_simplest")).hint("crash.simplest_hint").show(ui, theme) {
                w.asked = Some(Asked::StartSimplest);
            }
            if w.can_go_back && Button::secondary(t("base.tray_go_back")).hint("crash.go_back_hint").show(ui, theme) {
                w.asked = Some(Asked::GoBack);
            }
        });
    }
    if w.writing {
        ui.add_space(theme.spacing_md);
        feedback(ui, theme, state, w);
    }
}

fn feedback(ui: &mut Ui, theme: &Theme, state: &GuiState, w: &mut Window) {
    let small = |words: &str| RichText::new(words).size(theme.font_size_small).color(theme.text_secondary());
    let sent = matches!(w.said, Some(Ok(_)));
    let wide = ui.available_width();
    ui.label(RichText::new(t("crash.doing")).size(theme.font_size_body).color(theme.text_primary()));
    let written = crate::gui::widgets::emoji::text_box::show(
        egui::TextEdit::multiline(&mut w.report.doing)
            .touch(ui)
            .interactive(!sent)
            .desired_width(wide)
            .desired_rows(3)
            .char_limit(1_000)
            .layouter(&mut crate::gui::widgets::emoji::text_box::lines),
        ui,
    );
    written.response.response.hint("crash.doing_hint");
    ui.add_space(theme.spacing_sm);
    ui.label(small(t("crash.who_sees")));
    let text = egui::ScrollArea::vertical().max_height(220.0).auto_shrink([false, true]);
    widgets::fling::vertical(ui, "crash_text", state.prefs.settings.reduce_motion, text, |ui| {
        ui.label(RichText::new(text_of(&w.report)).monospace().size(theme.font_size_small).color(theme.text_secondary()));
    });
    ui.add_space(theme.spacing_sm);
    ui.horizontal_wrapped(|ui| {
        let busy = w.sending.is_some();
        let label = t(if busy { "crash.sending" } else { "crash.send" });
        if Button::primary(label).hint("crash.send_hint").disabled(busy || sent).show(ui, theme) {
            send(ui.ctx(), &state.servers.server_url, w);
        }
        match &w.said {
            Some(Ok(id)) => {
                ui.label(RichText::new(tf("crash.sent", &[("number", id)])).size(theme.font_size_body).color(theme.success()));
            }
            Some(Err(why)) => {
                ui.label(RichText::new(tf("crash.not_sent", &[("why", why)])).size(theme.font_size_body).color(theme.warning()));
            }
            None => {}
        }
    });
}

/// The report as it is sent and as it is copied.
fn text_of(r: &Report) -> String {
    let doing = r.doing.trim();
    let mut text = if doing.is_empty() { r.crash.text.clone() } else { format!("{}\n\n{}", tf("crash.i_was_doing", &[("what", &doing)]), r.crash.text) };
    let most = (0..=MOST_BYTES.min(text.len())).rev().find(|i| text.is_char_boundary(*i)).unwrap_or(0);
    text.truncate(most);
    text
}

fn send(ctx: &egui::Context, server: &str, w: &mut Window) {
    let server = if server.trim().is_empty() { crate::gui::OFFICIAL_SERVER.to_string() } else { server.to_string() };
    let (title, text) = (tf("crash.report_title", &[("why", &w.report.crash.why())]), text_of(&w.report));
    let (tx, rx) = std::sync::mpsc::channel();
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        // No key and no name goes along: a report is read by everybody.
        let _ = tx.send(crate::gui::pages::bugs::submit_bug_blocking(&server, &title, &text, "high", "crash", "", ""));
        ctx.request_repaint();
    });
    w.said = None;
    w.sending = Some(rx);
}

/// What the sending came to; one that failed is kept for the next start.
fn follow(ui: &Ui, w: &mut Window) {
    let Some(rx) = &w.sending else { return };
    let said = match rx.try_recv() {
        Ok(said) => said,
        Err(TryRecvError::Empty) => return ui.ctx().request_repaint_after(std::time::Duration::from_millis(300)),
        Err(TryRecvError::Disconnected) => Err(String::new()),
    };
    w.sending = None;
    settle(w, said, &folder());
}

fn settle(w: &mut Window, said: Result<i64, String>, folder: &Path) {
    if said.is_ok() {
        forget(folder);
    } else if let Err(e) = serde_json::to_vec(&w.report).map_err(std::io::Error::other).and_then(|b| std::fs::write(folder.join(KEPT), b)) {
        log::warn!("The crash window: the report could not be kept: {e}");
    }
    w.said = Some(said);
}

fn forget(folder: &Path) {
    let _ = std::fs::remove_file(folder.join(KEPT));
}

fn folder() -> std::path::PathBuf {
    crate::config::AppConfig::config_path().parent().map(Path::to_path_buf).unwrap_or_default()
}

/// A time of the log on this computer's own clock.
fn local(at: &str) -> Option<String> {
    let seconds = crate::gui::pages::dev_agents::read::parse_rfc3339(at)?;
    Some(crate::gui::pages::chat::format_date_minute(u64::try_from(seconds).ok()? * 1000))
}

#[cfg(test)]
#[path = "crash_window_tests.rs"]
mod tests;

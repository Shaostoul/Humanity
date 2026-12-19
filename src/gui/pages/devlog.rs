//! The Devlog (built on the desktop 2026-12-17; docs/design/navigation.md section 8, "Devlog, on the
//! desktop"): every release of HumanityOS, newest first, one update card each, a page at a time from
//! the connected server's `GET /api/releases` (src/relay/front_door.rs), with Load older releases.
//! A signed release is dressed its own way (widgets/update_card.rs). Above the cards, where to follow
//! the releases (`data/devlog/follow.json`, opened in the browser) and a note on where the cards
//! come from.
//!
//! The website's twin is web/pages/devlog.html with devlog-app.js: the same words by key
//! (`devlog.*`), the same answer read the same way, the same follow list. Nothing here asks GitHub:
//! a card's Release notes link opens that release's notes on GitHub only when pressed (once the
//! notes move onto our own site, the card opens them in the app instead).
//!
//! The list is asked again when the page is opened anew (as a website page is loaded again), and
//! when the server changes; nothing is kept beyond the page's own list while it is on screen.

use egui::{RichText, ScrollArea};
use std::sync::mpsc::{Receiver, TryRecvError};

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, update_card, update_card::Update, Hint};
use crate::gui::GuiState;
use humanity_core::i18n::{t, t_dyn, t_marked};

/// Cards asked for at a time (the website's `PAGE`).
pub const PAGE: usize = 25;

/// A page of the server's answer, or why it could not be had.
type Answer = Result<(Vec<Update>, Option<i64>), String>;

/// The Devlog's list while it is on screen.
#[derive(Default)]
pub struct DevlogState {
    /// The cards shown so far, newest first.
    pub cards: Vec<Update>,
    /// The cursor of the next older page; None at the end (or before the first answer).
    pub next: Option<i64>,
    /// The page being asked for, if any.
    pub asking: Option<Receiver<Answer>>,
    /// Whether the first page has been asked for, this visit.
    pub started: bool,
    /// Whether the last ask failed.
    pub failed: bool,
    /// The server (trimmed URL) the cards came from: another server's releases never show.
    pub server: String,
    /// When the page was last drawn (egui's clock), to tell a new visit from the next frame.
    pub drawn_at: f64,
}

/// A new visit begins when the page was not drawn for more than a second: the person went to
/// another page and came back, which is when a website page loads again.
pub fn new_visit(drawn_at: f64, now: f64) -> bool {
    drawn_at <= 0.0 || now - drawn_at > 1.0
}

/// One place to follow the releases (`data/devlog/follow.json`).
#[derive(Clone, Debug, serde::Deserialize)]
pub struct FollowLink {
    pub id: String,
    pub label: String,
    pub hint: String,
    pub url: String,
}

#[derive(Debug, Default, serde::Deserialize)]
pub struct FollowFile {
    #[serde(default)]
    pub links: Vec<FollowLink>,
}

/// The follow list, read from `data/devlog/follow.json` again whenever the file changes (an edit in
/// Notepad shows on the next frame); empty when it cannot be read.
pub fn follow_links() -> std::sync::Arc<FollowFile> {
    // reuse: site: the parsed list, kept while the file's modified time matches (`reuse::keeps`, in
    // gui/kept_json.rs); with the switch off the file is read again every time.
    static FOLLOW: crate::gui::kept_json::KeptJson<FollowFile> = crate::gui::kept_json::KeptJson::new("devlog/follow.json");
    FOLLOW.get().unwrap_or_default()
}

/// The front door's card numbers (`data/front_door/config.json`, the website's too): the narrowest
/// a card may be, and the room between cards. reuse: data read once per run.
pub fn card_sizes() -> (f32, f32) {
    static SIZES: std::sync::OnceLock<(f32, f32)> = std::sync::OnceLock::new(); // reuse: data read once per run
    *SIZES.get_or_init(|| {
        let path = humanity_core::storage::data_dir().join("front_door").join("config.json");
        let v: serde_json::Value = std::fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let n = |k: &str, d: f32| v.get(k).and_then(|x| x.as_f64()).map(|x| x as f32).unwrap_or(d);
        (n("card_min_px", 220.0), n("card_gap_px", 12.0))
    })
}

/// Ask the server for a page of cards, older than `before` when given, on a worker thread.
pub fn ask(base: &str, before: Option<i64>, limit: usize) -> Receiver<Answer> {
    let url = match before {
        Some(b) => format!("{}/api/releases?limit={limit}&before={b}", base.trim_end_matches('/')),
        None => format!("{}/api/releases?limit={limit}", base.trim_end_matches('/')),
    };
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let got = (|| -> Answer {
            let body = crate::net::http::get(&url)
                .call()
                .map_err(|e| format!("releases: {e}"))?
                .into_body()
                .read_to_string()
                .map_err(|e| format!("read: {e}"))?;
            let v: serde_json::Value = serde_json::from_str(&body).map_err(|e| format!("parse: {e}"))?;
            Ok(update_card::parse_releases(&v))
        })();
        let _ = tx.send(got);
    });
    rx
}

/// Start the list again (a new visit or another server), read what has arrived, ask for the first
/// page when nothing has been asked yet.
fn pump(ctx: &egui::Context, state: &mut GuiState) {
    let server = state.servers.server_url.clone();
    pump_list(ctx, &mut state.governance.devlog, &server, PAGE);
}

/// [`pump`] for any list of release cards: the Devlog's, and the Roadmap's newest three (`limit` 3).
pub fn pump_list(ctx: &egui::Context, d: &mut DevlogState, server: &str, limit: usize) {
    let now = ctx.input(|i| i.time);
    let server = server.trim_end_matches('/').to_string();
    if new_visit(d.drawn_at, now) || d.server != server {
        *d = DevlogState { server: server.clone(), ..Default::default() };
    }
    d.drawn_at = now;
    if let Some(rx) = &d.asking {
        match rx.try_recv() {
            Ok(Ok((cards, next))) => {
                d.cards.extend(cards);
                d.next = next;
                d.failed = false;
                d.asking = None;
            }
            Ok(Err(e)) => {
                log::info!("Devlog: {e}");
                d.failed = true;
                d.asking = None;
            }
            Err(TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(200)),
            Err(TryRecvError::Disconnected) => {
                d.failed = true;
                d.asking = None;
            }
        }
    }
    if !d.started && !server.is_empty() {
        d.started = true;
        d.asking = Some(ask(&server, None, limit));
    }
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    pump(ctx, state);
    let reduce = state.prefs.settings.reduce_motion; // a finger's flick keeps the page going (widgets/fling.rs)
    ctx.root_ui(|root| {
        egui::CentralPanel::default().frame(widgets::page_frame(theme)).show(root, |ui| {
            widgets::fling::vertical(ui, "devlog_page", reduce, ScrollArea::vertical().auto_shrink([false, false]), |ui| body(ui, theme, state));
        })
    });
}

fn body(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::section_header(ui, theme, t("devlog.title"));
    widgets::cards::prose(ui, theme, t("devlog.intro"), theme.text_secondary());
    ui.add_space(theme.spacing_sm);
    follow_line(ui, theme);
    ui.add_space(theme.spacing_sm);
    widgets::glossary_words(ui, theme, t_marked("devlog.note"), theme.font_size_small, theme.text_muted());
    ui.add_space(theme.spacing_md);

    let (min_w, gap) = card_sizes();
    let d = &state.governance.devlog;
    update_card::grid(ui, theme, "devlog_cards", &d.cards, min_w, gap);

    // What the list is doing when it has nothing to show: loading, empty, or unreachable.
    let status = if !d.cards.is_empty() {
        None
    } else if d.asking.is_some() || (!d.started && !d.failed) {
        Some(t("devlog.loading"))
    } else if d.failed || d.server.is_empty() {
        Some(t("devlog.offline"))
    } else {
        Some(t("devlog.none"))
    };
    if let Some(words) = status {
        ui.add_space(theme.spacing_lg);
        ui.vertical_centered(|ui| ui.label(RichText::new(words).size(theme.font_size_body).color(theme.text_muted())));
    }

    // Load older releases, while there are older ones; greyed while a page is on its way.
    if d.next.is_some() {
        ui.add_space(theme.spacing_md);
        let busy = d.asking.is_some();
        let pressed = ui
            .vertical_centered(|ui| widgets::Button::secondary(t("devlog.more")).hint("devlog.more_hint").disabled(busy).show(ui, theme))
            .inner;
        if pressed && !busy {
            let d = &mut state.governance.devlog;
            d.asking = Some(ask(&d.server, d.next, PAGE));
        }
    }
    ui.add_space(theme.spacing_lg);
}

/// "Follow:" and the places to follow the releases, each opening in the browser.
fn follow_line(ui: &mut egui::Ui, theme: &Theme) {
    let follow = follow_links();
    if follow.links.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("devlog.follow")).size(theme.font_size_small).color(theme.text_muted()));
        for link in &follow.links {
            let words = RichText::new(t_dyn(&link.label)).size(theme.font_size_small).color(theme.accent());
            let resp = widgets::touch::link(ui, words).on_hover_cursor(egui::CursorIcon::PointingHand).hint_dyn(&link.hint);
            if resp.clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(&link.url));
            }
        }
    });
}

#[cfg(test)]
#[path = "devlog_tests.rs"]
mod tests;

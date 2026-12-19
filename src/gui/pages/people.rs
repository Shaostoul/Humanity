//! People (built 2026-12-19; docs/design/navigation.md section 8, "Who"): the people on this
//! server and the people who build HumanityOS, in five parts, in this order:
//!
//! 1. **On this server:** how many are in the member directory, connected now and in the world,
//!    from `GET /api/server-info`.
//! 2. **Who looks after this server:** who runs it (`GET /api/server-operator`, what the Rules page
//!    reads for legal notices), the admins and moderators who chose to be listed
//!    (`GET /api/members?staff=true`), and one press to the Rules page for what each can do, so the
//!    powers table keeps one home.
//! 3. **The member directory:** `GET /api/members`, searchable by name, each person with their
//!    role. Only members who chose "List me in the public member directory" are in it, and anyone
//!    could already read it there, so this page adds no list a reader could not see (the design's
//!    "safe by default"). A name opens that person's card (Add, Follow, Message: the chat's own card,
//!    chat/modals.rs); Look up puts their DID in part 4 and asks.
//! 4. **Look someone up:** your DID and the DID look-up (people/look_up.rs), the old Identity page,
//!    deleted with the website's /identity on the same day, no redirect.
//! 5. **Who builds HumanityOS:** the contributions log (people/credits.rs, moved from Settings >
//!    Credits), the Library's Credits and Thanks, and one press to the licences, which stay in
//!    Settings > Credits.
//!
//! The server is asked again on each visit and when it changes (as a website page asks on each load,
//! and as the Rules page does); nothing is kept beyond the answers while the page is up. Rung 2
//! (people you follow, AI participants labelled as AI) is planned in the design.
//!
//! The website's twin is web/pages/people.html with people-app.js: the same parts, the same words by
//! key (`people.*`, and `identity.*` and `credits.contributors_*` for the parts that moved in), in
//! the same order (scripts/tests/people-web.test.js holds the order), from the same answers.

use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;

use egui::{RichText, ScrollArea, Vec2};
use serde::de::DeserializeOwned;
use serde::Deserialize;

use crate::gui::history::Place;
use crate::gui::pages::server_settings::operator::Served;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Button, Hint};
use crate::gui::{GuiPage, GuiState, How, SettingsCategory};
use crate::net::http::RequestExt;
use humanity_core::i18n::{t, tf};

pub(crate) mod credits;
pub(crate) mod look_up;

#[cfg(test)]
#[path = "people_tests.rs"]
pub(crate) mod tests;

/// The widest the page's words run, in points (the website's `.people-wrap` is 54rem).
const COLUMN: f32 = 860.0;
/// How long one question may take before the page says the server did not answer.
const ASK_WITHIN: Duration = Duration::from_secs(15);
/// Directory rows asked for at a time (the website's `PAGE`).
pub const DIRECTORY_PAGE: usize = 50;
/// The most staff named (the route's own cap is 200; a server's staff fit far fewer).
pub const STAFF_MOST: usize = 50;
/// The Library page of the full credits (CREDITS.md).
pub const CREDITS_DOC: &str = "credits";

/// The three counts `GET /api/server-info` answers (the rest of its answer is not read here).
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Counts {
    /// Members in the directory: only those who chose to be listed (the relay's public count).
    #[serde(default)]
    pub member_count: i64,
    /// Connections to the server now.
    #[serde(default)]
    pub users_online: i64,
    /// Players in the shared world now.
    #[serde(default)]
    pub game_players: i64,
}

/// One person in the member directory, as `GET /api/members` gives them.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Member {
    pub public_key: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub role: String,
    /// "YYYY-MM-DD HH:MM:SS" (the relay's SQLite `datetime('now')`).
    #[serde(default)]
    pub joined_at: String,
}

/// A page of the directory, or the staff.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Members {
    #[serde(default)]
    pub members: Vec<Member>,
    #[serde(default)]
    pub total: i64,
}

/// One question to the server: not asked yet, on its way, or answered (the answer, or the words
/// that say why there is none).
pub enum Asked<T> {
    Idle,
    Asking(Receiver<Result<T, String>>),
    Done(Result<T, String>),
}

impl<T> Default for Asked<T> {
    fn default() -> Self {
        Asked::Idle
    }
}

impl<T> Asked<T> {
    /// Take in an answer that has come, asking for another look in a moment while it has not.
    fn take_in(&mut self, ctx: &egui::Context) {
        if let Asked::Asking(rx) = self {
            match rx.try_recv() {
                Ok(answer) => *self = Asked::Done(answer),
                Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(250)),
                Err(TryRecvError::Disconnected) => *self = Asked::Done(Err(t("people.no_answer").to_string())),
            }
        }
    }

    pub fn is_asking(&self) -> bool {
        matches!(self, Asked::Asking(_))
    }
}

/// Ask `url` on a worker thread and read its answer as a `T`; the words for a failure are the
/// page's own (`people.*`), so the person reads why, never an error's code.
fn ask<T: DeserializeOwned + Send + 'static>(url: String) -> Asked<T> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let answer = (|| -> Result<T, String> {
            let body = match crate::net::http::get(&url).within(ASK_WITHIN).call() {
                Ok(r) => r.into_body().read_to_string().map_err(|_| t("people.no_answer").to_string())?,
                Err(ureq::Error::StatusCode(404)) => return Err(t("people.old_server").to_string()),
                Err(_) => return Err(t("people.no_answer").to_string()),
            };
            serde_json::from_str(&body).map_err(|_| t("people.unreadable").to_string())
        })();
        let _ = tx.send(answer);
    });
    Asked::Asking(rx)
}

/// The page's state between frames (`GuiState.governance.people`).
#[derive(Default)]
pub struct PeopleState {
    /// The server asked (its address as the app keeps it).
    pub server: String,
    /// When the page was last drawn (egui seconds), to ask again on each visit.
    pub drawn_at: f64,
    pub counts: Asked<Counts>,
    pub operator: Asked<Served>,
    pub staff: Asked<Members>,
    pub directory: Asked<Members>,
    /// The directory's search box, as typed.
    pub search: String,
    /// The search the directory's answer is for (Search or Enter asks; typing alone does not).
    pub searched: String,
    /// Look someone up's box (people/look_up.rs).
    pub look_up_did: String,
    /// Look someone up's question and answer (BUG-435).
    pub(crate) look_up: crate::gui::pages::identity_lookup::Lookup,
}

/// The server's address without a trailing slash; empty when there is none.
fn base(state: &GuiState) -> String {
    state.servers.server_url.trim().trim_end_matches('/').to_string()
}

/// The directory's address for `search` (empty: everyone listed).
pub fn directory_url(base: &str, search: &str) -> String {
    let search = search.trim();
    if search.is_empty() {
        format!("{base}/api/members?limit={DIRECTORY_PAGE}")
    } else {
        format!("{base}/api/members?limit={DIRECTORY_PAGE}&search={}", url::form_urlencoded::byte_serialize(search.as_bytes()).collect::<String>())
    }
}

/// Ask everything again on a new visit or another server, and take in what has come.
fn pump(ctx: &egui::Context, state: &mut GuiState) {
    let server = state.servers.server_url.clone();
    let now = ctx.input(|i| i.time);
    let base = base(state);
    let p = &mut state.governance.people;
    if super::devlog::new_visit(p.drawn_at, now) || p.server != server {
        p.server = server;
        if base.is_empty() {
            p.counts = Asked::Idle;
            p.operator = Asked::Idle;
            p.staff = Asked::Idle;
            p.directory = Asked::Idle;
        } else {
            p.counts = ask(format!("{base}/api/server-info"));
            p.operator = ask(format!("{base}/api/server-operator"));
            p.staff = ask(format!("{base}/api/members?staff=true&limit={STAFF_MOST}"));
            p.searched = p.search.trim().to_string();
            p.directory = ask(directory_url(&base, &p.searched));
        }
    }
    p.drawn_at = now;
    p.counts.take_in(ctx);
    p.operator.take_in(ctx);
    p.staff.take_in(ctx);
    p.directory.take_in(ctx);
}

/// What a press on the page asked for, done once the page is drawn.
enum Press {
    Go(GuiPage),
    Settings(SettingsCategory),
    Read(&'static str),
    Card(String, String),
    LookUp(String),
    Search,
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    pump(ctx, state);
    let reduce = state.prefs.settings.reduce_motion; // a finger's flick keeps the page going (widgets/fling.rs)
    let mut press = None;
    ctx.root_ui(|root| {
        egui::CentralPanel::default().frame(widgets::page_frame(theme)).show(root, |ui| {
            widgets::fling::vertical(ui, "people_page", reduce, ScrollArea::vertical().auto_shrink([false, false]), |ui| {
                ui.set_max_width(COLUMN.min(ui.available_width()));
                body(ui, theme, state, &mut press);
            });
        })
    });
    match press {
        Some(Press::Go(page)) => state.go(page, How::From),
        Some(Press::Settings(section)) => state.go_to(Place::settings(section), How::From),
        Some(Press::Read(slug)) => {
            if !super::library::show_doc(state, slug) {
                log::warn!("People: the Library has no {slug:?} document; opening the Library as it is");
            }
            state.go(GuiPage::Library, How::From);
        }
        Some(Press::Card(key, name)) => super::chat::open_profile(state, &key, &name),
        Some(Press::LookUp(key)) => {
            if let Ok(pk) = hex::decode(&key) {
                look_up::ask(state, &humanity_protocol::did::did_for_pubkey(&pk));
            }
        }
        Some(Press::Search) => {
            let base = base(state);
            let p = &mut state.governance.people;
            p.searched = p.search.trim().to_string();
            if !base.is_empty() {
                p.directory = ask(directory_url(&base, &p.searched));
            }
        }
        None => {}
    }
    // A name's card (Add, Follow, Message), the chat's own, over the page.
    super::chat::draw_user_modal(ctx, theme, state);
}

fn body(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, press: &mut Option<Press>) {
    widgets::section_header(ui, theme, t("people.title"));
    ui.label(RichText::new(t("people.intro")).size(theme.font_size_body).color(theme.text_secondary()));
    ui.add_space(theme.spacing_md);

    let connected = !base(state).is_empty();
    counts_part(ui, theme, state, connected);
    ui.add_space(theme.spacing_md);
    staff_part(ui, theme, state, connected, press);
    ui.add_space(theme.spacing_md);
    directory_part(ui, theme, state, connected, press);
    ui.add_space(theme.spacing_md);
    look_up::draw(ui, theme, state);
    ui.add_space(theme.spacing_md);
    builders_part(ui, theme, state, press);
    ui.add_space(theme.spacing_xl);
}

/// One part of the page: a card with its heading, as wide as the column, so the five parts line
/// up instead of each shrinking to its own words (the operator's pushback of 2026-05-08, recorded at
/// `widgets::tinted_section`: mismatched section widths read as a layout bug). On a phone the
/// column is the screen, so it never widens one.
pub(crate) fn part(ui: &mut egui::Ui, theme: &Theme, title: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    widgets::card_with_header(ui, theme, title, |ui| {
        ui.set_min_width(ui.available_width());
        add_contents(ui);
    });
}

/// What a question still on its way, or one that failed, shows in its part; None once answered.
fn waiting_or_failed<T>(ui: &mut egui::Ui, theme: &Theme, asked: &Asked<T>, server: &str) -> bool {
    match asked {
        Asked::Asking(_) => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new(tf("people.asking", &[("server", &server)])).size(theme.font_size_small).color(theme.text_muted()));
            });
            true
        }
        Asked::Done(Err(why)) => {
            widgets::alert(ui, theme, widgets::AlertKind::Warning, why);
            true
        }
        Asked::Idle | Asked::Done(Ok(_)) => false,
    }
}

/// The three counts, as the page shows them: (label key, number, hint key).
pub fn count_tiles(c: &Counts) -> [(&'static str, i64, &'static str); 3] {
    [
        ("people.count_directory", c.member_count, "people.count_directory_hint"),
        ("people.count_connected", c.users_online, "people.count_connected_hint"),
        ("people.count_in_world", c.game_players, "people.count_in_world_hint"),
    ]
}

fn counts_part(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, connected: bool) {
    part(ui, theme, t("people.counts_title"), |ui| {
        if !connected {
            ui.label(RichText::new(t("people.no_server")).color(theme.text_muted()));
            return;
        }
        let p = &state.governance.people;
        if waiting_or_failed(ui, theme, &p.counts, &state.servers.server_url) {
            return;
        }
        let Asked::Done(Ok(counts)) = &p.counts else { return };
        // As many tiles to a row as the room holds, up to all three. A tile is at least 180 points
        // plus its card's padding, and `horizontal_wrapped` cannot wrap one (it learns a tile's
        // width only once it is drawn): on a phone the three stood 562 points wide and widened every
        // part below them, the directory's note running off a 412-point screen (the phone sweep,
        // 2026-12-19).
        let gap = theme.spacing_sm;
        let tile = 180.0 + 2.0 * theme.card_padding + 2.0;
        let per_row = (((ui.available_width() + gap) / (tile + gap)).floor() as usize).clamp(1, 3);
        egui::Grid::new("people_counts").num_columns(per_row).spacing(Vec2::splat(gap)).show(ui, |ui| {
            for (i, (label, n, hint)) in count_tiles(counts).into_iter().enumerate() {
                ui.scope(|ui| super::mission::stat_card(ui, theme, t(label), &n.to_string(), "", 0.0)).response.hint(hint);
                if (i + 1) % per_row == 0 {
                    ui.end_row();
                }
            }
        });
    });
}

fn staff_part(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, connected: bool, press: &mut Option<Press>) {
    part(ui, theme, t("people.staff_title"), |ui| {
        if !connected {
            ui.label(RichText::new(t("people.no_server")).color(theme.text_muted()));
            return;
        }
        let p = &state.governance.people;
        // Who runs it: the person or group the owner named, else that the owner has not said.
        ui.label(RichText::new(t("people.runs_it")).size(theme.font_size_small).color(theme.text_muted()));
        if !waiting_or_failed(ui, theme, &p.operator, &state.servers.server_url) {
            let named = match &p.operator {
                Asked::Done(Ok(s)) if !s.operator.responsible.trim().is_empty() => Some(s.operator.responsible.trim().to_string()),
                _ => None,
            };
            match named {
                Some(who) => {
                    ui.label(RichText::new(who).strong().color(theme.text_primary()));
                }
                None => {
                    ui.label(RichText::new(t("server_operator.not_said")).color(theme.text_muted()));
                }
            }
        }
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("people.staff_listed")).size(theme.font_size_small).color(theme.text_muted()));
        if !waiting_or_failed(ui, theme, &p.staff, &state.servers.server_url) {
            if let Asked::Done(Ok(staff)) = &p.staff {
                if staff.members.is_empty() {
                    ui.label(RichText::new(t("people.staff_none")).color(theme.text_muted()));
                }
                for m in &staff.members {
                    person_row(ui, theme, m, false, press);
                }
            }
        }
        ui.add_space(theme.spacing_sm);
        if Button::secondary(t("people.staff_rules")).hint("people.staff_rules_hint").show(ui, theme) {
            *press = Some(Press::Go(GuiPage::Rules));
        }
    });
}

/// The date a member joined, from the relay's "YYYY-MM-DD HH:MM:SS": its day part.
pub fn joined_day(joined_at: &str) -> &str {
    joined_at.split(' ').next().unwrap_or("")
}

/// One person: the name (a press opens their card), their role, when they joined, and (in the
/// directory) Look up.
fn person_row(ui: &mut egui::Ui, theme: &Theme, m: &Member, with_look_up: bool, press: &mut Option<Press>) {
    let name = m.name.clone().filter(|n| !n.trim().is_empty()).unwrap_or_else(|| t("people.no_name").to_string());
    ui.horizontal_wrapped(|ui| {
        let resp = widgets::touch::link(ui, RichText::new(&name).strong().color(theme.accent()))
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .hint("people.name_hint");
        if resp.clicked() {
            *press = Some(Press::Card(m.public_key.clone(), name.clone()));
        }
        ui.label(RichText::new(super::server_settings::role_label(&m.role)).size(theme.font_size_small).color(theme.text_secondary()));
        let day = joined_day(&m.joined_at);
        if !day.is_empty() {
            ui.label(RichText::new(tf("people.joined", &[("date", &day)])).size(theme.font_size_small).color(theme.text_muted()));
        }
        if with_look_up && Button::secondary(t("people.look_up_row")).size(widgets::ButtonSize::Small).hint("people.look_up_row_hint").show(ui, theme) {
            *press = Some(Press::LookUp(m.public_key.clone()));
        }
    });
}

fn directory_part(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, connected: bool, press: &mut Option<Press>) {
    part(ui, theme, t("people.directory_title"), |ui| {
        ui.label(RichText::new(t("people.directory_note")).size(theme.font_size_small).color(theme.text_secondary()));
        if Button::secondary(t("people.directory_listing")).size(widgets::ButtonSize::Small).hint("people.directory_listing_hint").show(ui, theme) {
            *press = Some(Press::Settings(SettingsCategory::Privacy));
        }
        ui.add_space(theme.spacing_sm);
        if !connected {
            ui.label(RichText::new(t("people.no_server")).color(theme.text_muted()));
            return;
        }
        ui.horizontal(|ui| {
            let field = ui
                .add_sized(
                    [(ui.available_width() - 110.0).max(120.0), theme.input_height],
                    egui::TextEdit::singleline(&mut state.governance.people.search).hint_text(t("people.search_placeholder")),
                )
                .hint("people.search_hint");
            let entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if Button::primary(t("people.search")).hint("people.search_button_hint").show(ui, theme) || entered {
                *press = Some(Press::Search);
            }
        });
        ui.add_space(theme.spacing_sm);
        let p = &state.governance.people;
        if waiting_or_failed(ui, theme, &p.directory, &state.servers.server_url) {
            return;
        }
        let Asked::Done(Ok(found)) = &p.directory else { return };
        if found.members.is_empty() {
            let words = if p.searched.is_empty() { t("people.directory_empty").to_string() } else { tf("people.directory_none_match", &[("search", &p.searched)]) };
            ui.label(RichText::new(words).color(theme.text_muted()));
            return;
        }
        for m in &found.members {
            person_row(ui, theme, m, true, press);
        }
        if found.total > found.members.len() as i64 {
            ui.add_space(theme.spacing_xs);
            ui.label(
                RichText::new(tf("people.directory_more", &[("shown", &found.members.len()), ("total", &found.total)]))
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
        }
    });
}

fn builders_part(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, press: &mut Option<Press>) {
    part(ui, theme, t("people.builders_title"), |ui| {
        credits::draw_contributors(ui, theme, &state.prefs.credits.contributions);
        ui.add_space(theme.spacing_sm);
        ui.horizontal_wrapped(|ui| {
            if Button::secondary(t("people.credits_open")).hint("people.credits_open_hint").show(ui, theme) {
                *press = Some(Press::Read(CREDITS_DOC));
            }
            if Button::secondary(t("people.licences_open")).hint("people.licences_open_hint").show(ui, theme) {
                *press = Some(Press::Settings(SettingsCategory::Credits));
            }
        });
    });
}

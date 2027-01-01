//! Bug Reporter page - file a bug against the connected relay and read what
//! everyone else has already filed.
//!
//! v0.851: this page LOOKED finished but persisted nothing. "Submit Report"
//! pushed a `BugReport` into an in-session `Vec` that died with the process, and
//! the list underneath was seeded with two invented example bugs, so a user's
//! report went nowhere and no maintainer ever saw it. The relay has had the full
//! path all along and nothing was calling it:
//!
//!   POST /api/bugs  -> `relay::api::create_bug`  -> `Storage::create_bug`  -> table `bug_reports`
//!   GET  /api/bugs  -> `relay::api::get_bugs`    -> `Storage::get_bugs`    -> table `bug_reports`
//!
//! Both are wired now: submit POSTs and only clears the form once the server
//! hands back an id, and the list is whatever the server actually holds (which
//! is why it survives a restart). Fetch/submit run on worker threads with the
//! mpsc + `try_recv` pattern the Files page uses, so the UI never blocks.

use crate::net::http::RequestExt;
use egui::{Color32, Frame, RichText};
use crate::gui::widgets::TouchField;
use crate::gui::GuiState;
use crate::gui::theme::Theme;
use crate::gui::widgets;
use humanity_core::i18n::{t, t_marked, tf, tn};
use crate::gui::widgets::{with_hint, Hint};

// Severity and category lists are loaded from `data/bugs/taxonomy.json` into
// `GuiState.bug_severities` / `GuiState.bug_categories` at startup.

/// A bug report exactly as the relay stores it (the shape GET /api/bugs
/// returns). Never a local echo of what we just typed: after a successful
/// submit we re-fetch, so what is on screen is what is on the server.
#[derive(Debug, Clone)]
pub struct BugReport {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub severity: String,
    pub category: String,
    pub version: String,
    pub status: String,
    pub votes: i64,
    /// Who sent it and from where: empty in the list everyone gets, filled only in the admins' and
    /// moderators' signed read (POST /api/bugs/details, BUG-280).
    pub reporter_name: String,
    pub browser_info: String,
}

type ListResult = Result<Vec<BugReport>, String>;
type SubmitResult = Result<i64, String>;

/// Local state for the bug reporter page.
pub struct BugReporterState {
    pub title: String,
    pub description: String,
    pub severity_idx: usize,
    pub category_idx: usize,
    /// The server's reports (empty until the first fetch lands).
    pub reports: Vec<BugReport>,
    pub status_message: String,
    /// Pull the list once on first view.
    pub loaded: bool,
    /// In-flight GET /api/bugs.
    pub list_rx: Option<std::sync::mpsc::Receiver<ListResult>>,
    /// In-flight POST /api/bugs; on success we re-fetch the list.
    pub submit_rx: Option<std::sync::mpsc::Receiver<SubmitResult>>,
    /// The person pressed "Show who sent each report": the list is the signed staff read until a
    /// refusal turns it off (BUG-280).
    pub show_details: bool,
}

impl Default for BugReporterState {
    fn default() -> Self {
        Self {
            title: String::new(),
            description: String::new(),
            severity_idx: 0,
            category_idx: 0,
            reports: Vec::new(),
            status_message: String::new(),
            loaded: false,
            list_rx: None,
            submit_rx: None,
            show_details: false,
        }
    }
}

/// Whether a bug report is being written and not yet sent (its title or description holds words),
/// which nothing saves: the phone's updater does not install by itself while it does, since Android
/// ends the app to replace it (src/updater.rs `left_app`, src/gui/drafts.rs `unsent_words`, 2026-11-28).
pub fn unsent_report() -> bool {
    with_state(|s| !s.title.trim().is_empty() || !s.description.trim().is_empty())
}

/// A test's way to write into the report form (the phone updater's test of words left behind).
#[cfg(test)]
pub(crate) fn set_draft_for_test(title: &str, description: &str) {
    with_state(|s| {
        s.title = title.to_string();
        s.description = description.to_string();
    });
}

/// A test's way to give this thread's page its list as if the server had answered (`None`: back to
/// a page that has asked nothing), so a test that draws it asks no server (BUG-526: lib tests
/// reach this machine only) and measures the same rows on every computer.
#[cfg(test)]
pub(crate) fn answered_for_test(reports: Option<Vec<BugReport>>) {
    with_state(|s| {
        s.loaded = reports.is_some();
        s.reports = reports.unwrap_or_default();
        s.list_rx = None;
        s.status_message.clear();
    });
}

/// A report as the list everyone gets carries it (no sender), for the tests that draw the page.
#[cfg(test)]
pub(crate) fn sample_report(id: i64, title: &str, description: &str, severity: &str, status: &str, votes: i64) -> BugReport {
    BugReport {
        id,
        title: title.into(),
        description: description.into(),
        severity: severity.into(),
        category: "ui".into(),
        version: "0.1601.0".into(),
        status: status.into(),
        votes,
        reporter_name: String::new(),
        browser_info: String::new(),
    }
}

/// The page's lists (severities, categories), loaded once into a state that has none: the game's start
/// loads them (engine_boot.rs); a base service's Bugs window loads them here (base service piece 1e).
pub(crate) fn load_lists(state: &mut GuiState) {
    if state.prefs.bug_severities.is_empty() || state.prefs.bug_categories.is_empty() {
        let (severities, categories) = crate::gui::load_bug_taxonomy(&humanity_core::storage::data_dir());
        state.prefs.bug_severities = severities;
        state.prefs.bug_categories = categories;
    }
}

/// Ready the page to report a crash (the base service's Report this crash, piece 1e, after the game
/// stopped unexpectedly twice in a row): the title says what happened and the category is Crash,
/// unless the person already began a report; the Send my log panel opens with its parts chosen as it
/// chooses them (the crashed run's game.log, the run before, the crash record). Nothing is sent until
/// the person sends it.
pub(crate) fn ready_for_crash(state: &GuiState) {
    let crash = state.prefs.bug_categories.iter().position(|c| c.eq_ignore_ascii_case("crash"));
    with_state(|bs| {
        if bs.title.trim().is_empty() && bs.description.trim().is_empty() {
            bs.title = t("base.tray_crashed").to_string();
            if let Some(i) = crash {
                bs.category_idx = i;
            }
        }
    });
    crate::gui::pages::send_log::open_panel();
}

fn with_state<R>(f: impl FnOnce(&mut BugReporterState) -> R) -> R {
    use std::cell::RefCell;
    thread_local! {
        static STATE: RefCell<BugReporterState> = RefCell::new(BugReporterState::default());
    }
    STATE.with(|s| f(&mut s.borrow_mut()))
}

/// Blocking read of the list. Runs on a worker thread at the call site. With `staff` (the
/// person's key and a signature over `bug_details\n<time>`) it is the admins' and moderators'
/// read, POST /api/bugs/details, which also says who sent each report and from where; otherwise
/// GET /api/bugs, which never does (BUG-280). A POST because a key and a signature in an address
/// would pass nginx's 8 KB limit on a request line.
fn fetch_bugs_blocking(server_url: &str, staff: Option<serde_json::Value>) -> ListResult {
    let base = server_url.trim_end_matches('/');
    let resp = match staff {
        Some(mut auth) => {
            auth["limit"] = serde_json::json!(50);
            crate::net::http::post(&format!("{base}/api/bugs/details"))
                .header("Content-Type", "application/json")
                .send(&auth.to_string())
        }
        None => crate::net::http::get(&format!("{base}/api/bugs?limit=50")).call(),
    };
    let body = match resp {
        Ok(r) => r.into_body().read_to_string().map_err(|e| format!("read: {e}"))?,
        Err(ureq::Error::StatusCode(403)) => return Err(t("bugs.details_staff_only").to_string()),
        Err(e) => return Err(tf("bugs.load_failed", &[("error", &e)])),
    };
    let val: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("parse: {e}"))?;
    let arr = val
        .get("bugs")
        .and_then(|b| b.as_array())
        .cloned()
        .unwrap_or_default();
    let rows = arr
        .into_iter()
        .map(|b| BugReport {
            id: b.get("id").and_then(|v| v.as_i64()).unwrap_or(0),
            title: b.get("title").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            description: b.get("description").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            severity: b.get("severity").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            category: b.get("category").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            version: b.get("version").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            status: b.get("status").and_then(|v| v.as_str()).unwrap_or("open").to_string(),
            votes: b.get("votes").and_then(|v| v.as_i64()).unwrap_or(0),
            reporter_name: b.get("reporter_name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            browser_info: b.get("browser_info").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        })
        .collect();
    Ok(rows)
}

/// The severity string the relay accepts. Its whitelist is lowercase
/// (critical/high/medium/low/cosmetic) and `data/bugs/taxonomy.json` is
/// title-case, so every native label maps cleanly once lowercased.
fn relay_severity(label: &str) -> String {
    label.trim().to_lowercase()
}

/// The category string the relay accepts: the taxonomy's label in lower case. Since 2026-10-24
/// the relay checks against the same `data/bugs/taxonomy.json` (`relay::bug_taxonomy`), so every
/// category this page offers is kept; before, the relay had its own list and stored most of them
/// as "other".
fn relay_category(label: &str) -> String {
    label.trim().to_lowercase()
}

/// Blocking POST /api/bugs. Returns the new report's server-assigned id.
///
/// The route is unauthenticated by design on the relay side (no signature is
/// verified; `reporter_key` is whatever the client claims), so unlike the Files
/// page this sends no `pq_sign_request` signature: adding one would be theatre,
/// since `create_bug` never checks it. We do send our real public key and name
/// so a maintainer can follow up.
#[allow(clippy::too_many_arguments)]
pub(crate) fn submit_bug_blocking(
    server_url: &str,
    title: &str,
    description: &str,
    severity: &str,
    category: &str,
    reporter_key: &str,
    reporter_name: &str,
) -> SubmitResult {
    let base = server_url.trim_end_matches('/');
    let body = serde_json::json!({
        "title": title,
        "description": description,
        "severity": relay_severity(severity),
        "category": relay_category(category),
        "reporter_key": reporter_key,
        "reporter_name": reporter_name,
        // Provenance: which build and which client the report came from. The
        // relay's `browser_info` / `page_url` columns are free-form strings.
        "browser_info": format!(
            "HumanityOS native v{} ({})",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS
        ),
        "page_url": "native/bugs",
        "version": env!("CARGO_PKG_VERSION"),
    });
    let resp = crate::net::http::refusal(
        crate::net::http::post(&format!("{base}/api/bugs"))
            .keep_refusals()
            .header("Content-Type", "application/json")
            .send(&body.to_string()),
    );
    match resp {
        Ok(r) => {
            let text = crate::net::http::text(r).unwrap_or_default();
            let val: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
            Ok(val.get("id").and_then(|v| v.as_i64()).unwrap_or(0))
        }
        Err(crate::net::http::Failed::Refused(code, r)) => {
            let msg = crate::net::http::text(r).unwrap_or_default();
            Err(tf("bugs.submit_failed_code", &[("code", &code), ("message", &msg)]))
        }
        Err(e) => Err(tf("bugs.submit_failed", &[("error", &e)])),
    }
}

/// The signed staff read's credentials: this person's key and a request signature for `server`
/// over `bug_details` (the relay's `BUG_DETAILS_PURPOSE`). None without a seed here.
fn staff_auth(server: &str, keys: Option<&crate::net::keys::IdentityKeys>, key: &str) -> Option<serde_json::Value> {
    let keys = keys?;
    let ts = crate::net::identity::next_request_timestamp();
    Some(serde_json::json!({
        "key": key,
        "timestamp": ts,
        "sig": keys.sign_request(server, "bug_details", ts),
    }))
}

/// Kick off a list fetch on a worker thread: the staff read when `staff` is Some.
fn spawn_list_fetch(bs: &mut BugReporterState, server_url: &str, staff: Option<serde_json::Value>) {
    let (tx, rx) = std::sync::mpsc::channel();
    let server = server_url.to_string();
    std::thread::spawn(move || {
        let _ = tx.send(fetch_bugs_blocking(&server, staff));
    });
    bs.list_rx = Some(rx);
    bs.loaded = true;
}

/// The relay's statuses are snake_case (open, in_progress, fixed, wont_fix,
/// duplicate); show them the way a human writes them.
fn status_label(status: &str) -> String {
    match status {
        "open" => t("bugs.status_open").to_string(),
        "in_progress" => t("bugs.status_in_progress").to_string(),
        "fixed" => t("bugs.status_fixed").to_string(),
        "wont_fix" => t("bugs.status_wont_fix").to_string(),
        "duplicate" => t("bugs.status_duplicate").to_string(),
        other if other.is_empty() => t("bugs.status_open").to_string(),
        other => other.to_string(),
    }
}

fn status_color(status: &str, theme: &Theme) -> Color32 {
    match status {
        "open" => theme.warning(),
        "in_progress" => Theme::c32(&theme.info),
        "fixed" => theme.success(),
        "wont_fix" | "duplicate" => theme.text_muted(),
        _ => theme.text_secondary(),
    }
}

fn severity_label(severity: &str) -> String {
    let mut chars = severity.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn severity_color(severity: &str, theme: &Theme) -> Color32 {
    match severity {
        "critical" => theme.danger(),
        "high" => Theme::c32(&theme.badge_live),
        "medium" => theme.warning(),
        "low" | "cosmetic" => theme.text_secondary(),
        _ => theme.text_muted(),
    }
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let server = state.servers.server_url.clone();
    let my_key = state.profile.profile_public_key.clone();
    // The seed signs the admins' and moderators' read of who sent each report (BUG-280).
    let keys = state.identity.identity_keys.clone();
    let my_name = if !state.profile.profile_name.trim().is_empty() {
        state.profile.profile_name.clone()
    } else {
        state.profile.user_name.clone()
    };

    // Drain any finished network work before drawing, so the frame shows the
    // freshest truth we have.
    with_state(|bs| {
        if let Some(rx) = &bs.list_rx {
            match rx.try_recv() {
                Ok(Ok(rows)) => {
                    bs.reports = rows;
                    bs.list_rx = None;
                }
                Ok(Err(e)) => {
                    bs.status_message = e;
                    bs.list_rx = None;
                    // A refused staff read (not an admin or a moderator here): back to the list
                    // everyone gets.
                    if bs.show_details {
                        bs.show_details = false;
                        spawn_list_fetch(bs, &server, None);
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(300));
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    bs.list_rx = None;
                }
            }
        }
        if let Some(rx) = &bs.submit_rx {
            match rx.try_recv() {
                Ok(Ok(id)) => {
                    bs.submit_rx = None;
                    // Only NOW is the form safe to clear: the server has the
                    // report. A failed submit keeps everything the user typed.
                    bs.title.clear();
                    bs.description.clear();
                    bs.severity_idx = 0;
                    bs.category_idx = 0;
                    bs.status_message = tf("bugs.saved", &[("id", &id)]);
                    let staff = if bs.show_details { staff_auth(&server, keys.as_ref(), &my_key) } else { None };
                    spawn_list_fetch(bs, &server, staff);
                }
                Ok(Err(e)) => {
                    bs.status_message = e;
                    bs.submit_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(300));
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    bs.submit_rx = None;
                }
            }
        }
        if !bs.loaded && bs.list_rx.is_none() {
            spawn_list_fetch(bs, &server, None);
        }
    });

    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding))
        .show(root, |ui| {
            // The whole page scrolls, its header too, the way the website's Bugs page does
            // (2026-11-27). Turned sideways on a phone with the keyboard up, the visible area is about
            // 198 points high; the top menu's rows took 89 of them and a header held above the scroll
            // area about 70 more, leaving the form 26 points, less than one text box, so a tapped box
            // could never be scrolled above the keyboard (gui/phone_path_tests.rs, red on
            // 2026-11-27: "page_bugs sideways: KEYBOARD: the text box ... at [[13.0 198.0] - [854.0
            // 242.0]] is not above the keyboard (visible [[0.0 24.0] - [867.0 222.0]])", the same
            // for the description box).
            widgets::single_column::scroll(ui, theme, "bugs_page", state.prefs.settings.reduce_motion, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(t("bugs.report_a_bug"))
                            .size(theme.font_size_title)
                            .color(theme.text_primary()),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if with_hint(ui, "bugs.refresh_hint", |ui| widgets::secondary_button(ui, theme, t("common.refresh"))) {
                            with_state(|bs| {
                                let staff = if bs.show_details { staff_auth(&server, keys.as_ref(), &my_key) } else { None };
                                spawn_list_fetch(bs, &server, staff);
                            });
                        }
                        // Who sent each report, for the admins and moderators (BUG-280).
                        if with_hint(ui, "bugs.show_details_hint", |ui| widgets::secondary_button(ui, theme, t("bugs.show_details"))) {
                            with_state(|bs| match staff_auth(&server, keys.as_ref(), &my_key) {
                                Some(auth) => {
                                    bs.show_details = true;
                                    spawn_list_fetch(bs, &server, Some(auth));
                                }
                                None => bs.status_message = t("bugs.details_no_identity").to_string(),
                            });
                        }
                    });
                });
                ui.label(
                    RichText::new(tf("bugs.version", &[("version", &env!("CARGO_PKG_VERSION"))]))
                        .size(theme.font_size_small)
                        .color(theme.text_muted()),
                );
                ui.add_space(theme.spacing_sm);

                with_state(|bs| {
                    let submitting = bs.submit_rx.is_some();

                    // Form
                    widgets::card(ui, theme, |ui| {
                        // Title
                        ui.label(RichText::new(t("bugs.title_label")).color(theme.text_secondary()));
                        // Emoji as the pack's pictures (docs/design/emoji.md rung 5).
                        let title_box = widgets::emoji::text_box::show(
                            egui::TextEdit::singleline(&mut bs.title).touch(ui)
                                .desired_width(f32::INFINITY)
                                .hint_text(t("bugs.title_placeholder"))
                                .layouter(&mut widgets::emoji::text_box::one_line),
                            ui,
                        ).response.response.hint("bugs.title_hint");
                        // Above the phone's keyboard once tapped (gui/visible_area.rs).
                        crate::gui::visible_area::keep_in_view(ui, &title_box);
                        ui.add_space(theme.spacing_xs);

                        // Description
                        ui.label(RichText::new(t("bugs.description")).color(theme.text_secondary()));
                        let description_box = widgets::emoji::text_box::show(
                            egui::TextEdit::multiline(&mut bs.description).touch(ui)
                                .desired_width(f32::INFINITY)
                                .desired_rows(4)
                                .hint_text(t("bugs.description_placeholder"))
                                .layouter(&mut widgets::emoji::text_box::lines),
                            ui,
                        ).response.response.hint("bugs.description_hint");
                        crate::gui::visible_area::keep_in_view(ui, &description_box);
                        ui.add_space(theme.spacing_xs);

                        // Severity + Category dropdowns (lists from data/bugs/taxonomy.json)
                        let severities = &state.prefs.bug_severities;
                        let categories = &state.prefs.bug_categories;
                        let sev_label = severities.get(bs.severity_idx).map(String::as_str).unwrap_or("");
                        let cat_label = categories.get(bs.category_idx).map(String::as_str).unwrap_or("");
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(t("bugs.severity_label")).color(theme.text_secondary()));
                            egui::ComboBox::from_id_salt("severity")
                                .selected_text(sev_label)
                                .show_ui(ui, |ui| {
                                    for (i, sev) in severities.iter().enumerate() {
                                        ui.selectable_value(&mut bs.severity_idx, i, sev.as_str()).hint("bugs.severity_option_hint");
                                    }
                                })
                                .response
                                .hint("bugs.severity_hint");

                            ui.add_space(theme.spacing_md);

                            ui.label(RichText::new(t("bugs.category_label")).color(theme.text_secondary()));
                            egui::ComboBox::from_id_salt("category")
                                .selected_text(cat_label)
                                .show_ui(ui, |ui| {
                                    for (i, cat) in categories.iter().enumerate() {
                                        ui.selectable_value(&mut bs.category_idx, i, cat.as_str()).hint("bugs.category_option_hint");
                                    }
                                })
                                .response
                                .hint("bugs.category_hint");
                        });
                        ui.add_space(theme.spacing_sm);

                        // What goes with the report, and who sees it (BUG-280).
                        ui.label(RichText::new(t("bugs.who_sees")).size(theme.font_size_small).color(theme.text_muted()));
                        ui.add_space(theme.spacing_xs);
                        // A report carries no picture yet: how a tester shows a screenshot, from a
                        // phone too (docs/design/phone-tester-path.md, "Reporting a bug"). Its
                        // "screenshot" is a marked glossary word: the card says how to take one.
                        widgets::glossary_words(ui, theme, t_marked("bugs.screenshot_note"), theme.font_size_small, theme.text_muted());
                        ui.add_space(theme.spacing_xs);

                        // Submit: goes to the server, not to a local list.
                        ui.horizontal(|ui| {
                            let submit_label = if submitting { t("bugs.sending") } else { t("bugs.submit") };
                            let clicked = widgets::Button::primary(submit_label).hint("bugs.submit_hint").show(ui, theme);
                            if clicked && !submitting {
                                let title = bs.title.trim().to_string();
                                let description = bs.description.trim().to_string();
                                // The relay requires BOTH (create_bug returns 400
                                // otherwise), so say so here rather than let a
                                // report bounce off the server.
                                if title.is_empty() {
                                    bs.status_message = t("bugs.title_required").into();
                                } else if description.is_empty() {
                                    bs.status_message = t("bugs.description_required").into();
                                } else if crate::engine::warnings::holds_own_phrase(state, &[&title, &description, &my_name]) {
                                    bs.status_message = crate::net::warnings::guard_line().into(); // step F's guard
                                } else {
                                    let severity = severities
                                        .get(bs.severity_idx)
                                        .cloned()
                                        .unwrap_or_default();
                                    let category = categories
                                        .get(bs.category_idx)
                                        .cloned()
                                        .unwrap_or_default();
                                    let (tx, rx) = std::sync::mpsc::channel();
                                    let server = server.clone();
                                    let key = my_key.clone();
                                    let name = my_name.clone();
                                    std::thread::spawn(move || {
                                        let _ = tx.send(submit_bug_blocking(
                                            &server,
                                            &title,
                                            &description,
                                            &severity,
                                            &category,
                                            &key,
                                            &name,
                                        ));
                                    });
                                    bs.submit_rx = Some(rx);
                                    bs.status_message = t("bugs.sending_to_server").into();
                                }
                            }
                            if !bs.status_message.is_empty() {
                                ui.label(
                                    RichText::new(&bs.status_message)
                                        .color(theme.text_muted())
                                        .size(theme.font_size_small),
                                );
                            }
                        });
                    });
                });

                // "Send my log" (2026-12-03, pages/send_log.rs): the way to get the app's log to
                // someone helping, where a person in trouble looks. Between the form and the list,
                // outside the form's hold on this page's state (it needs the app's to send).
                // Web: no mirror, the website has no game.log (send_log.rs says so in full).
                ui.add_space(theme.spacing_md);
                widgets::card(ui, theme, |ui| crate::gui::pages::send_log::draw_block(ui, theme, state));

                with_state(|bs| {
                    ui.add_space(theme.spacing_md);

                    // Reports the SERVER holds (survives a restart, visible to
                    // every other member and to maintainers).
                    ui.label(
                        RichText::new(t("bugs.on_this_server"))
                            .size(theme.font_size_body)
                            .color(theme.text_secondary()),
                    );
                    if bs.reports.is_empty() {
                        let empty = if bs.list_rx.is_some() {
                            t("bugs.loading")
                        } else {
                            t("bugs.none_yet")
                        };
                        ui.label(RichText::new(empty).color(theme.text_muted()));
                    }
                    for report in &bs.reports {
                        widgets::card(ui, theme, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(&report.title)
                                        .color(theme.text_primary())
                                        .strong(),
                                );
                                widgets::badge(
                                    ui,
                                    theme,
                                    &severity_label(&report.severity),
                                    severity_color(&report.severity, theme),
                                );
                                widgets::badge(
                                    ui,
                                    theme,
                                    &status_label(&report.status),
                                    status_color(&report.status, theme),
                                );
                            });
                            let mut meta = format!("{} | v{}", report.category, report.version);
                            if !report.reporter_name.is_empty() {
                                meta.push_str(&format!(" | {}", report.reporter_name));
                            }
                            if report.votes > 0 {
                                meta.push_str(&format!(" | {}", tn("bugs.votes", report.votes, &[])));
                            }
                            ui.label(
                                RichText::new(meta)
                                    .size(theme.font_size_small)
                                    .color(theme.text_muted()),
                            );
                            if !report.description.is_empty() {
                                ui.label(
                                    RichText::new(&report.description)
                                        .size(theme.font_size_small)
                                        .color(theme.text_secondary()),
                                );
                            }
                            if !report.browser_info.is_empty() {
                                let name = if report.reporter_name.is_empty() { "?" } else { report.reporter_name.as_str() };
                                ui.label(
                                    RichText::new(tf("bugs.sent_by_native", &[("name", &name), ("browser", &report.browser_info)]))
                                        .size(theme.font_size_small)
                                        .color(theme.text_muted()),
                                );
                            }
                        });
                        ui.add_space(theme.row_gap);
                    }
                });
            });
        }));
}

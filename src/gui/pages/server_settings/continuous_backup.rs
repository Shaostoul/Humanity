//! Continuous backup in Server Settings > Backups (2026-10-22). The relay side is
//! `src/relay/backup_stream/`; this panel and the website's Server settings page's Backups panel
//! (`web/pages/backups-admin.js`) both talk to its one endpoint, `POST /api/admin/backups`, so
//! the two apps show and do the same things:
//!
//! - where the copies go, how far behind they are, what the destination can restore (from when
//!   to when), its size, the history kept, the backup key's fingerprint;
//! - Restore drill: the server restores from the destination into a scratch file and compares
//!   it with the live database (which it only reads), and says whether it passed;
//! - the destination editor (a folder, an S3-compatible bucket, or another HumanityOS server),
//!   tested before it is saved; a secret left blank keeps the saved one, and none is ever sent
//!   back to this app;
//! - which other servers may keep their backups on this one, and how much space each gets.
//!
//! Every request is signed by the admin's own identity over the action and a hash of its
//! settings, on a worker thread, so the page never waits on the network.

use crate::net::http::RequestExt;
use std::cell::RefCell;
use std::sync::mpsc;

use egui::RichText;

use super::numbers::{self, Number};
use crate::gui::areas::servers::StatusLine;
use crate::gui::theme::Theme;
use crate::gui::widgets::Hint as _;
use crate::gui::{widgets, GuiState};
use crate::relay::backup_stream::utc_text;
use humanity_core::i18n::{t, t_marked, tf, tn};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Kind {
    #[default]
    Off,
    Folder,
    S3,
    Server,
}

type Reply = Result<(bool, String, serde_json::Value), String>;

/// The panel's own state, kept with the page rather than in `GuiState`.
struct Panel {
    status: Option<serde_json::Value>,
    rx: Option<mpsc::Receiver<Reply>>,
    busy: String,
    last_fetch: Option<std::time::Instant>,
    editor_loaded: bool,
    kind: Kind,
    folder: String,
    endpoint: String,
    region: String,
    bucket: String,
    prefix: String,
    key_id: String,
    secret: String,
    path_style: bool,
    server_url: String,
    retention_hours: i64,
    snapshot_hours: i64,
    alert_minutes: i64,
    host_label: String,
    host_key: String,
    host_gb: String,
    confirm_remove: Option<String>,
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            status: None,
            rx: None,
            busy: String::new(),
            last_fetch: None,
            editor_loaded: false,
            kind: Kind::Off,
            folder: String::new(),
            endpoint: String::new(),
            region: "us-east-1".into(),
            bucket: String::new(),
            prefix: "humanityos".into(),
            key_id: String::new(),
            secret: String::new(),
            path_style: true,
            server_url: String::new(),
            retention_hours: 72,
            snapshot_hours: 24,
            alert_minutes: 5,
            host_label: String::new(),
            host_key: String::new(),
            host_gb: "20".into(),
            confirm_remove: None,
        }
    }
}

thread_local! {
    static PANEL: RefCell<Panel> = RefCell::new(Panel::default());
}

/// Send one action on a worker thread.
fn send(p: &mut Panel, state: &GuiState, action: &str, params: String, busy: &str) {
    let base = state.servers.server_url.trim_end_matches('/').to_string();
    let key = state.profile.profile_public_key.clone();
    let keys = state.identity.identity_keys.clone();
    let action = action.to_string();
    let (tx, rx) = mpsc::channel();
    p.rx = Some(rx);
    p.busy = busy.to_string();
    std::thread::spawn(move || {
        let run = || -> Reply {
            let keys = keys.ok_or(t("server_settings.continuous_backup.no_identity"))?;
            if key.is_empty() {
                return Err(t("server_settings.continuous_backup.no_identity").into());
            }
            let ts = crate::net::identity::next_request_timestamp();
            // The relay's own function for the words, so the two can never differ.
            let sig = keys.sign_request(&base, &crate::relay::backup_stream::api::purpose(&action, &params), ts);
            let body = serde_json::json!({ "key": key, "timestamp": ts, "sig": sig, "action": action, "params": params }).to_string();
            let text = match crate::net::http::refusal(crate::net::http::post(&format!("{base}/api/admin/backups")).keep_refusals().header("Content-Type", "application/json").send(&body)) {
                Ok(r) => crate::net::http::text(r).map_err(|e| tf("server_settings.continuous_backup.answer_unreadable", &[("error", &e)]))?,
                Err(crate::net::http::Failed::Refused(code, r)) => {
                    let body_text = crate::net::http::text(r).unwrap_or_default();
                    if serde_json::from_str::<serde_json::Value>(&body_text).is_err() {
                        return Err(match code {
                            404 => t("server_settings.continuous_backup.no_update").into(),
                            _ => tf("server_settings.continuous_backup.answered_http", &[("code", &code)]),
                        });
                    }
                    body_text
                }
                Err(e) => return Err(tf("server_settings.continuous_backup.unreachable", &[("error", &e)])),
            };
            let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| tf("server_settings.continuous_backup.answer_unreadable", &[("error", &e)]))?;
            Ok((v["ok"].as_bool().unwrap_or(false), v["message"].as_str().unwrap_or("").to_string(), v["status"].clone()))
        };
        let _ = tx.send(run());
    });
}

fn load_editor(p: &mut Panel, s: &serde_json::Value) {
    let c = &s["config"];
    let d = &c["destination"];
    p.kind = match (c["enabled"].as_bool().unwrap_or(false), d["kind"].as_str()) {
        (_, Some("folder")) => Kind::Folder,
        (_, Some("s3")) => Kind::S3,
        (_, Some("server")) => Kind::Server,
        _ => Kind::Off,
    };
    if !c["enabled"].as_bool().unwrap_or(false) {
        p.kind = Kind::Off;
    }
    let st = |v: &serde_json::Value| v.as_str().unwrap_or("").to_string();
    if let Some(k) = d["kind"].as_str() {
        match k {
            "folder" => p.folder = st(&d["path"]),
            "s3" => {
                p.endpoint = st(&d["endpoint"]);
                p.region = st(&d["region"]);
                p.bucket = st(&d["bucket"]);
                p.prefix = st(&d["prefix"]);
                p.path_style = d["path_style"].as_bool().unwrap_or(true);
            }
            "server" => p.server_url = st(&d["url"]),
            _ => {}
        }
    }
    for (field, key) in [(&mut p.retention_hours, "retention_hours"), (&mut p.snapshot_hours, "snapshot_every_hours"), (&mut p.alert_minutes, "alert_after_minutes")] {
        if let Some(n) = c[key].as_i64() {
            *field = n;
        }
    }
    p.editor_loaded = true;
}

/// The destination as the editor holds it, in the relay's shape.
fn destination_json(p: &Panel) -> serde_json::Value {
    match p.kind {
        Kind::Off => serde_json::Value::Null,
        Kind::Folder => serde_json::json!({ "kind": "folder", "path": p.folder.trim() }),
        Kind::S3 => serde_json::json!({
            "kind": "s3",
            "endpoint": p.endpoint.trim(),
            "region": p.region.trim(),
            "bucket": p.bucket.trim(),
            "prefix": p.prefix.trim(),
            "access_key_id": p.key_id.trim(),
            "secret_access_key": p.secret,
            "path_style": p.path_style,
        }),
        Kind::Server => serde_json::json!({ "kind": "server", "url": p.server_url.trim() }),
    }
}

fn status_dot(ui: &mut egui::Ui, color: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(10.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 5.0, color);
}

fn ago(now_ms: u64, then_ms: u64) -> String {
    if then_ms == 0 {
        return t("server_settings.continuous_backup.never").into();
    }
    let s = now_ms.saturating_sub(then_ms) / 1000;
    if s < 90 {
        tf("server_settings.continuous_backup.ago_seconds", &[("n", &s)])
    } else if s < 90 * 60 {
        tf("server_settings.continuous_backup.ago_minutes", &[("n", &(s / 60))])
    } else if s < 48 * 3600 {
        tf("server_settings.continuous_backup.ago_hours", &[("n", &(s / 3600))])
    } else {
        tn("server_settings.continuous_backup.ago_days", i64::try_from(s / 86_400).unwrap_or(i64::MAX), &[])
    }
}

/// In a test: the server said this of its second copy.
#[cfg(test)]
pub(super) fn answered(status: serde_json::Value) {
    PANEL.with(|cell| cell.borrow_mut().status = Some(status));
}

pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    PANEL.with(|cell| {
        let mut p = cell.borrow_mut();
        draw_panel(ui, theme, state, &mut p);
    });
}

/// For experts: how the copying goes in numbers, and whose backups this server keeps.
pub(crate) fn draw_more(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    PANEL.with(|cell| {
        let mut p = cell.borrow_mut();
        if let Some(s) = p.status.clone().filter(|s| s["stream"]["state"].as_str().is_some_and(|w| w != "off")) {
            draw_numbers(ui, theme, &s);
            ui.add_space(theme.spacing_md);
        }
        draw_host(ui, theme, state, &mut p);
    });
}

/// What a press came to, under the topic, in sight however far it is scrolled.
fn say(state: &mut GuiState, ok: bool, words: impl Into<String>) {
    state.servers.server_settings_status = if ok { StatusLine::done(words) } else { StatusLine::problem(words) };
}

/// Two columns of facts: what each is, and how it stands.
fn facts(ui: &mut egui::Ui, theme: &Theme, id: &str, rows: &[(&str, String)]) {
    egui::Grid::new(id).num_columns(2).spacing([theme.spacing_xl, theme.spacing_xs]).show(ui, |ui| {
        for (what, how) in rows {
            ui.label(RichText::new(*what).size(theme.font_size_small).color(theme.text_secondary()));
            ui.label(RichText::new(how).size(theme.font_size_small).color(theme.text_primary()));
            ui.end_row();
        }
    });
}

fn draw_panel(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, p: &mut Panel) {
    // A finished request.
    if let Some(rx) = &p.rx {
        match rx.try_recv() {
            Ok(Ok((ok, msg, status))) => {
                if status.is_object() {
                    if !p.editor_loaded {
                        load_editor(p, &status);
                    }
                    p.status = Some(status);
                }
                if !msg.is_empty() {
                    say(state, ok, msg);
                }
                p.rx = None;
                p.busy.clear();
                p.last_fetch = Some(std::time::Instant::now());
            }
            Ok(Err(e)) => {
                say(state, false, e);
                p.rx = None;
                p.busy.clear();
                p.last_fetch = Some(std::time::Instant::now());
            }
            Err(mpsc::TryRecvError::Empty) => ui.ctx().request_repaint_after(std::time::Duration::from_millis(300)),
            Err(mpsc::TryRecvError::Disconnected) => {
                p.rx = None;
                p.busy.clear();
            }
        }
    }
    // Keep the status fresh while the panel is open: every 10 s, every 2 s during a drill.
    let connected = state.chat.ws_client.as_ref().is_some_and(|c| c.is_connected());
    let drilling = p.status.as_ref().is_some_and(|s| s["stream"]["drill"]["running"].as_bool().unwrap_or(false));
    let every = if drilling { 2 } else { 10 };
    if connected && p.rx.is_none() && p.last_fetch.map_or(true, |t| t.elapsed().as_secs() >= every) {
        send(p, state, "status", String::new(), "");
    }
    ui.ctx().request_repaint_after(std::time::Duration::from_secs(every));

    widgets::subsection_label(ui, theme, t("server_settings.continuous_backup.title"));
    widgets::glossary_words(ui, theme, t_marked("server_settings.continuous_backup.intro"), theme.font_size_small, theme.text_muted());
    ui.add_space(theme.spacing_xs);

    let now = crate::relay::storage::now_millis();
    if let Some(s) = p.status.clone() {
        let st = &s["stream"];
        let state_word = st["state"].as_str().unwrap_or("off");
        let (color, label) = match state_word {
            "up_to_date" => (theme.success(), t("server_settings.continuous_backup.state_up_to_date")),
            "catching_up" => (theme.info(), t("server_settings.continuous_backup.state_sending")),
            "starting" => (theme.info(), t("server_settings.continuous_backup.state_starting")),
            "failing" => (theme.warning(), t("server_settings.continuous_backup.state_failing")),
            "behind" => (theme.danger(), t("server_settings.continuous_backup.state_behind")),
            "refused" => (theme.danger(), t("server_settings.continuous_backup.state_refused")),
            _ => (theme.text_muted(), t("server_settings.continuous_backup.state_off")),
        };
        // The relay's own sentence about the stream, beside this app's word for its state.
        let state_words = st["words"].as_str().unwrap_or("");
        ui.horizontal_wrapped(|ui| {
            status_dot(ui, color);
            ui.label(RichText::new(label).strong().color(color));
            ui.label(RichText::new(state_words).size(theme.font_size_small).color(theme.text_secondary()));
        });
        ui.add_space(theme.spacing_xs);
        let on = state_word != "off";
        if on {
            let g = |k: &str| st[k].as_u64().unwrap_or(0);
            // The destination's summary is the relay's words for it.
            let summary = s["config"]["destination"]["summary"].as_str().unwrap_or(t("server_settings.continuous_backup.nowhere_yet")).to_string();
            let newest = if g("restorable_to_ms") > 0 { ago(now, g("restorable_to_ms")) } else { t("server_settings.continuous_backup.none_yet").into() };
            let back_to = if g("restorable_from_ms") > 0 {
                tf("server_settings.continuous_backup.can_restore_value", &[("from", &utc_text(g("restorable_from_ms"))), ("to", &utc_text(g("restorable_to_ms")))])
            } else {
                t("server_settings.continuous_backup.not_yet").into()
            };
            let rows = [
                (t("server_settings.continuous_backup.row_where"), summary),
                (t("server_settings.continuous_backup.row_newest"), newest),
                (t("server_settings.continuous_backup.row_can_restore"), back_to),
            ];
            facts(ui, theme, "second_copy_facts", &rows);
            ui.add_space(theme.spacing_xs);
            widgets::body_hint(ui, theme, t("server_settings.continuous_backup.key_note"));
        }
        ui.add_space(theme.spacing_sm);
        ui.horizontal_wrapped(|ui| {
            let idle = p.rx.is_none();
            if on
                && widgets::Button::primary(t("server_settings.continuous_backup.drill"))
                    .disabled(!idle || drilling)
                    .hint("server_settings.continuous_backup.drill_hint")
                    .show(ui, theme)
            {
                send(p, state, "restore_drill", String::new(), t("server_settings.continuous_backup.starting_drill"));
            }
            if widgets::Button::ghost(t("line_admin.refresh")).disabled(!idle).hint("server_settings.continuous_backup.refresh_hint").show(ui, theme) {
                send(p, state, "status", String::new(), t("server_settings.continuous_backup.refreshing"));
            }
            if !p.busy.is_empty() {
                ui.label(RichText::new(&p.busy).size(theme.font_size_small).color(theme.text_muted()));
            }
        });
        let d = &st["drill"];
        let words = d["words"].as_str().unwrap_or("");
        if !words.is_empty() {
            let c = match d["ok"].as_bool() {
                Some(true) => theme.success(),
                Some(false) => theme.danger(),
                None => theme.text_secondary(),
            };
            ui.add(egui::Label::new(RichText::new(tf("server_settings.continuous_backup.drill_line", &[("words", &words)])).size(theme.font_size_small).color(c)).wrap());
        }
    } else if connected {
        widgets::body_hint(ui, theme, t("common.loading"));
    } else {
        widgets::body_hint(ui, theme, t("server_settings.continuous_backup.not_connected"));
    }
    ui.add_space(theme.spacing_lg);
    draw_editor(ui, theme, state, p);
}

/// How the copying goes, in numbers.
fn draw_numbers(ui: &mut egui::Ui, theme: &Theme, s: &serde_json::Value) {
    let st = &s["stream"];
    let g = |k: &str| st[k].as_u64().unwrap_or(0);
    let now = crate::relay::storage::now_millis();
    let lag = g("lag_secs");
    let behind = match lag {
        0 => t("server_settings.continuous_backup.behind_nothing").into(),
        1..=119 => tf("server_settings.continuous_backup.behind_seconds", &[("n", &lag)]),
        120..=7199 => tf("server_settings.continuous_backup.behind_minutes", &[("n", &(lag / 60))]),
        _ => tf("server_settings.continuous_backup.behind_hours", &[("n", &(lag / 3600))]),
    };
    let mut rows = vec![
        (t("server_settings.continuous_backup.row_last_copy"), ago(now, g("last_copy_ms"))),
        (t("server_settings.continuous_backup.row_behind"), behind),
        (t("server_settings.continuous_backup.row_waiting"), tf("server_settings.continuous_backup.pending_value", &[("parts", &g("pending_objects")), ("size", &human(g("pending_bytes")))])),
        (
            t("server_settings.continuous_backup.row_destination"),
            tf("server_settings.continuous_backup.dest_value", &[("size", &human(g("dest_bytes"))), ("objects", &g("dest_objects")), ("copies", &g("snapshots"))]),
        ),
        (t("server_settings.continuous_backup.row_backup_key"), st["key_fingerprint"].as_str().unwrap_or("").to_string()),
    ];
    // The relay's own words for its last alert, and when it was sent.
    let last_alert = st["last_alert"].as_str().unwrap_or("");
    if !last_alert.is_empty() {
        rows.push((t("server_settings.continuous_backup.row_last_alert"), humanity_core::i18n::aside(last_alert, ago(now, g("last_alert_ms")))));
    }
    widgets::subsection_label(ui, theme, t("server_settings.continuous_backup.numbers_title"));
    facts(ui, theme, "second_copy_numbers", &rows);
}

fn human(n: u64) -> String {
    crate::relay::backup_stream::human_bytes(n)
}

/// One box of the editor, with its name: `placeholder` shows while it is empty, `hint` is its hover hint's key.
fn field(ui: &mut egui::Ui, theme: &Theme, label: &str, value: &mut String, placeholder: &str, password: bool, hint: &'static str) {
    widgets::form_row_wide(ui, theme, label, |ui| {
        let resp = ui.add(egui::TextEdit::singleline(value).desired_width(ui.available_width().min(theme.font_size_body * 22.0)).hint_text(placeholder).password(password)).hint(hint);
        if password {
            // On a phone, a password keyboard with no suggestions and no learning (BUG-461).
            crate::gui::text_input::mark_private(ui.ctx(), resp.id);
        }
    });
}

/// How long and how often: hours kept, hours between two whole copies, minutes until somebody is told.
const HISTORY: [Number; 3] = [
    Number { field: "retention_hours", label: "server_settings.continuous_backup.field_retention", hint: "server_settings.continuous_backup.retention_hint", unit: "numbers.hours", zero: "" },
    Number { field: "snapshot_every_hours", label: "server_settings.continuous_backup.field_snapshot", hint: "server_settings.continuous_backup.snapshot_hint", unit: "numbers.hours", zero: "" },
    Number { field: "alert_after_minutes", label: "server_settings.continuous_backup.field_alert", hint: "server_settings.continuous_backup.alert_hint", unit: "numbers.minutes", zero: "" },
];

/// Where the second copy may go: each kind, and the keys of its name and its hint.
const KINDS: [(Kind, &str, &str); 4] = [
    (Kind::Off, "server_settings.continuous_backup.kind_off", "server_settings.continuous_backup.kind_off_hint"),
    (Kind::Server, "server_settings.continuous_backup.kind_server", "server_settings.continuous_backup.kind_server_hint"),
    (Kind::Folder, "server_settings.continuous_backup.kind_folder", "server_settings.continuous_backup.kind_folder_hint"),
    (Kind::S3, "server_settings.continuous_backup.kind_s3", "server_settings.continuous_backup.kind_s3_hint"),
];

fn draw_editor(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, p: &mut Panel) {
    widgets::subsection_label(ui, theme, t("server_settings.continuous_backup.editor_header"));
    let at = KINDS.iter().position(|(k, ..)| *k == p.kind).unwrap_or(0);
    let (names, hints) = (KINDS.map(|(_, name, _)| t(name).to_string()), KINDS.map(|(.., hint)| t(hint)));
    if let Some(i) = ui.horizontal_wrapped(|ui| widgets::cover_tile::choice_pills(ui, theme, &names, at, &hints)).inner {
        p.kind = KINDS[i].0;
    }
    ui.add_space(theme.spacing_xs);
    // The example placeholders (addresses, a region, a bucket name, numbers) are the same in every language.
    match p.kind {
        Kind::Off => widgets::body_hint(ui, theme, t("server_settings.continuous_backup.off_note")),
        Kind::Folder => {
            widgets::body_hint(ui, theme, t("server_settings.continuous_backup.folder_note"));
            field(
                ui,
                theme,
                t("server_settings.continuous_backup.field_folder"),
                &mut p.folder,
                t("server_settings.continuous_backup.folder_placeholder"),
                false,
                "server_settings.continuous_backup.folder_hint",
            );
        }
        Kind::S3 => {
            widgets::body_hint(ui, theme, t("server_settings.continuous_backup.s3_note"));
            field(ui, theme, t("server_settings.continuous_backup.field_endpoint"), &mut p.endpoint, "https://s3.eu-central-1.amazonaws.com", false, "server_settings.continuous_backup.endpoint_hint");
            field(ui, theme, t("server_settings.continuous_backup.field_region"), &mut p.region, "us-east-1", false, "server_settings.continuous_backup.region_hint");
            field(ui, theme, t("server_settings.continuous_backup.field_bucket"), &mut p.bucket, "my-relay-backups", false, "server_settings.continuous_backup.bucket_hint");
            field(ui, theme, t("server_settings.continuous_backup.field_prefix"), &mut p.prefix, "humanityos", false, "server_settings.continuous_backup.prefix_hint");
            let id_hint = p
                .status
                .as_ref()
                .and_then(|s| s["config"]["destination"]["access_key_hint"].as_str().map(|h| tf("server_settings.continuous_backup.key_id_saved", &[("hint", &h)])))
                .unwrap_or_else(|| t("server_settings.continuous_backup.key_id_placeholder").into());
            field(ui, theme, t("server_settings.continuous_backup.field_access_key_id"), &mut p.key_id, &id_hint, false, "server_settings.continuous_backup.key_id_hint");
            let secret_set = p.status.as_ref().is_some_and(|s| s["config"]["destination"]["secret_set"].as_bool().unwrap_or(false));
            let secret_placeholder = if secret_set { t("server_settings.continuous_backup.secret_saved") } else { t("server_settings.continuous_backup.secret_placeholder") };
            field(ui, theme, t("server_settings.continuous_backup.field_secret"), &mut p.secret, secret_placeholder, true, "server_settings.continuous_backup.secret_hint");
            ui.checkbox(&mut p.path_style, t("server_settings.continuous_backup.path_style")).hint("server_settings.continuous_backup.path_style_hint");
        }
        Kind::Server => {
            widgets::body_hint(ui, theme, t("server_settings.continuous_backup.server_note"));
            field(ui, theme, t("server_settings.continuous_backup.field_server_url"), &mut p.server_url, "https://public.guide", false, "server_settings.continuous_backup.server_url_hint");
        }
    }
    ui.add_space(theme.spacing_xs);
    if p.kind != Kind::Off {
        use crate::relay::backup_stream::{ALERT_RANGE, RETENTION_RANGE, SNAPSHOT_RANGE};
        let values = [(&mut p.retention_hours, RETENTION_RANGE), (&mut p.snapshot_hours, SNAPSHOT_RANGE), (&mut p.alert_minutes, ALERT_RANGE)];
        for (number, (value, (least, most))) in HISTORY.iter().zip(values) {
            numbers::row(ui, theme, number, (i64::from(least), i64::from(most)), value);
        }
        widgets::body_hint(ui, theme, t("server_settings.continuous_backup.alerts_note"));
    }
    ui.add_space(theme.spacing_sm);
    ui.horizontal_wrapped(|ui| {
        let idle = p.rx.is_none();
        if p.kind != Kind::Off
            && widgets::Button::secondary(t("server_settings.continuous_backup.test")).disabled(!idle).hint("server_settings.continuous_backup.test_hint").show(ui, theme)
        {
            let params = serde_json::json!({ "destination": destination_json(p) }).to_string();
            send(p, state, "test_destination", params, t("server_settings.continuous_backup.testing"));
        }
        if widgets::Button::primary(t("common.save")).disabled(!idle).hint("server_settings.continuous_backup.save_hint").show(ui, theme) {
            let dest = destination_json(p);
            let params = serde_json::json!({
                "enabled": p.kind != Kind::Off,
                // Off sends no destination: the relay keeps the saved one for next time.
                "destination": dest,
                "retention_hours": p.retention_hours,
                "snapshot_every_hours": p.snapshot_hours,
                "alert_after_minutes": p.alert_minutes,
            })
            .to_string();
            p.secret.clear();
            p.key_id.clear();
            p.editor_loaded = false;
            send(p, state, "set_destination", params, t("server_settings.continuous_backup.saving"));
        }
    });
}

fn draw_host(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, p: &mut Panel) {
    widgets::subsection_label(ui, theme, t("server_settings.continuous_backup.host_header"));
    widgets::glossary_words(ui, theme, t_marked("server_settings.continuous_backup.host_intro"), theme.font_size_small, theme.text_muted());
    let Some(s) = p.status.clone() else { return };
    let sending = s["sending_key"].as_str().unwrap_or("").to_string();
    if !sending.is_empty() {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t("server_settings.continuous_backup.sending_key")).size(theme.font_size_small).color(theme.text_secondary()));
            let shown = tf(
                "server_settings.continuous_backup.sending_key_shown",
                &[("start", &humanity_core::text::prefix(&sending, 16)), ("end", &humanity_core::text::suffix(&sending, 16)), ("n", &sending.len())],
            );
            ui.label(RichText::new(shown).size(theme.font_size_small).monospace());
            if widgets::Button::secondary(t("common.copy")).hint("server_settings.continuous_backup.copy_hint").show(ui, theme) {
                ui.ctx().copy_text(sending.clone());
                say(state, true, t("server_settings.continuous_backup.copied"));
            }
        });
    }
    ui.add_space(theme.spacing_xs);
    let senders = s["host"]["senders"].as_array().cloned().unwrap_or_default();
    if senders.is_empty() {
        widgets::body_hint(ui, theme, t("server_settings.continuous_backup.host_none"));
    }
    for snd in senders {
        let fp = snd["fingerprint"].as_str().unwrap_or("").to_string();
        ui.horizontal_wrapped(|ui| {
            // The name the admin gave that server, and its numbers as the relay counts them.
            let name = snd["label"].as_str().unwrap_or("");
            let number = |k: &str| snd[k].as_u64().unwrap_or(0);
            ui.label(RichText::new(name).strong().size(theme.font_size_small));
            let used = tf(
                "server_settings.continuous_backup.host_used",
                &[("used", &human(number("used_bytes"))), ("quota", &human(number("quota_bytes"))), ("objects", &number("objects"))],
            );
            ui.label(RichText::new(used).size(theme.font_size_small).color(theme.text_secondary()));
            if p.confirm_remove.as_deref() == Some(fp.as_str()) {
                if widgets::Button::secondary(t("server_settings.continuous_backup.host_keep")).hint("server_settings.continuous_backup.host_keep_hint").show(ui, theme) {
                    let params = serde_json::json!({ "fingerprint": fp, "delete_copies": false }).to_string();
                    p.confirm_remove = None;
                    send(p, state, "host_remove", params, t("server_settings.continuous_backup.removing"));
                }
                if widgets::Button::danger(t("server_settings.continuous_backup.host_delete")).hint("server_settings.continuous_backup.host_delete_hint").show(ui, theme) {
                    let params = serde_json::json!({ "fingerprint": fp, "delete_copies": true }).to_string();
                    p.confirm_remove = None;
                    send(p, state, "host_remove", params, t("server_settings.continuous_backup.removing"));
                }
                if widgets::Button::ghost(t("common.cancel")).hint("server_settings.continuous_backup.cancel_hint").show(ui, theme) {
                    p.confirm_remove = None;
                }
            } else if widgets::Button::secondary(t("server_settings.continuous_backup.host_stop")).hint("server_settings.continuous_backup.host_stop_hint").show(ui, theme) {
                p.confirm_remove = Some(fp.clone());
            }
        });
    }
    ui.add_space(theme.spacing_xs);
    field(
        ui,
        theme,
        t("server_settings.continuous_backup.field_host_name"),
        &mut p.host_label,
        t("server_settings.continuous_backup.host_name_placeholder"),
        false,
        "server_settings.continuous_backup.host_name_hint",
    );
    widgets::form_row_wide(ui, theme, t("server_settings.continuous_backup.field_host_key"), |ui| {
        ui.add(egui::TextEdit::multiline(&mut p.host_key).desired_rows(2).desired_width(ui.available_width().min(theme.font_size_body * 22.0)).hint_text(t("server_settings.continuous_backup.host_key_placeholder")))
            .hint("server_settings.continuous_backup.host_key_hint");
    });
    field(ui, theme, t("server_settings.continuous_backup.field_host_gb"), &mut p.host_gb, "20", false, "server_settings.continuous_backup.host_gb_hint");
    if widgets::Button::primary(t("server_settings.continuous_backup.host_add")).disabled(p.rx.is_some()).hint("server_settings.continuous_backup.host_add_hint").show(ui, theme) {
        match p.host_gb.trim().parse::<f64>() {
            Ok(gb) if gb > 0.0 => {
                let params = serde_json::json!({ "label": p.host_label.trim(), "public_key": p.host_key.trim(), "quota_gb": gb }).to_string();
                p.host_key.clear();
                send(p, state, "host_allow", params, t("server_settings.continuous_backup.adding"));
            }
            _ => say(state, false, t("server_settings.continuous_backup.gb_needed")),
        }
    }
}

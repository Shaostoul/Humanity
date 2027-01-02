//! Server Settings > All servers (operator, 2027-01-01): every server the same people run in one table, and what is wrong
//! with any of them in sentences under it. The list is data/admin/servers.json on the server, which the deploy and `just
//! servers` read too (docs/ai/release.md, "Our servers: one list").
//!
//! WHO SAYS WHAT. The server asked (`system.servers`, src/relay/admin/servers.rs) looks at the others from outside: whether
//! they answer, how many people are in, their certificate and their names. The rest of a row (version, disk, memory, the
//! last backup) each server tells only its own admins, so the app asks each one itself, signed by whoever looks. Who is
//! no admin there sees a dash. The website's page (web/pages/server-settings-console.js) has the same table; a browser
//! may not ask another server, so there those cells lead to that server's own page.

use egui::{Color32, Ui};
use humanity_core::i18n::{t, tf, tn};
use serde_json::{json, Value};

use super::admin_api::{run_action, server_base};
use super::overview::age_words;
use crate::gui::theme::Theme;
use crate::gui::widgets::data_table::{self, Column};
use crate::gui::widgets::{self, Button};
use crate::gui::{GuiState, RelayAdminStats};

/// From these on it is a fault, as in scripts/lib/servers-look.js: a certificate is renewed at 30 days left, and a
/// backup is made every half hour.
const DISK_FULL: u32 = 90;
const MEMORY_FULL: u32 = 92;
const CERTIFICATE_DAYS: i64 = 14;
const BACKUP_S: u64 = 7 * 60 * 60;

/// One server, as far as anybody would say. `None` is "nobody told", and never a zero.
#[derive(Debug, Default, PartialEq)]
struct Line {
    name: String,
    does: String,
    up: bool,
    people: Option<u64>,
    version: Option<String>,
    disk: Option<u32>,
    memory: Option<u32>,
    certificate: Option<i64>,
    names: u64,
    astray: Vec<String>,
    backup_s: Option<u64>,
    /// It was asked for what only its admins get: it has no backup, rather than nobody knowing of one.
    told: bool,
}

/// A row of `system.servers`, with what that server told the app itself.
fn line(row: &Value, told: Option<&RelayAdminStats>) -> Line {
    let system = &row["system"];
    let whole = |v: &Value| v.as_u64().and_then(|n| u32::try_from(n).ok());
    let own = system.is_object();
    Line {
        name: row["name"].as_str().unwrap_or_default().into(),
        does: row["does"].as_str().unwrap_or_default().into(),
        up: row["up"] == true,
        people: row["people"].as_u64(),
        version: system["version"].as_str().map(String::from).or_else(|| told.map(|s| s.version.clone())),
        disk: whole(&system["disk"]["used_pct"]).or_else(|| told?.disk_used_pct),
        memory: memory_percent(&system["memory"]).or_else(|| told?.memory_used_pct),
        certificate: row["certificate_days"].as_i64(),
        names: row["names"].as_u64().unwrap_or(0),
        astray: row["astray"].as_array().into_iter().flatten().filter_map(|n| n.as_str().map(String::from)).collect(),
        backup_s: system["backup"]["newest_age_secs"].as_u64().or_else(|| told?.backup_age_secs),
        told: own || told.is_some(),
    }
}

/// What a server is for is words of the list, which is translated (data/admin/servers.json in data/i18n/<language>/).
pub(super) fn in_our_words(data: &Value) -> Value {
    let english = data.to_string();
    serde_json::from_slice(&humanity_core::i18n_texts::json("admin/servers.json", english.as_bytes())).unwrap_or_else(|_| data.clone())
}

/// How much of a server's memory is taken, of its own numbers (`system.memory`).
pub(crate) fn memory_percent(memory: &Value) -> Option<u32> {
    let (used, total) = (memory["used_mb"].as_u64()?, memory["total_mb"].as_u64().filter(|t| *t > 0)?);
    u32::try_from(used * 100 / total).ok()
}

/// What is wrong with a server, a sentence each.
fn wrong(l: &Line) -> Vec<String> {
    let server = &l.name;
    if !l.up {
        return vec![tf("all_servers.wrong_down", &[("server", server)])];
    }
    let mut out = Vec::new();
    for name in &l.astray {
        out.push(tf("all_servers.wrong_name", &[("name", name), ("server", server)]));
    }
    if let Some(days) = l.certificate.filter(|d| *d < CERTIFICATE_DAYS) {
        out.push(tn("all_servers.wrong_certificate", days.max(0), &[("n", &days.max(0)), ("server", server)]));
    }
    if let Some(n) = l.disk.filter(|p| *p >= DISK_FULL) {
        out.push(tf("all_servers.wrong_disk", &[("n", &n), ("server", server)]));
    }
    if let Some(n) = l.memory.filter(|p| *p >= MEMORY_FULL) {
        out.push(tf("all_servers.wrong_memory", &[("n", &n), ("server", server)]));
    }
    match l.backup_s {
        Some(s) if s > BACKUP_S => out.push(tf("all_servers.wrong_backup", &[("age", &age_words(s)), ("server", server)])),
        None if l.told => out.push(tf("all_servers.wrong_no_backup", &[("server", server)])),
        _ => {}
    }
    out
}

/// The cells of a server's row after its name, each with whether something is wrong there.
fn cells(l: &Line) -> [(String, bool); 8] {
    let none = || "-".to_string();
    let percent = |p: Option<u32>, full: u32| (p.map_or_else(none, |p| format!("{p}%")), p.is_some_and(|p| p >= full));
    let right = l.names.saturating_sub(l.astray.len() as u64);
    [
        (t(if l.up { "all_servers.yes" } else { "all_servers.no" }).to_string(), !l.up),
        (l.people.map_or_else(none, |n| n.to_string()), false),
        (l.version.as_ref().map_or_else(none, |v| format!("v{v}")), false),
        percent(l.disk, DISK_FULL),
        percent(l.memory, MEMORY_FULL),
        (l.certificate.map_or_else(none, |d| tn("all_servers.days", d.max(0), &[("n", &d.max(0))])), l.certificate.is_some_and(|d| d < CERTIFICATE_DAYS)),
        (tf("all_servers.names_right", &[("n", &right), ("all", &l.names)]), !l.astray.is_empty()),
        (l.backup_s.map_or_else(none, age_words), l.backup_s.map_or(l.told, |s| s > BACKUP_S)),
    ]
}

const COLUMNS: [(&str, f32, f32); 9] = [
    ("all_servers.server", 3.0, 150.0),
    ("all_servers.up", 0.5, 60.0),
    ("all_servers.people", 0.5, 64.0),
    ("all_servers.version", 1.0, 76.0),
    ("all_servers.disk", 0.5, 52.0),
    ("all_servers.memory", 0.5, 64.0),
    ("all_servers.certificate", 1.0, 76.0),
    ("all_servers.names", 0.5, 64.0),
    ("all_servers.backup", 1.0, 92.0),
];

/// Ask each other server for what it tells only its admins, once for each look at the list, and take what came.
fn ask_the_others(ui: &Ui, state: &mut GuiState, rows: &[Value]) {
    for row in rows.iter().filter(|r| r["here"] != true && r["up"] == true) {
        let Some(name) = row["name"].as_str() else { continue };
        if !cfg!(test) && !state.servers.admin_console.servers_told.contains_key(name) && !state.servers.admin_console.servers_asked.contains_key(name) {
            let coming = crate::gui::pages::relay_control::fetch_admin_stats(state, &format!("https://{name}"));
            state.servers.admin_console.servers_asked.insert(name.to_string(), coming);
        }
    }
    let console = &mut state.servers.admin_console;
    console.servers_asked.retain(|name, coming| match coming.try_recv() {
        Err(std::sync::mpsc::TryRecvError::Empty) => true,
        answer => {
            console.servers_told.insert(name.clone(), answer.ok().and_then(Result::ok));
            false
        }
    });
    if !console.servers_asked.is_empty() {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(300));
    }
}

pub(crate) fn draw(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    if server_base(state).is_none() {
        widgets::body_hint(ui, theme, t("flood.connect_first"));
        return;
    }
    if state.servers.admin_console.servers.is_none() && state.servers.admin_console.servers_status.1.is_empty() {
        look(state);
    }
    if let Some(rows) = state.servers.admin_console.servers.as_ref().and_then(|v| v["servers"].as_array()).cloned() {
        ask_the_others(ui, state, &rows);
        if rows.is_empty() {
            widgets::body_hint(ui, theme, t("all_servers.in_no_list"));
        } else {
            let told = &state.servers.admin_console.servers_told;
            let lines: Vec<Line> = rows.iter().map(|r| line(r, r["name"].as_str().and_then(|n| told.get(n)).and_then(Option::as_ref))).collect();
            table(ui, theme, &lines);
        }
    }
    let (ok, words) = &state.servers.admin_console.servers_status;
    if !words.is_empty() {
        sentence(ui, theme, words, if *ok { theme.text_muted() } else { theme.danger() });
    }
    ui.add_space(theme.spacing_sm);
    if Button::ghost(t("line_admin.refresh")).hint("all_servers.refresh_hint").show(ui, theme) {
        look(state);
    }
}

/// Ask anew, every server.
fn look(state: &mut GuiState) {
    let console = &mut state.servers.admin_console;
    console.servers_status = (true, t("all_servers.loading").to_string());
    console.servers_told.clear();
    console.servers_asked.clear();
    run_action(state, "system.servers", json!({}), None);
}

fn sentence(ui: &mut Ui, theme: &Theme, words: &str, ink: Color32) {
    ui.add(egui::Label::new(egui::RichText::new(words).size(theme.font_size_body).color(ink)).wrap());
}

fn table(ui: &mut Ui, theme: &Theme, lines: &[Line]) {
    let columns = COLUMNS.map(|(key, weight, min)| Column::new(humanity_core::i18n::t_dyn(key), weight, min));
    data_table::show(ui, theme, "all_servers", &columns, lines.len(), |ui, row, column| {
        let l = &lines[row];
        if column == 0 {
            data_table::dot(ui, theme, if wrong(l).is_empty() { theme.success() } else { theme.danger() });
            data_table::text_cell(ui, theme, &l.name, theme.text_primary(), true);
            return;
        }
        let (words, bad) = &cells(l)[column - 1];
        let ink: Color32 = if *bad { theme.danger() } else { theme.text_secondary() };
        data_table::text_cell(ui, theme, words, ink, *bad);
    });
    ui.add_space(theme.spacing_sm);
    let faults: Vec<String> = lines.iter().flat_map(wrong).collect();
    for words in &faults {
        sentence(ui, theme, words, theme.danger());
    }
    if faults.is_empty() {
        sentence(ui, theme, t("all_servers.all_well"), theme.text_primary());
    }
    ui.add_space(theme.spacing_sm);
    for l in lines {
        widgets::body_hint(ui, theme, &tf("all_servers.what_it_does", &[("server", &l.name), ("does", &l.does)]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn here() -> Value {
        json!({ "name": "example.org", "does": "The main one.", "here": true, "up": true, "people": 12, "certificate_days": 75, "names": 3, "astray": [],
            "system": { "version": "0.1601.0", "disk": { "used_pct": 74 }, "memory": { "total_mb": 6000, "used_mb": 900 }, "backup": { "newest_age_secs": 1800 } } })
    }

    fn other(more: Value) -> Value {
        let mut row = json!({ "name": "example.net", "does": "The second.", "here": false, "up": true, "people": 0, "certificate_days": 89, "names": 2, "astray": [] });
        for (k, v) in more.as_object().unwrap() {
            row[k] = v.clone();
        }
        row
    }

    /// WHAT A SERVER DOES NOT TELL IS A DASH, NEVER A ZERO, and is no fault; what it tells its admins fills the row.
    #[test]
    fn a_row_shows_what_was_told() {
        let words = |l: &Line| cells(l).map(|(w, _)| w).join(" | ");
        assert_eq!(words(&line(&here(), None)), "Yes | 12 | v0.1601.0 | 74% | 15% | 75 days | 3 of 3 | 30 minutes");
        let stranger = line(&other(json!({})), None);
        assert_eq!(words(&stranger), "Yes | 0 | - | - | - | 89 days | 2 of 2 | -");
        assert!(wrong(&stranger).is_empty() && cells(&stranger).iter().all(|(_, bad)| !bad));
        let told = RelayAdminStats { version: "0.1600.0".into(), disk_used_pct: Some(21), memory_used_pct: Some(15), backup_age_secs: Some(600), ..Default::default() };
        assert_eq!(words(&line(&other(json!({})), Some(&told))), "Yes | 0 | v0.1600.0 | 21% | 15% | 89 days | 2 of 2 | 10 minutes");
    }

    /// EVERY FAULT IS SAID, with the server it belongs to, and its cell is marked; one that is down says only that.
    #[test]
    fn what_is_wrong_is_said() {
        let told = RelayAdminStats { disk_used_pct: Some(95), memory_used_pct: Some(97), ..Default::default() };
        let bad = line(&other(json!({ "certificate_days": 3, "astray": ["www.example.net"] })), Some(&told));
        let said = wrong(&bad).join(" ");
        for part in ["www.example.net", "3 more days", "95%", "97%", "no backup"] {
            assert!(said.contains(part), "{part} is missing: {said}");
        }
        assert_eq!(cells(&bad).iter().filter(|(_, bad)| *bad).count(), 5);
        let down = line(&other(json!({ "up": false, "people": null, "certificate_days": null })), None);
        assert_eq!(wrong(&down), ["example.net does not answer."]);
        assert!(cells(&down)[0].1);
    }
}

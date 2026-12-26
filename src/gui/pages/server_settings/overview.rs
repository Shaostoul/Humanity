//! Server settings > Overview (2026-12-25), the first thing whoever looks after a server sees. The operator, of
//! the page: "It feels a bit overwhelming at the moment", and of the drawing of this: "Just gotta make it tech
//! illiterate friendly is the main thing."
//!
//! THREE THINGS, top to bottom. How the server does: one sentence, and a tile for each number a person would ask
//! for. NEEDS YOU: what is wrong, then what wants a look, then what would be good to have, each in one sentence
//! with why and a button that opens the place. WHAT WOULD YOU LIKE TO DO: the commonest jobs, which are lines in
//! data/gui/server_settings.json.
//!
//! WHERE IT COMES FROM. Nothing here is measured by the app: an admin's come from the server's own answers
//! (`POST /api/admin/stats`, `traffic.status`, `alerts.list`), a moderator's from what every moderator's app has.
//! The server is asked when the page opens and once a minute while it is shown. What it could not tell is left
//! out, never drawn as a zero.

use std::sync::mpsc::{Receiver, TryRecvError};

use egui::{Color32, Rect, RichText, Ui, Vec2};
use humanity_core::i18n::{fill, t, t_dyn, tf, tn};
use serde_json::{json, Value};

use super::admin_api::{run_action, server_base};
use super::operator::{self, Served};
use super::topics::{Job, Who};
use super::contents;
use crate::gui::pages::money::day_words;
use crate::gui::theme::Theme;
use crate::gui::widgets::press_tiles::{self, Tile};
use crate::gui::widgets::{self, icons, Button};
use crate::gui::{ChatChannel, GuiState, RelayAdminStats};

/// How often the server is asked while this is shown, in seconds.
const AGAIN_S: f64 = 60.0;
/// The disk's use from which it wants a look, and from which something is wrong, in percent.
const DISK: [u32; 2] = [80, 95];
/// The age from which the last backup is too old. A server makes one every six hours (src/relay/mod.rs), and one set up
/// by scripts/provision-vps.sh every half hour as well.
const OLD_BACKUP_S: u64 = 2 * 24 * 60 * 60;

/// What this part keeps for as long as the app runs. The answers are one server's.
#[derive(Debug, Default)]
pub struct Page {
    server: String,
    pub(crate) stats: Option<RelayAdminStats>,
    /// Why there are none.
    failed: String,
    coming: Option<Receiver<Result<RelayAdminStats, String>>>,
    /// When the server was last asked (egui's clock).
    asked: Option<f64>,
}

/// How much something matters: something is wrong, it wants a look, or it would be good to have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Level {
    Wrong,
    Look,
    Idea,
}

/// Something that needs whoever looks after the server. Its words are `server_settings.overview.needs.<id>`.
#[derive(Debug, Clone, PartialEq)]
struct Need {
    id: &'static str,
    level: Level,
    words: Vec<(&'static str, String)>,
    icon: &'static str,
    topic: &'static str,
    /// The part and the setting it is about, by the words' key.
    at: Option<(&'static str, &'static str)>,
    /// The channel it is about.
    room: Option<String>,
}

/// Everything this part knows about the server now.
struct Known<'a> {
    stats: Option<&'a RelayAdminStats>,
    traffic: Option<&'a Value>,
    /// Where the server's warnings go.
    alerts: Option<&'a Value>,
    /// Reports nobody has decided; None while the server has not said.
    reports: Option<usize>,
    rooms: &'a [ChatChannel],
    /// Who runs it, as everybody can read it.
    operator: Option<&'a Served>,
    admin: bool,
    owner: bool,
}

fn known<'a>(state: &'a GuiState, role: &str) -> Known<'a> {
    let (servers, reports) = (&state.servers, &state.chat.reports);
    Known {
        stats: servers.server_settings_overview.stats.as_ref(),
        traffic: servers.admin_console.traffic.as_ref(),
        alerts: servers.admin_console.alerts.as_ref(),
        reports: (reports.answered && !reports.list_is_decided).then_some(reports.list.len()),
        rooms: &state.chat.chat_channels,
        operator: servers.admin_console.operator.view.as_ref().and_then(|v| v.as_ref().ok()),
        admin: Who::Admin.sees(role),
        owner: Who::Owner.sees(role),
    }
}

/// Whether the backups are kept away from the server's own computer as well, by the server's word for how that
/// goes (relay: backup_stream `Status.state`).
fn kept_away(stats: &RelayAdminStats) -> bool {
    ["up_to_date", "catching_up", "starting", "behind"].contains(&stats.copies_away.as_str())
}

/// What needs somebody, what matters most first.
fn needs(k: &Known) -> Vec<Need> {
    use Level::*;
    let mut out = Vec::new();
    let mut need = |id, level, icon, topic, words: Vec<(&'static str, String)>, at| out.push(Need { id, level, words, icon, topic, at, room: None });
    let backup_now = Some(("backups", "server_settings.page.backup_now"));
    if let Some(n) = k.reports.filter(|n| *n > 0) {
        need("reports", Look, "flag", "reports", vec![("n", n.to_string())], None);
    }
    if let Some(s) = k.stats.filter(|_| k.admin) {
        if ["down-critical", "suspect", "healing"].contains(&s.watchdog_state.as_str()) {
            need("down", Wrong, "pulse", "health", vec![], None);
        }
        if s.world_unread.is_some() {
            need("world_unread", Wrong, "warning", "backups", vec![], None);
        }
        let away = kept_away(s);
        if ["failing", "refused"].contains(&s.copies_away.as_str()) {
            need("backup_stopped", Wrong, "history", "backups", vec![], None);
        }
        match s.backup_age_secs {
            None if !away => need("backup_none", Wrong, "history", "backups", vec![], backup_now),
            Some(age) if age > OLD_BACKUP_S && !away => need("backup_old", Look, "history", "backups", vec![("age", age_words(age))], backup_now),
            Some(_) if s.copies_away == "off" => need("backup_here", Idea, "history", "backups", vec![], None),
            _ => {}
        }
        if let Some(p) = s.disk_used_pct.filter(|p| *p >= DISK[0]) {
            need("disk", if p >= DISK[1] { Wrong } else { Look }, "storage", "files", vec![("percent", p.to_string())], None);
        }
    }
    if let Some(v) = k.traffic.filter(|v| k.admin && v["lasts"] == "until") {
        need("traffic", Look, "traffic", "traffic", vec![("date", day_words(v["until"].as_str().unwrap_or("")))], None);
    }
    if let Some(all) = k.alerts.filter(|_| k.admin).and_then(|v| v["channels"].as_array()) {
        if !all.iter().any(|c| c["enabled"] != false) {
            need("warnings", Idea, "bell", "warnings", vec![], None);
        }
    }
    // Only the owner can say it, and in many countries the law asks for it.
    if k.operator.is_some_and(|s| k.owner && (s.operator.responsible.trim().is_empty() || s.operator.contact.trim().is_empty())) {
        need("operator", Look, "crown", "operator", vec![], Some(("operator", "server_operator.responsible_label")));
    }
    // One at a time, and only where the other channels have a text: a server without any does not use them.
    if k.admin && k.rooms.iter().any(|c| !c.pinned_text.is_empty()) {
        if let Some(c) = k.rooms.iter().find(|c| c.pinned_text.is_empty() && !c.local_only) {
            need("pin", Idea, "pin", "channels", vec![("name", c.name.clone())], Some(("channels", "server_settings.channels.pinned")));
            out.last_mut().expect("just added").room = Some(c.id.clone());
        }
    }
    out.sort_by_key(|n| n.level);
    out
}

/// A time gone by in round words: "40 minutes", "2 hours", "3 days".
fn age_words(secs: u64) -> String {
    let minutes = (secs / 60).max(1) as i64;
    let round = match minutes {
        0..60 => minutes,
        60..2880 => minutes / 60 * 60,
        _ => minutes / 1440 * 1440,
    };
    widgets::keep_time::words(round)
}

/// An amount of data as people buy it: "820 GB", "1.5 TB", "3 TB".
fn data_words(gb: f64) -> String {
    if gb >= 1000.0 {
        format!("{} TB", format!("{:.1}", gb / 1000.0).trim_end_matches(".0"))
    } else {
        format!("{gb:.0} GB")
    }
}

/// The tiles, each with the topic a press opens. A number the server did not say has no tile.
fn tiles(theme: &Theme, k: &Known, here: usize) -> Vec<(&'static str, Tile)> {
    let good = theme.success();
    let by_level = |wrong: bool, look: bool| if wrong { theme.danger() } else if look { theme.warning() } else { good };
    let tile = |icon: &str, ink: Color32, big: String, name: String, more: String, full: Option<f32>, tip: &'static str| Tile { icon: icon.into(), ink, big: Some(big), name, more, full, tip: t(tip).to_string() };
    let admins = k.stats.filter(|_| k.admin);
    let mut out = Vec::new();
    let all = admins.map(|s| tn("server_settings.overview.members", s.user_count as i64, &[("n", &s.user_count)])).unwrap_or_default();
    out.push(("members", tile("users", good, here.to_string(), tn("server_settings.overview.people", here as i64, &[]), all, None, "server_settings.overview.people_hint")));
    if let Some(n) = k.reports {
        let more = if n == 0 { t("server_settings.overview.reports_none") } else { t("server_settings.overview.reports_some") };
        out.push(("reports", tile("flag", by_level(false, n > 0), n.to_string(), tn("server_settings.overview.reports", n as i64, &[]), more.into(), None, "server_settings.overview.reports_hint")));
    }
    if let Some((s, p)) = admins.and_then(|s| Some((s, s.disk_used_pct?))) {
        let more = s.disk_avail_bytes.map(|b| tf("server_settings.overview.disk_free", &[("free", &data_words(b as f64 / 1e9))])).unwrap_or_default();
        out.push(("files", tile("storage", by_level(p >= DISK[1], p >= DISK[0]), format!("{p}%"), t("server_settings.overview.disk").into(), more, Some(p as f32 / 100.0), "server_settings.overview.disk_hint")));
    }
    if let Some((v, used)) = k.traffic.filter(|_| k.admin).and_then(|v| Some((v, v["used_gb"].as_f64()?))) {
        let part = v["percent"].as_f64().map(|p| p as f32 / 100.0);
        let name = match v["rules"]["allowance_gb"].as_f64().filter(|_| part.is_some()) {
            Some(all) => tf("server_settings.overview.traffic_of", &[("all", &data_words(all))]),
            None => t("server_settings.overview.traffic").to_string(),
        };
        let short = v["lasts"] == "until";
        let more = match v["lasts"].as_str() {
            Some("until") => tf("traffic_admin.lasts_until", &[("date", &day_words(v["until"].as_str().unwrap_or("")))]),
            Some(_) => t("traffic_admin.lasts_month").to_string(),
            None => String::new(),
        };
        out.push(("traffic", tile("traffic", by_level(false, short), data_words(used), name, more, part, "server_settings.overview.traffic_hint")));
    }
    if let Some(s) = admins {
        let away = kept_away(s);
        let more = if away { t("server_settings.overview.backup_two") } else { t("server_settings.overview.backup_one") };
        let hint = "server_settings.overview.backup_hint";
        out.push(("backups", match s.backup_age_secs {
            Some(age) => tile("history", by_level(false, age > OLD_BACKUP_S && !away), age_words(age), t("server_settings.overview.backup").into(), more.into(), None, hint),
            None => tile("history", by_level(!away, false), "0".into(), t("server_settings.overview.backup_none").into(), if away { more.into() } else { String::new() }, None, hint),
        }));
    }
    out
}

/// Ask the server, when this is first shown, once a minute after, and again when the app talks to another one.
fn ask(ui: &Ui, state: &mut GuiState, admin: bool) {
    operator::poll(state, ui.ctx());
    let Some(base) = server_base(state) else { return };
    let now = ui.input(|i| i.time);
    let page = &mut state.servers.server_settings_overview;
    if page.server != base {
        *page = Page { server: base.clone(), ..Default::default() };
    }
    match page.coming.as_ref().map(Receiver::try_recv) {
        Some(Ok(answer)) => {
            page.coming = None;
            match answer {
                Ok(stats) => (page.stats, page.failed) = (Some(stats), String::new()),
                Err(why) => (page.stats, page.failed) = (None, why),
            }
        }
        Some(Err(TryRecvError::Disconnected)) => page.coming = None,
        Some(Err(TryRecvError::Empty)) => ui.ctx().request_repaint_after(std::time::Duration::from_millis(300)),
        None => {}
    }
    if page.asked.is_some_and(|at| now - at < AGAIN_S) {
        ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(AGAIN_S));
        return;
    }
    page.asked = Some(now);
    if admin {
        let coming = crate::gui::pages::relay_control::fetch_admin_stats(state, &base);
        state.servers.server_settings_overview.coming = Some(coming);
        run_action(state, "traffic.status", json!({}), None);
        run_action(state, "alerts.list", json!({}), None);
    }
    // The open ones, whichever list was looked at last under Reports.
    state.chat.reports.show_decided = false;
    crate::engine::report::request_list(state);
}

pub(super) fn draw(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    let role = super::current_user_role(state);
    let admin = Who::Admin.sees(&role);
    ask(ui, state, admin);
    let here = state.chat.chat_users.iter().filter(|u| u.status != "offline" && !u.public_key.starts_with("bot_")).count();
    let k = known(state, &role);
    let (needs, tiles) = (needs(&k), tiles(theme, &k, here));
    how_it_does(ui, theme, state, &needs, admin);
    ui.add_space(theme.spacing_md);
    let (places, tiles): (Vec<&str>, Vec<Tile>) = tiles.into_iter().unzip();
    if let Some(i) = press_tiles::grid(ui, theme, "server_settings_overview_numbers", theme.font_size_body * 10.5, &tiles) {
        contents::open(state, places[i]);
    }
    ui.add_space(theme.spacing_lg);
    widgets::subsection_label(ui, theme, t("server_settings.overview.needs_title"));
    needing(ui, theme, state, &needs);
    ui.add_space(theme.spacing_lg);
    widgets::subsection_label(ui, theme, t("server_settings.overview.jobs_title"));
    let jobs: Vec<Job> = contents::jobs(ui.ctx(), state, &role);
    let tiles: Vec<Tile> = jobs
        .iter()
        .map(|j| Tile { icon: j.icon.clone(), ink: theme.info(), big: None, name: j.name().to_string(), more: j.more().to_string(), full: None, tip: t("server_settings.overview.go_hint").to_string() })
        .collect();
    if let Some(i) = press_tiles::grid(ui, theme, "server_settings_overview_jobs", theme.font_size_body * 17.0, &tiles) {
        let job = &jobs[i];
        contents::open_at(state, &job.topic, job.at());
    }
}

/// One sentence for how the server does, and the way to ask it again.
fn how_it_does(ui: &mut Ui, theme: &Theme, state: &mut GuiState, needs: &[Need], admin: bool) {
    let page = &state.servers.server_settings_overview;
    let count = |level| needs.iter().filter(|n| n.level == level).count();
    let look = count(Level::Look);
    let (icon, ink, words) = if count(Level::Wrong) > 0 {
        ("warning", theme.danger(), t("server_settings.overview.wrong").to_string())
    } else if admin && page.stats.is_none() && !page.failed.is_empty() {
        ("info", theme.warning(), tf("server_settings.overview.failed", &[("why", &page.failed)]))
    } else if admin && page.stats.is_none() && page.server.is_empty() {
        ("info", theme.text_secondary(), t("server_settings.admin_api.connect_first").to_string())
    } else if admin && page.stats.is_none() {
        ("clock", theme.text_secondary(), t("server_settings.overview.asking").to_string())
    } else if look > 0 {
        ("info", theme.warning(), tn("server_settings.overview.look", look as i64, &[("n", &look)]))
    } else {
        ("check", theme.success(), t("server_settings.overview.well").to_string())
    };
    let mut again = false;
    ui.horizontal_wrapped(|ui| {
        let line = ui.fonts_mut(|f| f.row_height(&egui::FontId::proportional(theme.font_size_heading)));
        let (at, _) = ui.allocate_exact_size(Vec2::splat(line), egui::Sense::hover());
        if let Some(picture) = icons::named(icon) {
            picture.paint(ui.painter(), at.shrink(line * 0.1), ink);
        }
        ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_heading).color(ink)).wrap());
        ui.add_space(theme.spacing_md);
        again = Button::ghost(t("server_settings.overview.again")).hint("server_settings.overview.again_hint").show(ui, theme);
    });
    if again {
        state.servers.server_settings_overview.asked = None;
    }
}

/// What needs somebody: a row each, on the two blues in turn, with what it is, why, and the way there.
fn needing(ui: &mut Ui, theme: &Theme, state: &mut GuiState, needs: &[Need]) {
    if needs.is_empty() {
        widgets::body_hint(ui, theme, t("server_settings.overview.nothing"));
        return;
    }
    let mut go = None;
    let wide = ui.available_width() >= 2.0 * contents::narrowest(theme);
    for (i, need) in needs.iter().enumerate() {
        let ground = if i % 2 == 0 { theme.list_row_bg() } else { theme.list_row_alt_bg() };
        let word = |what: &str| {
            let vars: Vec<(&str, &dyn std::fmt::Display)> = need.words.iter().map(|(k, v)| (*k, v as &dyn std::fmt::Display)).collect();
            fill(t_dyn(&format!("server_settings.overview.needs.{}.{what}", need.id)), &vars)
        };
        let ink = match need.level {
            Level::Wrong => theme.danger(),
            Level::Look => theme.warning(),
            Level::Idea => theme.info(),
        };
        let says = |ui: &mut Ui| {
            ui.vertical(|ui| {
                ui.add(egui::Label::new(RichText::new(word("what")).size(theme.font_size_body).color(theme.text_strong())).wrap());
                ui.add(egui::Label::new(RichText::new(word("why")).size(theme.font_size_body).color(theme.text_secondary())).wrap());
            });
        };
        egui::Frame::NONE.fill(ground).inner_margin(theme.spacing_md).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let button = word("go");
            let press = Button::secondary(&button).hint("server_settings.overview.go_hint");
            ui.horizontal(|ui| {
                let side = theme.font_size_title;
                let (at, _) = ui.allocate_exact_size(Vec2::splat(side), egui::Sense::hover());
                if let Some(picture) = icons::named(need.icon) {
                    picture.paint(ui.painter(), Rect::from_center_size(at.center(), Vec2::splat(side)), ink);
                }
                ui.add_space(theme.spacing_sm);
                if !wide {
                    says(ui);
                    return;
                }
                let layout = egui::Layout::right_to_left(egui::Align::Center);
                ui.with_layout(layout, |ui| {
                    if press.show(ui, theme) {
                        go = Some(need);
                    }
                    ui.add_space(theme.spacing_md);
                    ui.with_layout(egui::Layout::top_down(egui::Align::Min), says);
                });
            });
            if !wide && Button::secondary(&button).hint("server_settings.overview.go_hint").show(ui, theme) {
                go = Some(need);
            }
        });
    }
    if let Some(need) = go {
        if let Some(room) = &need.room {
            state.servers.server_settings_channels.chosen = room.clone();
        }
        contents::open_at(state, need.topic, need.at.map(|(part, key)| (part.to_string(), t_dyn(key))));
    }
}

#[cfg(test)]
#[path = "overview_tests.rs"]
mod tests;

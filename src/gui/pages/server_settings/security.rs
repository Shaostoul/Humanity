//! Server settings > Security (2026-12-25). The operator: "So, we'll want a dedicated like security section. Maybe
//! like internal and external protections?"
//!
//! ON TOP one sentence: whether the server is well protected, and whether anything wants a look. UNDER IT two
//! halves: FROM OUTSIDE, what keeps strangers, robots and attacks away, and FROM INSIDE, what those with powers
//! here can do, and somebody who stole a key of theirs. Each line says in plain words how it stands and has one
//! button, or the few choices there are. Which lines there are, in which order, and where each button leads is
//! data ("security" in data/gui/server_settings.json); what a line says is here, by its id ([`now`]).
//!
//! NOTHING IS SET IN TWO PLACES: what has a topic of its own (roles, muted and banned, linked servers) is set
//! there, and the line leads there. Who may join and the protection against attacks are set in their lines, and
//! the protection's exact numbers under "For experts" at the topic's end (flood.rs).
//!
//! The server is asked for all of it when somebody comes here, and once a minute while they stay.

use egui::{Color32, RichText, Ui, Vec2};
use humanity_core::i18n::{t, t_dyn, tf, tn};
use serde_json::{json, Value};

use super::admin_api::{run_action, server_base, time_ago};
use super::topics::{Half, Line};
use super::{contents, flood, joining};
use crate::engine::member_rows;
use crate::gui::theme::Theme;
use crate::gui::widgets::cover_tile::choice_pills;
use crate::gui::widgets::said_row::SaidRow;
use crate::gui::widgets::{self, icons, Button};
use crate::gui::GuiState;
use crate::net::roles::{is_admin_role, is_owner_role};

/// How often the server is asked again while this is shown, in seconds.
const AGAIN_S: f64 = 60.0;
/// What it is asked: actions of its registry that only read.
const READS: [&str; 5] = ["registration.status", "flood.status", "federation.list", "members.powers", "log.recent"];

/// What this topic keeps for as long as the app runs.
#[derive(Debug, Default)]
pub struct Page {
    server: String,
    /// When the server was last asked (egui's clock).
    asked: Option<f64>,
    /// The pass this was last drawn in.
    last_pass: u64,
}

/// How a line stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Level {
    /// As it should be.
    Good,
    /// It wants a look.
    Look,
    /// The server is not protected.
    Bare,
}

/// What a line says now: its words, or, while nothing is known, None or why the server didn't say.
type Now = Result<(Level, String), Option<String>>;

/// What the line called `id` says of the server now. A test holds that every line of the data file has its words.
pub(super) fn now(state: &GuiState, id: &str) -> Now {
    use Level::*;
    let console = &state.servers.admin_console;
    // What an action answered, or why it did not.
    let read = |action: &str, known: Option<&Value>| known.cloned().ok_or_else(|| console.results.get(action).filter(|(ok, _)| !ok).map(|(_, why)| why.clone()));
    match id {
        "joining" => {
            let now = read("registration.status", console.answers.get("registration.status"))?;
            Ok((if joining::closed_itself(&now) { Look } else { Good }, joining::says(&now)))
        }
        "attacks" => {
            let view = read("flood.status", console.flood.as_ref())?;
            Ok(match view["settings"]["attack"].as_str() {
                Some("off") => (Bare, t("server_settings.security.attacks.off").to_string()),
                _ if view["attack"]["on"] == true && view["settings"]["attack"] != "on" => (Look, t("server_settings.security.attacks.awake").to_string()),
                Some("on") => (Good, t("server_settings.security.attacks.on").to_string()),
                _ => (Good, t("server_settings.security.attacks.auto").to_string()),
            })
        }
        "accounts" => {
            let view = read("flood.status", console.flood.as_ref())?;
            let most = view["settings"]["new_accounts_most_per_hour"].as_i64().unwrap_or(0);
            Ok((Good, tn("server_settings.security.accounts.now", most, &[("n", &most)])))
        }
        "files" => {
            let all = state.servers.server_settings.as_ref().ok_or(None)?;
            Ok((Good, t_dyn(&format!("server_settings.security.files.{}", match (all.image_sharing_enabled, all.file_sharing_enabled) {
                (true, true) => "all",
                (true, false) => "pictures",
                (false, true) => "no_pictures",
                (false, false) => "none",
            })).to_string()))
        }
        "kept_out" => {
            if !(state.chat.chat_muted_requested && state.chat.chat_banned_requested) {
                return Err(None);
            }
            let (muted, banned) = (state.chat.chat_muted_users.len() as i64, state.chat.chat_banned_users.len() as i64);
            let mut parts = Vec::new();
            if muted > 0 {
                parts.push(tn("server_settings.security.kept_out.muted", muted, &[("n", &muted)]));
            }
            if banned > 0 {
                parts.push(tn("server_settings.security.kept_out.banned", banned, &[("n", &banned)]));
            }
            Ok((Good, if parts.is_empty() { t("server_settings.security.kept_out.nobody").to_string() } else { parts.join(t("common.list_separator")) }))
        }
        "linked" => {
            let view = read("federation.list", console.federation.as_ref())?;
            let n = view["peers"].as_array().map_or(0, Vec::len) as i64;
            Ok((Good, if n == 0 { t("server_settings.security.linked.none").to_string() } else { tn("server_settings.security.linked.some", n, &[("n", &n)]) }))
        }
        "powers" => {
            read("members.powers", console.answers.get("members.powers"))?;
            let people = member_rows::with_powers(state).unwrap_or_default();
            let owners = people.iter().filter(|p| is_owner_role(&p.role)).count() as i64;
            let admins = people.iter().filter(|p| is_admin_role(&p.role)).count() as i64 - owners;
            let moderators = people.len() as i64 - owners - admins;
            let parts: Vec<String> = [("owners", owners), ("admins", admins), ("moderators", moderators)]
                .into_iter()
                .filter(|(_, n)| *n > 0)
                .map(|(who, n)| match who {
                    "owners" => tn("server_settings.security.powers.owners", n, &[("n", &n)]),
                    "admins" => tn("server_settings.security.powers.admins", n, &[("n", &n)]),
                    _ => tn("server_settings.security.powers.moderators", n, &[("n", &n)]),
                })
                .collect();
            let all = parts.join(t("common.list_separator"));
            // Somebody who can do all their role may, and whom no list of names shows.
            let nameless = people.iter().any(|p| p.name.trim().is_empty());
            Ok(if nameless { (Look, tf("server_settings.security.powers.nameless", &[("all", &all)])) } else { (Good, all) })
        }
        "log" => {
            let none = Value::Null;
            read("log.recent", console.log.is_some().then_some(&none))?;
            let last = console.log.as_ref().and_then(|l| l.first());
            Ok((Good, match last {
                None => t("server_settings.security.log.empty").to_string(),
                Some(e) => tf("server_settings.security.log.last", &[("what", &e["label"].as_str().unwrap_or_default()), ("ago", &time_ago(e["at"].as_i64().unwrap_or(0)))]),
            }))
        }
        "successor" => {
            let list = state.chat.reports.held.list.as_ref().ok_or(None)?;
            Ok(match &list.successor {
                Some(s) => (Good, tf("server_settings.security.successor.named", &[("name", &s.name)])),
                None => (Look, t("server_settings.security.successor.nobody").to_string()),
            })
        }
        _ => Err(None),
    }
}

/// Ask the server: when somebody comes here, and once a minute while they stay.
fn ask(ui: &Ui, state: &mut GuiState, owner: bool) {
    super::ask_who_is_muted(state);
    super::ask_who_is_banned(state);
    let Some(base) = server_base(state) else { return };
    let (now, pass) = (ui.input(|i| i.time), ui.ctx().cumulative_pass_nr());
    let page = &mut state.servers.server_settings_security;
    if page.server != base || pass > page.last_pass + 1 {
        *page = Page { server: base, ..Default::default() };
    }
    page.last_pass = pass;
    ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(AGAIN_S));
    if page.asked.is_some_and(|at| now - at < AGAIN_S) {
        return;
    }
    page.asked = Some(now);
    for action in READS {
        run_action(state, action, json!({}), None);
    }
    if owner {
        crate::engine::held::request_list(state);
    }
}

pub(super) fn draw(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    let role = super::current_user_role(state);
    ask(ui, state, is_owner_role(&role));
    joining::take_answer(state);
    let halves = contents::security(ui.ctx(), state, &role);
    how_it_stands(ui, theme, state, &halves);
    ui.add_space(theme.spacing_md);
    let mut go = None;
    // Beside each other where there is room for two, else under each other.
    if ui.available_width() >= theme.font_size_body * 60.0 {
        ui.spacing_mut().item_spacing.x = theme.spacing_lg;
        ui.columns(halves.len().max(1), |sides| {
            for (side, half) in sides.iter_mut().zip(&halves) {
                go = half_drawn(side, theme, state, half).or(go.take());
            }
        });
    } else {
        for half in &halves {
            go = half_drawn(ui, theme, state, half).or(go.take());
            ui.add_space(theme.spacing_lg);
        }
    }
    if let Some(line) = go {
        if line.id == "powers" {
            // Those with powers only, of everybody.
            state.servers.server_settings_members = super::members::Page::with_powers();
        }
        contents::open_at(state, &line.topic, line.at());
    }
}

/// One sentence for all of it.
fn how_it_stands(ui: &mut Ui, theme: &Theme, state: &GuiState, halves: &[Half]) {
    let all: Vec<Now> = halves.iter().flat_map(|h| &h.lines).map(|l| now(state, &l.id)).collect();
    let bare = all.iter().any(|n| matches!(n, Ok((Level::Bare, _))));
    let why = all.iter().find_map(|n| n.as_ref().err().and_then(Option::as_ref));
    let look = all.iter().filter(|n| matches!(n, Ok((Level::Look, _)))).count() as i64;
    let (icon, ink, words) = if server_base(state).is_none() {
        ("info", theme.text_secondary(), t("server_settings.admin_api.connect_first").to_string())
    } else if bare {
        ("warning", theme.danger(), t("server_settings.security.bare").to_string())
    } else if let Some(why) = why {
        ("info", theme.warning(), tf("server_settings.security.failed", &[("why", why)]))
    } else if all.iter().any(Result::is_err) {
        ("clock", theme.text_secondary(), t("server_settings.security.asking").to_string())
    } else if look > 0 {
        ("shield", theme.success(), tn("server_settings.security.look", look, &[("n", &look)]))
    } else {
        ("shield", theme.success(), t("server_settings.security.well").to_string())
    };
    ui.horizontal(|ui| {
        let line = ui.fonts_mut(|f| f.row_height(&egui::FontId::proportional(theme.font_size_heading)));
        let (at, _) = ui.allocate_exact_size(Vec2::splat(line), egui::Sense::hover());
        if let Some(picture) = icons::named(icon) {
            picture.paint(ui.painter(), at.shrink(line * 0.05), ink);
        }
        ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_heading).color(ink)).wrap());
    });
}

/// One half: its name, what it is about, and its lines. The line whose button was pressed.
fn half_drawn(ui: &mut Ui, theme: &Theme, state: &mut GuiState, half: &Half) -> Option<Line> {
    widgets::subsection_label(ui, theme, half.name());
    widgets::body_hint(ui, theme, half.about());
    ui.add_space(theme.spacing_sm);
    let mut go = None;
    ui.spacing_mut().item_spacing.y = theme.spacing_xs;
    for (i, line) in half.lines.iter().enumerate() {
        let now = now(state, &line.id);
        let level = now.as_ref().map_or(Level::Good, |(level, _)| *level);
        let ink = match level {
            Level::Good => theme.info(),
            Level::Look => theme.warning(),
            Level::Bare => theme.danger(),
        };
        let (words, now_ink): (String, Color32) = match now {
            Ok((level, words)) => (words, if level == Level::Good { theme.text_secondary() } else { ink }),
            Err(None) => (t("common.loading").to_string(), theme.text_muted()),
            Err(Some(why)) => (why, theme.warning()),
        };
        let button = (!line.topic.is_empty()).then(|| (line.go(), "server_settings.overview.go_hint"));
        let row = SaidRow { icon: &line.icon, ink, name: line.name(), now: &words, now_ink, edge: level > Level::Good, second: i % 2 == 1, button };
        if row.show(ui, theme, |ui| choices(ui, theme, state, &line.id)) {
            go = Some(line.clone());
        }
    }
    go
}

/// The few choices of a line that is set right here, the one that holds now marked.
fn choices(ui: &mut Ui, theme: &Theme, state: &mut GuiState, id: &str) {
    match id {
        "joining" => joining::choice(ui, theme, state),
        "attacks" => flood::choice(ui, theme, state),
        _ => {}
    }
}

/// Two or three choices under a line's words; the place of the one pressed, when it is another.
pub(super) fn pills<const N: usize>(ui: &mut Ui, theme: &Theme, chosen: usize, names: [&'static str; N], hints: [&'static str; N]) -> Option<usize> {
    ui.add_space(theme.spacing_xs);
    let names = names.map(|n| t_dyn(n).to_string());
    ui.horizontal_wrapped(|ui| choice_pills(ui, theme, &names, chosen, &hints.map(t_dyn))).inner.filter(|i| *i != chosen)
}

/// The line and its button in another topic, for what is set here.
pub(super) fn leads_here(ui: &mut Ui, theme: &Theme, state: &mut GuiState, words: &str, button: &str, setting: &'static str) {
    ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_body).color(theme.text_primary())).wrap());
    ui.add_space(theme.spacing_xs);
    if Button::secondary(button).hint("server_settings.overview.go_hint").show(ui, theme) {
        contents::open_at(state, "security", Some(("security".to_string(), t(setting))));
    }
}

#[cfg(test)]
#[path = "security_tests.rs"]
mod tests;

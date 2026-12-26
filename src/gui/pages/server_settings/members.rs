//! Server settings > Members (2026-12-25): LEFT everybody this server has, with their round picture, their name in
//! their own colour and what they are here; RIGHT the one picked, and what whoever looks may do about them, each
//! with a sentence of what happens. The operator: "Just gotta make it tech illiterate friendly is the main thing."
//!
//! Until then a name was typed into a box, a dozen buttons under it acted on whoever was called that, a table of
//! everybody stood below them, and what came of a press was said in the chat.
//!
//! NOBODY IS PICKED UNTIL SOMEBODY IS PRESSED, so no press lands on whoever happens to be first. Until then the right
//! side says what can be done there, which is also where "Find a setting" leads.
//!
//! WHAT IS DONE runs through the server's action registry (`members.*`, src/relay/admin/members.rs), which checks it
//! again; the answer stands under the topic (doing.rs). What would only be refused is not offered: nothing to
//! yourself, to the owner or to one of the server's own helpers, and to an admin only by an admin.
//!
//! WHO HAS POWERS HERE, for admins: the list can show only those (`members.powers`), where Security leads. A key
//! that nobody goes by the name of any more is in it too, as what it may do is not gone with its name.

use egui::{pos2, Rect, RichText, ScrollArea, Ui, Vec2};
use humanity_core::i18n::{t, tf, tn};
use humanity_protocol::names::folded;
use serde_json::json;

use super::{admin_erase, contents, doing, roles};
use crate::engine::member_rows::{self, Row};
use crate::gui::pages::chat::person_color;
use crate::gui::theme::Theme;
use crate::gui::widgets::ask_first::{self, Ask};
use crate::gui::widgets::contents_list::{self, Did, Group, Rows};
use crate::gui::widgets::panes::{self, Arrange};
use crate::gui::widgets::{self, emoji, finder, icons, Button, Hint as _};
use crate::gui::GuiState;
use crate::net::roles::{is_admin_role, is_owner_role};

/// The part's name in data/gui/server_settings.json.
const PART: &str = "members";
/// The two panes' shares of the room.
const SHARES: [f32; 2] = [0.4, 0.6];
/// The next hundred are asked for this many rows before the end.
const AHEAD: usize = 20;

/// What this part keeps for as long as the app runs.
#[derive(Debug, Clone, Default)]
pub struct Page {
    /// Whoever was picked, as the list last had them: a search that no longer finds them leaves them shown.
    pub(crate) picked: Option<Row>,
    /// Only those with powers are listed (an admin's choice).
    powers: bool,
    /// In a window too narrow for both sides: what can be done is shown, though nobody is picked.
    about: bool,
    /// The panes' shares, once a drag moved them.
    shares: Vec<f32>,
}

impl Page {
    /// Those with powers here, and nobody picked: what Security's button opens.
    pub(crate) fn with_powers() -> Page {
        Page { powers: true, ..Default::default() }
    }
}

/// What somebody is called here, for a key nobody goes by the name of too.
fn called(who: &Row) -> &str {
    if who.name.is_empty() { t("server_settings.kept_out.no_name") } else { &who.name }
}

pub(super) fn draw(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    super::ask_who_is_muted(state);
    // The erase sent and not answered yet, or the server's receipt (admin_erase.rs).
    admin_erase::draw_receipt(ui, theme, state);
    let search = state.identity.admin_erase.member_search.clone();
    let found = if with_powers(state) {
        let all = member_rows::with_powers(state);
        // Whoever has none any more leaves the list, and the page.
        let page = &mut state.servers.server_settings_members;
        page.picked.take_if(|p| all.as_ref().is_some_and(|all| all.iter().all(|r| r.id != p.id)));
        let wanted = folded(&search);
        all.unwrap_or_default().into_iter().filter(|r| folded(called(r)).contains(&wanted)).collect()
    } else {
        member_rows::shows(state, &search);
        member_rows::listed(state, &search)
    };
    // A setting somebody goes to is on the right, unless it is the search itself.
    let going = contents::going_to(state, PART).map(|name| name != t("server_settings.members.find"));
    let page = &mut state.servers.server_settings_members;
    if going == Some(false) {
        page.picked = None;
    }
    page.about = going.unwrap_or(page.about);
    if let Some(now) = page.picked.as_ref().and_then(|p| found.iter().find(|r| r.id == p.id)) {
        page.picked = Some(now.clone());
    }
    let (picked, about) = (page.picked.clone(), page.about);
    let least = contents::narrowest(theme);
    if ui.available_width() >= 2.0 * least + theme.spacing_md {
        let mut shares = panes::checked(&state.servers.server_settings_members.shares, &SHARES);
        let moved = panes::show(ui, theme, egui::Id::unique("server_settings_member_panes"), Arrange::Across, &mut shares, &SHARES, least, |ui, i, _| match i {
            0 => list_pane(ui, theme, state, &search, &found, picked.as_ref()),
            _ => details(ui, theme, state, picked.as_ref()),
        });
        if moved.changed {
            state.servers.server_settings_members.shares = shares;
        }
    } else if picked.is_some() || about {
        if Button::ghost(t("server_settings.members.all")).hint("server_settings.members.all_hint").show(ui, theme) {
            let page = &mut state.servers.server_settings_members;
            page.picked = None;
            page.about = false;
        }
        details(ui, theme, state, picked.as_ref());
    } else {
        list_pane(ui, theme, state, &search, &found, None);
    }
}

/// Whether only those with powers are listed now.
fn with_powers(state: &GuiState) -> bool {
    state.servers.server_settings_members.powers && is_admin_role(&super::current_user_role(state))
}

// ── The list ────────────────────────────────────────────────────────────────

fn list_pane(ui: &mut Ui, theme: &Theme, state: &mut GuiState, search: &str, found: &[Row], picked: Option<&Row>) {
    let name = t("server_settings.members.find");
    let mut typed = search.to_string();
    let field = ui.add(egui::TextEdit::singleline(&mut typed).desired_width(ui.available_width()).hint_text(name));
    let field = field.called(name).hint("server_settings.members.find_hint");
    finder::note(ui, name, field.rect);
    if typed != search {
        state.identity.admin_erase.member_search = typed;
    }
    let powers = with_powers(state);
    if is_admin_role(&super::current_user_role(state)) {
        let names = [t("server_settings.members.everybody").to_string(), t("server_settings.members.powers").to_string()];
        let hints = [t("server_settings.members.everybody_hint"), t("server_settings.members.powers_hint")];
        if let Some(i) = ui.horizontal_wrapped(|ui| widgets::cover_tile::choice_pills(ui, theme, &names, usize::from(powers), &hints)).inner {
            state.servers.server_settings_members.powers = i == 1;
        }
    }
    if powers {
        widgets::body_hint(ui, theme, t("server_settings.members.powers_about"));
        if doing::known(ui, theme, state, "members.powers").is_none() {
            return;
        }
    } else {
        let (total, here) = member_rows::counts(state);
        widgets::body_hint(ui, theme, &tn("server_settings.members.count", total as i64, &[("here", &here)]));
    }
    ui.add_space(theme.spacing_xs);
    if found.is_empty() {
        let words = if !powers && member_rows::waiting(state, search) {
            t("common.loading")
        } else if search.trim().is_empty() {
            t("server_settings.members.none_yet")
        } else {
            t("server_settings.members.none_found")
        };
        widgets::body_hint(ui, theme, words);
        return;
    }
    let chosen = picked.and_then(|p| found.iter().position(|r| r.id == p.id)).map(|r| (0, r));
    let tall = (theme.font_size_body + theme.font_size_small + theme.spacing_md * 2.0).round();
    let end_near = std::cell::Cell::new(false);
    let did = contents_list::show(
        ui,
        theme,
        "server_settings_member_list",
        state.prefs.settings.reduce_motion,
        &[Group { title: "", rows: found.len(), open: true, folds: false, empty: "", tint: None }],
        chosen,
        false,
        Rows { tall: Some(tall), banded: true, drags: false },
        |_, r| called(&found[r]).to_string(),
        |_, r| tf("server_settings.members.row_hint", &[("name", &called(&found[r]))]),
        |ui, rect, _, r| {
            end_near.set(end_near.get() || r + AHEAD >= found.len());
            row(ui, theme, state, rect, &found[r]);
        },
    );
    if !powers && end_near.get() && member_rows::more(state) {
        member_rows::end_shown(state);
    }
    for d in did {
        if let Did::Pick(_, r) | Did::Open(_, r) = d {
            state.servers.server_settings_members.picked = Some(found[r].clone());
            state.servers.server_settings_confirm_action = None;
            state.servers.server_settings_status.clear();
        }
    }
}

/// A person's round picture, filling `rect`: their first letter on their own colour (none: one of the server's helpers).
pub(super) fn picture(ui: &Ui, theme: &Theme, rect: Rect, hue: Option<u16>, name: &str) {
    let own = hue.map_or(theme.text_muted(), |h| theme.people().picture(h));
    ui.painter().circle_filled(rect.center(), rect.width() / 2.0, own);
    let first = name.chars().next().unwrap_or('?').to_uppercase().to_string();
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, first, egui::FontId::proportional(rect.width() * 0.5), Theme::ink_on(own));
}

/// "Moderator, here now, muted".
fn about(state: &GuiState, who: &Row) -> String {
    let mut said = vec![roles::name_of(&state.chat.chat_roles, &who.role)];
    said.push(t(if who.status == "offline" { "server_settings.members.away" } else { "server_settings.members.here" }).to_string());
    if muted(state, who) {
        said.push(t("server_settings.members.muted").to_string());
    }
    said.join(t("common.list_separator"))
}

/// One row: the picture with a dot for whoever is here, the name in the person's own colour, and under it what they
/// are here; a mark at the end of whoever is muted.
fn row(ui: &mut Ui, theme: &Theme, state: &GuiState, rect: Rect, who: &Row) {
    let side = (rect.height() - theme.spacing_sm * 2.0).max(0.0);
    let round = Rect::from_center_size(pos2(rect.left() + side / 2.0, rect.center().y), Vec2::splat(side));
    let hue = person_color::hue_of_row(&who.id, &who.key, who.bot);
    picture(ui, theme, round, hue, called(who));
    if who.status != "offline" {
        let r = theme.status_dot_size / 2.0;
        let at = round.right_bottom() - Vec2::splat(r);
        ui.painter().circle_filled(at, r + 1.5, theme.bg_panel());
        ui.painter().circle_filled(at, r, theme.success());
    }
    let mut end = rect.right();
    if muted(state, who) {
        let mark = Rect::from_center_size(pos2(end - side / 4.0, rect.center().y), Vec2::splat(side / 2.0));
        if let Some(icon) = icons::named("block") {
            icon.paint(ui.painter(), mark, theme.warning());
        }
        end = mark.left() - theme.spacing_sm;
    }
    let left = round.right() + theme.spacing_md;
    let own = hue.map_or(theme.text_primary(), |h| theme.people().name(h));
    let apart = (theme.font_size_body + theme.font_size_small) / 2.0 * 0.62;
    for (words, size, ink, y) in [(called(who).to_string(), theme.font_size_body, own, -apart), (about(state, who), theme.font_size_small, theme.text_secondary(), apart)] {
        let mut job = egui::text::LayoutJob::simple_singleline(words, egui::FontId::proportional(size), ink);
        job.wrap = egui::text::TextWrapping::truncate_at_width((end - left).max(0.0));
        let (words, pictures) = emoji::layout(ui.ctx(), job);
        let at = pos2(left, rect.center().y + y - words.size().y / 2.0);
        ui.painter().galley(at, words.clone(), ink);
        emoji::paint(ui.painter(), at, &words, &pictures);
    }
}

// ── What they are here ──────────────────────────────────────────────────────

fn muted(state: &GuiState, who: &Row) -> bool {
    state.chat.chat_muted_users.iter().any(|m| member_rows::id_of(&m.public_key) == who.id)
}

fn out_of_the_game(state: &GuiState, who: &Row) -> bool {
    state.servers.game_bans.iter().any(|b| member_rows::id_of(&b.public_key) == who.id)
}

// ── The one picked ──────────────────────────────────────────────────────────

fn details(ui: &mut Ui, theme: &Theme, state: &mut GuiState, picked: Option<&Row>) {
    let salt = format!("server_settings_member_{}", picked.map_or("", |p| p.id.as_str()));
    let still = state.prefs.settings.reduce_motion;
    widgets::fling::vertical(ui, &salt, still, ScrollArea::vertical().auto_shrink([false, false]), |ui| {
        let admin = is_admin_role(&super::current_user_role(state));
        match picked {
            None => nobody_yet(ui, theme, admin),
            Some(who) => person(ui, theme, state, who, admin),
        }
        ui.add_space(theme.spacing_md);
    });
}

/// Nobody is picked: how to begin, and what can be done then, by the names it has there.
fn nobody_yet(ui: &mut Ui, theme: &Theme, admin: bool) {
    widgets::subsection_label(ui, theme, t("server_settings.members.pick"));
    widgets::body_hint(ui, theme, t("server_settings.members.pick_more"));
    ui.add_space(theme.spacing_md);
    let all = [
        (false, t("server_settings.members.write"), "server_settings.members.write_about"),
        (true, t("server_settings.members.play"), "server_settings.members.play_about"),
        (false, t("server_settings.members.out"), "server_settings.members.out_about"),
        (true, t("server_settings.members.role"), "server_settings.members.role_about"),
        (true, t("server_settings.members.ban"), "server_settings.members.ban_about"),
        (true, t("server_settings.members.free_name"), "server_settings.members.free_name_about"),
        (true, crate::net::admin_erase::action_label(), "server_settings.members.erase_about"),
    ];
    for (_, name, about) in all.into_iter().filter(|(admins, ..)| admin || !admins) {
        let said = ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = theme.spacing_xs;
            ui.add(egui::Label::new(RichText::new(name).size(theme.font_size_body).color(theme.text_primary())).wrap());
            widgets::body_hint(ui, theme, humanity_core::i18n::t_dyn(about));
        });
        finder::note(ui, name, said.response.rect);
        ui.add_space(theme.spacing_sm);
    }
}

fn person(ui: &mut Ui, theme: &Theme, state: &mut GuiState, who: &Row, admin: bool) {
    ui.horizontal(|ui| {
        let (at, _) = ui.allocate_exact_size(Vec2::splat(theme.font_size_title * 2.0), egui::Sense::hover());
        picture(ui, theme, at, person_color::hue_of_row(&who.id, &who.key, who.bot), called(who));
        ui.add_space(theme.spacing_sm);
        ui.vertical(|ui| {
            ui.add(emoji::Label::new(RichText::new(called(who)).size(theme.font_size_heading).color(theme.text_strong())).wrap());
            widgets::body_hint(ui, theme, &about(state, who));
        });
    });
    ui.add_space(theme.spacing_md);
    let me = member_rows::id_of(&state.profile.profile_public_key) == who.id;
    let why_not = if me {
        "server_settings.members.is_you"
    } else if who.bot {
        "server_settings.members.is_helper"
    } else if is_owner_role(&who.role) {
        "server_settings.members.is_owner"
    } else if !admin && is_admin_role(&who.role) {
        "server_settings.members.is_admin"
    } else if who.name.is_empty() {
        // What is done by a name can't be done to them; their role is, by their code.
        widgets::body_hint(ui, theme, t("server_settings.members.nameless"));
        ui.add_space(theme.spacing_md);
        what_they_are(ui, theme, state, who);
        code(ui, theme, who);
        return;
    } else {
        writes(ui, theme, state, who);
        if admin {
            plays(ui, theme, state, who);
            what_they_are(ui, theme, state, who);
        }
        taken_out(ui, theme, state, who);
        if admin {
            for_good(ui, theme, state, who);
        }
        code(ui, theme, who);
        return;
    };
    widgets::body_hint(ui, theme, humanity_core::i18n::t_dyn(why_not));
    code(ui, theme, who);
}

/// Whether they can write, as a switch that says which.
fn writes(ui: &mut Ui, theme: &Theme, state: &mut GuiState, who: &Row) {
    let now = !muted(state, who);
    let mut can = now;
    let name = t("server_settings.members.write");
    let (on, off) = (t("server_settings.members.write_on"), t("server_settings.members.write_off"));
    if widgets::with_hint(ui, "server_settings.members.write_hint", |ui| widgets::said_switch(ui, theme, name, &mut can, on, off)) {
        let (action, done) = if can { ("members.unmute", "server_settings.members.unmuted") } else { ("members.mute", "server_settings.members.now_muted") };
        act(state, action, json!({ "name": who.name }), done, &who.name);
    }
    ui.add_space(theme.spacing_lg);
}

/// Whether they can come aboard and play, the same. Never the chat: writing and playing are two switches (the operator,
/// 2026-06-16: "Bans for characters shouldn't ban users from chat").
fn plays(ui: &mut Ui, theme: &Theme, state: &mut GuiState, who: &Row) {
    super::ask_who_is_out_of_the_game(state);
    let mut can = !out_of_the_game(state, who);
    let name = t("server_settings.members.play");
    let (on, off) = (t("server_settings.members.play_on"), t("server_settings.members.play_off"));
    if widgets::with_hint(ui, "server_settings.members.play_hint", |ui| widgets::said_switch(ui, theme, name, &mut can, on, off)) {
        let (action, done) = if can { ("members.game_unban", "server_settings.members.plays_again") } else { ("members.game_ban", "server_settings.members.now_not_playing") };
        act(state, action, json!({ "name": who.name }), done, &who.name);
    }
    ui.add_space(theme.spacing_lg);
}

/// Their role, one of the server's, and what the one they have means.
fn what_they_are(ui: &mut Ui, theme: &Theme, state: &mut GuiState, who: &Row) {
    widgets::subsection_label(ui, theme, t("server_settings.members.role"));
    let all = state.chat.chat_roles.clone();
    if all.is_empty() {
        widgets::body_hint(ui, theme, t("server_settings.page.roles_waiting"));
        ui.add_space(theme.spacing_lg);
        return;
    }
    let now = roles::id_of(&who.role);
    let at = all.iter().position(|r| r.id == now).unwrap_or(usize::MAX);
    let names: Vec<String> = all.iter().map(|r| roles::name_of(&all, &r.id)).collect();
    let hints = vec![t("server_settings.members.role_hint"); all.len()];
    let pressed = ui.horizontal_wrapped(|ui| widgets::cover_tile::choice_pills(ui, theme, &names, at, &hints)).inner;
    let means = roles::means(&now);
    widgets::body_hint(ui, theme, means);
    let asks = format!("admin:{}", who.id);
    if let Some(to) = pressed.filter(|i| *i != at).map(|i| &all[i]) {
        if is_admin_role(&to.id) {
            // Somebody who can do everything here: asked first.
            state.servers.server_settings_confirm_action = Some(asks.clone());
        } else {
            give(state, who, &to.id, &roles::name_of(&all, &to.id));
        }
    }
    if state.servers.server_settings_confirm_action.as_ref() == Some(&asks) {
        ui.add_space(theme.spacing_sm);
        let lost = tf("server_settings.members.admin_sure", &[("name", &called(who))]);
        let ask = Ask { id: &asks, button: "", hint: "", lost: &lost, yes: t("server_settings.members.admin_yes") };
        if ask_first::show(ui, theme, &mut state.servers.server_settings_confirm_action, ask) {
            give(state, who, "admin", &roles::name_of(&all, "admin"));
        }
    }
    ui.add_space(theme.spacing_lg);
}

/// Give them `role`, which is called `named`.
fn give(state: &mut GuiState, who: &Row, role: &str, named: &str) {
    let done = tf("server_settings.members.role_given", &[("name", &called(who)), ("role", &named)]);
    let name = if who.name.is_empty() { &who.id } else { &who.name };
    doing::run(state, "members.role", json!({ "name": name, "role": role }), move |_| done.clone());
}

/// Out of the chat for now.
fn taken_out(ui: &mut Ui, theme: &Theme, state: &mut GuiState, who: &Row) {
    let name = t("server_settings.members.out");
    widgets::subsection_label(ui, theme, name);
    widgets::body_hint(ui, theme, t("server_settings.members.out_about"));
    ui.add_space(theme.spacing_xs);
    if Button::secondary(t("server_settings.members.out_now")).hint("server_settings.members.out_hint").show(ui, theme) {
        act(state, "members.kick", json!({ "name": who.name }), "server_settings.members.taken_out", &who.name);
    }
    ui.add_space(theme.spacing_lg);
}

/// Apart from the rest: what somebody would be sorry to have pressed by mistake.
fn for_good(ui: &mut Ui, theme: &Theme, state: &mut GuiState, who: &Row) {
    ui.separator();
    ui.add_space(theme.spacing_md);
    let named = |key: &'static str| tf(key, &[("name", &who.name)]);
    let asks = [
        ("ban", "members.ban", "server_settings.members.ban", "server_settings.members.ban_about", "server_settings.members.ban_hint", "server_settings.members.ban_sure", "server_settings.members.ban_yes", "server_settings.members.banned"),
        (
            "name",
            "members.name_release",
            "server_settings.members.free_name",
            "server_settings.members.free_name_about",
            "server_settings.members.free_name_hint",
            "server_settings.members.free_name_sure",
            "server_settings.members.free_name_yes",
            "server_settings.members.name_freed",
        ),
    ];
    for (what, action, name, about, hint, sure, yes, done) in asks {
        widgets::body_hint(ui, theme, humanity_core::i18n::t_dyn(about));
        ui.add_space(theme.spacing_xs);
        let (id, button, lost) = (format!("{what}:{}", who.id), humanity_core::i18n::t_dyn(name), named(sure));
        let ask = Ask { id: &id, button, hint, lost: &lost, yes: humanity_core::i18n::t_dyn(yes) };
        if ask_first::show(ui, theme, &mut state.servers.server_settings_confirm_action, ask) {
            act(state, action, json!({ "name": who.name }), done, &who.name);
        }
        ui.add_space(theme.spacing_lg);
    }
    if admin_erase::offered(state, who) {
        widgets::body_hint(ui, theme, t("server_settings.members.erase_about"));
        ui.add_space(theme.spacing_xs);
        admin_erase::draw_action(ui, theme, state, who);
        ui.add_space(theme.spacing_lg);
    }
}

/// The letters the server knows them by: what tells two people with names alike apart.
fn code(ui: &mut Ui, theme: &Theme, who: &Row) {
    ui.add_space(theme.spacing_sm);
    let words = tf("server_settings.members.code", &[("code", &who.id)]);
    ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(theme.text_muted())).wrap()).hint("server_settings.members.code_hint");
}

/// Run `action` about `name`, and say `done` (a key with `{{name}}`) once the server has done it.
fn act(state: &mut GuiState, action: &'static str, inputs: serde_json::Value, done: &'static str, name: &str) {
    let words = tf(done, &[("name", &name)]);
    doing::run(state, action, inputs, move |_| words.clone());
}

#[cfg(test)]
#[path = "members_tests.rs"]
mod tests;

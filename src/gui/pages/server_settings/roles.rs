//! Server settings > Roles (2026-12-25): what people may do here. LEFT the whole server, whose switches count for
//! everybody, and under it every role; RIGHT the one chosen: a switch for each thing that says in words what it
//! means for people now, a few numbers, and, apart, Delete, which asks first. The operator: "Just gotta make it tech
//! illiterate friendly is the main thing."
//!
//! Until then the page was one table of thirteen columns, a check mark in each box and "Server master" as its top
//! row, with a second table of upload limits under it.
//!
//! BOTH HAVE TO BE ON: a role's switch that is on says so when the whole server's is off.
//!
//! A NEW ROLE has a name, a colour and one of the server's roles to start from; the id the server knows it by is made
//! of the name (docs/design/roles-system.md).
//!
//! WHAT THE SERVER IS TOLD: a Save is one `role_upsert`, the whole role; the whole server's switches are four of its
//! settings (settings_draft.rs `MASTER`). What is saved is shown here at once, and the server's list, which every
//! app gets, has it a moment later.

use egui::{pos2, Rect, RichText, ScrollArea, Ui, Vec2};
use humanity_core::i18n::{t, t_dyn, tf};

use super::numbers::{self, Number};
use super::{contents, role_limits, settings_draft};
use crate::gui::areas::servers::StatusLine;
use crate::gui::theme::Theme;
use crate::gui::widgets::ask_first::{self, Ask};
use crate::gui::widgets::contents_list::{self, Did, Group, Rows};
use crate::gui::widgets::panes::{self, Arrange};
use crate::gui::widgets::save_row::{self, Hints, Pressed};
use crate::gui::widgets::tint_section::{self, Tint};
use crate::gui::widgets::{self, icons, role_badge, Button, Hint as _};
use crate::gui::GuiState;
use crate::net::roles::is_staff_role;
use crate::relay::storage::{RoleDef, ServerSettings};

/// The part's name in data/gui/server_settings.json.
const PART: &str = "roles";
/// The two panes' shares of the room.
const SHARES: [f32; 2] = [0.4, 0.6];
/// The role of whoever has none.
pub(super) const PLAIN: &str = "unverified";
/// The names a fresh server gives the roles it is made with (relay/storage/mod.rs): this app has its own word for
/// each, in the person's language, until an admin gives it another name.
const SEEDED: [(&str, &str); 5] = [(PLAIN, "Unverified"), ("verified", "Verified"), ("donor", "Donor"), ("mod", "Moderator"), ("admin", "Admin")];

/// What the right side shows.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) enum Shown {
    /// The switches of the whole server.
    #[default]
    Server,
    Role(String),
    /// The boxes for a new role.
    New,
}

/// What this part keeps for as long as the app runs.
#[derive(Debug, Clone, Default)]
pub struct Page {
    /// None until something was pressed: the whole server, or in a narrow window the list.
    pub(crate) shown: Option<Shown>,
    /// The role just asked for: shown as soon as the server has made it.
    made: String,
    /// The role a new one starts from.
    like: String,
    /// What the last Save changed, as it was before.
    before: Option<RoleDef>,
    /// The upload limits are open.
    experts: bool,
    /// The panes' shares, once a drag moved them.
    shares: Vec<f32>,
}

// ── What a role may do ──────────────────────────────────────────────────────

/// One thing a role may do: the start of its words' keys (`.name`, `.on`, `.off`, `_hint`), its switch in a role, and
/// the whole server's switch over it.
struct May {
    key: &'static str,
    role: fn(&mut RoleDef) -> &mut bool,
    server: Option<fn(&mut ServerSettings) -> &mut bool>,
}

const MAY: [May; 6] = [
    May { key: "send", role: |r| &mut r.can_upload, server: None },
    May { key: "pictures", role: |r| &mut r.can_image_share, server: Some(|s| &mut s.image_sharing_enabled) },
    May { key: "files", role: |r| &mut r.can_file_share, server: Some(|s| &mut s.file_sharing_enabled) },
    May { key: "calls", role: |r| &mut r.can_voice, server: Some(|s| &mut s.voice_channels_enabled) },
    May { key: "live", role: |r| &mut r.can_stream, server: Some(|s| &mut s.video_streaming_enabled) },
    May { key: "ship", role: |r| &mut r.can_edit_ship, server: None },
];

impl May {
    fn word(&self, what: &str) -> &'static str {
        t_dyn(&format!("server_settings.roles.may.{}.{what}", self.key))
    }

    /// Why a role's switch that is on lets nobody do it now: the whole server's is off, or, for pictures and files,
    /// the role may send nothing at all.
    fn held_back(&self, role: &RoleDef, server: Option<&mut ServerSettings>) -> Option<&'static str> {
        let sends = matches!(self.key, "pictures" | "files");
        if self.server.zip(server).is_some_and(|(of, s)| !*of(s)) {
            Some(t("server_settings.roles.not_here"))
        } else {
            (sends && !role.can_upload).then(|| t("server_settings.roles.not_sending"))
        }
    }
}

/// The numbers a role has that anybody may want to change; its upload limits are role_limits.rs.
const NUMBERS: [(Number, fn(&mut RoleDef) -> &mut i64, (i64, i64)); 3] = [
    (Number { field: "max_chars", label: "server_settings.roles.longest", hint: "server_settings.roles.longest_hint", unit: "server_settings.channels.longest_unit", zero: "" }, |r| &mut r.max_chars, (1, 1_000_000)),
    (Number { field: "max_upload_mb", label: "server_settings.roles.biggest", hint: "server_settings.roles.biggest_hint", unit: "server_settings.roles.mb", zero: "" }, |r| &mut r.max_upload_mb, (1, 10_000)),
    (Number { field: "max_uploads_kept", label: "server_settings.roles.kept", hint: "server_settings.roles.kept_hint", unit: "server_settings.roles.kept_unit", zero: "" }, |r| &mut r.max_uploads_kept, (1, 1_000)),
];

/// The id of `role` in the server's list: whoever has none is there under [`PLAIN`].
pub(super) fn id_of(role: &str) -> String {
    match role.trim().to_lowercase().as_str() {
        "" | "member" | "user" | "muted" | PLAIN => PLAIN.to_string(),
        "moderator" => "mod".to_string(),
        other => other.to_string(),
    }
}

/// What a role is called: as the server's admins named it, else this app's own word for it.
pub(super) fn name_of(roles: &[RoleDef], role: &str) -> String {
    let id = id_of(role);
    let named = roles.iter().find(|r| r.id == id).map(|r| r.label.trim()).filter(|l| !l.is_empty());
    match named {
        Some(own) if !SEEDED.contains(&(id.as_str(), own)) => own.to_string(),
        _ => match id.as_str() {
            PLAIN => t("server_settings.page.role_member").to_string(),
            "owner" => t("server_settings.page.role_owner").to_string(),
            "admin" => t("server_settings.page.role_admin").to_string(),
            "mod" => t("server_settings.page.role_moderator").to_string(),
            "verified" => t("server_settings.roles.verified").to_string(),
            "donor" => t("server_settings.roles.donor").to_string(),
            other => other.to_string(),
        },
    }
}

/// Who has the role `id`, in a sentence that stands under its name.
pub(super) fn means(id: &str) -> &'static str {
    match id {
        PLAIN => t("server_settings.members.role_plain"),
        "verified" => t("server_settings.roles.means.verified"),
        "donor" => t("server_settings.roles.means.donor"),
        "mod" => t("server_settings.roles.means.moderator"),
        "admin" => t("server_settings.roles.means.admin"),
        _ => t("server_settings.roles.means.own"),
    }
}

// ── The page ────────────────────────────────────────────────────────────────

pub(super) fn draw(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    let roles = state.chat.chat_roles.clone();
    let page = &mut state.servers.server_settings_roles;
    if !page.made.is_empty() && roles.iter().any(|r| r.id == page.made) {
        page.shown = Some(Shown::Role(std::mem::take(&mut page.made)));
    }
    // One that is gone meanwhile.
    page.shown.take_if(|s| matches!(s, Shown::Role(id) if !roles.iter().any(|r| r.id == *id)));
    // A setting somebody went to is a role's, whichever: the first that has it will do.
    if let Some(name) = contents::going_to(state, PART).map(str::to_string) {
        let page = &mut state.servers.server_settings_roles;
        if name == t("server_settings.roles.whole") || name == t("server_settings.roles.new") {
            // Both stand in the list, whatever the window.
            page.shown = None;
        } else if name == t("server_settings.roles.name") || name == t("server_settings.roles.color") {
            // Only a role this server made has them, and a new one.
            let own = |r: &&RoleDef| !r.built_in;
            let here = roles.iter().filter(own).any(|r| page.shown == Some(Shown::Role(r.id.clone())));
            if !here {
                page.shown = Some(roles.iter().find(own).map_or(Shown::New, |r| Shown::Role(r.id.clone())));
            }
        } else if !matches!(page.shown, Some(Shown::Role(_))) {
            page.shown = roles.first().map(|r| Shown::Role(r.id.clone()));
        }
        if role_limits::NUMBERS.iter().any(|(n, ..)| t(n.label) == name) {
            page.experts = true;
        }
    }
    let least = contents::narrowest(theme);
    let shown = state.servers.server_settings_roles.shown.clone();
    if ui.available_width() >= 2.0 * least + theme.spacing_md {
        let shown = shown.unwrap_or_default();
        let mut shares = panes::checked(&state.servers.server_settings_roles.shares, &SHARES);
        let moved = panes::show(ui, theme, egui::Id::unique("server_settings_role_panes"), Arrange::Across, &mut shares, &SHARES, least, |ui, i, _| match i {
            0 => list_pane(ui, theme, state, &roles, Some(&shown)),
            _ => details(ui, theme, state, &roles, &shown),
        });
        if moved.changed {
            state.servers.server_settings_roles.shares = shares;
        }
    } else if let Some(shown) = shown {
        if Button::ghost(t("server_settings.roles.all")).hint("server_settings.roles.all_hint").show(ui, theme) {
            state.servers.server_settings_roles.shown = None;
        }
        details(ui, theme, state, &roles, &shown);
    } else {
        list_pane(ui, theme, state, &roles, None);
    }
}

fn list_pane(ui: &mut Ui, theme: &Theme, state: &mut GuiState, roles: &[RoleDef], shown: Option<&Shown>) {
    if Button::primary(t("server_settings.roles.new")).hint("server_settings.roles.new_hint").full_width().disabled(roles.is_empty()).show(ui, theme) {
        state.servers.server_settings_roles.shown = Some(Shown::New);
    }
    ui.add_space(theme.spacing_sm);
    let groups = [
        Group { title: "", rows: 1, open: true, folds: false, empty: "", tint: Some(Tint::Blue) },
        Group { title: t("server_settings.roles.title"), rows: roles.len(), open: true, folds: false, empty: t("server_settings.page.roles_waiting"), tint: Some(Tint::Blue) },
    ];
    let chosen = match shown {
        Some(Shown::Server) => Some((0, 0)),
        Some(Shown::Role(id)) => roles.iter().position(|r| r.id == *id).map(|r| (1, r)),
        _ => None,
    };
    let tall = (theme.font_size_body + theme.font_size_small + theme.spacing_md * 2.0).round();
    let did = contents_list::show(
        ui,
        theme,
        "server_settings_role_list",
        state.prefs.settings.reduce_motion,
        &groups,
        chosen,
        false,
        Rows { tall: Some(tall), banded: true, drags: false },
        |g, r| if g == 0 { t("server_settings.roles.whole").to_string() } else { name_of(roles, &roles[r].id) },
        |g, r| if g == 0 { t("server_settings.roles.whole_about").to_string() } else { means(&roles[r].id).to_string() },
        |ui, rect, g, r| row(ui, theme, state, rect, (g > 0).then(|| &roles[r]), roles),
    );
    for d in did {
        if let Did::Pick(g, r) | Did::Open(g, r) = d {
            state.servers.server_settings_roles.shown = Some(if g == 0 { Shown::Server } else { Shown::Role(roles[r].id.clone()) });
            state.servers.server_settings_confirm_action = None;
        }
    }
}

/// One row: the role's colour with its first letter, its name, and under it who has it; None: the whole server.
fn row(ui: &mut Ui, theme: &Theme, state: &GuiState, rect: Rect, role: Option<&RoleDef>, roles: &[RoleDef]) {
    let side = (theme.font_size_body * 1.4).round();
    let mark = Rect::from_center_size(pos2(rect.left() + side / 2.0, rect.center().y), Vec2::splat(side));
    let (name, under, unsaved) = match role {
        None => {
            if let Some(icon) = icons::named("server") {
                icon.paint(ui.painter(), mark, tint_section::edge(theme, Tint::Blue));
            }
            (t("server_settings.roles.whole").to_string(), t("server_settings.roles.whole_under").to_string(), settings_draft::unsaved(state, settings_draft::MASTER))
        }
        Some(r) => {
            let name = name_of(roles, &r.id);
            letter(ui, theme, mark, &name, role_badge::color(&r.color).unwrap_or(theme.text_muted()));
            (name, means(&r.id).to_string(), state.chat.roles_drafts.contains_key(&r.id))
        }
    };
    let mut end = rect.right();
    if unsaved {
        let r = theme.spacing_xs;
        ui.painter().circle_filled(pos2(end - r, rect.center().y), r, theme.warning());
        end -= 2.0 * r + theme.spacing_sm;
    }
    let left = mark.right() + theme.spacing_md;
    let apart = (theme.font_size_body + theme.font_size_small) / 2.0 * 0.62;
    for (words, size, ink, y) in [(name, theme.font_size_body, theme.text_primary(), -apart), (under, theme.font_size_small, theme.text_secondary(), apart)] {
        let words = contents_list::fitted(ui, &words, size, end - left, ink);
        ui.painter().galley(pos2(left, rect.center().y + y - words.size().y / 2.0), words, ink);
    }
}

/// A role's mark: the first letter of its name on its own colour.
fn letter(ui: &Ui, theme: &Theme, rect: Rect, name: &str, colour: egui::Color32) {
    ui.painter().rect_filled(rect, theme.border_radius / 2.0, colour);
    let first = name.chars().next().unwrap_or(' ').to_uppercase().to_string();
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, first, egui::FontId::proportional(rect.height() * 0.6), Theme::ink_on(colour));
}

fn details(ui: &mut Ui, theme: &Theme, state: &mut GuiState, roles: &[RoleDef], shown: &Shown) {
    match shown {
        Shown::Server => whole_server(ui, theme, state),
        Shown::New => new_role(ui, theme, state, roles),
        Shown::Role(id) => match roles.iter().find(|r| r.id == *id) {
            Some(role) => editor(ui, theme, state, roles, role),
            None => widgets::body_hint(ui, theme, t("server_settings.page.roles_waiting")),
        },
    }
}

/// What is shown, by its name, and beside it what saves or drops what was typed: in sight however far the rest is
/// scrolled.
fn head(ui: &mut Ui, theme: &Theme, name: &str, row: impl FnOnce(&mut Ui)) {
    ui.horizontal_wrapped(|ui| {
        ui.add(egui::Label::new(RichText::new(name).size(theme.font_size_heading).color(theme.text_strong())).wrap());
        ui.add_space(theme.spacing_md);
        row(ui);
    });
    ui.add_space(theme.spacing_sm);
}

/// The rest of it, scrolling by itself; each has its own place.
fn scrolled(ui: &mut Ui, theme: &Theme, salt: &str, still: bool, body: impl FnOnce(&mut Ui)) {
    widgets::fling::vertical(ui, salt, still, ScrollArea::vertical().auto_shrink([false, false]), |ui| {
        body(ui);
        ui.add_space(theme.spacing_md);
    });
}

/// The four switches that count for everybody.
fn whole_server(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    let still = state.prefs.settings.reduce_motion;
    head(ui, theme, t("server_settings.roles.whole"), |ui| {
        if state.servers.server_settings.is_some() {
            settings_draft::save_buttons(ui, theme, state, settings_draft::MASTER);
        }
    });
    scrolled(ui, theme, "server_settings_role_whole", still, |ui| {
        widgets::body_hint(ui, theme, t("server_settings.roles.whole_about"));
        ui.add_space(theme.spacing_md);
        if state.servers.server_settings.is_none() {
            widgets::body_hint(ui, theme, t("server_settings.page.policy_waiting"));
            return;
        }
        settings_draft::changed_underneath_note(ui, theme, state, settings_draft::MASTER);
        settings_draft::edit(ui, theme, state, |ui, theme, draft, _| {
            for may in &MAY {
                if let Some(of) = may.server {
                    let (on, off) = (may.word("server_on"), may.word("server_off"));
                    widgets::with_hint(ui, "server_settings.roles.server_switch_hint", |ui| widgets::said_switch(ui, theme, may.word("name"), of(draft), on, off));
                    ui.add_space(theme.spacing_md);
                }
            }
        });
    });
}

/// One role's boxes, and what saves or drops what was typed in them.
fn editor(ui: &mut Ui, theme: &Theme, state: &mut GuiState, roles: &[RoleDef], role: &RoleDef) {
    let mut draft = state.chat.roles_drafts.get(&role.id).cloned().unwrap_or_else(|| role.clone());
    let changed = draft != *role;
    let undo = state.servers.server_settings_roles.before.as_ref().is_some_and(|b| b.id == role.id && b != role);
    let hints = Hints { save: "server_settings.roles.save_hint", undo: "save_row.put_back_saved_hint" };
    let still = state.prefs.settings.reduce_motion;
    let mut pressed = None;
    let mut delete = false;
    let title = name_of(roles, &role.id);
    head(ui, theme, &title, |ui| pressed = save_row::show(ui, theme, changed, undo, hints));
    scrolled(ui, theme, &format!("server_settings_role_{}", role.id), still, |ui| {
        widgets::body_hint(ui, theme, means(&role.id));
        ui.add_space(theme.spacing_md);
        if !role.built_in {
            looks(ui, theme, &mut draft);
        }
        switches(ui, theme, state, &mut draft);
        for (number, of, range) in &NUMBERS {
            numbers::row(ui, theme, number, *range, of(&mut draft));
        }
        ui.add_space(theme.spacing_lg);
        let colour = tint_section::edge(theme, Tint::Blue);
        let experts = &mut state.servers.server_settings_roles.experts;
        let open = *experts;
        widgets::experts::fold(ui, theme, &role.id, t("server_settings.role_limits.when"), colour, experts);
        if open {
            ui.add_space(theme.spacing_md);
            role_limits::draw(ui, theme, &mut draft);
        }
        if !role.built_in {
            ui.add_space(theme.spacing_lg);
            ui.separator();
            ui.add_space(theme.spacing_md);
            delete = delete_role(ui, theme, state, role, &title);
        }
    });
    // A draft is kept only while it differs, so an untouched role always shows what the server sent last.
    if draft == *role {
        state.chat.roles_drafts.remove(&role.id);
    } else {
        state.chat.roles_drafts.insert(role.id.clone(), draft);
    }
    match pressed {
        Some(Pressed::Save) => save(state, role),
        Some(Pressed::PutBack) => put_back(state, role),
        None => {}
    }
    if delete {
        gone(state, role, &title);
    }
}

/// The name and the colour people see.
fn looks(ui: &mut Ui, theme: &Theme, draft: &mut RoleDef) {
    widgets::subsection_label(ui, theme, t("server_settings.roles.name"));
    widgets::emoji::text_box::show(egui::TextEdit::singleline(&mut draft.label).desired_width(f32::INFINITY).layouter(&mut widgets::emoji::text_box::one_line), ui)
        .response
        .response
        .hint("server_settings.roles.name_hint");
    ui.add_space(theme.spacing_md);
    widgets::form_row(ui, theme, t("server_settings.roles.color"), |ui| {
        let now = role_badge::color(&draft.color).unwrap_or(theme.text_muted());
        let mut rgb = [now.r(), now.g(), now.b()];
        if ui.color_edit_button_srgb(&mut rgb).hint("server_settings.roles.color_hint").changed() {
            draft.color = format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
        }
    });
    ui.add_space(theme.spacing_md);
}

fn switches(ui: &mut Ui, theme: &Theme, state: &GuiState, draft: &mut RoleDef) {
    let mut server = state.servers.server_settings.clone();
    for may in &MAY {
        let held = may.held_back(draft, server.as_mut());
        let on = held.map_or_else(|| may.word("on").to_string(), |why| why.to_string());
        widgets::with_hint(ui, "server_settings.roles.switch_hint", |ui| widgets::said_switch(ui, theme, may.word("name"), (may.role)(draft), &on, may.word("off")));
        ui.add_space(theme.spacing_md);
    }
}

fn delete_role(ui: &mut Ui, theme: &Theme, state: &mut GuiState, role: &RoleDef, called: &str) -> bool {
    widgets::body_hint(ui, theme, t("server_settings.roles.delete_about"));
    ui.add_space(theme.spacing_xs);
    let (id, button, lost) = (format!("role:{}", role.id), tf("server_settings.roles.delete", &[("name", &called)]), tf("server_settings.roles.delete_sure", &[("name", &called)]));
    let ask = Ask { id: &id, button: &button, hint: "server_settings.roles.delete_hint", lost: &lost, yes: t("server_settings.roles.delete_yes") };
    ask_first::show(ui, theme, &mut state.servers.server_settings_confirm_action, ask)
}

// ── What the server is told ─────────────────────────────────────────────────

/// Send `msg`; False, and why, when there is no connection.
fn send(state: &mut GuiState, msg: serde_json::Value) -> bool {
    if let Some(client) = state.chat.ws_client.as_ref().filter(|c| c.is_connected()) {
        client.send(&msg.to_string());
        return true;
    }
    state.servers.server_settings_status = StatusLine::problem(t("server_settings.channels.offline"));
    false
}

fn save(state: &mut GuiState, role: &RoleDef) {
    let Some(mut draft) = state.chat.roles_drafts.get(&role.id).cloned() else { return };
    draft.label = draft.label.trim().to_string();
    if draft.label.is_empty() {
        state.servers.server_settings_status = StatusLine::problem(t("server_settings.roles.no_name"));
        return;
    }
    if !send(state, role_limits::upsert_frame(&draft)) {
        return;
    }
    state.chat.roles_drafts.remove(&role.id);
    if let Some(r) = state.chat.chat_roles.iter_mut().find(|r| r.id == role.id) {
        *r = draft;
    }
    let called = name_of(&state.chat.chat_roles, &role.id);
    state.servers.server_settings_roles.before = Some(role.clone());
    state.servers.server_settings_status = StatusLine::done(tf("server_settings.roles.saved", &[("name", &called)]));
}

/// What is typed is dropped; with nothing typed, the last Save is undone.
fn put_back(state: &mut GuiState, role: &RoleDef) {
    if state.chat.roles_drafts.remove(&role.id).is_some() {
        return;
    }
    if let Some(before) = state.servers.server_settings_roles.before.clone() {
        state.chat.roles_drafts.insert(role.id.clone(), before);
        save(state, role);
        // As it was, or not sent: nothing is left to undo, or nothing is typed.
        if state.chat.roles_drafts.remove(&role.id).is_none() {
            state.servers.server_settings_roles.before = None;
        }
    }
}

fn gone(state: &mut GuiState, role: &RoleDef, called: &str) {
    if send(state, serde_json::json!({ "type": "role_delete", "id": role.id })) {
        state.chat.roles_drafts.remove(&role.id);
        state.servers.server_settings_roles.shown = None;
        state.servers.server_settings_status = StatusLine::done(tf("server_settings.roles.deleted", &[("name", &called)]));
    }
}

// ── A new role ──────────────────────────────────────────────────────────────

/// The words the server has for people whose role is no role of the list, or who have none.
const SERVERS_WORDS: [&str; 5] = ["owner", "member", "moderator", "user", "muted"];

/// The id a new role is known by on the server, made of its name: small letters, numbers and dashes, one no other role
/// has. A name with none of them is "role".
fn new_id(name: &str, roles: &[RoleDef]) -> String {
    let mut out = String::new();
    for c in name.trim().chars().map(|c| c.to_ascii_lowercase()) {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let first = humanity_core::text::prefix(out.trim_matches('-'), 32).trim_end_matches('-').to_string();
    let first = if first.is_empty() { "role".to_string() } else { first };
    let taken = |id: &str| roles.iter().any(|r| r.id == id) || SERVERS_WORDS.contains(&id) || SEEDED.iter().any(|(s, _)| *s == id);
    (1..).map(|n| if n == 1 { first.clone() } else { format!("{first}-{n}") }).find(|id| !taken(id)).unwrap_or(first)
}

fn new_role(ui: &mut Ui, theme: &Theme, state: &mut GuiState, roles: &[RoleDef]) {
    let still = state.prefs.settings.reduce_motion;
    let (mut make, mut cancel) = (false, false);
    head(ui, theme, t("server_settings.roles.new"), |_| {});
    scrolled(ui, theme, "server_settings_new_role", still, |ui| {
        looks(ui, theme, &mut state.chat.new_role_draft);
        // Not from a moderator's or an admin's: what those may do besides comes with their own role alone.
        let from: Vec<&RoleDef> = roles.iter().filter(|r| r.built_in && !is_staff_role(&r.id)).collect();
        widgets::subsection_label(ui, theme, t("server_settings.roles.like"));
        let like = &mut state.servers.server_settings_roles.like;
        let at = from.iter().position(|r| r.id == *like).or_else(|| from.iter().position(|r| r.id == "verified")).unwrap_or(0);
        let names: Vec<String> = from.iter().map(|r| name_of(roles, &r.id)).collect();
        let hints = vec![t("server_settings.roles.like_hint"); from.len()];
        if let Some(i) = ui.horizontal_wrapped(|ui| widgets::cover_tile::choice_pills(ui, theme, &names, at, &hints)).inner {
            like.clone_from(&from[i].id);
        } else if let Some(r) = from.get(at) {
            like.clone_from(&r.id);
        }
        ui.add_space(theme.spacing_md);
        widgets::body_hint(ui, theme, t("server_settings.roles.new_after"));
        ui.add_space(theme.spacing_md);
        let ready = !state.chat.new_role_draft.label.trim().is_empty();
        ui.horizontal_wrapped(|ui| {
            let hint = if ready { "server_settings.roles.make_hint" } else { "server_settings.roles.no_name" };
            make = Button::primary(t("server_settings.roles.make")).disabled(!ready).hint_dyn(hint).show(ui, theme);
            cancel = Button::secondary(t("common.cancel")).hint("server_settings.channels.make_cancel_hint").show(ui, theme);
        });
    });
    if cancel {
        state.servers.server_settings_roles.shown = None;
    }
    if make {
        make_role(state, roles);
    }
}

fn make_role(state: &mut GuiState, roles: &[RoleDef]) {
    let typed = &state.chat.new_role_draft;
    let like = &state.servers.server_settings_roles.like;
    let label = typed.label.trim().to_string();
    let mut role = roles.iter().find(|r| r.id == *like).cloned().unwrap_or_else(|| typed.clone());
    role.id = new_id(&label, roles);
    role.label.clone_from(&label);
    role.color.clone_from(&typed.color);
    role.built_in = false;
    // After the server's own, before what comes later.
    role.sort_order = roles.iter().map(|r| r.sort_order).max().unwrap_or(0).max(49) + 1;
    if send(state, role_limits::upsert_frame(&role)) {
        state.chat.new_role_draft.label.clear();
        state.servers.server_settings_roles.made = role.id;
        state.servers.server_settings_status = StatusLine::done(tf("server_settings.roles.made", &[("name", &label)]));
    }
}

#[cfg(test)]
#[path = "roles_tests.rs"]
mod tests;

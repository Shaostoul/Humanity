//! PEOPLE ON A PHONE (2026-11-30; docs/design/chat-layout.md, "Finding and adding people"; gap C6
//! of docs/design/mobile-pilot.md). A village may use the chat in place of services it distrusts:
//! people who meet face to face must find each other and connect in one or two taps on a cheap
//! phone. The desktop lists people in a column beside the messages (chat/right_panel.rs); a phone
//! shows one column at a time (chat/phone.rs) and had no people at all.
//!
//! - **The People button** in the phone's header row (chat/phone_header.rs) opens this list in
//!   place of the conversation, the way the Rooms arrow opens the rooms; Close comes back.
//! - **The list**: who is here first (the open group's members, the open conversation's other
//!   person, or for a room whoever is online on this server now), then your friends, then everyone
//!   else this server lists. Each person once, in the first part that holds them; yourself left
//!   out (your own is My code). A server that lists nobody says so.
//! - **Search by name** at the top: what a person types keeps the rows whose name holds it, in any
//!   case (and a key's start, for someone comparing keys).
//! - **Each row is a finger tall** (the theme's `touch_target`): a tap opens the person's card
//!   (chat/modals.rs `draw_user_modal`), where Add, Message and Invite are.
//! - **My code** at the top opens the QR code and link that let someone add you (people/my_code.rs).
//!
//! The children: `add_link` (My code's link format, and opening one), `my_code` (its window),
//! `card_actions` (Add and Invite on a person's card) and `group_invite` (an invitation sent from a
//! card, drawn with Join in the conversation). Whether the list is up and what is typed in its
//! search live in egui's memory for the run, as the rooms list's do. Colours are theme tokens,
//! every word is by key with its hint, and the rows are painted (no glyphs).

use egui::{Frame, Id, Rect, Sense, Vec2};
use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint as _, TouchField as _};
use crate::gui::GuiState;

pub(crate) mod add_link;
pub(crate) mod card_actions;
pub(crate) mod group_invite;
pub(crate) mod my_code;

#[cfg(test)]
mod tests;

/// The egui memory key for "the People list is up" (the tests and the phone sweep set it).
pub(crate) const SHOWS_PEOPLE: &str = "chat_phone_shows_people";
/// What is typed in the list's search, in egui's memory.
const QUERY_ID: &str = "chat_people_query";
/// The shortest typed text read as the start of a key (a name is matched at any length).
const KEY_START_LEAST: usize = 8;

/// Which part of the list a person is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Section {
    /// The open group's members, the open conversation's other person, or who is online now.
    Here,
    Friends,
    /// Everyone else this server lists.
    Others,
}

/// One person in the list.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub section: Section,
    pub name: String,
    /// Their id in the server's list, and their whole key once this app has it, else empty
    /// (engine/member_rows.rs).
    pub id: String,
    pub key: String,
    /// "online", "away", "busy", "offline", or empty when the server did not say.
    pub status: String,
    /// A bot of the server's own: no one person, so it has no colour.
    pub bot: bool,
}

/// What the "here" part is, for its heading.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Here {
    Group(String),
    Conversation,
    OnlineNow,
}

/// What the open conversation makes the "here" part: a group's members, a direct message's other
/// person, else whoever is online on this server now.
pub(crate) fn here_of(state: &GuiState) -> Here {
    let ac = &state.chat.chat_active_channel;
    if let Some(gid) = ac.strip_prefix("p2pgroup:") {
        let name = state.chat.p2p_groups.iter().find(|g| g.group_id == gid).map(|g| g.name.clone()).unwrap_or_else(|| gid.to_string());
        return Here::Group(name);
    }
    if ac.starts_with("dm:") {
        return Here::Conversation;
    }
    Here::OnlineNow
}

fn is_online(status: &str) -> bool {
    status != "offline"
}

/// The list as shown for `query`, in its order: here, friends, everyone else; each person once (the first
/// part that holds them), yourself left out, and within a part whoever is online first and then by name.
/// The server has searched its own list (`member_rows::listed`); the friends and the open conversation are
/// searched here.
pub(crate) fn rows(state: &GuiState, query: &str) -> Vec<Row> {
    use crate::engine::member_rows::id_of;
    let of_key = |section: Section, key: &str, name: String| {
        let known = state.chat.chat_users.iter().chain(&state.chat.chat_friends).find(|u| u.public_key == key);
        Row { section, name, id: id_of(key), key: key.to_string(), status: known.map_or_else(|| "offline".to_string(), |u| u.status.clone()), bot: key.starts_with("bot_") }
    };
    let others: Vec<Row> = crate::engine::member_rows::listed(state, query).into_iter().map(|r| Row { section: Section::Others, name: r.name, id: r.id, key: r.key, status: r.status, bot: r.bot }).collect();
    let mut here: Vec<Row> = Vec::new();
    let ac = &state.chat.chat_active_channel;
    let named = |key: &str| of_key(Section::Here, key, crate::engine::dm::dm_display_name(state, key));
    if let Some(gid) = ac.strip_prefix("p2pgroup:") {
        let members = state.chat.p2p_groups.iter().filter(|g| g.group_id == gid).flat_map(|g| &g.members);
        here.extend(members.map(|k| named(k)).filter(|r| matches(r, query)));
    } else if let Some(k) = ac.strip_prefix("dm:") {
        here.extend(Some(named(k)).filter(|r| matches(r, query)));
    } else {
        here.extend(others.iter().filter(|r| is_online(&r.status)).map(|r| Row { section: Section::Here, ..r.clone() }));
    }
    let friends = state.chat.chat_friends.iter().map(|f| of_key(Section::Friends, &f.public_key, f.name.clone())).filter(|r| matches(r, query));

    let me = id_of(&state.profile.profile_public_key);
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::from([me, String::new()]);
    let mut out: Vec<Row> = Vec::new();
    for mut part in [here, friends.collect(), others] {
        part.retain(|r| seen.insert(r.id.clone()));
        part.sort_by_cached_key(|r| (!is_online(&r.status), r.name.to_lowercase()));
        out.extend(part);
    }
    out
}

/// Whether `row` is one the search `query` keeps: its name holds the query in any case, or the
/// query is the start of its key (at least eight hex characters). An empty query keeps everyone.
pub(crate) fn matches(row: &Row, query: &str) -> bool {
    let q = query.trim();
    if q.is_empty() {
        return true;
    }
    let lower = q.to_lowercase();
    if row.name.to_lowercase().contains(&lower) {
        return true;
    }
    q.len() >= KEY_START_LEAST && q.bytes().all(|b| b.is_ascii_hexdigit()) && row.key.to_lowercase().starts_with(&lower)
}

/// Whether the People list is up (egui's memory).
pub(crate) fn shown(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(Id::unique(SHOWS_PEOPLE))).unwrap_or(false)
}

/// Put the People list up or take it down.
pub(crate) fn set_shown(ctx: &egui::Context, on: bool) {
    ctx.data_mut(|d| d.insert_temp(Id::unique(SHOWS_PEOPLE), on));
}

/// Take the People list down (the phone's own Back, pages/menu/mod.rs `phone_back`). True when it
/// was up.
pub(crate) fn close(ctx: &egui::Context) -> bool {
    let up = shown(ctx);
    if up {
        set_shown(ctx, false);
    }
    up
}

/// Draw the People list in place of the conversation (chat/phone.rs, while it is up): Close and My
/// code across the top with the search under them, the rows below. Takes itself down on Close.
pub(super) fn draw_sheet(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let mut query = ctx.data(|d| d.get_temp::<String>(Id::unique(QUERY_ID))).unwrap_or_default();
    let mut close = false;
    let mut open_code: Option<String> = None;
    ctx.root_ui(|root| egui::Panel::top("chat_phone_people_top")
        .frame(Frame::NONE.fill(theme.bg_sidebar_dark()).inner_margin(theme.spacing_xs))
        .resizable(false)
        .show(root, |ui| {
            ui.horizontal(|ui| {
                if widgets::Button::secondary(t("chat.phone.close")).hint("chat.people.close_hint").show(ui, theme) {
                    close = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    my_code::button(ui, theme);
                    // Scan someone's My code with the camera (2026-12-08, gui/scan/, gap C6 (b)).
                    crate::gui::scan::button(ui, theme, state);
                });
            });
            ui.add_space(theme.spacing_xs);
            let resp = ui
                .add(egui::TextEdit::singleline(&mut query).touch(ui).hint_text(t("chat.people.search_placeholder")).desired_width(f32::INFINITY))
                .hint("chat.people.search_hint");
            crate::gui::visible_area::keep_in_view(ui, &resp);
            super::phone::note_drawn(ui.ctx(), "people_search", resp.rect);
            // Someone's link (or code) pasted in, received in another app: open their card.
            if let Some(code) = pasted_code(&query) {
                ui.add_space(theme.spacing_xs);
                if widgets::Button::primary(t("chat.people.open_code")).hint("chat.people.open_code_hint").full_width().show(ui, theme) {
                    open_code = Some(code);
                }
            }
        }));
    ctx.data_mut(|d| d.insert_temp(Id::unique(QUERY_ID), query.clone()));
    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(0.0))
        .show(root, |ui| {
            // A flick keeps the list going and slows to a stop (widgets/fling.rs).
            let reduce = state.prefs.settings.reduce_motion;
            widgets::fling::vertical(ui, "chat_people_scroll", reduce, egui::ScrollArea::vertical().auto_shrink([false, false]), |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                draw_rows(ui, theme, state, &query);
            });
        }));
    if close {
        set_shown(ctx, false);
    }
    if let Some(code) = open_code {
        add_link::open_code(ctx, state, &code);
    }
}

/// The code in what was typed in the search, when it is someone's add link or a bare code (pasted
/// from a message in another app).
pub(crate) fn pasted_code(query: &str) -> Option<String> {
    let q = query.trim();
    add_link::parse(q).map(|l| l.code).or_else(|| add_link::code_of_hash(q))
}

/// The list's parts and rows, or a line saying why there is nobody to show.
/// The next hundred of the server's members are asked for as the end comes near.
fn draw_rows(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, query: &str) {
    use crate::engine::member_rows;
    member_rows::shows(state, query);
    let shown = rows(state, query);
    if shown.is_empty() {
        let connected = state.chat.ws_client.as_ref().is_some_and(|c| c.is_connected());
        let words = if member_rows::waiting(state, query) {
            t("common.loading").to_string()
        } else if member_rows::counts(state).0 > 1 || !rows(state, "").is_empty() {
            tf("chat.people.no_match", &[("query", &query.trim())])
        } else if !connected {
            t("chat.people.not_connected").to_string()
        } else {
            t("chat.people.none_listed").to_string()
        };
        ui.add_space(theme.spacing_md);
        ui.horizontal(|ui| {
            ui.add_space(theme.spacing_md);
            ui.add(egui::Label::new(egui::RichText::new(words).size(theme.font_size_body).color(theme.text_muted())).wrap());
        });
        return;
    }
    let here = here_of(state);
    let server = crate::gui::pages::server_strip::short_label(state);
    let mut open: Option<Row> = None;
    for section in [Section::Here, Section::Friends, Section::Others] {
        let part: Vec<&Row> = shown.iter().filter(|r| r.section == section).collect();
        if part.is_empty() {
            continue;
        }
        let label = match (section, &here) {
            (Section::Here, Here::Group(name)) => tf("chat.people.here_group", &[("group", name)]),
            (Section::Here, Here::Conversation) => t("chat.people.here_conversation").to_string(),
            (Section::Here, Here::OnlineNow) => t("chat.people.here_online").to_string(),
            (Section::Friends, _) => t("chat.people.friends").to_string(),
            (Section::Others, _) => tf("chat.people.others", &[("server", &server)]),
        };
        // While the server has more of its list than is here, a part that may go on says "100+".
        let goes_on = match (section, &here) {
            (Section::Here, Here::OnlineNow) => !shown.iter().any(|r| r.section == Section::Others && !is_online(&r.status)),
            (Section::Others, _) => true,
            _ => false,
        };
        let count = format!("{}{}", part.len(), if goes_on && member_rows::more(state) { "+" } else { "" });
        let heading = tf("chat.people.section", &[("name", &label), ("count", &count)]);
        ui.add_space(theme.spacing_sm);
        ui.horizontal(|ui| {
            ui.add_space(theme.spacing_md);
            ui.label(egui::RichText::new(heading).size(theme.font_size_small).color(theme.text_muted()).strong());
        });
        ui.add_space(theme.spacing_xs);
        for row in part {
            if draw_row(ui, theme, state, row) {
                open = Some(row.clone());
            }
        }
    }
    super::end_of_list(ui, state);
    if let Some(row) = open {
        let row = member_rows::Row { id: row.id, key: row.key, name: row.name, ..Default::default() };
        member_rows::open(state, &row, member_rows::For::Card);
    }
}

/// The words under a person's name: how the two of you stand, or nothing.
fn standing_words(state: &GuiState, key: &str) -> Option<&'static str> {
    if crate::engine::block::is_blocked(state, key) {
        return Some(t("chat.people.blocked"));
    }
    let i_follow = state.chat.chat_following_keys.contains(key) || state.chat.chat_friends.iter().any(|f| f.public_key == key);
    let follows_me = state.chat.chat_followers.contains(key);
    match (i_follow, follows_me) {
        (true, true) => Some(t("chat.people.friend")),
        (true, false) => Some(t("chat.people.you_follow")),
        (false, true) => Some(t("chat.people.follows_you")),
        (false, false) => None,
    }
}

/// One row a finger tall: the person's initial in their colour with a presence dot, their name and
/// how you stand. True when it was tapped.
fn draw_row(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, row: &Row) -> bool {
    let h = theme.touch_target;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
    let resp = ui.interact(rect, Id::unique(("chat_people_row", row.id.as_str())), Sense::click()).hint("chat.people.row_hint");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, row.name.clone()));
    if !ui.is_rect_visible(rect) {
        return resp.clicked();
    }
    let painter = ui.painter_at(rect);
    if resp.hovered() || resp.has_focus() {
        painter.rect_filled(rect, 0.0, theme.bg_tertiary());
    }
    // The initial on their picture, in their own colour, the presence dot on its lower right.
    let colors = theme.people();
    let r = h * 0.34;
    let centre = egui::pos2(rect.left() + theme.spacing_md + r, rect.center().y);
    let hue = super::person_color::hue_of_row(&row.id, &row.key, row.bot);
    let picture = hue.map_or(theme.text_muted(), |h| colors.picture(h));
    painter.circle_filled(centre, r, picture);
    let initial = row.name.chars().next().unwrap_or('?').to_uppercase().to_string();
    painter.text(centre, egui::Align2::CENTER_CENTER, initial, egui::FontId::proportional(r * 1.1), Theme::ink_on(picture));
    let dot = match row.status.as_str() {
        "offline" => theme.text_muted(),
        "away" => theme.warning(),
        "busy" | "dnd" => theme.danger(),
        _ => theme.success(),
    };
    let dot_c = centre + Vec2::splat(r * 0.72);
    painter.circle_filled(dot_c, theme.status_dot_size / 2.0 + 1.5, theme.bg_panel());
    painter.circle_filled(dot_c, theme.status_dot_size / 2.0, dot);
    // The name, and how you stand under it; each one line, cut short.
    let left = centre.x + r + theme.spacing_md;
    let width = (rect.right() - theme.spacing_md - left).max(1.0);
    let one_line = |text: String, size: f32, color: egui::Color32| {
        let mut job = egui::text::LayoutJob::single_section(text, egui::TextFormat { font_id: egui::FontId::proportional(size), color, ..Default::default() });
        job.wrap = egui::text::TextWrapping { max_width: width, max_rows: 1, break_anywhere: true, overflow_character: Some('\u{2026}') };
        ui.fonts_mut(|f| f.layout_job(job))
    };
    let name_ink = match hue {
        Some(h) if is_online(&row.status) => colors.name(h),
        Some(h) => colors.away(h),
        None => theme.text_primary(),
    };
    let name = one_line(row.name.clone(), theme.font_size_body, name_ink);
    let under = standing_words(state, &row.key).map(|w| one_line(w.to_string(), theme.font_size_small, theme.text_muted()));
    let block = name.size().y + under.as_ref().map_or(0.0, |g| g.size().y);
    let top = rect.center().y - block / 2.0;
    let name_h = name.size().y;
    painter.galley(egui::pos2(left, top), name, name_ink);
    if let Some(g) = under {
        painter.galley(egui::pos2(left, top + name_h), g, theme.text_muted());
    }
    widgets::focus_ring(ui, theme, &resp);
    super::phone::note_drawn(ui.ctx(), "people_row", Rect::from_min_size(rect.min, rect.size()));
    resp.clicked()
}

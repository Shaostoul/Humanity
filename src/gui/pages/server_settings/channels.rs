//! Server settings > Channels (2026-12-25). The operator, of the old table with every channel's every box open at
//! once: "Can we figure out some way to clean this up too? Maybe alternating bluish colors so the individual ones
//! stand out better?" And of the drawings of this: "Just gotta make it tech illiterate friendly is the main
//! thing."
//!
//! LEFT, the channels as people see them in the chat, under their headings, each on one of two blues in turn
//! (widgets/contents_list.rs); a drag moves one, under another heading too. RIGHT, the one chosen, and only that
//! one: every box with a word over it, every switch saying what it does now, one Save, and "Put back as it was"
//! before a Save and after it. DELETE stands apart, asks first and says what is lost.
//!
//! A NARROW WINDOW, or words twice the size, has room for one of the two: the list, or the channel with a way
//! back to the list.
//!
//! WHAT THE SERVER IS TOLD: a Save is one `channel_update`; a move is the whole order (`channels.order`,
//! relay/admin/channels.rs) and, under another heading, the channel's heading. Nothing is changed here first when
//! this app is not connected.

use egui::{Rect, RichText, ScrollArea, Ui, Vec2};
use humanity_core::i18n::{t, tf};
use humanity_protocol::{chat_access, keep_time as keeping};

use super::{contents, federation};
use crate::gui::areas::servers::StatusLine;
use crate::gui::pages::chat::{access, headings};
use crate::gui::theme::Theme;
use crate::gui::widgets::contents_list::{self, Did, Group, Rows};
use crate::gui::widgets::panes::{self, Arrange};
use crate::gui::widgets::tint_section::Tint;
use crate::gui::widgets::{self, emoji, icons, Button, Hint as _};
use crate::gui::{ChannelDraft, ChatChannel, GuiState};

/// The part's name in data/gui/server_settings.json.
const PART: &str = "channels";
/// The two panes' shares of the room.
const SHARES: [f32; 2] = [0.4, 0.6];
/// How long a message may be when a channel is first given a length of its own.
const FIRST_LENGTH: u32 = 2_000;
/// The longest name a new channel may be made with (the relay's /channel-create).
const NEW_NAME: usize = 24;

/// What this part keeps for as long as the app runs.
#[derive(Debug, Clone, Default)]
pub struct Page {
    /// The channel shown, by its id. Empty, or one that is gone: the first, or in a narrow window the list.
    pub(crate) chosen: String,
    /// The boxes for a new channel are shown in place of a channel.
    making: bool,
    /// The channel whose Delete was pressed and waits for a yes.
    deleting: String,
    /// The channel just asked for: shown as soon as the server has made it.
    made: String,
    /// The channel a heading nobody has yet is being typed for.
    new_heading: String,
    /// What the last Save changed, as it was before: the channel's id, and its boxes.
    before: Option<(String, ChannelDraft)>,
    /// The panes' shares, once a drag moved them.
    shares: Vec<f32>,
}

/// What was pressed in the channel shown.
enum Act {
    Save,
    PutBack,
    /// One place up or down under its heading.
    Step(isize),
    Pin,
    Linked,
    AskDelete,
    KeepIt,
    Delete,
    ToList,
}

pub(super) fn draw(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    federation::ask_once(state);
    answered(state);
    let least = contents::narrowest(theme);
    let wide = ui.available_width() >= 2.0 * least + theme.spacing_md;
    // A setting somebody went to is in a channel, whichever: the first will do.
    let new = t("server_settings.channels.new");
    let going = contents::gone_to(state, PART).map(|name| name != new);
    let page = &mut state.servers.server_settings_channels;
    if going == Some(true) {
        page.making = false;
    }
    let rooms = state.chat.chat_channels.clone();
    if rooms.iter().any(|c| c.id == page.made) {
        page.chosen = std::mem::take(&mut page.made);
    }
    let mut shown = rooms.iter().find(|c| c.id == page.chosen);
    if shown.is_none() && (wide || going == Some(true)) {
        shown = in_order(&rooms).first().map(|i| &rooms[*i]);
        page.chosen = shown.map(|c| c.id.clone()).unwrap_or_default();
    }
    if wide {
        let mut shares = panes::checked(&page.shares, &SHARES);
        let moved = panes::show(ui, theme, egui::Id::unique("server_settings_channel_panes"), Arrange::Across, &mut shares, &SHARES, least, |ui, i, _| match i {
            0 => list_pane(ui, theme, state, &rooms, shown),
            _ => details(ui, theme, state, shown, false),
        });
        if moved.changed {
            state.servers.server_settings_channels.shares = shares;
        }
    } else if going != Some(false) && (page.making || shown.is_some()) {
        details(ui, theme, state, shown, true);
    } else {
        list_pane(ui, theme, state, &rooms, None);
    }
}

// ── The list ────────────────────────────────────────────────────────────────

/// The headings, each with its channels by their place in `rooms`, as the chat's list has them: the ones without a
/// heading first.
fn grouped(rooms: &[ChatChannel]) -> Vec<(String, Vec<usize>)> {
    let mut out: Vec<(String, Vec<usize>)> = Vec::new();
    for (i, above) in headings::grouped(rooms, |_| true) {
        match (above, out.last_mut()) {
            (None, Some((_, under))) => under.push(i),
            (above, _) => out.push((above.unwrap_or_default(), vec![i])),
        }
    }
    out
}

fn in_order(rooms: &[ChatChannel]) -> Vec<usize> {
    grouped(rooms).into_iter().flat_map(|(_, under)| under).collect()
}

fn list_pane(ui: &mut Ui, theme: &Theme, state: &mut GuiState, rooms: &[ChatChannel], shown: Option<&ChatChannel>) {
    let page = &mut state.servers.server_settings_channels;
    if Button::primary(t("server_settings.channels.new")).hint("server_settings.channels.new_hint").full_width().show(ui, theme) {
        page.making = true;
    }
    ui.add_space(theme.spacing_xs);
    if rooms.is_empty() {
        widgets::body_hint(ui, theme, t("server_settings.channels.none_yet"));
        return;
    }
    let drags = !humanity_core::platform::device::phone();
    if drags {
        widgets::body_hint(ui, theme, t("server_settings.channels.drag_tip"));
    }
    ui.add_space(theme.spacing_xs);
    let all = grouped(rooms);
    let chosen = shown.filter(|_| !page.making).and_then(|s| all.iter().enumerate().find_map(|(g, (_, under))| under.iter().position(|i| rooms[*i].id == s.id).map(|r| (g, r))));
    let groups: Vec<Group> = all
        .iter()
        .map(|(heading, under)| {
            let title = if heading.is_empty() { t("server_settings.channels.no_heading") } else { headings::words(heading) };
            Group { title, rows: under.len(), open: true, folds: false, empty: "", tint: Some(Tint::Blue) }
        })
        .collect();
    let room = |g: usize, r: usize| &rooms[all[g].1[r]];
    let tall = (theme.font_size_body + theme.font_size_small + theme.spacing_md * 2.0).round();
    let did = contents_list::show(
        ui,
        theme,
        "server_settings_channel_list",
        state.prefs.settings.reduce_motion,
        &groups,
        chosen,
        false,
        Rows { tall: Some(tall), banded: true, drags },
        |g, r| room(g, r).name.clone(),
        |g, r| hover_words(state, room(g, r)),
        |ui, rect, g, r| row(ui, theme, state, rect, room(g, r), chosen == Some((g, r))),
    );
    for d in did {
        match d {
            Did::Pick(g, r) | Did::Open(g, r) => {
                let page = &mut state.servers.server_settings_channels;
                page.chosen = room(g, r).id.clone();
                page.making = false;
                page.deleting.clear();
            }
            Did::Move { from, to } => {
                let ids: Vec<Vec<String>> = all.iter().map(|(_, under)| under.iter().map(|i| rooms[*i].id.clone()).collect()).collect();
                put(state, room(from.0, from.1), after_move(ids, from, to), &all[to.0].0);
            }
            Did::Fold(_) => {}
        }
    }
}

/// What a row's marks and its dot mean, in words.
fn hover_words(state: &GuiState, ch: &ChatChannel) -> String {
    let mut out = vec![access::badge_hint(ch.read_level, ch.post_level)];
    if ch.voice_enabled {
        out.push(t("server_settings.channels.voice_on").to_string());
    }
    if ch.federated {
        out.push(t("server_settings.channels.row_linked").to_string());
    }
    if state.servers.server_settings_channel_drafts.contains_key(&ch.id) {
        out.push(t("server_settings.topics.unsaved").to_string());
    }
    out.join("\n")
}

/// `text` from the left of `rect` at the height `y`, cut to its width, its emoji as pictures.
fn line(ui: &Ui, rect: Rect, y: f32, text: String, size: f32, ink: egui::Color32) {
    let mut job = egui::text::LayoutJob::simple_singleline(text, egui::FontId::proportional(size), ink);
    job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width().max(0.0));
    let (words, pictures) = emoji::layout(ui.ctx(), job);
    let at = egui::pos2(rect.left(), y - words.size().y / 2.0);
    ui.painter().galley(at, words.clone(), ink);
    emoji::paint(ui.painter(), at, &words, &pictures);
}

/// One row: the channel's name, under it what it is about, and at its end who can read it, whether it is shared
/// and whether people can call; a dot while something typed in it is not saved.
fn row(ui: &mut Ui, theme: &Theme, state: &GuiState, rect: Rect, ch: &ChatChannel, on: bool) {
    let side = theme.font_size_body.round();
    let quiet = if on { theme.text_primary() } else { theme.text_secondary() };
    let mut end = rect.right();
    let mut mark = |paint: fn(&egui::Painter, Rect, egui::Color32)| {
        let at = Rect::from_center_size(egui::pos2(end - side / 2.0, rect.center().y), Vec2::splat(side));
        paint(ui.painter(), at, quiet);
        end = at.left() - theme.spacing_sm;
    };
    mark(match ch.read_level {
        chat_access::ReadLevel::Anyone => icons::paint_globe,
        chat_access::ReadLevel::Members => icons::paint_person,
        chat_access::ReadLevel::Verified => icons::paint_check,
    });
    if ch.federated {
        mark(icons::paint_federation);
    }
    if ch.voice_enabled {
        mark(icons::paint_mic);
    }
    if state.servers.server_settings_channel_drafts.contains_key(&ch.id) {
        let r = theme.spacing_xs;
        ui.painter().circle_filled(egui::pos2(end - r, rect.center().y), r, theme.warning());
        end -= 2.0 * r + theme.spacing_sm;
    }
    let words = Rect::from_min_max(rect.min, egui::pos2(end, rect.bottom()));
    let name = format!("# {}", ch.name);
    if ch.description.is_empty() {
        line(ui, words, rect.center().y, name, theme.font_size_body, theme.text_primary());
        return;
    }
    let apart = (theme.font_size_body + theme.font_size_small) / 2.0 * 0.62;
    line(ui, words, rect.center().y - apart, name, theme.font_size_body, theme.text_primary());
    line(ui, words, rect.center().y + apart, ch.description.clone(), theme.font_size_small, quiet);
}

// ── Where a channel stands ──────────────────────────────────────────────────

/// Every channel's id in the list's order, heading by heading, once the one at `from` stands before place `to`.
fn after_move(mut ids: Vec<Vec<String>>, from: (usize, usize), to: (usize, usize)) -> Vec<String> {
    let id = ids[from.0].remove(from.1);
    let before = if from.0 == to.0 && to.1 > from.1 { to.1 - 1 } else { to.1 };
    let under = &mut ids[to.0];
    under.insert(before.min(under.len()), id);
    ids.concat()
}

/// Put the channels in this `order` (their ids), `ch` under `heading`: shown here at once, and told to the server.
fn put(state: &mut GuiState, ch: &ChatChannel, order: Vec<String>, heading: &str) {
    if !connected(state) {
        state.servers.server_settings_status = StatusLine::problem(t("server_settings.channels.offline"));
        return;
    }
    let place = |id: &str| order.iter().position(|o| o == id).unwrap_or(order.len());
    state.chat.chat_channels.sort_by_key(|c| place(&c.id));
    if ch.heading != heading {
        if let Some(c) = state.chat.chat_channels.iter_mut().find(|c| c.id == ch.id) {
            c.heading = heading.to_string();
        }
        if let Some(d) = state.servers.server_settings_channel_drafts.get_mut(&ch.id) {
            d.heading = heading.to_string();
        }
        send(state, serde_json::json!({ "type": "channel_update", "channel_id": ch.id, "heading": heading }));
    }
    super::admin_api::run_action(state, "channels.order", serde_json::json!({ "order": order.join(" ") }), None);
    state.servers.server_settings_status = StatusLine::done(tf("server_settings.channels.moved", &[("name", &ch.name)]));
}

/// The server's answer to a move, when it could not be made. The list is right again with the server's next one.
fn answered(state: &mut GuiState) {
    if let Some((false, why)) = state.servers.admin_console.results.remove("channels.order") {
        state.servers.server_settings_status = StatusLine::problem(why);
    }
}

/// One place up or down among the channels under the same heading; None at the end of them.
fn step(rooms: &[ChatChannel], id: &str, by: isize) -> Option<Vec<String>> {
    let all: Vec<Vec<String>> = grouped(rooms).into_iter().map(|(_, under)| under.into_iter().map(|i| rooms[i].id.clone()).collect()).collect();
    let (g, r) = all.iter().enumerate().find_map(|(g, under)| under.iter().position(|i| i == id).map(|r| (g, r)))?;
    let to = r.checked_add_signed(by).filter(|to| *to < all[g].len())?;
    Some(after_move(all, (g, r), (g, if by > 0 { to + 1 } else { to })))
}

// ── The channel shown ───────────────────────────────────────────────────────

fn details(ui: &mut Ui, theme: &Theme, state: &mut GuiState, shown: Option<&ChatChannel>, narrow: bool) {
    if narrow && Button::ghost(t("server_settings.channels.all")).hint("server_settings.channels.all_hint").show(ui, theme) {
        act(state, None, Act::ToList);
        return;
    }
    if state.servers.server_settings_channels.making {
        new_channel(ui, theme, state);
    } else if let Some(ch) = shown {
        editor(ui, theme, state, ch);
    }
}

/// A small name over a box, then the box.
fn titled(ui: &mut Ui, theme: &Theme, name: &str, draw: impl FnOnce(&mut Ui)) {
    widgets::subsection_label(ui, theme, name);
    draw(ui);
    ui.add_space(theme.spacing_md);
}

/// Two things beside each other where both have room, else one above the other.
fn pair(ui: &mut Ui, theme: &Theme, mut draw: impl FnMut(&mut Ui, usize)) {
    if ui.available_width() >= 2.0 * contents::narrowest(theme) + theme.spacing_md {
        ui.columns(2, |half| {
            draw(&mut half[0], 0);
            draw(&mut half[1], 1);
        });
    } else {
        draw(ui, 0);
        draw(ui, 1);
    }
}

fn editor(ui: &mut Ui, theme: &Theme, state: &mut GuiState, ch: &ChatChannel) {
    let mut draft = state.servers.server_settings_channel_drafts.get(&ch.id).cloned().unwrap_or_else(|| draft_of(ch));
    let mut acts = Vec::new();
    head(ui, theme, state, ch, &draft, &mut acts);
    ui.add_space(theme.spacing_sm);
    // Each channel keeps its own place, so another one opens at its top.
    let still = state.prefs.settings.reduce_motion;
    widgets::fling::vertical(ui, &format!("server_settings_channel_{}", ch.id), still, ScrollArea::vertical().auto_shrink([false, false]), |ui| {
        boxes(ui, theme, state, ch, &mut draft, &mut acts);
        ui.add_space(theme.spacing_lg);
        ending(ui, theme, state, ch, &mut acts);
        ui.add_space(theme.spacing_md);
    });
    // A draft is kept only while it differs from the channel, so an untouched channel always shows what the server
    // sent last.
    let drafts = &mut state.servers.server_settings_channel_drafts;
    if changes(ch, &draft).is_empty() {
        drafts.remove(&ch.id);
    } else {
        drafts.insert(ch.id.clone(), draft);
    }
    for a in acts {
        act(state, Some(ch), a);
    }
}

/// The channel's name, and beside it whether all is saved, or what saves it and what drops it. It stays in sight
/// however far the boxes are scrolled.
fn head(ui: &mut Ui, theme: &Theme, state: &GuiState, ch: &ChatChannel, draft: &ChannelDraft, acts: &mut Vec<Act>) {
    let changed = !changes(ch, draft).is_empty();
    let undo = state.servers.server_settings_channels.before.as_ref().is_some_and(|(id, _)| *id == ch.id);
    ui.horizontal_wrapped(|ui| {
        ui.add(emoji::Label::new(RichText::new(format!("# {}", ch.name)).size(theme.font_size_heading).color(theme.text_strong())).wrap());
        ui.add_space(theme.spacing_md);
        if changed {
            if Button::primary(t("common.save")).hint("server_settings.channels.save_hint").show(ui, theme) {
                acts.push(Act::Save);
            }
        } else {
            let (at, _) = ui.allocate_exact_size(Vec2::splat(theme.font_size_body), egui::Sense::hover());
            icons::paint_check(ui.painter(), at, theme.success());
            ui.label(RichText::new(t("server_settings.channels.all_saved")).size(theme.font_size_body).color(theme.success()));
        }
        let hint = if changed { "server_settings.channels.put_back_typed_hint" } else { "server_settings.channels.put_back_saved_hint" };
        if (changed || undo) && Button::secondary(t("server_settings.channels.put_back")).hint_dyn(hint).show(ui, theme) {
            acts.push(Act::PutBack);
        }
    });
}

fn boxes(ui: &mut Ui, theme: &Theme, state: &mut GuiState, ch: &ChatChannel, draft: &mut ChannelDraft, acts: &mut Vec<Act>) {
    let words = |text: String, ink: egui::Color32, ui: &mut Ui| {
        ui.add(egui::Label::new(RichText::new(text).size(theme.font_size_small).color(ink)).wrap());
    };
    pair(ui, theme, |ui, i| match i {
        0 => titled(ui, theme, t("server_settings.channels.name"), |ui| line_box(ui, &mut draft.name, "server_settings.channels.name_hint")),
        _ => titled(ui, theme, t("server_settings.channels.heading"), |ui| heading_box(ui, state, ch, draft)),
    });
    titled(ui, theme, t("server_settings.channels.about"), |ui| line_box(ui, &mut draft.description, "server_settings.channels.about_hint"));
    titled(ui, theme, t("server_settings.channels.pinned"), |ui| {
        emoji::text_box::show(
            egui::TextEdit::multiline(&mut draft.pinned_text)
                .desired_rows(3)
                .desired_width(f32::INFINITY)
                .char_limit(chat_access::PINNED_TEXT_CEILING)
                .layouter(&mut emoji::text_box::lines),
            ui,
        )
        .response
        .response
        .hint("server_settings.channels.pinned_hint");
        if Button::ghost(t("server_settings.channels.pin_newest")).hint("server_settings.channels.pin_newest_hint").show(ui, theme) {
            acts.push(Act::Pin);
        }
    });
    pair(ui, theme, |ui, i| match i {
        0 => titled(ui, theme, t("chat.level_read_label"), |ui| {
            access::read_choice(ui, theme, &mut draft.read_level);
            if draft.read_level == chat_access::ReadLevel::Anyone && ch.read_level != chat_access::ReadLevel::Anyone {
                words(t("server_settings.channels.opens").to_string(), theme.warning(), ui);
            }
        }),
        _ => titled(ui, theme, t("chat.level_post_label"), |ui| {
            access::post_choice(ui, theme, draft.read_level, &mut draft.post_level);
        }),
    });
    pair(ui, theme, |ui, i| {
        match i {
            0 => {
                // The whole server's switch comes first (Roles).
                let anywhere = state.servers.server_settings.as_ref().is_none_or(|s| s.voice_channels_enabled);
                let on = if anywhere { t("server_settings.channels.voice_on") } else { t("server_settings.channels.voice_on_not_now") };
                let off = t("server_settings.channels.voice_off");
                widgets::with_hint(ui, "server_settings.channels.voice_hint", |ui| widgets::said_switch(ui, theme, t("server_settings.channels.voice"), &mut draft.voice_enabled, on, off));
            }
            _ => linked_switch(ui, theme, state, ch, draft, acts),
        }
        ui.add_space(theme.spacing_md);
    });
    pair(ui, theme, |ui, i| match i {
        0 => titled(ui, theme, t("keep_time.label"), |ui| {
            let of_server = state.servers.server_settings.as_ref().map_or(keeping::YEAR, |s| s.message_keep_minutes);
            widgets::keep_time::picker(ui, &ch.id, "keep_time.room_hint", &mut draft.keep_minutes, Some(of_server));
            // What a shorter time deletes, before Save.
            let (now, then) = (keeping::kept(ch.keep_minutes, of_server), keeping::kept(draft.keep_minutes, of_server));
            if widgets::keep_time::shortens(now, then) {
                words(tf("keep_time.shorter_room", &[("name", &ch.name), ("time", &widgets::keep_time::words(then))]), theme.warning(), ui);
            }
        }),
        _ => titled(ui, theme, t("server_settings.channels.longest"), |ui| longest_box(ui, theme, draft)),
    });
}

/// A box for one line of words, emoji and all (the pack's pictures, docs/design/emoji.md).
fn line_box(ui: &mut Ui, words: &mut String, hint: &'static str) {
    emoji::text_box::show(egui::TextEdit::singleline(words).desired_width(f32::INFINITY).layouter(&mut emoji::text_box::one_line), ui).response.response.hint(hint);
}

/// The heading it stands under: none, one that is there already, or a new one, typed in a box of its own.
fn heading_box(ui: &mut Ui, state: &mut GuiState, ch: &ChatChannel, draft: &mut ChannelDraft) {
    let mut known: Vec<&str> = Vec::new();
    for c in &state.chat.chat_channels {
        if !c.heading.is_empty() && !known.contains(&c.heading.as_str()) {
            known.push(&c.heading);
        }
    }
    let typing = &mut state.servers.server_settings_channels.new_heading;
    let own = !draft.heading.trim().is_empty() && !known.contains(&draft.heading.trim());
    let fresh = own || *typing == ch.id;
    let now = if fresh {
        t("server_settings.channels.heading_new")
    } else if draft.heading.trim().is_empty() {
        t("server_settings.channels.no_heading")
    } else {
        headings::words(draft.heading.trim())
    };
    let mut picked = None;
    egui::ComboBox::from_id_salt("channel_heading")
        .selected_text(now)
        .width(ui.available_width() - ui.spacing().item_spacing.x)
        .show_ui(ui, |ui| {
            let mut offer = |on: bool, words: &str, then: Option<&str>| {
                if ui.selectable_label(on, words).hint("server_settings.channels.heading_hint").clicked() {
                    picked = Some(then.map(str::to_string));
                }
            };
            offer(!fresh && draft.heading.trim().is_empty(), t("server_settings.channels.no_heading"), Some(""));
            for h in &known {
                offer(!fresh && draft.heading.trim() == *h, headings::words(h), Some(*h));
            }
            offer(fresh, t("server_settings.channels.heading_new"), None);
        })
        .response
        .hint("server_settings.channels.heading_hint");
    match picked {
        Some(Some(heading)) => {
            draft.heading = heading;
            typing.clear();
        }
        // The box starts with the heading it has, so nothing is lost by looking.
        Some(None) => typing.clone_from(&ch.id),
        None => {}
    }
    if fresh {
        line_box(ui, &mut draft.heading, "server_settings.channels.heading_new_hint");
    }
}

/// Whether the servers linked with this one have the channel too, naming them; the room that never travels says so
/// in place of a switch.
fn linked_switch(ui: &mut Ui, theme: &Theme, state: &GuiState, ch: &ChatChannel, draft: &mut ChannelDraft, acts: &mut Vec<Act>) {
    if ch.local_only {
        draft.federated = false;
        widgets::subsection_label(ui, theme, t("server_settings.channels.linked"));
        widgets::body_hint(ui, theme, t("server_settings.channels.linked_never"));
        return;
    }
    // Who they are, once the server has said (federation.list).
    let servers: Option<Vec<&str>> = state.servers.admin_console.federation.as_ref().and_then(|v| v["peers"].as_array()).map(|all| all.iter().filter(|p| p["federates"] == true).filter_map(|p| p["name"].as_str()).collect());
    let nobody = servers.as_ref().is_some_and(|s| s.is_empty());
    let on = match servers {
        Some(s) if !s.is_empty() => tf("server_settings.channels.linked_on_named", &[("servers", &s.join(t("common.list_separator")))]),
        Some(_) => t("server_settings.channels.linked_on_nobody").to_string(),
        None => t("server_settings.channels.linked_on").to_string(),
    };
    widgets::with_hint(ui, "server_settings.channels.linked_hint", |ui| {
        widgets::said_switch(ui, theme, t("server_settings.channels.linked"), &mut draft.federated, &on, t("server_settings.channels.linked_off"))
    });
    if nobody && draft.federated && Button::ghost(t("server_settings.topics.linked.name")).hint("server_settings.channels.go_linked_hint").show(ui, theme) {
        acts.push(Act::Linked);
    }
}

/// The longest message: what each person's role allows, or a length of its own for everybody here.
fn longest_box(ui: &mut Ui, theme: &Theme, draft: &mut ChannelDraft) {
    let choices = [t("server_settings.channels.longest_role").to_string(), t("server_settings.channels.longest_own").to_string()];
    let hints = [t("server_settings.channels.longest_role_hint"), t("server_settings.channels.longest_own_hint")];
    let own = usize::from(draft.max_chars > 0);
    let picked = ui.horizontal_wrapped(|ui| widgets::cover_tile::choice_pills(ui, theme, &choices, own, &hints)).inner;
    match picked {
        Some(0) => draft.max_chars = 0,
        Some(_) => draft.max_chars = FIRST_LENGTH,
        None => {}
    }
    if draft.max_chars > 0 {
        ui.horizontal(|ui| {
            let most = chat_access::CHANNEL_LINE_CEILING as u32;
            ui.add(egui::DragValue::new(&mut draft.max_chars).range(1..=most).speed(10.0)).hint("server_settings.channels.longest_box_hint");
            ui.label(RichText::new(t("server_settings.channels.longest_unit")).size(theme.font_size_body).color(theme.text_secondary()));
        });
    }
}

/// The end of the channel: its place in the list, and, apart from everything, Delete.
fn ending(ui: &mut Ui, theme: &Theme, state: &GuiState, ch: &ChatChannel, acts: &mut Vec<Act>) {
    titled(ui, theme, t("server_settings.channels.place"), |ui| {
        ui.horizontal_wrapped(|ui| {
            for (by, name, hint) in [(-1, t("server_settings.channels.up"), "server_settings.channels.up_hint"), (1, t("server_settings.channels.down"), "server_settings.channels.down_hint")] {
                let can = step(&state.chat.chat_channels, &ch.id, by).is_some();
                if Button::secondary(name).disabled(!can).hint_dyn(hint).show(ui, theme) {
                    acts.push(Act::Step(by));
                }
            }
        });
    });
    ui.separator();
    ui.add_space(theme.spacing_md);
    let say = |ui: &mut Ui, words: &str, ink: egui::Color32| {
        ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_body).color(ink)).wrap());
        ui.add_space(theme.spacing_sm);
    };
    if ch.id == chat_access::MAIN_CHANNEL {
        say(ui, t("server_settings.channels.delete_never"), theme.text_secondary());
        return;
    }
    if state.servers.server_settings_channels.deleting != ch.id {
        say(ui, t("server_settings.channels.delete_about"), theme.text_secondary());
        let name = tf("server_settings.channels.delete", &[("name", &ch.name)]);
        if Button::danger(&name).hint("server_settings.channels.delete_hint").show(ui, theme) {
            acts.push(Act::AskDelete);
        }
        return;
    }
    say(ui, &tf("server_settings.channels.delete_sure", &[("name", &ch.name)]), theme.danger());
    ui.horizontal_wrapped(|ui| {
        if Button::danger(t("server_settings.channels.delete_yes")).hint("server_settings.channels.delete_yes_hint").show(ui, theme) {
            acts.push(Act::Delete);
        }
        if Button::secondary(t("server_settings.channels.keep_it")).hint("server_settings.channels.keep_it_hint").show(ui, theme) {
            acts.push(Act::KeepIt);
        }
    });
}

fn act(state: &mut GuiState, ch: Option<&ChatChannel>, act: Act) {
    let page = &mut state.servers.server_settings_channels;
    match (act, ch) {
        (Act::ToList, _) => {
            page.chosen.clear();
            page.making = false;
        }
        (Act::Save, Some(ch)) => save(state, ch),
        (Act::PutBack, Some(ch)) => {
            page.new_heading.clear();
            if state.servers.server_settings_channel_drafts.remove(&ch.id).is_none() {
                if let Some((_, before)) = page.before.clone() {
                    state.servers.server_settings_channel_drafts.insert(ch.id.clone(), before);
                    save(state, ch);
                    // Back as it was, so there is no Save to undo any more; unless this one could not be sent.
                    if !state.servers.server_settings_channel_drafts.contains_key(&ch.id) {
                        state.servers.server_settings_channels.before = None;
                    }
                }
            }
        }
        (Act::Step(by), Some(ch)) => {
            if let Some(order) = step(&state.chat.chat_channels, &ch.id, by) {
                put(state, ch, order, &ch.heading);
            }
        }
        (Act::Pin, Some(ch)) => {
            let line = if connected(state) {
                super::send_slash_in(state, &ch.id, "/pin");
                StatusLine::done(tf("server_settings.channels.pin_asked", &[("name", &ch.name)]))
            } else {
                StatusLine::problem(t("server_settings.channels.offline"))
            };
            state.servers.server_settings_status = line;
        }
        (Act::Linked, _) => contents::open(state, "linked"),
        (Act::AskDelete, Some(ch)) => page.deleting = ch.id.clone(),
        (Act::KeepIt, _) => page.deleting.clear(),
        (Act::Delete, Some(ch)) => {
            page.deleting.clear();
            let line = if connected(state) {
                super::send_slash(state, &format!("/channel-delete {}", ch.id));
                state.servers.server_settings_channel_drafts.remove(&ch.id);
                StatusLine::done(tf("server_settings.channels.delete_asked", &[("name", &ch.name)]))
            } else {
                StatusLine::problem(t("server_settings.channels.offline"))
            };
            state.servers.server_settings_status = line;
        }
        (_, None) => {}
    }
}

fn connected(state: &GuiState) -> bool {
    state.chat.ws_client.as_ref().is_some_and(|c| c.is_connected())
}

fn send(state: &GuiState, msg: serde_json::Value) {
    if let Some(client) = &state.chat.ws_client {
        client.send(&msg.to_string());
    }
}

// ── A new channel ───────────────────────────────────────────────────────────

/// The name a new channel is made with, from what was typed: small letters a to z, numbers, - and _, a dash for a
/// space. The relay takes no other; afterwards it can be given any name.
fn first_name(typed: &str) -> String {
    let mut out = String::new();
    for c in typed.trim().chars() {
        let c = if c.is_whitespace() { '-' } else { c.to_ascii_lowercase() };
        if (c.is_ascii_alphanumeric() || c == '_' || (c == '-' && !out.is_empty() && !out.ends_with('-'))) && out.len() < NEW_NAME {
            out.push(c);
        }
    }
    out.trim_end_matches('-').to_string()
}

fn new_channel(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    ui.label(RichText::new(t("server_settings.channels.new_title")).size(theme.font_size_heading).color(theme.text_strong()));
    ui.add_space(theme.spacing_sm);
    let (mut make, mut cancel) = (false, false);
    let still = state.prefs.settings.reduce_motion;
    let rooms = &state.chat.chat_channels;
    let draft = &mut state.servers.server_settings_new_channel;
    widgets::fling::vertical(ui, "server_settings_new_channel", still, ScrollArea::vertical().auto_shrink([false, false]), |ui| {
        titled(ui, theme, t("server_settings.channels.name"), |ui| {
            ui.add(egui::TextEdit::singleline(&mut draft.name).desired_width(f32::INFINITY)).hint("server_settings.channels.new_name_hint");
        });
        let name = first_name(&draft.name);
        let taken = rooms.iter().any(|c| c.id == name);
        let (says, ink) = if draft.name.trim().is_empty() {
            (t("server_settings.channels.new_rule").to_string(), theme.text_muted())
        } else if name.is_empty() {
            (t("server_settings.channels.new_letters").to_string(), theme.warning())
        } else if taken {
            (tf("server_settings.channels.new_taken", &[("name", &name)]), theme.warning())
        } else {
            (tf("server_settings.channels.new_called", &[("name", &name)]), theme.success())
        };
        ui.add(egui::Label::new(RichText::new(says).size(theme.font_size_small).color(ink)).wrap());
        ui.add_space(theme.spacing_md);
        titled(ui, theme, t("server_settings.channels.about"), |ui| line_box(ui, &mut draft.description, "server_settings.channels.about_hint"));
        widgets::body_hint(ui, theme, t("server_settings.channels.new_after"));
        ui.add_space(theme.spacing_md);
        ui.horizontal_wrapped(|ui| {
            make = Button::primary(t("server_settings.channels.make")).disabled(name.is_empty() || taken).hint("server_settings.channels.make_hint").show(ui, theme);
            cancel = Button::secondary(t("common.cancel")).hint("server_settings.channels.make_cancel_hint").show(ui, theme);
        });
    });
    if cancel {
        state.servers.server_settings_new_channel = ChannelDraft::default();
        state.servers.server_settings_channels.making = false;
    }
    if make {
        make_channel(state);
    }
}

fn make_channel(state: &mut GuiState) {
    let draft = state.servers.server_settings_new_channel.clone();
    // Step F's recovery-phrase guard: words that hold it are not sent.
    if crate::engine::warnings::guard_stops(state, &[&draft.name, &draft.description]) {
        state.servers.server_settings_status = StatusLine::problem(t("server_settings.channels.phrase"));
        return;
    }
    if !connected(state) {
        state.servers.server_settings_status = StatusLine::problem(t("server_settings.channels.offline"));
        return;
    }
    let name = first_name(&draft.name);
    super::send_slash(state, format!("/channel-create {name} {}", draft.description.trim()).trim_end());
    state.servers.server_settings_new_channel = ChannelDraft::default();
    state.servers.server_settings_status = StatusLine::done(tf("server_settings.channels.make_asked", &[("name", &name)]));
    let page = &mut state.servers.server_settings_channels;
    page.making = false;
    page.made = name;
}

// ── What is typed, and Save ─────────────────────────────────────────────────

/// A channel's boxes as the channel stands: what they show until somebody changes them.
pub(crate) fn draft_of(ch: &ChatChannel) -> ChannelDraft {
    ChannelDraft {
        name: ch.name.clone(),
        description: ch.description.clone(),
        read_level: ch.read_level,
        post_level: ch.post_level,
        federated: ch.federated,
        voice_enabled: ch.voice_enabled,
        max_chars: ch.max_chars,
        pinned_text: ch.pinned_text.clone(),
        keep_minutes: ch.keep_minutes,
        heading: ch.heading.clone(),
    }
}

/// What the boxes change from the channel, by their names on the page (empty: nothing). Words count as the relay
/// keeps them, trimmed; who can post counts as it will be kept, never wider than who can read; sharing does not
/// count for the room that never travels.
fn changes(ch: &ChatChannel, d: &ChannelDraft) -> Vec<&'static str> {
    let post = chat_access::normalized_post(d.read_level, d.post_level);
    [
        (d.name.trim() != ch.name, t("server_settings.channels.name")),
        (d.heading.trim() != ch.heading, t("server_settings.channels.heading")),
        (d.description.trim() != ch.description, t("server_settings.channels.about")),
        (d.pinned_text.trim() != ch.pinned_text, t("server_settings.channels.pinned")),
        (d.read_level != ch.read_level, t("chat.level_read_label")),
        (post != ch.post_level, t("chat.level_post_label")),
        (d.voice_enabled != ch.voice_enabled, t("server_settings.channels.voice")),
        (!ch.local_only && d.federated != ch.federated, t("server_settings.channels.linked")),
        (d.keep_minutes != ch.keep_minutes, t("keep_time.label")),
        (d.max_chars != ch.max_chars, t("server_settings.channels.longest")),
    ]
    .into_iter()
    .filter_map(|(differs, name)| differs.then_some(name))
    .collect()
}

/// Save the channel's boxes, or say why not: it needs a name, no recovery phrase in its words (step F's guard) and a
/// connection. What is saved is shown here at once and sent as `channel_update`; the relay keeps it and sends
/// every app the new list. What is not saved stays typed.
fn save(state: &mut GuiState, ch: &ChatChannel) {
    let Some(draft) = state.servers.server_settings_channel_drafts.get(&ch.id).cloned() else { return };
    let changed = changes(ch, &draft);
    let why = if draft.name.trim().is_empty() {
        Some(t("server_settings.channels.no_name"))
    } else if crate::engine::warnings::guard_stops(state, &[&draft.name, &draft.description, &draft.pinned_text, &draft.heading]) {
        Some(t("server_settings.channels.phrase"))
    } else if !connected(state) {
        Some(t("server_settings.channels.offline"))
    } else {
        None
    };
    if let Some(why) = why {
        state.servers.server_settings_status = StatusLine::problem(tf("server_settings.channels.not_saved", &[("name", &ch.name), ("why", &why)]));
        return;
    }
    let post = chat_access::normalized_post(draft.read_level, draft.post_level);
    let (name, about, pinned, heading) = (draft.name.trim(), draft.description.trim(), draft.pinned_text.trim(), draft.heading.trim());
    let federated = draft.federated && !ch.local_only;
    if let Some(c) = state.chat.chat_channels.iter_mut().find(|c| c.id == ch.id) {
        c.name = name.to_string();
        c.description = about.to_string();
        c.read_level = draft.read_level;
        c.post_level = post;
        c.voice_enabled = draft.voice_enabled;
        c.federated = federated;
        c.max_chars = draft.max_chars;
        c.pinned_text = pinned.to_string();
        c.keep_minutes = draft.keep_minutes;
        c.heading = heading.to_string();
    }
    send(state, serde_json::json!({
        "type": "channel_update",
        "channel_id": ch.id,
        "name": name,
        "description": about,
        "read_level": draft.read_level.as_str(),
        "post_level": post.as_str(),
        "voice_enabled": draft.voice_enabled,
        "federated": federated,
        "max_chars": draft.max_chars,
        "pinned_text": pinned,
        "keep_minutes": draft.keep_minutes.unwrap_or(keeping::AS_SERVER),
        "heading": heading,
    }));
    state.servers.server_settings_status = StatusLine::done(tf("server_settings.channels.saved", &[("name", &name), ("what", &changed.join(t("common.list_separator")))]));
    state.servers.server_settings_channel_drafts.remove(&ch.id);
    let page = &mut state.servers.server_settings_channels;
    page.new_heading.clear();
    page.before = Some((ch.id.clone(), draft_of(ch)));
}

#[cfg(test)]
#[path = "channels_tests.rs"]
mod tests;

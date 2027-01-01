//! Chat access levels in the desktop app's chat (2026-11-02, docs/design/chat-access.md).
//!
//! - **The line just above the box you type in**, for a server channel: who can read it ("Anyone
//!   can read this, even without signing up." and so on), then why you cannot post there, or, for a
//!   member not yet verified, the one-link rule with a glossary card saying what Verified means,
//!   and last how long the room keeps its messages (chat/keep_time.rs, BUG-469).
//! - **The two choices** an admin sets a channel's levels with, in Server Settings > Channels.
//! - **Whether a poster's links show as links.** A line from someone below Verified on this server
//!   has its links and its picture and file addresses drawn as plain words: no picture pulled in,
//!   no card, nothing to click (the website draws them the same way, web/chat/app.js `formatBody`).
//!
//! The levels and the rules are `humanity_protocol::chat_access`, the relay's own, and the relay
//! enforces them (src/relay/chat_access.rs): what is here only says them and draws by them.

use egui::RichText;

use humanity_core::i18n::{t, t_marked, tf};
use humanity_protocol::chat_access::{self as access, PostLevel, Rank, ReadLevel};

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::{ChatMessage, GuiState};

/// The rank of `key` on the active server, from the member list's role and the roles list (a role
/// the admins made counts by its trust level). Someone the list does not name (a federated poster,
/// the server's own announcements) reads as a Member, so their links are plain words.
pub(crate) fn rank_of(state: &GuiState, key: &str) -> Rank {
    if key.starts_with("bot_") {
        return Rank::Admin; // the server's own bots, signed in with its bot secret
    }
    let Some(user) = state.chat.chat_users.iter().find(|u| u.public_key == key) else { return Rank::Member };
    let trust = state.chat.chat_roles.iter().find(|r| r.id == user.role).map_or(0, |r| r.trust_level);
    access::rank_for_member(&user.role, trust)
}

/// The badge of `msg`'s writer's role on the active server, beside their name as in the list of members. None for
/// a line from another server, whose roles are its own.
pub(crate) fn badge_of(state: &GuiState, theme: &Theme, msg: &ChatMessage) -> Option<widgets::role_badge::RoleBadge> {
    if !msg.origin.is_network() || !msg.origin_server.is_empty() {
        return None;
    }
    let user = state.chat.chat_users.iter().find(|u| u.public_key == msg.sender_key)?;
    widgets::role_badge::of(theme, &state.chat.chat_roles, &user.role)
}

/// Whether `msg`'s links and picture and file addresses are drawn as links, pictures and files:
/// its poster is Verified or above on this server. In a direct message, a group or the scratchpad
/// (not channels) they are, as before.
pub(crate) fn shows_links(state: &GuiState, msg: &ChatMessage) -> bool {
    super::is_private_channel(&state.chat.chat_active_channel) || access::shows_links(rank_of(state, &msg.sender_key))
}

/// The channel the box you type in posts to, when it is one of the active server's channels.
fn active_channel(state: &GuiState) -> Option<&crate::gui::ChatChannel> {
    let active = state.chat.chat_active_channel.as_str();
    if super::is_private_channel(active) {
        return None;
    }
    let room = super::commons_room_of(active).unwrap_or(active);
    state.chat.chat_channels.iter().find(|c| c.id == room)
}

/// The words of the line above the box for a channel with these levels, for someone of `me`: who
/// can read it, then (marked for the glossary) why `me` cannot post there, or the one-link rule
/// below Verified.
pub(crate) fn audience_words(read: ReadLevel, post: PostLevel, me: Rank) -> (&'static str, Option<&'static str>) {
    let who_reads = match read {
        ReadLevel::Anyone => t("chat.access_read_anyone"),
        ReadLevel::Members => t("chat.access_read_members"),
        ReadLevel::Verified => t("chat.access_read_verified"),
    };
    let more = if !access::may_post(read, post, me) {
        Some(match access::normalized_post(read, post) {
            PostLevel::Mods => t_marked("chat.access_post_mods"),
            PostLevel::Verified => t_marked("chat.access_post_verified"),
            PostLevel::Members => t_marked("chat.access_post_members"),
        })
    } else if me < Rank::Verified {
        Some(t_marked("chat.access_one_link"))
    } else {
        None
    };
    (who_reads, more)
}

/// Paint a channel's read-level badge in `rect` (docs/design/chat-access.md 6.1, the operator:
/// "Anyone, members, verified, mods/admins"): a globe for Anyone, a person for Members, a tick for
/// Verified. Painted shapes, so no glyph the font draws as a box; a channel where only moderators
/// and admins post also carries the sidebar's eye. The website draws the same three icons.
pub(crate) fn paint_level_badge(painter: &egui::Painter, rect: egui::Rect, read: ReadLevel, color: egui::Color32) {
    match read {
        ReadLevel::Anyone => widgets::icons::paint_globe(painter, rect, color),
        ReadLevel::Members => widgets::icons::paint_person(painter, rect, color),
        ReadLevel::Verified => widgets::icons::paint_check(painter, rect, color),
    }
}

/// A badge's hint: who can read the channel and who can post in it.
pub(crate) fn badge_hint(read: ReadLevel, post: PostLevel) -> String {
    let post = access::normalized_post(read, post);
    tf("chat.badge_hint", &[("read", &read_word(read)), ("post", &post_word(post))])
}

/// Show the badge's hint under the pointer (the sidebar's rows paint their badge, so it has no
/// response of its own to hang a hint on).
pub(crate) fn badge_tooltip(ui: &egui::Ui, channel: &str, read: ReadLevel, post: PostLevel) {
    let hint = badge_hint(read, post);
    egui::Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), egui::Id::unique(("channel_level_badge", channel)), egui::PopupAnchor::Pointer).gap(12.0).show(|ui| {
        ui.label(hint);
    });
}

/// The id of the badge on the line above the box.
pub(crate) const COMPOSER_BADGE_ID: &str = "chat_composer_level_badge";

/// The badge as a widget of its own, its hint under the pointer (the line above the box).
fn level_badge(ui: &mut egui::Ui, theme: &Theme, read: ReadLevel, post: PostLevel) -> egui::Response {
    let size = (theme.font_size_small * 1.1).min(14.0);
    let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(size), egui::Sense::hover());
    // A known id, so the badge can be found and rested on (chat/access_tests.rs).
    let resp = ui.interact(rect, egui::Id::unique(COMPOSER_BADGE_ID), egui::Sense::hover());
    paint_level_badge(ui.painter(), rect, read, theme.text_muted());
    // At once under the pointer, as the glossary cards beside it open (no hover delay).
    if resp.hovered() {
        badge_tooltip(ui, "composer_line", read, post);
    }
    resp
}

/// The line above the box you type in: who can read this channel, and what you may post here.
/// Nothing for a direct message, a group or the scratchpad.
pub(crate) fn draw_audience_line(ui: &mut egui::Ui, theme: &Theme, state: &GuiState) {
    let Some(ch) = active_channel(state) else { return };
    let (who_reads, more) = audience_words(ch.read_level, ch.post_level, rank_of(state, &state.profile.profile_public_key));
    ui.horizontal_wrapped(|ui| {
        ui.add_space(12.0);
        ui.spacing_mut().item_spacing.x = theme.spacing_xs;
        level_badge(ui, theme, ch.read_level, ch.post_level);
        ui.label(RichText::new(who_reads).size(theme.font_size_small).color(theme.text_muted()));
        if let Some(more) = more {
            widgets::glossary_words(ui, theme, more, theme.font_size_small, theme.text_muted());
        }
        if let Some(kept) = super::keep_time::kept_here(state, ch) {
            ui.label(RichText::new(kept).size(theme.font_size_small).color(theme.text_muted()));
        }
    });
}

/// The same on a phone, in the room left in the row under the box (chat/composer_tools.rs): the
/// badge and who reads, on one line cut short; the badge says it all under the pointer.
pub(crate) fn draw_audience_compact(ui: &mut egui::Ui, theme: &Theme, state: &GuiState) {
    let Some(ch) = active_channel(state) else { return };
    let (who_reads, _) = audience_words(ch.read_level, ch.post_level, rank_of(state, &state.profile.profile_public_key));
    ui.spacing_mut().item_spacing.x = theme.spacing_xs;
    level_badge(ui, theme, ch.read_level, ch.post_level);
    ui.add(egui::Label::new(RichText::new(who_reads).size(theme.font_size_small).color(theme.text_muted())).truncate());
}

/// Who reads, what I may post and how long messages are kept, as words only (a phone's About this room, chat/phone_header.rs).
pub(crate) fn draw_audience_words(ui: &mut egui::Ui, theme: &Theme, state: &GuiState) {
    let Some(ch) = active_channel(state) else { return };
    let (who_reads, more) = audience_words(ch.read_level, ch.post_level, rank_of(state, &state.profile.profile_public_key));
    ui.add(egui::Label::new(RichText::new(who_reads).color(theme.text_primary())).wrap());
    if let Some(more) = more {
        widgets::glossary_words(ui, theme, more, theme.font_size_body, theme.text_secondary());
    }
    if let Some(kept) = super::keep_time::kept_here(state, ch) {
        ui.add(egui::Label::new(RichText::new(kept).color(theme.text_secondary())).wrap());
    }
}

/// A read level's name, as the pickers show it.
pub(crate) fn read_word(level: ReadLevel) -> &'static str {
    match level {
        ReadLevel::Anyone => t("chat.level_anyone"),
        ReadLevel::Members => t("chat.level_members"),
        ReadLevel::Verified => t("chat.level_verified"),
    }
}

/// A post level's name, as the pickers show it.
pub(crate) fn post_word(level: PostLevel) -> &'static str {
    match level {
        PostLevel::Members => t("chat.level_members"),
        PostLevel::Verified => t("chat.level_verified"),
        PostLevel::Mods => t("chat.level_mods"),
    }
}

fn read_hint(level: ReadLevel) -> &'static str {
    match level {
        ReadLevel::Anyone => t("chat.level_anyone_hint"),
        ReadLevel::Members => t("chat.level_members_hint"),
        ReadLevel::Verified => t("chat.level_verified_hint"),
    }
}

fn post_hint(level: PostLevel) -> &'static str {
    match level {
        PostLevel::Members => t("chat.level_members_hint"),
        PostLevel::Verified => t("chat.level_verified_hint"),
        PostLevel::Mods => t("chat.level_mods_hint"),
    }
}

/// Choose who can read: a pill for each, and under them what the chosen one means. True when it changed.
pub(crate) fn read_choice(ui: &mut egui::Ui, theme: &Theme, level: &mut ReadLevel) -> bool {
    let all: Vec<_> = ReadLevel::ALL.iter().map(|l| (*l, read_word(*l), read_hint(*l))).collect();
    choice(ui, theme, &all, level)
}

/// Choose who can post, of those who may read: nobody posts where they cannot read.
pub(crate) fn post_choice(ui: &mut egui::Ui, theme: &Theme, read: ReadLevel, level: &mut PostLevel) -> bool {
    let all: Vec<_> = PostLevel::ALL.iter().filter(|l| access::normalized_post(read, **l) == **l).map(|l| (*l, post_word(*l), post_hint(*l))).collect();
    let mut shown = access::normalized_post(read, *level);
    let changed = choice(ui, theme, &all, &mut shown);
    if changed {
        *level = shown;
    }
    changed
}

fn choice<L: Copy + PartialEq>(ui: &mut egui::Ui, theme: &Theme, all: &[(L, &'static str, &'static str)], level: &mut L) -> bool {
    let words: Vec<String> = all.iter().map(|(_, word, _)| word.to_string()).collect();
    let hints: Vec<&str> = all.iter().map(|(.., hint)| *hint).collect();
    let now = all.iter().position(|(l, ..)| l == level).unwrap_or(0);
    let picked = ui.horizontal_wrapped(|ui| widgets::cover_tile::choice_pills(ui, theme, &words, now, &hints)).inner;
    ui.add(egui::Label::new(RichText::new(hints[picked.unwrap_or(now)]).size(theme.font_size_small).color(theme.text_secondary())).wrap());
    if let Some(i) = picked {
        *level = all[i].0;
    }
    picked.is_some()
}

#[cfg(test)]
#[path = "access_tests.rs"]
mod tests;

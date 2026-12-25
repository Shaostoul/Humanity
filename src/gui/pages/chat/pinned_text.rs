//! The text pinned at the top of a room (2026-12-24, docs/design/chat-channels.md section 8), above
//! its messages, on the Chat page, a phone and the chat box on the other pages: what the room is
//! for and how to use it. The operator: "make sure all channels have the perfect pinned message
//! that defaults shown at the top of the channel. The channel messages appear south of the pinned
//! message".
//!
//! WHAT IS SHOWN: the room's own text (`ChatChannel::pinned_text`, which an admin writes in Server
//! Settings > Channels; the default channels come with one, `data/server/default_channels.json`),
//! and in a room without one its newest pinned message with who wrote it. The other pinned
//! messages open from the button beside it (chat/modals.rs), as from the composer's.
//!
//! FOLDED: a press folds it to one line and another opens it. The fold is kept on this device with
//! the text's fingerprint, so a room's NEW text is shown open once more. In a very short window
//! (a phone's keyboard is up) it is one line whatever was chosen. A long text scrolls in its own
//! third of the room: the messages keep the rest.

use egui::{RichText, Vec2};

use super::norm_server_url;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, hint::Hint};
use crate::gui::GuiState;
use humanity_core::i18n::{t, tf, tn};

/// Under this many points of room for the text and the messages together, the text is one line.
const SHORT_ROOM: f32 = 0.0;

/// What stands at a room's top.
pub(crate) struct Pinned {
    /// The words, in the reader's language when they are the ones the room came with; their
    /// glossary marks (`[[term]]`) kept.
    pub words: String,
    /// Whether the words are ours, so their glossary marks are drawn.
    pub ours: bool,
    /// Who wrote it, for a pinned message shown in place of a text.
    pub by: Option<String>,
    /// Pinned messages besides what is shown here.
    pub more: usize,
    /// Where its fold is kept, and the fingerprint of these words.
    fold: (String, String),
}

/// What stands at the top of the open room, or None: a private conversation, a room with nothing
/// pinned, or one this app does not know yet.
pub(crate) fn of(state: &GuiState) -> Option<Pinned> {
    let active = state.chat.chat_active_channel.as_str();
    if super::is_private_channel(active) {
        return None;
    }
    let room = super::commons_room_of(active).unwrap_or(active); // a linked room, whichever server's
    let channel = state.chat.chat_channels.iter().find(|c| c.id == room)
        .or_else(|| state.chat.connections.iter().flat_map(|c| &c.channels).find(|c| c.id == room && c.federated));
    let pins = state.chat.chat_pins.get(room).map_or(&[][..], |p| p.as_slice());
    let fold = |text: &str| (format!("{}#{room}", norm_server_url(&state.servers.server_url)), humanity_core::i18n::fingerprint(text));
    if let Some(text) = channel.map(|c| c.pinned_text.as_str()).filter(|t| !t.is_empty()) {
        let key = crate::relay::default_channels::pinned_key(room, text);
        let words = key.map_or_else(|| text.to_string(), |k| humanity_core::i18n::t_marked_dyn(k).to_string());
        return Some(Pinned { words, ours: key.is_some(), by: None, more: pins.len(), fold: fold(text) });
    }
    let newest = pins.last()?;
    Some(Pinned { words: newest.content.clone(), ours: false, by: Some(newest.from_name.clone()), more: pins.len() - 1, fold: fold(&newest.content) })
}

/// Whether the person folded these very words in this room on this device.
fn folded(state: &GuiState, p: &Pinned) -> bool {
    state.chat.pinned_folded.get(&p.fold.0) == Some(&p.fold.1)
}

/// The strip, at the top of what `ui` has left; nothing when the room has nothing pinned.
pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let Some(p) = of(state) else { return };
    let room = ui.available_height();
    let short = room < SHORT_ROOM;
    let open = !folded(state, &p) && !short;
    let icon = theme.font_size_body;
    let mut toggle = false;
    let frame = egui::Frame::new().fill(theme.bg_card()).inner_margin(egui::Margin {
        left: (theme.row_accent_width + theme.spacing_sm) as i8,
        right: theme.spacing_sm as i8,
        top: theme.spacing_xs as i8,
        bottom: theme.spacing_xs as i8,
    });
    let out = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        // The words' width leaves the fold's button its own column at the right edge.
        let column = icon + theme.spacing_sm;
        let words_w = (ui.available_width() - column).max(80.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.vertical(|ui| {
                ui.set_width(words_w);
                if open {
                    if let Some(by) = &p.by {
                        widgets::emoji::label(ui, RichText::new(tf("chat.pinned_text.by", &[("name", by)])).size(theme.font_size_small).color(theme.text_muted()));
                    }
                    let area = egui::ScrollArea::vertical().max_height((room / 3.0).max(60.0)).auto_shrink([false, true]);
                    let reduce = state.prefs.settings.reduce_motion;
                    widgets::fling::vertical(ui, "chat_pinned_text_scroll", reduce, area, |ui| words(ui, theme, &p));
                    if p.more > 0 && widgets::Button::ghost(&tn("chat.pinned_text.more", p.more as i64, &[])).size(widgets::ButtonSize::Small).hint("chat.pinned_text.more_hint").show(ui, theme) {
                        state.chat.chat_pins_open = true;
                    }
                } else {
                    let line = humanity_core::i18n::plain(&p.words).split_whitespace().collect::<Vec<_>>().join(" ");
                    let line = RichText::new(line).size(theme.font_size_small).color(theme.text_muted());
                    let r = ui.add(widgets::emoji::Label::new(line).truncate().sense(egui::Sense::click()));
                    toggle |= r.hint("chat.pinned_text.open_hint").clicked();
                }
            });
            ui.add_space(theme.spacing_sm);
            // In a short window there is nothing to open: the button would do nothing.
            if !short {
                let (rect, r) = widgets::icons::icon_button(ui, icon);
                let color = if r.hovered() { theme.text_primary() } else { theme.text_muted() };
                let paint = if open { widgets::icons::paint_triangle_down } else { widgets::icons::paint_triangle_right };
                paint(ui.painter(), rect.shrink(icon * 0.15), color);
                let key = if open { "chat.pinned_text.fold_hint" } else { "chat.pinned_text.open_hint" };
                toggle |= r.called(t("chat.pinned_text.title")).hint(key).clicked();
            }
        });
    });
    let r = out.response.rect;
    ui.painter().rect_filled(egui::Rect::from_min_size(r.min, Vec2::new(theme.row_accent_width, r.height())), 0.0, theme.accent());
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique(RECT_ID), r));
    if toggle && !short {
        if open {
            state.chat.pinned_folded.insert(p.fold.0, p.fold.1);
        } else {
            state.chat.pinned_folded.remove(&p.fold.0);
        }
        state.save_settings();
    }
}

/// Where the strip was drawn, for the layout tests.
pub(crate) const RECT_ID: &str = "chat_pinned_text_rect";

/// The words themselves: ours with their glossary terms, anybody else's with their web addresses
/// as links, line by line as they were written.
fn words(ui: &mut egui::Ui, theme: &Theme, p: &Pinned) {
    if p.ours {
        widgets::glossary_words(ui, theme, &p.words, theme.font_size_body, theme.text_primary());
        return;
    }
    use widgets::msg_format::{parse, SpanKind};
    for line in p.words.lines() {
        let (shown, spans) = parse(line);
        let links: Vec<(usize, usize, String)> = spans.iter().filter_map(|s| match &s.kind {
            SpanKind::Link(url) if url.is_empty() => Some((s.start, s.len, url.clone())),
            _ => None,
        }).collect();
        let body = |s: String| RichText::new(s).size(theme.font_size_body).color(theme.text_primary());
        if links.is_empty() {
            widgets::emoji::label(ui, body(shown));
            continue;
        }
        let chars: Vec<char> = shown.chars().collect();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let mut at = 0;
            for (start, len, url) in links {
                if start > at {
                    ui.label(body(chars[at..start].iter().collect()));
                }
                let words: String = chars[start..start + len].iter().collect();
                if ui.link(RichText::new(words).size(theme.font_size_body)).on_hover_text(&url).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                }
                at = start + len;
            }
            if at < chars.len() {
                ui.label(body(chars[at..].iter().collect()));
            }
        });
    }
}

#[cfg(test)]
#[path = "pinned_text_tests.rs"]
mod tests;

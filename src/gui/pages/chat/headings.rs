//! The headings rooms stand under in the chat's list (2026-12-24, docs/design/chat-channels.md
//! section 10): "The ship" over the ship's, the rings' and the towns' own rooms. A heading is a room's
//! own setting (Server Settings > Channels), not a thing of its own: it is drawn while a room stands
//! under it. The website's twin: `web/shared/room-headings.js`.

use super::*;
use crate::gui::ChatChannel;

/// The rooms in the order they are drawn, each by its place in `rooms`: the ones without a heading
/// first, then each heading's together, in the order the headings come in the server's list. A room
/// has `Some` heading when that heading is drawn above it. Only rooms that are `shown` count, so a
/// heading never stands over nothing.
pub(crate) fn grouped(rooms: &[ChatChannel], shown: impl Fn(&ChatChannel) -> bool) -> Vec<(usize, Option<String>)> {
    let mut headings = vec![""];
    for r in rooms {
        if !headings.contains(&r.heading.as_str()) {
            headings.push(&r.heading);
        }
    }
    let mut out = Vec::new();
    for heading in headings {
        let mut above = (!heading.is_empty()).then(|| heading.to_string());
        for (i, _) in rooms.iter().enumerate().filter(|(_, r)| r.heading == heading && shown(r)) {
            out.push((i, above.take()));
        }
    }
    out
}

/// A heading in the reader's language while it is one we give, else as its admin wrote it.
pub(crate) fn words(heading: &str) -> &str {
    crate::relay::default_channels::heading_key(heading).map_or(heading, |key| humanity_core::i18n::t_dyn(key))
}

/// Draw a heading on the rooms' own ground, its words where their names start.
pub(super) fn draw(ui: &mut egui::Ui, theme: &Theme, heading: &str) {
    let font = egui::FontId::proportional(theme.font_size_small);
    let line = ui.fonts_mut(|f| f.row_height(&font));
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), line + theme.spacing_xs), egui::Sense::hover());
    let p = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    p.rect_filled(rect, 0.0, theme.server_row_bg());
    let at = egui::pos2(rect.left() + super::channel_row::room_indent(theme), rect.bottom());
    widgets::emoji::text(&p, at, egui::Align2::LEFT_BOTTOM, words(heading), font, theme.text_muted());
}

#[cfg(test)]
#[path = "headings_tests.rs"]
mod tests;

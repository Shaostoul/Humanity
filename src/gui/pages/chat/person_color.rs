//! Who a name in the chat is, for its colour (2026-12-25; the operator: "I feel like we should make the user
//! names different color from the text. Even the unverified/verified."). The hue comes from the person's key
//! (`humanity_protocol::did`), how it is drawn from the theme (theme/people.rs); the website's twin is
//! web/shared/person-color.js. A bot and the server's own words are no one person: their names keep the words' ink.

use std::fmt::Display;

use egui::text::LayoutJob;
use egui::{Color32, FontId, TextFormat};
use humanity_protocol::did;

use crate::engine::member_rows::Row;
use crate::gui::ChatMessage;

/// The hue of whoever `key` names.
pub(crate) fn hue_of_key(key: &str) -> Option<u16> {
    (!key.is_empty() && !key.starts_with("bot_")).then(|| did::hue_of_key(key))
}

/// The hue of whoever wrote `msg`. A line from another server comes under that server's key and not its
/// writer's, so it goes by that key and the name it shows.
pub(crate) fn hue_of_line(msg: &ChatMessage) -> Option<u16> {
    if !msg.origin.is_network() {
        None
    } else if msg.origin_server.is_empty() {
        hue_of_key(&msg.sender_key)
    } else {
        Some(did::hue_of(&format!("fed:{}:{}", msg.origin_server, msg.sender_name)))
    }
}

/// The hue of somebody in the list of people: by their id, all the server gives of a key there.
pub(crate) fn hue_of_row(row: &Row) -> Option<u16> {
    if row.bot { None } else if row.id.is_empty() { hue_of_key(&row.key) } else { Some(did::hue_of(&row.id)) }
}

/// `before`, `name` and `after` as one line of text, the name in `own` and the rest in `ink`.
pub(crate) fn line(before: &str, name: &str, after: &str, size: f32, own: Color32, ink: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    for (words, color) in [(before, ink), (name, own), (after, ink)] {
        if !words.is_empty() {
            job.append(words, 0.0, TextFormat { font_id: FontId::proportional(size), color, ..Default::default() });
        }
    }
    job
}

/// The words of `key`, which name somebody (`{{name}}`), as [`line`] has them.
pub(crate) fn sentence(key: &'static str, name: &str, others: &[(&str, &dyn Display)], size: f32, own: Color32, ink: Color32) -> LayoutJob {
    const HERE: &str = "\u{1f}"; // a letter no words of the app hold
    let vars: Vec<(&str, &dyn Display)> = std::iter::once(("name", &HERE as &dyn Display)).chain(others.iter().copied()).collect();
    let words = humanity_core::i18n::tf(key, &vars);
    let (before, after) = words.split_once(HERE).unwrap_or((&words, ""));
    line(before, name, after, size, own, ink)
}

#[cfg(test)]
#[path = "person_color_tests.rs"]
mod tests;

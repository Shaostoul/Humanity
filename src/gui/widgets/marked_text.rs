//! Text with some of its words MARKED (2026-12-08, the search inside messages, gap C12 of
//! docs/design/mobile-pilot.md): the words a search found, shown on a wash of the theme's accent
//! inside the rest of the text, emoji drawn as pictures (`widgets::emoji::label`). The web twin is
//! the `.hos-mark` class (web/chat/modals.css, the only page that marks words so far), a `<mark>`
//! styled from the same tokens.
//!
//! The marks are byte ranges into `text` (as `humanity_core::text_find` gives them); a range that
//! is out of order, overlaps the one before it or does not fall on a character's edge is skipped
//! rather than trusted, so a wrong range can never panic the frame.

use egui::text::{LayoutJob, TextFormat};
use egui::{FontId, Response, Ui};

use crate::gui::theme::Theme;

/// How strongly the accent washes a marked word's background (the token itself, faded).
const MARK_WASH: f32 = 0.35;

/// The text laid out with its marks: plain sections in `color`, marked ones in the primary text
/// colour on the accent's wash, all in a body-sized font of `size`.
pub fn job(theme: &Theme, text: &str, marks: &[std::ops::Range<usize>], size: f32, color: egui::Color32) -> LayoutJob {
    let plain = TextFormat { font_id: FontId::proportional(size), color, ..Default::default() };
    let marked = TextFormat { background: theme.accent().gamma_multiply(MARK_WASH), color: theme.text_primary(), ..plain.clone() };
    let mut job = LayoutJob::default();
    let mut at = 0usize;
    for r in marks {
        let ok = r.start >= at && r.start < r.end && r.end <= text.len() && text.is_char_boundary(r.start) && text.is_char_boundary(r.end);
        if !ok {
            continue;
        }
        if r.start > at {
            job.append(&text[at..r.start], 0.0, plain.clone());
        }
        job.append(&text[r.start..r.end], 0.0, marked.clone());
        at = r.end;
    }
    if at < text.len() {
        job.append(&text[at..], 0.0, plain);
    }
    job
}

/// Draw `text` with `marks` washed in the accent, wrapping to the width given.
pub fn marked_text(ui: &mut Ui, theme: &Theme, text: &str, marks: &[std::ops::Range<usize>], size: f32, color: egui::Color32) -> Response {
    crate::gui::widgets::emoji::label(ui, job(theme, text, marks, size, color))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The marked words get the accent's wash, the rest none, and a range that does not fall on a
    /// character's edge (inside "é") is skipped instead of panicking. Seen red 2026-12-08 with every
    /// range trusted unchecked: the overlapping one cut the text out of bounds.
    #[test]
    fn marks_wash_only_the_found_words_and_a_bad_range_is_skipped() {
        let theme = crate::gui::theme::load_theme();
        let text = "the café well";
        // "café" is bytes 4..9 ("é" is two), "well" 10..14; 5..7 overlaps the first and is skipped.
        let j = job(&theme, text, &[4..9, 5..7, 10..14], 14.0, theme.text_secondary());
        let parts: Vec<(&str, bool)> = j.sections.iter().map(|s| (&text[s.byte_range.start.0..s.byte_range.end.0], s.format.background != egui::Color32::TRANSPARENT)).collect();
        assert_eq!(parts, vec![("the ", false), ("café", true), (" ", false), ("well", true)]);
        let bad = job(&theme, text, &[8..9], 14.0, theme.text_secondary());
        assert_eq!(bad.sections.len(), 1, "a range inside a letter is skipped");
    }
}

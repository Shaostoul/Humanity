//! Words with glossary terms in them (the ELI5 mandate, "the glossary on every
//! page", 2026-10-22): the desktop twin of the website's `[data-term]` overlay
//! (`web/shared/glossary.js`).
//!
//! A word a newcomer may not know is marked in its string in `data/i18n/`:
//! `[[relay]]`, or `[[relays|relay]]` when the shown word differs from the
//! glossary entry. This draws the string as one wrapping run of text, the marked
//! words underlined in the accent colour, and resting the pointer on one shows
//! its definition from `data/glossary.json` (the term, its category, the plain
//! definition and where to read more), the same card the website shows on a
//! click. A mark whose term the glossary lacks draws as plain text, and
//! `scripts/tests/glossary-terms.test.js` fails on it.
//!
//! ```ignore
//! widgets::glossary_text(ui, theme, "chat.relay_note");   // body text by key
//! widgets::glossary_words(ui, theme, marked, size, color); // any marked string
//! ```

use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontId, Response, Sense, Stroke, Ui};

use humanity_core::i18n::{self, Segment};
use crate::gui::theme::Theme;

/// Body text by key, its glossary marks underlined and explained on hover.
pub fn glossary_text(ui: &mut Ui, theme: &Theme, key: &'static str) -> Response {
    glossary_words(ui, theme, i18n::t_marked(key), theme.font_size_body, theme.text_primary())
}

/// Small muted text by key (a hint or a note line), with its glossary marks.
pub fn glossary_note(ui: &mut Ui, theme: &Theme, key: &'static str) -> Response {
    glossary_words(ui, theme, i18n::t_marked(key), theme.font_size_small, theme.text_muted())
}

/// Where each marked term sits in the laid-out text, by character index.
struct TermSpan {
    start: usize,
    end: usize,
    term: String,
}

/// Draw a marked string (see the module doc) at `size` in `color`.
pub fn glossary_words(ui: &mut Ui, theme: &Theme, marked: &str, size: f32, color: Color32) -> Response {
    let wrap = ui.available_width().max(40.0);
    words_wrapped_at(ui, theme, marked, size, color, wrap)
}

/// [`glossary_words`] on one line, never wrapped: for a cell of an `egui::Grid`, whose column is as
/// wide as its widest cell was last frame, so words wrapped to the room the cell offers narrow the
/// column frame by frame until each word stands on a line of its own (2026-11-28: Ship status's
/// readings, so drawn, ran its power card off the bottom of a wall screen).
pub fn glossary_line(ui: &mut Ui, theme: &Theme, marked: &str, size: f32, color: Color32) -> Response {
    words_wrapped_at(ui, theme, marked, size, color, f32::INFINITY)
}

fn words_wrapped_at(ui: &mut Ui, theme: &Theme, marked: &str, size: f32, color: Color32, wrap: f32) -> Response {
    let gl = crate::gui::glossary::glossary();
    let font = FontId::proportional(size);
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap;
    let mut spans: Vec<TermSpan> = Vec::new();
    let mut at = 0usize;
    let mut plain = String::new();
    for seg in i18n::segments(marked) {
        match seg {
            Segment::Text(s) => {
                job.append(s, 0.0, TextFormat { font_id: font.clone(), color, ..Default::default() });
                at += s.chars().count();
                plain.push_str(s);
            }
            Segment::Term { shown, term } => {
                let n = shown.chars().count();
                let known = gl.lookup(term).is_some();
                let format = if known {
                    TextFormat {
                        font_id: font.clone(),
                        color: theme.accent(),
                        underline: Stroke::new(1.0_f32, theme.accent()),
                        ..Default::default()
                    }
                } else {
                    TextFormat { font_id: font.clone(), color, ..Default::default() }
                };
                job.append(shown, 0.0, format);
                if known {
                    spans.push(TermSpan { start: at, end: at + n, term: term.to_string() });
                }
                at += n;
                plain.push_str(shown);
            }
        }
    }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    // On a phone a finger cannot rest on a word (no hover): a TAP on a marked word opens its card,
    // and the next tap anywhere closes it (docs/design/phone-tester-path.md). The words take the tap
    // without becoming a Tab stop: they are text in a sentence, not a control.
    let touch = super::touch::target(ui.ctx()).is_some() && !spans.is_empty();
    let (rect, resp) = ui.allocate_exact_size(galley.size(), if touch { Sense::CLICK } else { Sense::hover() });
    // A screen reader reads the words, without the marks.
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, plain.clone()));
    if ui.is_rect_visible(rect) {
        ui.painter().galley(rect.min, galley.clone(), color);
    }
    // The marked word under `pos`, if any.
    let span_at = |pos: egui::Pos2| {
        let rel = pos - rect.min;
        let cursor = galley.cursor_from_pos(rel);
        let left = galley.pos_from_cursor(cursor).min.x;
        let mut idx = cursor.index.0;
        if rel.x < left && idx > 0 {
            idx -= 1;
        }
        spans.iter().find(|s| idx >= s.start && idx < s.end)
    };
    let card = |span: &TermSpan, at: Option<egui::Pos2>| {
        if let Some(entry) = gl.lookup(&span.term) {
            let category = gl.category_name(&entry.category).unwrap_or("").to_string();
            let id = resp.id.with(("term", span.start));
            let add = |ui: &mut Ui| definition_card(ui, theme, &entry.term, &category, &entry.definition, &entry.link);
            match at {
                Some(pos) => {
                    egui::Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), id, pos).show(add);
                }
                None => {
                    egui::Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), id, egui::PopupAnchor::Pointer).gap(12.0).show(add);
                }
            }
        }
    };
    if touch {
        let open_id = resp.id.with("term_open");
        if resp.clicked() {
            let tapped = resp.interact_pointer_pos().and_then(|p| span_at(p).map(|s| (s.start, p)));
            ui.ctx().data_mut(|d| match tapped {
                Some(open) => _ = d.insert_temp(open_id, open),
                None => d.remove::<(usize, egui::Pos2)>(open_id),
            });
        } else if ui.input(|i| i.pointer.any_click()) {
            ui.ctx().data_mut(|d| d.remove::<(usize, egui::Pos2)>(open_id));
        }
        let open: Option<(usize, egui::Pos2)> = ui.ctx().data(|d| d.get_temp(open_id));
        if let Some((start, pos)) = open {
            if let Some(span) = spans.iter().find(|s| s.start == start) {
                card(span, Some(pos + egui::vec2(0.0, theme.font_size_body)));
            }
        }
    } else if let Some(pos) = resp.hover_pos() {
        if let Some(span) = span_at(pos) {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Help);
            card(span, None);
        }
    }
    resp
}

/// The definition card: the term, its category, the definition, and where to
/// read more. Shared with anything else that shows a glossary entry.
pub fn definition_card(ui: &mut Ui, theme: &Theme, term: &str, category: &str, definition: &str, link: &str) {
    ui.set_max_width(360.0);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(term).strong().color(theme.accent()));
        if !category.is_empty() {
            ui.label(egui::RichText::new(category).size(theme.font_size_small).color(theme.text_muted()));
        }
    });
    ui.add_space(theme.spacing_xs);
    ui.label(egui::RichText::new(definition).color(theme.text_primary()));
    if !link.is_empty() {
        ui.add_space(theme.spacing_xs);
        ui.label(
            egui::RichText::new(i18n::tf("glossary.learn_more_at", &[("link", &link)]))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(ctx: &egui::Context, pos: Option<egui::Pos2>, marked: &str, out: &mut egui::Rect) {
        let theme = crate::gui::theme::load_theme();
        let mut input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(600.0, 200.0))),
            ..Default::default()
        };
        if let Some(p) = pos {
            input.events.push(egui::Event::PointerMoved(p));
        }
        let _ = ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                *out = glossary_words(ui, &theme, marked, 14.0, Color32::WHITE).rect;
            }));
        });
    }

    fn tooltip_up(ctx: &egui::Context) -> bool {
        ctx.memory(|m| m.areas().visible_layer_ids().iter().any(|l| l.order == egui::Order::Tooltip))
    }

    /// Resting on the marked word shows its definition; resting on plain words
    /// beside it shows nothing. "relay" is in the shipped glossary.
    #[test]
    fn a_marked_term_shows_its_definition_and_plain_words_do_not() {
        let marked = "Messages go to a [[relay]] first";
        let ctx = crate::gui::headless::context();
        ctx.global_style_mut(|s| {
            s.interaction.tooltip_delay = 0.0;
            s.interaction.show_tooltips_only_when_still = false;
        });
        let mut rect = egui::Rect::NOTHING;
        run(&ctx, None, marked, &mut rect);
        // Where "relay" sits: lay the prefix out to measure it.
        let prefix_w = ctx.fonts_mut(|f| f.layout_no_wrap("Messages go to a ".into(), FontId::proportional(14.0), Color32::WHITE).size().x);
        let on_term = egui::pos2(rect.min.x + prefix_w + 8.0, rect.center().y);
        for _ in 0..3 {
            run(&ctx, Some(on_term), marked, &mut rect);
        }
        assert!(tooltip_up(&ctx), "the definition shows on the marked word");

        let ctx2 = crate::gui::headless::context();
        ctx2.global_style_mut(|s| {
            s.interaction.tooltip_delay = 0.0;
            s.interaction.show_tooltips_only_when_still = false;
        });
        let on_plain = egui::pos2(rect.min.x + 6.0, rect.center().y);
        for _ in 0..3 {
            run(&ctx2, Some(on_plain), marked, &mut rect);
        }
        assert!(!tooltip_up(&ctx2), "plain words show nothing");
    }
}

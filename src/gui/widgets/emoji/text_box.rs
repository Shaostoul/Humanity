//! Pictures in a text box (2026-12-05, docs/design/emoji.md rung 5).
//!
//! Since v0.1588.0 the phone's keyboard types emoji into the app's text boxes (BUG-461,
//! `gui::text_input`), and egui's text box drew them as the fonts' one-colour glyphs: on Android,
//! whose own emoji font is a colour-bitmap font egui cannot read, as grey shapes or empty boxes. A
//! box now shows the same pictures the chat's messages show.
//!
//! HOW. egui's `TextEdit` lays its text out through a layouter a caller may give it
//! (`TextEdit::layouter`). The layouters here lay the box's text out through `inline::layout`, the
//! same path as a chat message's line: each emoji with a picture becomes a TRANSPARENT placeholder
//! made of the emoji's own characters, the picture's room wide and no taller than the line. Because
//! the placeholder is the same characters, the box's text, its cursor index, a click's hit-test, the
//! selection, the IME's preedit, Undo, Copy and Cut all see exactly what they saw before; only the
//! glyphs' widths change, so the cursor after an emoji lands right after its picture. After the box
//! is drawn, [`paint`] puts each picture on its placeholder at the place the box drew its text
//! (`TextEditOutput::galley_pos`, which already carries a single-line box's sideways scroll),
//! clipped to the box (`text_clip_rect`), painted over the text so a selection's highlight shows
//! through the picture's clear parts and round it.
//!
//! The layouter only returns a galley, so it notes which pictures go where for the pass it ran in,
//! keyed by the laid-out job (the galley egui finally draws holds that same job, even after egui
//! copies the galley to paint a selection into it); [`paint`] reads the note back. Nothing is kept
//! past the pass, and nothing on disk: the pictures are the pack's own kept textures (`pack.rs`,
//! memory only, under the reuse switch).
//!
//! USE. A plain box: `.layouter(&mut text_box::one_line)` (a single-line box) or
//! `.layouter(&mut text_box::lines)` (a multi-line one), then [`show`] instead of `ui.add`:
//!
//! ```ignore
//! let out = text_box::show(egui::TextEdit::singleline(&mut name).layouter(&mut text_box::one_line), ui);
//! ```
//!
//! A box with a layouter of its own (the line limit's red, `over_limit.rs`) lays its job out through
//! [`layout`]. The layouter must match the box (one line for `singleline`, lines for `multiline`), and
//! the font and colour are the box's defaults; a box given `.font()` or `.text_color()` needs a
//! layouter that makes that job and hands it to [`layout`].
//!
//! NEVER ON A PASSWORD BOX. egui hides a password behind dots only in its OWN layouter
//! (`mask_if_password`); a box given any layouter draws its text as given, so a layouter on a
//! password box would show the secret. `secret_field.rs` keeps egui's layouter for that reason (and
//! while a secret is shown, a picture would tell nothing the shown text does not).

use std::sync::Arc;

use egui::text::{Galley, LayoutJob};
use egui::text_edit::TextEditOutput;

use super::inline::{self, Placed};

/// What one pass's text boxes laid out with pictures: each job with its pictures.
#[derive(Clone, Default)]
struct Noted {
    pass: u64,
    jobs: Vec<(Arc<LayoutJob>, Vec<Placed>)>,
}

fn noted_id() -> egui::Id {
    egui::Id::unique("hos_emoji_text_box_noted")
}

/// Lay out a text box's `job` with the installed pictures in its emoji (as `inline::layout`), noting
/// them for [`paint`]. With nothing installed, or no emoji that has a picture, exactly the job's own
/// galley. For a box's own layouter: return what this returns.
pub fn layout(ui: &egui::Ui, job: LayoutJob) -> Arc<Galley> {
    let ctx = ui.ctx();
    let (galley, placed) = inline::layout(ctx, job);
    if !placed.is_empty() {
        let pass = ctx.cumulative_pass_nr();
        ctx.data_mut(|d| {
            let noted = d.get_temp_mut_or_default::<Noted>(noted_id());
            if noted.pass != pass {
                noted.pass = pass;
                noted.jobs.clear();
            }
            noted.jobs.push((galley.job.clone(), placed));
        });
    }
    galley
}

/// The job egui's own text box makes (`TextEdit`'s default layouter, less the password dots): the
/// box's font (the style's body font unless the box was given `.font()`) in the box's text colour,
/// wrapped at `wrap_width` (`lines`) or on one line.
fn plain_job(ui: &egui::Ui, font: &egui::FontSelection, text: &str, wrap_width: f32, lines: bool) -> LayoutJob {
    // `FontSelection::resolve` takes it by value and it is not `Clone`: the same three answers.
    let font_id = match font {
        egui::FontSelection::Default => egui::FontSelection::Default.resolve(ui.style()),
        egui::FontSelection::FontId(f) => f.clone(),
        egui::FontSelection::Style(s) => s.resolve(ui.style()),
    };
    let color = ui.visuals().override_text_color.unwrap_or_else(|| ui.visuals().widgets.inactive.text_color());
    // Since egui 0.36 its box gives each section the line height the box is sized by: the font's row
    // height and the style's extra line spacing.
    let line_height = ui.fonts_mut(|f| f.row_height(&font_id)) + ui.spacing().extra_text_line_spacing;
    let mut job = if lines {
        LayoutJob::simple(text.to_owned(), font_id, color, wrap_width)
    } else {
        LayoutJob::simple_singleline(text.to_owned(), font_id, color)
    };
    // Since egui 0.35 its box keeps the spaces at a line's end, so a space typed last moves the caret.
    job.keep_trailing_whitespace = true;
    for section in &mut job.sections {
        section.format.line_height = Some(line_height);
    }
    job
}

/// The layouter for a single-line box (`TextEdit::singleline`): `.layouter(&mut text_box::one_line)`.
pub fn one_line(ui: &egui::Ui, text: &dyn egui::TextBuffer, wrap_width: f32) -> Arc<Galley> {
    layout(ui, plain_job(ui, &egui::FontSelection::Default, text.as_str(), wrap_width, false))
}

/// The layouter for a multi-line box (`TextEdit::multiline`): `.layouter(&mut text_box::lines)`.
pub fn lines(ui: &egui::Ui, text: &dyn egui::TextBuffer, wrap_width: f32) -> Arc<Galley> {
    layout(ui, plain_job(ui, &egui::FontSelection::Default, text.as_str(), wrap_width, true))
}

/// The layouter for a box given `.font(font)`: the same as [`one_line`] (`lines` false) or [`lines`]
/// in that font. Give the box the same font: `.font(f).layouter(&mut text_box::in_font(f, false))`.
pub fn in_font(font: impl Into<egui::FontSelection>, lines: bool) -> impl FnMut(&egui::Ui, &dyn egui::TextBuffer, f32) -> Arc<Galley> {
    let font = font.into();
    move |ui: &egui::Ui, text: &dyn egui::TextBuffer, wrap_width: f32| layout(ui, plain_job(ui, &font, text.as_str(), wrap_width, lines))
}

/// The pictures noted for `job` on this pass, if any.
fn noted(ctx: &egui::Context, job: &Arc<LayoutJob>) -> Option<Vec<Placed>> {
    let pass = ctx.cumulative_pass_nr();
    // Read in place (`get_temp` would copy every box's note to look at one).
    ctx.data_mut(|d| {
        let noted = d.get_temp_mut_or_default::<Noted>(noted_id());
        if noted.pass != pass {
            return None;
        }
        noted.jobs.iter().rev().find(|(j, _)| Arc::ptr_eq(j, job)).map(|(_, p)| p.clone())
    })
}

/// Paint the pictures of a text box drawn on `ui` (its output `out`) over its text, clipped to the
/// box. Nothing for a box laid out by any other layouter (no pictures were noted for its text).
pub fn paint(ui: &egui::Ui, out: &TextEditOutput) {
    let Some(placed) = noted(ui.ctx(), &out.galley.job) else { return };
    if !ui.is_rect_visible(out.text_clip_rect) {
        return;
    }
    // The same clip the box draws its text with (egui widens it by a point for the cursor).
    let painter = ui.painter_at(out.text_clip_rect.expand(1.0));
    inline::paint(&painter, out.galley_pos, &out.galley, &placed);
}

/// Draw `edit` (given one of the layouters here, or one that ends in [`layout`]) and paint its
/// pictures: `ui.add(edit)` for a box that shows emoji as pictures. Its output, `.response` being
/// what `ui.add` returned.
pub fn show(edit: egui::TextEdit<'_>, ui: &mut egui::Ui) -> TextEditOutput {
    let out = edit.show(ui);
    paint(ui, &out);
    out
}

/// Entering the box selects all of it, so that a paste replaces what is there: for a box that comes filled
/// with something long, an address or a key. A second press puts the caret where it is pressed, and what was
/// dragged over on the way in stays the selection. Called with what [`show`] gave, on every frame.
pub fn select_all_on_entry(ctx: &egui::Context, out: &TextEditOutput) {
    let response = &out.response.response;
    let entered = response.id.with("entered");
    if response.gained_focus() {
        ctx.data_mut(|d| d.insert_temp(entered, true));
    }
    // egui puts the caret where the press is, on the way down and while it is held: after it, then.
    if ctx.input(|i| i.pointer.any_down()) || ctx.data_mut(|d| d.remove_temp::<bool>(entered)).is_none() {
        return;
    }
    let mut state = out.state.clone();
    if state.cursor.char_range().is_none_or(|range| range.is_empty()) {
        let end = egui::text::CCursor::new(out.galley.text().chars().count());
        state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::default(), end)));
        state.store(ctx, response.id);
        ctx.request_repaint();
    }
}

/// [`show`] in a space `size` big: `ui.add_sized(size, edit)` for a box that shows emoji as
/// pictures (the same layout egui's `add_sized` uses, keeping the ui's direction so wrapping holds).
pub fn show_sized(edit: egui::TextEdit<'_>, ui: &mut egui::Ui, size: egui::Vec2) -> TextEditOutput {
    let layout = egui::Layout::centered_and_justified(ui.layout().main_dir());
    ui.allocate_ui_with_layout(size, layout, |ui| show(edit, ui)).inner
}

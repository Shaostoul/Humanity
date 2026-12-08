//! Names and other labels with their emoji drawn as pictures (2026-12-05, docs/design/emoji.md
//! "Names in labels").
//!
//! egui's `Label` and selectable label (`Button::selectable`) lay their text out inside themselves, where
//! `inline::layout` cannot reach, so a person's chosen name, or a channel's, a group's, a server's
//! or an organisation's, showed its emoji as the fonts' one-colour glyph (on Android a grey shape or
//! an empty box) while the same name in a message's line showed the picture. [`Label`] is egui's
//! `Label` with the same options (`wrap`, `truncate`, `extend`, `sense`, `selectable`, `halign`),
//! laid out through `inline::layout` and painted with its pictures; [`label`] is `ui.label`, and
//! [`selectable_label`] is `ui.selectable_label`.
//!
//! A text with no emoji and no mark drawn as nothing ([`changes`]) goes to egui's own widget
//! untouched, so most labels are exactly what they were, and with no pictures installed every label
//! without a variation selector is. Otherwise the widget does what egui's does, line for line (its
//! sense, text selection, the hover text of a shortened label, the screen reader's words), with two
//! differences:
//! - SHORTENED WITH "…" (`truncate`). egui puts its "…" in the format of the glyph before it, and
//!   that glyph may be a picture's invisible placeholder (the "…" invisible and the picture painted
//!   over it) or a mark drawn as nothing (the "…" invisible and no wider than a hair). When egui's
//!   cut lands there, the line is cut again, before a whole emoji, with the "…" in the text's own
//!   format. The drawn text is then the start and the "…"; the hover text and the screen reader still
//!   get the whole name.
//! - IN A GRID egui left-aligns a label by asking `Ui::is_grid`, which only egui itself may ask; a
//!   grid's cells run left to right, which places it left the same way.
//!
//! Nothing is kept past the frame and nothing on disk: the pictures are the pack's kept textures
//! (`pack.rs`, memory only, under the reuse switch).

use std::sync::Arc;

use egui::text::{Galley, LayoutJob, LayoutSection, TextFormat, TextWrapping};
use egui::text_selection::LabelSelectionState;
use egui::{Align, Color32, Direction, FontSelection, Pos2, Response, Role, Sense, Stroke, TextStyle, TextWrapMode, Ui, Widget, WidgetInfo, WidgetText};

use super::inline::{self, bytes, drawn_as_nothing, plain, Placed};

/// Would laying `text` out through `inline::layout` change it: an emoji the installed pictures may
/// draw, or a mark drawn as nothing (`inline::drawn_as_nothing`)? Text that is all ASCII never does.
pub fn changes(ctx: &egui::Context, text: &str) -> bool {
    if text.is_ascii() {
        return false;
    }
    text.chars().any(drawn_as_nothing) || (inline::source(ctx).is_some() && !super::find(text).is_empty())
}

/// egui's `Label` with its emoji drawn as pictures: `ui.add(emoji::Label::new(name).truncate())`.
#[must_use = "put it in a ui with `ui.add(label)`"]
pub struct Label {
    text: WidgetText,
    wrap_mode: Option<TextWrapMode>,
    sense: Option<Sense>,
    selectable: Option<bool>,
    halign: Option<Align>,
}

impl Label {
    pub fn new(text: impl Into<WidgetText>) -> Self {
        Label { text: text.into(), wrap_mode: None, sense: None, selectable: None, halign: None }
    }

    /// As egui's `Label::wrap_mode` (by default the ui's).
    pub fn wrap_mode(mut self, wrap_mode: TextWrapMode) -> Self {
        self.wrap_mode = Some(wrap_mode);
        self
    }

    /// Wrap onto more lines.
    pub fn wrap(self) -> Self {
        self.wrap_mode(TextWrapMode::Wrap)
    }

    /// One line, shortened with "…" when it does not fit (the hover text is then the whole text).
    pub fn truncate(self) -> Self {
        self.wrap_mode(TextWrapMode::Truncate)
    }

    /// One line, as long as it is.
    pub fn extend(self) -> Self {
        self.wrap_mode(TextWrapMode::Extend)
    }

    pub fn halign(mut self, align: Align) -> Self {
        self.halign = Some(align);
        self
    }

    /// Can the text be selected with the mouse (by default the style's `selectable_labels`)?
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = Some(selectable);
        self
    }

    /// Respond to clicks or drags, as egui's `Label::sense`.
    pub fn sense(mut self, sense: Sense) -> Self {
        self.sense = Some(sense);
        self
    }

    /// egui's own label with the same options.
    fn egui(self) -> egui::Label {
        let mut l = egui::Label::new(self.text);
        if let Some(m) = self.wrap_mode {
            l = l.wrap_mode(m);
        }
        if let Some(s) = self.sense {
            l = l.sense(s);
        }
        if let Some(b) = self.selectable {
            l = l.selectable(b);
        }
        if let Some(a) = self.halign {
            l = l.halign(a);
        }
        l
    }

    /// egui's `Label::layout_in_ui` with the text laid out through `inline::layout`: where the
    /// galley goes, the galley, its pictures, whether it was shortened, and the response.
    fn layout_in_ui(self, ui: &mut Ui) -> (Pos2, Arc<Galley>, Vec<Placed>, bool, Response) {
        let selectable = self.selectable.unwrap_or_else(|| ui.style().interaction.selectable_labels);
        let mut sense = self.sense.unwrap_or_else(|| if ui.memory(|m| m.options.screen_reader) { Sense::focusable_noninteractive() } else { Sense::hover() });
        if selectable {
            // As egui: on a touch screen a drag scrolls rather than selects.
            let drag_selects = ui.input(|i| !i.has_touch_screen());
            let mut select_sense = if drag_selects { Sense::click_and_drag() } else { Sense::click() }; // hint-exempt: egui's selectable label, its caller's hint reaches it
            select_sense -= Sense::FOCUSABLE;
            sense = sense.union(select_sense);
        }
        // egui 0.32 hands the job back shared; this one is changed, so it is taken out (a copy only
        // when something else holds it).
        let mut job = Arc::unwrap_or_clone(self.text.into_layout_job(ui.style(), FontSelection::Default, ui.text_valign()));
        let available_width = ui.available_width();
        let wrap_mode = self.wrap_mode.unwrap_or_else(|| ui.wrap_mode());
        if wrap_mode == TextWrapMode::Wrap && ui.layout().main_dir() == Direction::LeftToRight && ui.layout().main_wrap() && available_width.is_finite() {
            // A wrapping row (`horizontal_wrapped`): the text starts after the widget before it and
            // goes on below, each row taken from the ui on its own.
            let first_row_indentation = available_width - ui.available_size_before_wrap().x;
            job.wrap.max_width = available_width;
            job.first_row_min_height = ui.cursor().height();
            job.halign = Align::Min;
            job.justify = false;
            if let Some(first) = job.sections.first_mut() {
                first.leading_space = first_row_indentation;
            }
            let (galley, placed) = inline::layout(ui.ctx(), job);
            let pos = egui::pos2(ui.max_rect().left(), ui.cursor().top());
            let mut response = ui.allocate_rect(galley.rows[0].rect().translate(pos.to_vec2()), sense);
            for row in galley.rows.iter().skip(1) {
                response |= ui.allocate_rect(row.rect().translate(pos.to_vec2()), sense);
            }
            return (pos, galley, placed, false, response);
        }
        match wrap_mode {
            TextWrapMode::Extend => job.wrap.max_width = f32::INFINITY,
            TextWrapMode::Wrap => job.wrap.max_width = available_width,
            TextWrapMode::Truncate => {
                job.wrap.max_width = available_width;
                job.wrap.max_rows = 1;
                job.wrap.break_anywhere = true;
            }
        }
        job.halign = self.halign.unwrap_or(ui.layout().horizontal_placement());
        job.justify = ui.layout().horizontal_justify();
        let (galley, placed, shortened) = lay_out(ui.ctx(), job);
        let (rect, response) = ui.allocate_exact_size(galley.size(), sense);
        let pos = match galley.job.halign {
            Align::LEFT => rect.left_top(),
            Align::Center => rect.center_top(),
            Align::RIGHT => rect.right_top(),
        };
        (pos, galley, placed, shortened, response)
    }
}

impl Widget for Label {
    fn ui(self, ui: &mut Ui) -> Response {
        if matches!(self.text, WidgetText::Galley(_)) || !changes(ui.ctx(), self.text.text()) {
            return ui.add(self.egui());
        }
        // egui's `Widget for Label`, with the pictures painted over the text.
        let interactive = self.sense.is_some_and(|sense| sense != Sense::hover());
        let selectable = self.selectable.unwrap_or_else(|| ui.style().interaction.selectable_labels);
        let words = self.text.text().to_owned();
        let (pos, galley, placed, shortened, mut response) = self.layout_in_ui(ui);
        response.widget_info(|| WidgetInfo::labeled(Role::Label, ui.is_enabled(), &words));
        if ui.is_rect_visible(response.rect) {
            if shortened {
                response = response.on_hover_text(&words);
            }
            let color = if interactive { ui.style().interact(&response).text_color() } else { ui.style().visuals.text_color() };
            let underline = if response.has_focus() || response.highlighted() { Stroke::new(1.0_f32, color) } else { Stroke::NONE };
            if selectable {
                LabelSelectionState::label_text_selection(ui, &response, pos, galley.clone(), color, underline);
            } else {
                ui.painter().add(egui::epaint::TextShape::new(pos, galley.clone(), color).with_underline(underline));
            }
            inline::paint(ui.painter(), pos, &galley, &placed);
        }
        response
    }
}

/// `ui.label(text)` with the text's emoji drawn as pictures.
pub fn label(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    ui.add(Label::new(text))
}

/// `ui.selectable_label(selected, text)` with the text's emoji drawn as pictures: what egui draws for
/// it (since 0.32 `Button::selectable`, which replaced `SelectableLabel`), laid out through
/// `inline::layout`. Its frame shows when selected, hovered, pressed or focused, as egui's does; it
/// tells a screen reader it is selected, which egui's button does not.
pub fn selectable_label(ui: &mut Ui, selected: bool, text: impl Into<WidgetText>) -> Response {
    let text = text.into();
    if matches!(text, WidgetText::Galley(_)) || !changes(ui.ctx(), text.text()) {
        return ui.add(egui::Button::selectable(selected, text)); // hint-exempt: the caller's own control, its hint follows this call
    }
    let button_padding = ui.spacing().button_padding;
    let total_extra = button_padding + button_padding;
    let wrap_width = ui.available_width() - total_extra.x;
    let words = text.text().to_owned();
    let mut job = Arc::unwrap_or_clone(text.into_layout_job(ui.style(), TextStyle::Button.into(), ui.text_valign()));
    job.wrap = TextWrapping::from_wrap_mode_and_width(ui.wrap_mode(), wrap_width);
    let (galley, placed, _) = lay_out(ui.ctx(), job);
    let mut desired_size = total_extra + galley.size();
    desired_size.y = desired_size.y.max(ui.spacing().interact_size.y);
    let (rect, response) = ui.allocate_at_least(desired_size, Sense::click()); // hint-exempt: the caller's own control, its hint follows this call
    response.widget_info(|| WidgetInfo::selected(Role::Button, ui.is_enabled(), selected, &words));
    if ui.is_rect_visible(response.rect) {
        let text_pos = ui.layout().align_size_within_rect(galley.size(), rect.shrink2(button_padding)).min;
        let visuals = ui.style().interact_selectable(&response, selected);
        if selected || response.hovered() || response.is_pointer_button_down_on() || response.has_focus() {
            ui.painter().rect(rect.expand(visuals.expansion), visuals.corner_radius, visuals.weak_bg_fill, visuals.bg_stroke, egui::StrokeKind::Inside);
        }
        ui.painter().galley(text_pos, galley.clone(), visuals.text_color());
        inline::paint(ui.painter(), text_pos, &galley, &placed);
    }
    response
}

/// Lay `job` out with its pictures (`inline::layout`), making sure a "…" that shortens it to one
/// line shows (the top of this file): the galley, its pictures, and whether it was shortened.
pub fn lay_out(ctx: &egui::Context, job: LayoutJob) -> (Arc<Galley>, Vec<Placed>, bool) {
    if job.wrap.max_rows != 1 || !job.wrap.max_width.is_finite() {
        let (galley, placed) = inline::layout(ctx, job);
        let shortened = galley.elided;
        return (galley, placed, shortened);
    }
    let (galley, placed) = inline::layout(ctx, job.clone());
    if !galley.elided || cut_shows(&galley, &placed) {
        let shortened = galley.elided;
        return (galley, placed, shortened);
    }
    let (galley, placed) = cut_before_a_whole_emoji(ctx, &job);
    (galley, placed, true)
}

/// Does egui's own cut of a shortened galley show: its "…" in a format that draws (not a picture's
/// placeholder or a mark drawn as nothing), and no picture's placeholder cut part-way?
fn cut_shows(galley: &Galley, placed: &[Placed]) -> bool {
    let sources: Vec<inline::GlyphSource> = inline::glyph_sources(galley).into_iter().flatten().collect();
    let hidden = |section: usize| galley.job.sections[section].format.color == Color32::TRANSPARENT;
    if let [.., before, last] | [before @ last] = sources.as_slice() {
        // The "…" is drawn in the format of the character it replaced or of the one before it
        // (`inline::GlyphSource`); either drawn as nothing may hide it, so the hand cut is used.
        if last.overflow && (hidden(last.section) || hidden(before.section)) {
            return false;
        }
    }
    placed.iter().all(|p| {
        let kept = sources.iter().filter(|s| !s.overflow && s.section == p.section).count();
        kept == 0 || kept == galley.job.text[p.range.clone()].chars().count()
    })
}

/// `job` (one row, shortened) cut by hand: the longest start of its first line that is not inside an
/// emoji and fits the width with the "…" (`wrap.overflow_character`) after it, the "…" in the format
/// of the text it follows; laid out with its pictures.
fn cut_before_a_whole_emoji(ctx: &egui::Context, job: &LayoutJob) -> (Arc<Galley>, Vec<Placed>) {
    let dots = job.wrap.overflow_character;
    let line_end = job.text.find('\n').unwrap_or(job.text.len());
    // Where each character of the first line starts, laid out on one line with its pictures.
    let mut wide = job.clone();
    wide.wrap = TextWrapping::no_max_width();
    wide.halign = Align::LEFT;
    wide.justify = false;
    let (galley, placed) = inline::layout(ctx, wide);
    let row = &galley.rows[0];
    let starts: Vec<usize> = job.text[..line_end].char_indices().map(|(b, _)| b).chain([line_end]).collect();
    let n = row.glyphs.len().min(starts.len() - 1);
    // A glyph sits relative to its row (epaint 0.32), the row relative to the galley.
    let x_at = |k: usize| row.pos.x + if k < n { row.glyphs[k].pos.x } else { row.glyphs[..n].last().map_or(0.0, |g| g.pos.x + g.advance_width) };
    for k in (1..=n).rev() {
        let cut = starts[k];
        if placed.iter().any(|p| p.range.start < cut && cut < p.range.end) {
            continue; // inside an emoji's picture
        }
        let format = format_before(job, cut);
        let dots_w = dots.map_or(0.0, |c| ctx.fonts_mut(|f| f.glyph_width(&format.font_id, c)));
        if x_at(k) + dots_w > job.wrap.max_width {
            continue;
        }
        let (galley, placed) = inline::layout(ctx, shortened(job, cut, dots, format));
        if !galley.elided {
            return (galley, placed);
        }
    }
    inline::layout(ctx, shortened(job, 0, dots, format_before(job, 0)))
}

/// The format of the text just before byte `at` of `job` (the first section's at its start).
fn format_before(job: &LayoutJob, at: usize) -> TextFormat {
    let b = at.saturating_sub(1);
    job.sections.iter().find(|s| plain(&s.byte_range).contains(&b)).or(job.sections.first()).map(|s| s.format.clone()).unwrap_or_default()
}

/// `job`'s text up to byte `cut`, then `dots` in `format`.
fn shortened(job: &LayoutJob, cut: usize, dots: Option<char>, format: TextFormat) -> LayoutJob {
    let mut out = job.clone();
    out.text.truncate(cut);
    out.sections = job.sections.iter().filter(|s| s.byte_range.start.0 < cut).map(|s| LayoutSection { byte_range: bytes(s.byte_range.start.0..s.byte_range.end.0.min(cut)), ..s.clone() }).collect();
    if let Some(c) = dots {
        let leading_space = if out.sections.is_empty() { job.sections.first().map_or(0.0, |s| s.leading_space) } else { 0.0 };
        // The hanging indent (egui 0.38) of the paragraph the dots end.
        let wrap_indent = out.sections.last().or(job.sections.first()).map_or(0.0, |s| s.wrap_indent);
        out.sections.push(LayoutSection { leading_space, wrap_indent, byte_range: bytes(cut..cut + c.len_utf8()), format });
        out.text.push(c);
    }
    out
}

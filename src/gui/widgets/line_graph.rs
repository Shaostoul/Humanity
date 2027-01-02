//! Readings over time as lines (2026-12-18, Your home's power, water and air graphs, which took in
//! the Ship status page: docs/design/companion-play.md, "The dashboard").
//!
//! WHY. A reading now says how the home stands; a line of it says where it is going: a battery
//! falling all evening, a tank filling, the oxygen sagging when a scrubber stopped. The operator,
//! 2026-12-18, asked for "line graphs over time" beside the gauges.
//!
//! WHAT IT DRAWS. The time across (the oldest on the left, now on the right, the span in words under
//! it), the values up from the lowest (0 unless the caller says otherwise) with three lines across
//! and their values, each line in its colour, and under the graph each line's name and its newest
//! value in words, so colour is never the only sign. Pointing at the graph marks that moment and
//! shows each line's value then. A graph with fewer than two moments says so in the caller's words.
//!
//! MANY POINTS. A day of samples is thousands of points across a few hundred pixels: each pixel
//! column keeps its lowest and highest point in the order they came, so a short spike still shows.

use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2};

use crate::gui::theme::Theme;

/// One line: its name, its colour, and its points as (time in seconds, value), oldest first.
pub struct Line<'a> {
    pub label: &'a str,
    pub colour: Color32,
    pub points: Vec<(f64, f32)>,
}

/// A graph's lines and how to say its numbers.
pub struct Graph<'a> {
    pub lines: Vec<Line<'a>>,
    /// Seconds across the graph, ending at `now`.
    pub span_s: f64,
    /// The time at the graph's right edge (the newest sample's).
    pub now: f64,
    /// The plot's height, points.
    pub height: f32,
    /// Whether the values start from 0 (power, litres) or from the lowest seen (a temperature).
    pub from_zero: bool,
    /// A value in words, with its unit ("1234 W").
    pub value_words: &'a dyn Fn(f32) -> String,
    /// A span of seconds in words, for the left edge ("60 minutes ago").
    pub ago_words: &'a dyn Fn(f64) -> String,
    /// The right edge's word ("now").
    pub now_word: &'a str,
    /// What to say while there are fewer than two moments.
    pub empty_words: &'a str,
}

/// The values' range: from 0 or the lowest, to the highest, with room above; a flat line gets a
/// little room both ways so it is drawn inside the graph, not along its edge. Pure, for the tests.
pub fn value_range(values: impl Iterator<Item = f32>, from_zero: bool) -> (f32, f32) {
    let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
    for v in values.filter(|v| v.is_finite()) {
        lo = lo.min(v);
        hi = hi.max(v);
    }
    if !lo.is_finite() {
        return (0.0, 1.0);
    }
    if from_zero {
        lo = lo.min(0.0);
    }
    let spread = hi - lo;
    if spread < 1e-6 {
        let pad = (hi.abs() * 0.05).max(1e-3);
        return (if from_zero { lo } else { lo - pad }, hi + pad);
    }
    (lo, hi + spread * 0.08)
}

/// The points to draw across `columns` pixel columns: each column's lowest and highest, in the order
/// they came; every point when there are few. Pure, for the tests.
pub fn thinned(points: &[(f64, f32)], t0: f64, span: f64, columns: usize) -> Vec<(f64, f32)> {
    if points.len() <= columns * 2 || columns == 0 || span <= 0.0 {
        return points.to_vec();
    }
    let mut out = Vec::with_capacity(columns * 2);
    let mut i = 0;
    while i < points.len() {
        let col = (((points[i].0 - t0) / span) * columns as f64).floor();
        let (mut lo, mut hi) = (i, i);
        let mut j = i + 1;
        while j < points.len() && (((points[j].0 - t0) / span) * columns as f64).floor() == col {
            if points[j].1 < points[lo].1 {
                lo = j;
            }
            if points[j].1 > points[hi].1 {
                hi = j;
            }
            j += 1;
        }
        let (a, b) = if lo <= hi { (lo, hi) } else { (hi, lo) };
        out.push(points[a]);
        if b != a {
            out.push(points[b]);
        }
        i = j;
    }
    out
}

/// The thin lines across a graph's `plot` in `colour`, each at its height with its value in words at the left.
pub(super) fn values_across(painter: &egui::Painter, theme: &Theme, plot: Rect, colour: Color32, marks: &[(f32, String)]) {
    for (y, words) in marks {
        painter.line_segment([Pos2::new(plot.min.x, *y), Pos2::new(plot.max.x, *y)], Stroke::new(1.0, colour));
        painter.text(Pos2::new(plot.min.x - theme.spacing_xs, *y), Align2::RIGHT_CENTER, words, FontId::proportional(theme.font_size_small), theme.text_muted());
    }
}

/// Draw the graph.
pub fn show(ui: &mut Ui, theme: &Theme, g: &Graph) {
    let small = FontId::proportional(theme.font_size_small);
    let moments = g.lines.iter().map(|l| l.points.len()).max().unwrap_or(0);
    let (lo, hi) = value_range(g.lines.iter().flat_map(|l| l.points.iter().map(|p| p.1)), g.from_zero);
    let marks = [hi, (lo + hi) / 2.0, lo];
    let mark_words: Vec<String> = marks.iter().map(|v| (g.value_words)(*v)).collect();
    let axis_w = mark_words.iter().map(|w| ui.fonts_mut(|f| f.layout_no_wrap(w.clone(), small.clone(), Color32::WHITE).size().x)).fold(0.0, f32::max) + theme.spacing_sm;
    let row_h = ui.fonts_mut(|f| f.row_height(&small));
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, g.height + row_h + theme.spacing_xs), Sense::hover());
    let plot = Rect::from_min_max(Pos2::new(rect.min.x + axis_w, rect.min.y + row_h / 2.0), Pos2::new(rect.max.x, rect.min.y + g.height));
    let painter = ui.painter_at(rect.expand(2.0));
    // Three lines across, with their values at the left.
    let across: Vec<(f32, String)> = marks.iter().zip(mark_words).map(|(v, words)| (plot.max.y - (v - lo) / (hi - lo) * plot.height(), words)).collect();
    painter.rect_filled(plot, 4.0, theme.slider_track().gamma_multiply(0.35));
    values_across(&painter, theme, plot, theme.border().gamma_multiply(0.6), &across);
    // The span under the graph: how long ago its left edge was, and now at its right.
    let under = plot.max.y + theme.spacing_xs;
    painter.text(Pos2::new(plot.min.x, under), Align2::LEFT_TOP, (g.ago_words)(g.span_s), small.clone(), theme.text_muted());
    painter.text(Pos2::new(plot.max.x, under), Align2::RIGHT_TOP, g.now_word, small.clone(), theme.text_muted());
    if moments < 2 {
        painter.text(plot.center(), Align2::CENTER_CENTER, g.empty_words, FontId::proportional(theme.font_size_body), theme.text_secondary());
        return;
    }
    let t0 = g.now - g.span_s;
    let at = |t: f64, v: f32| Pos2::new(plot.min.x + ((t - t0) / g.span_s) as f32 * plot.width(), plot.max.y - (v - lo) / (hi - lo) * plot.height());
    let columns = plot.width().max(1.0) as usize;
    let stroke_w = (theme.font_size_small * 0.16).clamp(1.5, 3.0);
    for line in &g.lines {
        let pts: Vec<Pos2> = thinned(&line.points, t0, g.span_s, columns).into_iter().filter(|p| p.0 >= t0).map(|(t, v)| at(t, v)).collect();
        if pts.len() >= 2 {
            painter.add(Shape::line(pts, Stroke::new(stroke_w, line.colour)));
        }
    }
    // Pointing at the graph: the moment marked, and each line's value then.
    if let Some(p) = response.hover_pos().filter(|p| plot.contains(*p)) {
        let t = t0 + f64::from((p.x - plot.min.x) / plot.width()) * g.span_s;
        painter.line_segment([Pos2::new(p.x, plot.min.y), Pos2::new(p.x, plot.max.y)], Stroke::new(1.0, theme.text_secondary()));
        let mut words = vec![(g.ago_words)(g.now - t)];
        for line in &g.lines {
            if let Some(&(pt, v)) = line.points.iter().min_by(|a, b| (a.0 - t).abs().total_cmp(&(b.0 - t).abs())) {
                painter.circle_filled(at(pt, v), stroke_w * 1.8, line.colour);
                words.push(humanity_core::i18n::labelled(&line.label, (g.value_words)(v)));
            }
        }
        response.on_hover_text(words.join("\n"));
    }
}

/// Each line's name and newest value, in its colour's swatch: the graph's legend, under it.
pub fn legend(ui: &mut Ui, theme: &Theme, g: &Graph) {
    ui.horizontal_wrapped(|ui| {
        for line in &g.lines {
            let (sw, _) = ui.allocate_exact_size(Vec2::splat(theme.font_size_small), Sense::hover());
            ui.painter().rect_filled(sw.shrink(sw.width() * 0.15), 2.0, line.colour);
            let newest = line.points.last().map(|p| (g.value_words)(p.1)).unwrap_or_default();
            ui.label(egui::RichText::new(format!("{} {newest}", line.label)).size(theme.font_size_small).color(theme.text_secondary()));
            ui.add_space(theme.spacing_sm);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From zero, with room above the highest.
    #[test]
    fn the_range_starts_at_zero_with_room_above() {
        let (lo, hi) = value_range([10.0, 50.0, 30.0].into_iter(), true);
        assert_eq!(lo, 0.0);
        assert!(hi > 50.0 && hi < 60.0, "{hi}");
    }

    /// A flat line sits inside the graph, never along its edge.
    #[test]
    fn a_flat_line_gets_room() {
        let (lo, hi) = value_range([21.0, 21.0].into_iter(), false);
        assert!(lo < 21.0 && hi > 21.0, "{lo} {hi}");
        let (lo, hi) = value_range(std::iter::empty(), true);
        assert!(hi > lo);
    }

    /// Thousands of points across a few columns keep each column's spike.
    #[test]
    fn thinning_keeps_a_spike() {
        let mut pts: Vec<(f64, f32)> = (0..10_000).map(|i| (f64::from(i), 1.0)).collect();
        pts[5_003].1 = 99.0;
        let out = thinned(&pts, 0.0, 10_000.0, 100);
        assert!(out.len() <= 200, "{}", out.len());
        assert!(out.iter().any(|p| p.1 == 99.0), "the spike stays");
        assert!(out.windows(2).all(|w| w[0].0 <= w[1].0), "still oldest first");
    }
}

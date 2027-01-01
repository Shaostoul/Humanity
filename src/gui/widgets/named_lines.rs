//! A few lines of readings that each count, one for a month say (2027-01-01, the Money part's income month by
//! month: docs/design/money-page.md, "Month by month").
//!
//! WHY NOT [`super::line_graph`]. That one draws thousands of readings of the last hours, where the way a line goes
//! is what is read. Here every reading is a figure somebody wrote down: it has a mark of its own, a month nobody
//! wrote anything for breaks the line instead of being drawn over, and the words under the graph are months.
//! The lines across it, with their values, are that one's.
//!
//! TOLD APART BY MORE THAN COLOUR. Each line has a mark of its own shape, and its name stands at its right end, with
//! the same mark. Names that would stand on each other are moved apart, and a thin line leads to the one that
//! was moved. Pointing at the graph marks the nearest reading and says every line's value there.
//!
//! The website's twin is web/shared/named-lines.js: the same shapes, the same steps, the same places.

use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2};

use super::line_graph::values_across;
use crate::gui::theme::Theme;

/// One line: its name, its colour, and its readings, none where there is no reading.
pub struct Line<'a> {
    pub name: &'a str,
    pub colour: Color32,
    pub values: Vec<Option<f64>>,
}

/// The lines and how to say their numbers. Every line has the same number of readings, two or more, and no
/// value is below 0.
pub struct Lines<'a> {
    /// What a screen reader calls it.
    pub label: &'a str,
    pub lines: Vec<Line<'a>>,
    /// A value of the scale in words, with its unit ("$40").
    pub value_words: &'a dyn Fn(f64) -> String,
    /// What is written under a reading ("Oct 2026").
    pub under: &'a dyn Fn(usize) -> String,
    /// All it says when a reading is pointed at.
    pub told: &'a dyn Fn(usize) -> String,
}

/// The top of the scale: the next round number, whose half is round too. Pure, for the tests.
pub fn round_top(highest: f64) -> f64 {
    if !highest.is_finite() || highest <= 0.0 {
        return 1.0;
    }
    let ten = 10f64.powf(highest.log10().floor());
    let enough = |n: &f64| n * ten >= highest * (1.0 - 1e-9);
    [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0].into_iter().find(enough).unwrap_or(10.0) * ten
}

/// How many readings from one with words under it to the next, when `apart` of them fit: whole parts of a year.
pub fn step_under(apart: f32) -> usize {
    [1, 2, 3, 4, 6, 12, 24, 60, 120].into_iter().find(|n| *n as f32 >= apart).unwrap_or(600)
}

/// Where each name stands so that none is closer than `gap` to another, between `top` and `bottom`, each as near
/// to the place it asks for as its neighbours let it. In the order given. Pure, for the tests.
pub fn apart(wanted: &[f32], gap: f32, top: f32, bottom: f32) -> Vec<f32> {
    let mut order: Vec<usize> = (0..wanted.len()).collect();
    order.sort_by(|a, b| wanted[*a].total_cmp(&wanted[*b]));
    let mut out = vec![0.0; wanted.len()];
    let mut least = top;
    for &n in &order {
        out[n] = wanted[n].max(least);
        least = out[n] + gap;
    }
    let mut most = bottom;
    for &n in order.iter().rev() {
        out[n] = out[n].min(most);
        most = out[n] - gap;
    }
    out
}

/// The corners of a mark `r` in size round `at`, none for a round one. The sixth to the eighth are the first ones
/// again, hollow.
fn corners(at: Pos2, r: f32, line: usize) -> Vec<Pos2> {
    let unit: &[(f32, f32)] = match line % 8 {
        1 | 6 => &[(-0.88, -0.88), (0.88, -0.88), (0.88, 0.88), (-0.88, 0.88)],
        2 => &[(0.0, -1.15), (1.1, 0.8), (-1.1, 0.8)],
        3 | 7 => &[(0.0, -1.25), (1.25, 0.0), (0.0, 1.25), (-1.25, 0.0)],
        4 => &[(0.0, 1.15), (-1.1, -0.8), (1.1, -0.8)],
        _ => &[],
    };
    unit.iter().map(|(x, y)| at + Vec2::new(x * r, y * r)).collect()
}

/// A line's mark, with a rim of the ground it stands on, so it is read where lines cross.
fn mark(painter: &egui::Painter, at: Pos2, r: f32, line: usize, colour: Color32, ground: Color32) {
    let filled = |r: f32, fill: Color32| match corners(at, r, line) {
        c if c.is_empty() => Shape::circle_filled(at, r, fill),
        c => Shape::convex_polygon(c, fill, Stroke::NONE),
    };
    painter.add(filled(r + 1.5, ground));
    painter.add(filled(r, colour));
    if line % 8 >= 5 {
        painter.add(filled(r * 0.5, ground));
    }
}

/// Draw the lines, as wide as there is room.
pub fn show(ui: &mut Ui, theme: &Theme, g: &Lines) {
    let readings = g.lines.iter().map(|l| l.values.len()).max().unwrap_or(0);
    if readings < 2 {
        return;
    }
    let small = FontId::proportional(theme.font_size_small);
    let wide = |ui: &Ui, words: &str| ui.fonts_mut(|f| f.layout_no_wrap(words.to_string(), small.clone(), Color32::WHITE).size().x);
    let row_h = ui.fonts_mut(|f| f.row_height(&small));
    let top = round_top(g.lines.iter().flat_map(|l| l.values.iter().flatten()).copied().fold(0.0, f64::max));
    let scale = [top, top / 2.0, 0.0].map(|v| (v, (g.value_words)(v)));
    let r = (theme.font_size_small * 0.34).max(4.0);

    // The values at the left, the names at the right, never more than a third of it, the plot between them.
    let full = ui.available_width();
    let axis_w = scale.iter().map(|(_, words)| wide(ui, words)).fold(0.0, f32::max) + theme.spacing_sm;
    let names_w = g.lines.iter().map(|l| wide(ui, l.name)).fold(0.0, f32::max).ceil().min(full * 0.3);
    let lead = theme.spacing_md + r * 2.0;
    let height = (row_h * 1.1 * g.lines.len() as f32).max(theme.touch_target * 4.5);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(full, row_h + height + theme.spacing_sm + row_h), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, g.label));
    if !ui.is_rect_visible(rect) {
        return;
    }
    let right = rect.max.x - names_w - lead - r - theme.spacing_xs;
    let plot = Rect::from_min_max(Pos2::new(rect.min.x + axis_w, rect.min.y + row_h / 2.0), Pos2::new(right, rect.min.y + row_h / 2.0 + height));
    let painter = ui.painter_at(rect.expand(2.0));
    let ground = theme.bg_card();
    let inside = plot.shrink2(Vec2::new(r * 2.0, 0.0));
    let apart_x = inside.width() / (readings - 1) as f32;
    let y_of = |v: f64| plot.max.y - (v / top) as f32 * plot.height();
    let at = |n: usize, v: f64| Pos2::new(inside.min.x + apart_x * n as f32, y_of(v));
    painter.rect_filled(plot, 4.0, theme.text_primary().gamma_multiply(0.08));
    values_across(&painter, theme, plot, theme.text_muted().gamma_multiply(0.3), &scale.map(|(v, words)| (y_of(v), words)));

    // The words under it, from the newest back, as close as they fit.
    let under_w = (0..readings.min(12)).chain([readings - 1]).map(|n| wide(ui, &(g.under)(n))).fold(0.0, f32::max);
    let step = step_under((under_w + theme.spacing_md) / apart_x);
    for n in (0..readings).rev().step_by(step) {
        let words = (g.under)(n);
        let x = at(n, 0.0).x.max(rect.min.x + wide(ui, &words) / 2.0);
        painter.text(Pos2::new(x, plot.max.y + theme.spacing_sm), Align2::CENTER_TOP, words, small.clone(), theme.text_muted());
    }

    // The lines, broken where there is no reading, then the marks over all of them.
    let every = (r * 2.6 / apart_x).ceil().max(1.0) as usize;
    for line in &g.lines {
        for run in runs(&line.values) {
            let points: Vec<Pos2> = run.iter().map(|(n, v)| at(*n, *v)).collect();
            if points.len() > 1 {
                painter.add(Shape::line(points, Stroke::new(2.0, line.colour)));
            }
        }
    }
    for (l, line) in g.lines.iter().enumerate() {
        for run in runs(&line.values) {
            let end = run.last().map_or(0, |p| p.0);
            for (n, v) in run.iter().filter(|(n, _)| (end - n) % every == 0) {
                mark(&painter, at(*n, *v), r, l, line.colour, ground);
            }
        }
    }

    // Each line's name at its end.
    let ends: Vec<(usize, Pos2)> = g.lines.iter().enumerate().filter_map(|(l, line)| line.values.iter().rposition(Option::is_some).and_then(|n| line.values[n].map(|v| (l, at(n, v))))).collect();
    let places = apart(&ends.iter().map(|e| e.1.y).collect::<Vec<_>>(), row_h * 1.05, plot.min.y, plot.max.y);
    for ((l, end), y) in ends.into_iter().zip(places) {
        let line = &g.lines[l];
        let to = Pos2::new(right + lead, y);
        painter.line_segment([end + Vec2::new(r * 1.6, 0.0), to - Vec2::new(r * 1.6, 0.0)], Stroke::new(1.0, theme.text_muted().gamma_multiply(0.6)));
        mark(&painter, to, r, l, line.colour, ground);
        let mut job = egui::text::LayoutJob::simple_singleline(line.name.to_string(), small.clone(), theme.text_primary());
        job.wrap = egui::text::TextWrapping::truncate_at_width(names_w + 1.0);
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        painter.galley(Pos2::new(to.x + r + theme.spacing_xs, y - galley.size().y / 2.0), galley, theme.text_primary());
    }

    // Pointing at it: the nearest reading marked, and what every line was there.
    if let Some(p) = response.hover_pos().filter(|p| p.x <= plot.max.x + r) {
        let n = ((p.x - inside.min.x) / apart_x).round().clamp(0.0, (readings - 1) as f32) as usize;
        let x = at(n, 0.0).x;
        painter.line_segment([Pos2::new(x, plot.min.y), Pos2::new(x, plot.max.y)], Stroke::new(1.0, theme.text_secondary()));
        for (l, line) in g.lines.iter().enumerate() {
            if let Some(v) = line.values[n] {
                mark(&painter, at(n, v), r * 1.25, l, line.colour, ground);
            }
        }
        response.on_hover_text((g.told)(n));
    }
}

/// The readings one after another without a gap, each run with its places.
fn runs(values: &[Option<f64>]) -> Vec<Vec<(usize, f64)>> {
    let mut out: Vec<Vec<(usize, f64)>> = vec![Vec::new()];
    for (n, v) in values.iter().enumerate() {
        match (v, out.last_mut()) {
            (Some(v), Some(run)) => run.push((n, *v)),
            (None, Some(run)) if !run.is_empty() => out.push(Vec::new()),
            _ => {}
        }
    }
    out.retain(|run| !run.is_empty());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The scale ends on a round number whose half is round, never under the highest value.
    #[test]
    fn the_scale_ends_on_a_round_number() {
        for (highest, top) in [(61.0, 80.0), (80.0, 80.0), (80.01, 100.0), (1.1, 2.0), (0.42, 0.5), (0.3, 0.3), (2_500.0, 3_000.0), (1_000.0, 1_000.0), (0.0, 1.0), (f64::NAN, 1.0)] {
            assert!((round_top(highest) - top).abs() < 1e-9, "{highest}: {}", round_top(highest));
        }
    }

    /// Names that ask for one place stand one under the other, inside the plot; those with room stay.
    #[test]
    fn names_stand_apart() {
        assert_eq!(apart(&[50.0, 10.0, 52.0], 12.0, 0.0, 100.0), vec![50.0, 10.0, 62.0]);
        assert_eq!(apart(&[99.0, 98.0, 97.0], 12.0, 0.0, 100.0), vec![100.0, 88.0, 76.0], "pushed up from the bottom");
        assert_eq!(apart(&[-5.0], 12.0, 0.0, 100.0), vec![0.0]);
    }

    /// A month nobody wrote anything for breaks the line, and a reading alone stays one.
    #[test]
    fn a_gap_breaks_the_line() {
        let run = |v: &[Option<f64>]| runs(v).iter().map(|r| r.iter().map(|p| p.0).collect::<Vec<_>>()).collect::<Vec<_>>();
        assert_eq!(run(&[None, Some(1.0), Some(0.0), None, None, Some(2.0)]), vec![vec![1, 2], vec![5]]);
        assert!(run(&[None, None]).is_empty());
    }

    /// Words as far apart as they need, in parts of a year.
    #[test]
    fn the_words_under_it_fit() {
        assert_eq!([0.4, 1.0, 1.1, 5.0, 7.0, 13.0, 1_000.0].map(step_under), [1, 1, 2, 6, 12, 24, 600]);
    }
}

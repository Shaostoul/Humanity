//! Where something comes from and where it goes, as bands whose widths are the amounts (a flow
//! chart, also called a Sankey diagram; 2026-12-18, Your home's power and water, which took in the
//! Ship status page: docs/design/companion-play.md, "The dashboard").
//!
//! WHY. The operator, 2026-12-18: "What if we combine them into one chart? Like ship power and home
//! power? How could we condense their information without losing the legibility?" One picture
//! answers both halves: the ship's feed and the home's own makers flow in on the left, the home's
//! loads, its battery and what goes back to the ship flow out on the right, each band as wide as its
//! watts. A home that sends back everything it makes and draws its use from the ship shows exactly
//! that at a glance.
//!
//! LAYOUT. The sources stand in a column on the left, each a bar with its name and amount beside
//! it, the middle (the home) is one bar in the centre as tall as the larger side, and the sinks
//! stand on the right. Each end gets at least the height of its words, so names never overlap,
//! and at least two points of band, so a small flow beside a large one still shows. Colours are the
//! caller's theme tokens; each end's words carry its amount, so colour is never the only sign.

use egui::{Align2, Color32, FontId, Mesh, Pos2, Rect, Sense, Ui, Vec2};

use crate::gui::theme::Theme;

/// One end of the chart: a source or a sink, its name, its amount (any unit, all ends alike), the
/// amount in words, and its colour.
#[derive(Debug, Clone)]
pub struct End {
    pub label: String,
    pub value: f32,
    pub words: String,
    pub colour: Color32,
}

impl End {
    pub fn new(label: impl Into<String>, value: f32, words: impl Into<String>, colour: Color32) -> Self {
        Self { label: label.into(), value, words: words.into(), colour }
    }
}

/// The ends worth drawing: an amount above nothing.
fn shown(ends: &[End]) -> Vec<&End> {
    ends.iter().filter(|e| e.value.is_finite() && e.value > 0.0).collect()
}

/// Points per unit so the larger side fills `band_h`, and each end's band thickness (at least
/// `min_t`). Pure, for the tests.
pub fn thicknesses(sources: &[f32], sinks: &[f32], band_h: f32, min_t: f32) -> (Vec<f32>, Vec<f32>) {
    let total = sources.iter().sum::<f32>().max(sinks.iter().sum::<f32>());
    let scale = if total > 0.0 { band_h / total } else { 0.0 };
    let t = |v: &f32| (v * scale).max(min_t);
    (sources.iter().map(t).collect(), sinks.iter().map(t).collect())
}

/// One band from the edge at `a` (x, top, bottom) to the edge at `b`, eased so it leaves and
/// arrives level.
fn band(mesh: &mut Mesh, a: (f32, f32, f32), b: (f32, f32, f32), colour: Color32) {
    const STEPS: usize = 24;
    let base = mesh.vertices.len() as u32;
    for k in 0..=STEPS {
        let t = k as f32 / STEPS as f32;
        let e = t * t * (3.0 - 2.0 * t);
        let x = a.0 + (b.0 - a.0) * t;
        mesh.colored_vertex(Pos2::new(x, a.1 + (b.1 - a.1) * e), colour);
        mesh.colored_vertex(Pos2::new(x, a.2 + (b.2 - a.2) * e), colour);
    }
    for k in 0..STEPS as u32 {
        let i = base + k * 2;
        mesh.add_triangle(i, i + 1, i + 2);
        mesh.add_triangle(i + 1, i + 3, i + 2);
    }
}

/// Draw the chart: `sources` flowing into `middle`, and out of it to `sinks`. Nothing is drawn
/// when no end has an amount.
pub fn show(ui: &mut Ui, theme: &Theme, sources: &[End], middle: &str, sinks: &[End]) {
    let (src, snk) = (shown(sources), shown(sinks));
    if src.is_empty() && snk.is_empty() {
        return;
    }
    let width = ui.available_width();
    let gap = theme.spacing_sm;
    let bar_w = theme.spacing_sm.max(6.0);
    let node_w = bar_w * 1.6;
    let label_w = (width * 0.30).min(theme.font_size_body * 14.0).max(theme.font_size_body * 5.0);
    let band_h = theme.touch_target * 2.6;
    let (src_t, snk_t) = thicknesses(&src.iter().map(|e| e.value).collect::<Vec<_>>(), &snk.iter().map(|e| e.value).collect::<Vec<_>>(), band_h, 2.0);

    // Each end's words, laid out to the label column's width.
    let name_font = FontId::proportional(theme.font_size_body);
    let words_font = FontId::proportional(theme.font_size_small);
    let wrap = (label_w - gap).max(10.0);
    let lay = |ui: &Ui, e: &End| {
        ui.fonts_mut(|f| {
            (f.layout(e.label.clone(), name_font.clone(), theme.text_primary(), wrap), f.layout(e.words.clone(), words_font.clone(), theme.text_secondary(), wrap))
        })
    };
    let src_words: Vec<_> = src.iter().map(|e| lay(ui, e)).collect();
    let snk_words: Vec<_> = snk.iter().map(|e| lay(ui, e)).collect();
    // Each end's slot: as tall as its band or its words, whichever is more.
    let slots = |t: &[f32], w: &[(std::sync::Arc<egui::Galley>, std::sync::Arc<egui::Galley>)]| -> Vec<f32> {
        t.iter().zip(w).map(|(t, (n, v))| t.max(n.size().y + v.size().y)).collect()
    };
    let (src_s, snk_s) = (slots(&src_t, &src_words), slots(&snk_t, &snk_words));
    let column_h = |s: &[f32]| if s.is_empty() { 0.0 } else { s.iter().sum::<f32>() + gap * (s.len() - 1) as f32 };
    let node_h = src_t.iter().sum::<f32>().max(snk_t.iter().sum::<f32>());
    let middle_galley = ui.fonts_mut(|f| f.layout_no_wrap(middle.to_string(), FontId::proportional(theme.font_size_small), theme.text_primary()));
    let mid_label_h = middle_galley.size().y + theme.spacing_xs * 2.0;
    let height = column_h(&src_s).max(column_h(&snk_s)).max(node_h + mid_label_h * 2.0);

    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter();
    let left_bar_x = rect.min.x + label_w;
    let right_bar_x = rect.max.x - label_w - bar_w;
    let node_x = rect.center().x - node_w / 2.0;
    let node_top = rect.center().y - node_h / 2.0;
    let mut mesh = Mesh::default();

    // A column's slots from the top, centred in the chart's height: each end's centre.
    let centres = |s: &[f32]| -> Vec<f32> {
        let mut y = rect.center().y - column_h(s) / 2.0;
        s.iter()
            .map(|h| {
                let c = y + h / 2.0;
                y += h + gap;
                c
            })
            .collect()
    };
    let (src_c, snk_c) = (centres(&src_s), centres(&snk_s));

    // Sources: bar, band into the node's left side (stacked, centred on the node), words to the
    // bar's left, set against it.
    let mut into = rect.center().y - src_t.iter().sum::<f32>() / 2.0;
    for (i, e) in src.iter().enumerate() {
        let (c, t) = (src_c[i], src_t[i]);
        let bar = Rect::from_min_size(Pos2::new(left_bar_x, c - t / 2.0), Vec2::new(bar_w, t));
        painter.rect_filled(bar, 1.0, e.colour);
        band(&mut mesh, (bar.max.x, bar.min.y, bar.max.y), (node_x, into, into + t), e.colour.gamma_multiply(0.45));
        into += t;
        let (n, v) = &src_words[i];
        let top = c - (n.size().y + v.size().y) / 2.0;
        let right = left_bar_x - gap;
        painter.galley(Pos2::new(right - n.size().x, top), n.clone(), theme.text_primary());
        painter.galley(Pos2::new(right - v.size().x, top + n.size().y), v.clone(), theme.text_secondary());
    }
    // Sinks: band out of the node's right side, bar, words to the bar's right.
    let mut out = rect.center().y - snk_t.iter().sum::<f32>() / 2.0;
    for (i, e) in snk.iter().enumerate() {
        let (c, t) = (snk_c[i], snk_t[i]);
        let bar = Rect::from_min_size(Pos2::new(right_bar_x, c - t / 2.0), Vec2::new(bar_w, t));
        band(&mut mesh, (node_x + node_w, out, out + t), (bar.min.x, bar.min.y, bar.max.y), e.colour.gamma_multiply(0.45));
        painter.rect_filled(bar, 1.0, e.colour);
        out += t;
        let (n, v) = &snk_words[i];
        let top = c - (n.size().y + v.size().y) / 2.0;
        let left = right_bar_x + bar_w + gap;
        painter.galley(Pos2::new(left, top), n.clone(), theme.text_primary());
        painter.galley(Pos2::new(left, top + n.size().y), v.clone(), theme.text_secondary());
    }
    painter.add(egui::Shape::mesh(mesh));
    // The middle: one bar, its name above it on a backing so a band under it never hides it.
    let node = Rect::from_min_size(Pos2::new(node_x, node_top), Vec2::new(node_w, node_h.max(2.0)));
    painter.rect_filled(node, 2.0, theme.text_secondary());
    let name_at = Pos2::new(rect.center().x, node_top - theme.spacing_xs);
    let back = Rect::from_center_size(Pos2::new(name_at.x, name_at.y - middle_galley.size().y / 2.0), middle_galley.size() + Vec2::splat(theme.spacing_xs * 2.0));
    painter.rect_filled(back, 4.0, theme.bg_card());
    painter.text(name_at, Align2::CENTER_BOTTOM, middle, FontId::proportional(theme.font_size_small), theme.text_primary());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The larger side fills the band height, each band as wide as its share of it.
    #[test]
    fn the_larger_side_fills_the_height() {
        let (s, k) = thicknesses(&[300.0, 100.0], &[200.0], 100.0, 2.0);
        assert_eq!(s, vec![75.0, 25.0]);
        assert_eq!(k, vec![50.0]);
    }

    /// A flow far smaller than the rest still shows: two points at least.
    #[test]
    fn a_small_flow_still_shows() {
        let (s, k) = thicknesses(&[69_282.0], &[42.0, 69_240.0], 120.0, 2.0);
        assert_eq!(k[0], 2.0, "42 W beside 69 kW: {k:?}");
        assert!((s[0] - 120.0).abs() < 0.01);
    }

    /// Ends of nothing are left out, and nothing at all draws nothing.
    #[test]
    fn ends_of_nothing_are_left_out() {
        let ends = [End::new("a", 0.0, "0 W", Color32::RED), End::new("b", 5.0, "5 W", Color32::RED), End::new("c", f32::NAN, "", Color32::RED)];
        assert_eq!(shown(&ends).len(), 1);
    }
}

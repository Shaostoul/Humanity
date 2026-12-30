//! What a person at the town square's floor map reads on their screen (2026-12-23; engine/floor_map.rs works it
//! out, docs/design/ship-homes-and-logistics.md section 10.4): under the crosshair the plot they look at and
//! what the key does there, and round it, while they hold the key, the ring of colour that fills. The
//! operator: "Make sure to show the RGB charging wheel widget so people know something is happening and
//! display the text."

use egui::{Align2, FontId, Pos2, Rect, StrokeKind, Vec2};
use humanity_ship::home_cells::PlotKey;

use super::theme::Theme;

/// Filled once a frame by `engine::floor_map::tick`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FloorMapHud {
    /// A map is close enough to be drawn, and to ask a server which homes are free.
    pub near: bool,
    /// They stand on it, or a step off its edge.
    pub on_it: bool,
    /// The plot their eyes are on.
    pub over: Option<PlotKey>,
    /// That plot, when they may move there now.
    pub can_choose: Option<PlotKey>,
    /// The key is held, and how far the hold is, 0 to 1.
    pub holding: bool,
    pub held: f32,
    /// One or two lines.
    pub words: String,
}

/// Round the crosshair and under it, clear of the crosshair itself.
const RING_R: f32 = 24.0;
const RING_WIDE: f32 = 4.0;
const WORDS_PT: f32 = 14.0;
const LINE_PT: f32 = WORDS_PT + 5.0;
/// Room round the words on their plate.
const PAD: Vec2 = Vec2::new(10.0, 5.0);

/// The lines and the ring. `time_s` runs the ring's colours; with `still` (Reduce motion) it keeps the accent's.
pub fn draw(painter: &egui::Painter, theme: &Theme, center: Pos2, hud: &FloorMapHud, time_s: f64, still: bool) {
    let mut y = center.y + 22.0;
    if hud.holding {
        super::widgets::fill_ring(painter, theme, center, RING_R, RING_WIDE, hud.held, (!still).then_some(time_s));
        y = center.y + RING_R + RING_WIDE + 6.0;
    }
    // On a plate, as a notice is (widgets/toasts.rs): the map under them is bright (the operator, 2026-12-29).
    let wide = hud.words.lines().map(|l| painter.layout_no_wrap(l.to_string(), FontId::proportional(WORDS_PT), theme.accent()).size().x).fold(0.0, f32::max);
    let size = Vec2::new(wide, hud.words.lines().count() as f32 * LINE_PT) + PAD * 2.0;
    let plate = Rect::from_min_size(Pos2::new(center.x - size.x / 2.0, y), size);
    painter.rect(plate, theme.border_radius, theme.bg_card(), (1.0_f32, theme.border()), StrokeKind::Inside);
    y += PAD.y;
    for line in hud.words.lines() {
        super::pages::hud::text_shadowed(painter, Pos2::new(center.x, y), Align2::CENTER_TOP, line, WORDS_PT, theme.accent());
        y += LINE_PT;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(hud: &FloorMapHud, still: bool) -> Vec<egui::Shape> {
        let ctx = crate::gui::headless::context();
        let theme = crate::gui::theme::load_theme();
        let out = ctx.run_ui(egui::RawInput::default(), |ui| {
            draw(ui.painter(), &theme, Pos2::new(400.0, 300.0), hud, 1.0, still);
        });
        out.shapes.into_iter().map(|s| s.shape).collect()
    }

    /// The ring shows only while the key is held, is as long as the hold is far, and never lies over the words; each line of the
    /// words is one of its own.
    #[test]
    fn the_ring_fills_as_the_key_is_held_and_the_words_stand_under_it() {
        let hud = |holding, held| FloorMapHud { words: "1 Street 18, free\nHold F".into(), holding, held, ..Default::default() };
        let arc = |shapes: &[egui::Shape]| shapes.iter().filter_map(|s| match s { egui::Shape::Path(p) => Some(p.points.len()), _ => None }).max().unwrap_or(0);
        assert_eq!(arc(&drawn(&hud(false, 0.0), false)), 0);
        let (half, full) = (arc(&drawn(&hud(true, 0.5), false)), arc(&drawn(&hud(true, 1.0), false)));
        assert!(half > 4 && full > half + half / 2, "{half} then {full} points");
        let tops: Vec<f32> = drawn(&hud(true, 0.5), true).iter().filter_map(|s| match s { egui::Shape::Text(t) => Some(t.pos.y), _ => None }).collect();
        assert!(tops.iter().all(|y| *y > 300.0 + RING_R), "under the ring: {tops:?}");
        assert!(tops.iter().any(|y| *y > tops[0] + WORDS_PT), "two lines");
        // Every line on the plate, which is no part of the ring.
        let shapes = drawn(&hud(true, 0.5), true);
        let plate = shapes.iter().find_map(|s| match s { egui::Shape::Rect(r) if r.fill.a() > 200 => Some(r.rect), _ => None }).expect("a plate behind the words");
        assert!(plate.top() >= 300.0 + RING_R);
        for s in &shapes {
            if let egui::Shape::Text(t) = s {
                assert!(plate.contains_rect(t.galley.rect.translate(t.pos.to_vec2())), "{:?} off {plate:?}", t.galley.text());
            }
        }
    }
}

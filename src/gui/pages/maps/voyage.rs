//! THE FLEET'S WAY on the Galaxy view (docs/design/home-needle.md, rung 2, 2026-12-31): the line from Sol to the next star, the stops
//! between the jumps, and where the fleet is on it. In the map's corner stands the same in words, and a press brings the whole way into view.
//!
//! WHERE IT GOES IS DATA: data/fleet/voyage.json, which the website reads too, read again when it is saved.

use egui::text::{LayoutJob, TextFormat};
use egui::{FontId, Galley, Painter, Pos2, Rect, RichText, Sense, Shape, Stroke, Ui, Vec2};
use glam::DVec3;
use humanity_core::i18n::{aside, t, tf};

use crate::gui::kept_json::KeptJson;
use crate::gui::theme::Theme;
use crate::gui::widgets::label_placer::{self, LabelPlacer};
use crate::gui::widgets::Hint;

#[derive(serde::Deserialize, Clone, Debug)]
struct Star {
    star: String,
    #[serde(default)]
    also: String,
}

/// The file; each part is explained in it.
#[derive(serde::Deserialize, Clone, Debug)]
struct Voyage {
    way: Vec<Star>,
    jump_ly: f64,
    stop_days: f64,
    jumps_made: usize,
}

// reuse: site: read again when the file's modified time changes; with the "turn off all reuse" switch off, read every frame
// (gui/kept_json.rs).
static FILE: KeptJson<Voyage> = KeptJson::new("fleet/voyage.json");

/// A place on the way, in light years from Sol: a star, or a stop between two (None).
struct Place {
    at: DVec3,
    star: Option<Star>,
}

/// The way as the file tells it.
pub(super) struct Route {
    places: Vec<Place>,
    here: usize,
    stop_days: f64,
}

impl Route {
    /// From the file. None when it does not read or names a star `find` does not know: then there is no line, and the map goes on.
    pub(super) fn read(find: impl Fn(&str) -> Option<DVec3>) -> Option<Self> {
        Self::of(&*FILE.get()?, find)
    }

    fn of(voyage: &Voyage, find: impl Fn(&str) -> Option<DVec3>) -> Option<Self> {
        let jump = voyage.jump_ly.max(0.1);
        let mut places: Vec<Place> = Vec::new();
        for star in &voyage.way {
            let at = if star.star == "Sol" { DVec3::ZERO } else { find(&star.star)? };
            if let Some(from) = places.last().map(|p| p.at) {
                let (far, way) = ((at - from).length(), (at - from).normalize_or_zero());
                let jumps = ((far / jump - 1.0e-6).ceil() as usize).clamp(1, 500);
                places.extend((1..jumps).map(|i| Place { at: from + way * jump * i as f64, star: None }));
            }
            places.push(Place { at, star: Some(star.clone()) });
        }
        let here = voyage.jumps_made.min(places.len().checked_sub(1)?);
        Some(Self { places, here, stop_days: voyage.stop_days })
    }

    /// Which stop since the last star place `i` is.
    fn stop_number(&self, i: usize) -> usize {
        self.places[..=i].iter().rev().take_while(|p| p.star.is_none()).count()
    }

    /// Where the fleet is, and how far it is to the next star.
    fn words(&self) -> String {
        let (here, far) = (&self.places[self.here], format!("{:.1}", self.places[self.here].at.length()));
        let at = match &here.star {
            Some(s) if s.star == "Sol" => t("maps.voyage.at_earth").to_string(),
            Some(s) => tf("maps.voyage.at_star", &[("star", &name(s)), ("ly", &far)]),
            None => tf("maps.voyage.at_stop", &[("n", &self.stop_number(self.here)), ("ly", &far)]),
        };
        let next = self.places[self.here + 1..].iter().enumerate().find_map(|(i, p)| Some((i + 1, p.at, p.star.as_ref()?)));
        let Some((jumps, there, star)) = next else { return at };
        // At a star the drive is charged when the fleet leaves; at a stop it charges there first.
        let stops = jumps - here.star.is_some() as usize;
        let ly = format!("{:.1}", (there - here.at).length());
        let days = format!("{:.0}", stops as f64 * self.stop_days);
        format!("{at}\n{}", tf("maps.voyage.next", &[("star", &name(star)), ("ly", &ly), ("jumps", &jumps), ("days", &days)]))
    }

    /// The zoom and the pan that bring the whole way into the middle of a map whose circle of 50 light years is `half` points wide.
    pub(super) fn in_view(&self, half: f64) -> (f32, Vec2) {
        let (low, high) = self.places.iter().fold((DVec3::MAX, DVec3::MIN), |(l, h), p| (l.min(p.at), h.max(p.at)));
        let (middle, wide) = (0.5 * (low + high), 0.5 * (high - low));
        let zoom = (0.6 * 50.0 / wide.x.max(wide.y).max(0.25)).clamp(0.005, 200.0);
        let scale = half / 50.0 * zoom;
        (zoom as f32, Vec2::new((-middle.x * scale) as f32, (middle.y * scale) as f32))
    }

    /// The line, flown and still to fly, the stops while there is room between them, and the fleet.
    pub(super) fn draw(&self, ui: &Ui, theme: &Theme, paint: &Painter, labels: &mut LabelPlacer, on_screen: impl Fn(DVec3) -> Pos2) {
        let at: Vec<Pos2> = self.places.iter().map(|p| on_screen(p.at)).collect();
        let ink = theme.accent();
        for (i, leg) in at.windows(2).enumerate() {
            if i < self.here {
                paint.line_segment([leg[0], leg[1]], Stroke::new(1.5_f32, ink));
            } else {
                paint.extend(Shape::dashed_line(leg, Stroke::new(1.0_f32, ink.gamma_multiply(0.7)), 5.0, 4.0));
            }
        }
        for (i, place) in self.places.iter().enumerate().filter(|(_, p)| p.star.is_none()) {
            if (at[i] - at[i - 1]).length() < 12.0 {
                continue;
            }
            paint.circle(at[i], 3.0, if i < self.here { ink } else { theme.bg_primary() }, Stroke::new(1.0_f32, ink));
            labels.reserve_exact(Rect::from_center_size(at[i], Vec2::splat(6.0)));
            let spot = ui.interact(Rect::from_center_size(at[i], Vec2::splat(16.0)).intersect(paint.clip_rect()), ui.scope_id().with(("maps_voyage_stop", i)), Sense::hover());
            spot.on_hover_ui_at_pointer(|ui| {
                ui.set_max_width(300.0);
                let title = tf("maps.voyage.stop", &[("n", &self.stop_number(i)), ("ly", &format!("{:.1}", place.at.length()))]);
                ui.label(RichText::new(title).size(theme.font_size_body).color(theme.text_primary()));
                let why = tf("maps.voyage.stop_why", &[("days", &format!("{:.0}", self.stop_days))]);
                ui.label(RichText::new(why).size(theme.font_size_small).color(theme.text_secondary()));
            });
        }
        let (here, r) = (at[self.here], 8.0);
        paint.circle_stroke(here, r, Stroke::new(1.5_f32, ink));
        let words = paint.layout_no_wrap(t("maps.voyage.fleet").to_string(), FontId::proportional(theme.font_size_small), ink);
        if let Some(spot) = labels.place(label_placer::point_candidates(here, r, words.size(), 2.0)) {
            paint.galley(spot.min, words, ink);
        }
    }
}

/// A star's name, with the one more people know beside it.
fn name(star: &Star) -> String {
    if star.also.is_empty() { star.star.clone() } else { aside(&star.star, &star.also) }
}

/// The words in the map's corner, one press wide.
pub(super) struct Corner {
    words: std::sync::Arc<Galley>,
    pub(super) block: Rect,
}

impl Corner {
    pub(super) fn lay_out(paint: &Painter, theme: &Theme, map: Rect, route: &Route) -> Self {
        let font = FontId::proportional(theme.font_size_small);
        let mut job = LayoutJob::default();
        job.wrap.max_width = (map.width() - 32.0).min(420.0);
        job.append(&route.words(), 0.0, TextFormat::simple(font.clone(), theme.text_primary()));
        job.append("\n", 0.0, TextFormat::simple(font.clone(), theme.accent()));
        job.append(t("maps.voyage.show"), 0.0, TextFormat::simple(font, theme.accent()));
        let words = paint.layout_job(job);
        let block = Rect::from_min_size(map.min + Vec2::splat(8.0), words.size() + 2.0 * Vec2::splat(theme.spacing_sm));
        Self { words, block }
    }

    /// Drawn over the map. True when it was pressed.
    pub(super) fn show(self, ui: &mut Ui, theme: &Theme) -> bool {
        let pressed = ui.interact(self.block, egui::Id::unique("maps_voyage"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).hint("maps.voyage.hint");
        pressed.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, self.words.text()));
        let line = if pressed.hovered() { theme.accent() } else { theme.border() };
        ui.painter().rect(self.block, theme.border_radius, theme.bg_panel().gamma_multiply(0.85), Stroke::new(crate::gui::theme::LINE, line), egui::StrokeKind::Inside);
        ui.painter().galley(self.block.min + Vec2::splat(theme.spacing_sm), self.words, theme.text_primary());
        pressed.clicked()
    }
}

#[cfg(test)]
#[path = "voyage_tests.rs"]
mod tests;

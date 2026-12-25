//! The Roadmap's path drawn: the star it leads to, the road, the ship and the worlds with their names
//! (docs/design/roadmap-flight.md). What stands where is flight.rs's.

use egui::epaint::Mesh;
use egui::{pos2, vec2, Color32, Pos2, Rect, Shape, Stroke, Ui, Vec2};

use super::flight::{Part, Path, World};
use crate::gui::theme::Theme;
use crate::gui::widgets::cut_box::{self, Mark, Words};
use crate::gui::widgets::space::{self, Far};

/// A stretch's colour.
pub(super) fn colour(theme: &Theme, part: Part) -> Color32 {
    match part {
        Part::Done => theme.map_road_done(),
        Part::Now => theme.map_road_now(),
        Part::Next => theme.map_road_next(),
        Part::Later => theme.map_road_later(),
    }
}

/// How far a world of this stretch has come. Each world being built is drawn half finished: the roadmap says
/// that work is under way and not how much of it is done.
pub(super) fn far(theme: &Theme, part: Part) -> Far {
    match part {
        Part::Done => Far::Alive,
        Part::Now => Far::Half,
        _ => Far::Lines(colour(theme, part)),
    }
}

/// One world on the page.
pub(super) struct Place {
    pub world: usize,
    pub at: Pos2,
    pub radius: f32,
    /// Its name's box.
    pub label: Rect,
    /// How much of it shows, less than 1 where it leaves the page.
    solid: f32,
    named: f32,
    words: std::sync::Arc<egui::Galley>,
    words_at: Pos2,
}

impl Place {
    pub fn holds(&self, p: Pos2) -> bool {
        self.at.distance(p) < self.radius * 1.15 || self.label.contains(p)
    }
}

fn name<'a>(w: &World<'a>, words: &'a str, size: f32) -> Words<'a> {
    Words { words, mark: Some(Mark::Icon(&w.item.icon)), size }
}

/// Every world on the page with the path at `at`, `chosen` a little larger.
pub(super) fn places(ui: &Ui, theme: &Theme, path: &Path, room: Rect, at: f32, all: &[World], chosen: usize) -> Vec<Place> {
    let (f, n) = (path.font, path.n() as f32);
    let pad = vec2(f * 0.8, f * 0.42);
    let from = (at.ceil() as usize).saturating_sub(1);
    (from..all.len())
        .take_while(|i| (*i as f32 - at) < n)
        .filter_map(|i| {
            let slot = i as f32 - at;
            let solid = (1.0 + slot).min(n - slot).clamp(0.0, 1.0);
            let (middle, _) = path.place(slot);
            let radius = path.radius * if i == chosen { 1.2 } else { 1.0 };
            let beside = path.cols == 1;
            let off = path.radius * if i == chosen { 1.55 } else { 1.35 };
            // On a phone the name stands on the side the world leaves free, and is gone where it crosses over.
            let left = middle.x < room.center().x;
            let (most, named) = if beside {
                let swung = (middle.x - room.center().x).abs() / (path.place(0.0).0.x - room.center().x).abs().max(1.0);
                (room.width() * 0.5 + (middle.x - room.center().x).abs() - off - f * 0.4, swung * swung)
            } else {
                (path.step.x - f * 0.6, 1.0)
            };
            let title = w_name(&all[i]);
            let (words, inner) = name(&all[i], title, f).lay(ui, theme.map_label().gamma_multiply(solid * named), most - 2.0 * pad.x);
            let size = inner + 2.0 * pad;
            let label = match (beside, left) {
                (false, _) => Rect::from_min_size(pos2(middle.x - size.x / 2.0, middle.y + radius + f * 0.55), size),
                (true, true) => Rect::from_min_size(pos2(middle.x + off, middle.y - size.y / 2.0), size),
                (true, false) => Rect::from_min_size(pos2(middle.x - off - size.x, middle.y - size.y / 2.0), size),
            };
            (solid > 0.0).then(|| Place { world: i, at: middle, radius, label, solid, named, words, words_at: label.min + pad })
        })
        .collect()
}

pub(super) fn w_name(w: &World) -> &'static str {
    super::words(&w.item.id, "name")
}

/// All of it: `under` is the world under the pointer, and `keys` whether the keyboard is on the path.
pub(super) fn draw(ui: &Ui, theme: &Theme, path: &Path, room: Rect, at: f32, all: &[World], places: Vec<Place>, chosen: usize, under: Option<usize>, keys: bool) {
    let n = path.n() as f32;
    // The star stands where the path leaves the page.
    let (end, _) = path.place(n);
    let reach = path.step.y * if path.cols == 1 { 1.0 } else { 0.62 };
    // Down a phone the road comes out of the dark above and goes on into it below.
    let soft = path.radius * 0.75;
    let seen = |p: Pos2| if path.cols == 1 { ((p.y - room.top()).min(room.bottom() - p.y) / soft).clamp(0.0, 1.0) } else { 1.0 };
    space::star(ui, room.clamp(end), reach, &seen);
    ui.painter().add(road(theme, path, at, all, &seen));

    let next = all.iter().position(|w| w.part > Part::Now);
    let ship = next.filter(|i| *i > 0).map(|i| i as f32 - 0.5 - at).filter(|slot| *slot > -1.0 && *slot < n);
    let shows = |slot: f32| (1.0 + slot).min(n - slot).clamp(0.0, 1.0);
    let k = path.radius / 86.0;
    let mut slot = 0.5 - at.fract() - 1.0;
    while slot < n {
        let alone = ship.is_none_or(|s| (s - slot).abs() > 0.1);
        if alone && slot + at > 0.0 {
            let (p, way) = path.place(slot);
            for (nth, strong) in [0.3, 0.6, 0.95].into_iter().enumerate() {
                let tip = p + way * k * ((nth as f32 - 1.0) * 30.0 + 7.0);
                let arm = |side: f32| tip - way * k * 16.0 + way.rot90() * k * 14.0 * side;
                let ink = theme.map_label().gamma_multiply(strong * shows(slot) * seen(p));
                ui.painter().add(Shape::line(vec![arm(-1.0), tip, arm(1.0)], Stroke::new((5.0 * k).max(1.5), ink)));
            }
        }
        slot += 1.0;
    }
    if let (Some(slot), Some(w)) = (ship, space::worlds()) {
        let (p, way) = path.place(slot);
        space::turned(ui, &w.ship, p, vec2(288.0, 128.0) * (path.radius / 128.0), way);
    }

    let half_from = all.iter().position(|w| w.part == Part::Now).unwrap_or(0);
    for p in places {
        let w = &all[p.world];
        let nth = if w.part == Part::Now { p.world - half_from } else { p.world };
        space::world(ui, nth, far(theme, w.part), p.at, p.radius, p.solid);
        let tone = colour(theme, w.part);
        if p.world == chosen {
            let ink = if keys { theme.border_focus() } else { theme.map_label() }.gamma_multiply(p.solid);
            for quarter in 0..4 {
                let arc = arc(p.at, p.radius * 1.36, quarter as f32 * 0.25 + 0.0716, 0.1068);
                ui.painter().add(Shape::line(arc, Stroke::new((4.0 * k).max(2.0), ink)));
            }
        }
        if p.named < 0.05 {
            continue;
        }
        let show = p.solid * p.named;
        let line = if p.world == chosen || under == Some(p.world) { 2.5 } else { 1.0 };
        ui.painter().add(cut_box::shape(p.label, path.font * 0.45, cut_box::ground(theme).gamma_multiply(show), Stroke::new(line, tone.gamma_multiply(show))));
        name(w, w_name(w), path.font).paint(ui, p.words_at, p.words, theme.map_label().gamma_multiply(show), tone.gamma_multiply(show));
    }
}

/// A piece of a circle, `from` and `long` in turns, clockwise from the right.
pub(super) fn arc(middle: Pos2, radius: f32, from: f32, long: f32) -> Vec<Pos2> {
    let steps = ((long * 96.0) as usize).max(2);
    (0..=steps).map(|s| middle + radius * Vec2::angled((from + long * s as f32 / steps as f32) * std::f32::consts::TAU)).collect()
}

/// The road: a soft band with a bright line along its middle, each stretch in its colour, as strong at each
/// point as `seen` says. One mesh.
fn road(theme: &Theme, path: &Path, at: f32, all: &[World], seen: &dyn Fn(Pos2) -> f32) -> Shape {
    // Across it: how far from the middle, in worlds' radii, and how strong.
    let half = [(0.75, 0.0), (0.63, 0.05), (0.51, 0.11), (0.39, 0.18), (0.27, 0.25), (0.15, 0.3)];
    let band: Vec<(f32, f32)> = half.iter().map(|(off, strong)| (-off, *strong)).chain(half.iter().rev().copied()).collect();
    let thin = (0.028_f32).max(1.2 / path.radius);
    let bright = [(-2.0 * thin, 0.0), (-thin, 0.95), (thin, 0.95), (2.0 * thin, 0.0)];
    let ink = |world: f32| {
        // Between two worlds the one colour runs into the other; before the first there is no road.
        let i = world.floor().max(0.0);
        let part = |n: f32| colour(theme, all.get(n as usize).or(all.last()).map_or(Part::Later, |w| w.part));
        let t = ((world - i - 0.35) / 0.3).clamp(0.0, 1.0);
        part(i).lerp_to_gamma(part(i + 1.0), t).gamma_multiply((world * 2.0 + 1.0).clamp(0.0, 1.0))
    };
    let mut mesh = Mesh::default();
    const FINE: usize = 20;
    for across in [&band[..], &bright[..]] {
        let wide = across.len() as u32;
        for step in 0..=(path.n() + 1) * FINE {
            let slot = step as f32 / FINE as f32 - 1.0;
            let (p, way) = path.place(slot);
            let ink = ink(slot + at);
            let first = mesh.vertices.len() as u32;
            for (off, strong) in across {
                let v = p + way.rot90() * *off * path.radius;
                mesh.colored_vertex(v, ink.gamma_multiply(*strong * seen(v)));
            }
            if step > 0 {
                for k in 0..wide - 1 {
                    mesh.add_triangle(first + k - wide, first + k + 1 - wide, first + k);
                    mesh.add_triangle(first + k + 1 - wide, first + k + 1, first + k);
                }
            }
        }
    }
    Shape::mesh(mesh)
}

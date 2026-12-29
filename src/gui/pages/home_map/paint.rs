//! Drawing the map of the ship's homes (pages/home_map.rs): clouds, the main paths, a point of
//! light a plot far off, and each plot with its house and garden near. The website draws the same
//! from the same figures (web/shared/home-map.js); what a line below measures is said there too.
//!
//! Drawn new every frame, nothing kept: the whole ring is about 18,000 small shapes, and closer the box
//! holds a hundred plots.

use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};
use humanity_core::i18n::{t, tf};

use super::plan::{clouds, grain, house_parts, plot_hash, smooth, Plan, Standing, View};
use crate::gui::theme::Theme;

/// What is marked on the map: the person's own home, the one picked, the one under the pointer.
#[derive(Clone, Copy, Default)]
pub struct Marks {
    pub mine: Option<usize>,
    pub chosen: Option<usize>,
    pub under: Option<usize>,
}

/// `c` at `a` of its strength, 0 to 1.
fn fade(c: Color32, a: f64) -> Color32 {
    c.gamma_multiply(a.clamp(0.0, 1.0) as f32)
}

/// A square standing on its corner, `d` from its middle to each.
pub fn diamond(at: Pos2, d: f32, colour: Color32) -> Shape {
    Shape::convex_polygon(vec![at + vec2(0.0, -d), at + vec2(d, 0.0), at + vec2(0.0, d), at + vec2(-d, 0.0)], colour, Stroke::NONE)
}

/// The colour a kind of shared place is drawn in.
fn kind_colour(theme: &Theme, kind: u8) -> Color32 {
    match kind {
        b'c' => theme.map_home_shared(),
        b'p' | b'a' | b'm' => theme.map_home_park(),
        b's' => theme.map_reference(),
        _ => theme.map_label_minor(),
    }
}

/// A shared place's name on the map.
pub fn kind_word(kind: u8) -> &'static str {
    match kind {
        b'p' => t("ship_gen.shared.park"),
        b'a' => t("home_map.kind_pasture"),
        b'm' => t("home_map.kind_meadow"),
        b's' => t("ship_gen.shared.stair"),
        b'r' => t("ship_gen.shared.ramp"),
        b'l' => t("ship_gen.shared.shaft"),
        _ => t("ship_gen.shared.commons"),
    }
}

/// The map's painter: the box it draws in and what it draws from.
struct Map<'a> {
    paint: Painter,
    at: Rect,
    p: &'a Plan,
    st: &'a [Standing],
    v: View,
    k: (f64, f64),
    theme: &'a Theme,
    /// A plot's shorter side, points: what decides between points of light and plots with houses.
    cell: f64,
}

/// Draw the map in `at`.
pub fn draw(ui: &egui::Ui, at: Rect, p: &Plan, st: &[Standing], v: &View, theme: &Theme, marks: Marks) {
    let k = v.scales(p);
    let m = Map { paint: ui.painter().with_clip_rect(at.intersect(ui.clip_rect())), at, p, st, v: *v, k, theme, cell: (p.said.around_m * k.0).min(p.said.along_m * k.1) };
    m.paint.rect_filled(at, CornerRadius::ZERO, theme.map_space());
    m.clouds();
    let plots = smooth(9.0, 15.0, m.cell);
    m.lines(1.0 - plots);
    let seen = m.seen();
    if plots < 0.99 {
        m.dots(&seen, 1.0 - plots);
    }
    if plots > 0.01 {
        m.plots(&seen, plots);
    }
    m.names(1.0 - plots);
    m.marks(marks);
}

impl Map<'_> {
    fn to(&self, s: f64, x: f64) -> Pos2 {
        let (a, b) = self.v.to_box(self.p, self.k, s, x);
        self.at.min + vec2(a as f32, b as f32)
    }
    fn middle(&self, i: usize) -> Pos2 {
        let (s, x) = self.p.middle(i);
        self.to(s, x)
    }
    /// A piece of floor `ds` metres round by `dx` along from (`s`, `x`), in the box.
    fn floor(&self, s: f64, x: f64, ds: f64, dx: f64) -> Rect {
        let (w, h) = ((ds * self.k.0) as f32, (dx * self.k.1) as f32);
        Rect::from_min_size(self.to(s, x), if self.v.tall { vec2(h, w) } else { vec2(w, h) })
    }

    /// Two colours of cloud behind it all, as a sheet of small squares coloured at their corners.
    fn clouds(&self) {
        let (a, b) = (self.theme.map_home_cloud(), self.theme.map_home_cloud_2());
        let (w, h) = (f64::from(self.at.width()), f64::from(self.at.height()));
        let (nx, ny) = (96usize, ((96.0 * h / w).round() as usize).clamp(8, 160));
        let mut mesh = Mesh::default();
        for j in 0..=ny {
            for i in 0..=nx {
                let (px, py) = (i as f64 / nx as f64 * w, j as f64 / ny as f64 * h);
                let (m, n) = clouds(&self.v, self.k, px, py);
                let f = if m + n > 0.0 { n / (m + n) } else { 0.0 };
                let c = a.lerp_to_gamma(b, f as f32);
                mesh.colored_vertex(self.at.min + vec2(px as f32, py as f32), fade(c, (0.52 * m + 0.30 * n).min(0.62)));
            }
        }
        let row = nx as u32 + 1;
        for j in 0..ny as u32 {
            for i in 0..nx as u32 {
                let v = j * row + i;
                mesh.add_triangle(v, v + 1, v + row);
                mesh.add_triangle(v + 1, v + row + 1, v + row);
            }
        }
        self.paint.add(Shape::mesh(mesh));
    }

    /// Main Street and the tram's other lines, along the whole ring.
    fn lines(&self, dots: f64) {
        let every = self.p.said.line_every;
        let lines = if every > 0 { self.p.blocks / every } else { 1 };
        for l in 0..lines {
            let s = (l * every) as f64 * self.p.pitch_s;
            let main = l == 0;
            let (a, b) = (self.to(s, 0.0), self.to(s, self.p.long_m));
            if !self.at.expand(10.0).intersects(Rect::from_two_pos(a, b)) {
                continue;
            }
            let wide = if main { (3.0 * self.k.0).max(2.0) } else { (1.4 * self.k.0).max(1.0) };
            let on = if main { 0.9 } else { 0.4 + 0.2 * (1.0 - dots) };
            self.paint.line_segment([a, b], Stroke::new(wide as f32, fade(self.theme.map_home_street(), on)));
        }
    }

    /// Every plot in the box, with its middle.
    fn seen(&self) -> Vec<(usize, usize, usize, Pos2)> {
        let (ends, round) = if self.v.tall { (self.v.w, self.v.h) } else { (self.v.h, self.v.w) };
        let (long, span) = (ends / self.k.1 / 2.0 + 60.0, round / self.k.0 / 2.0 + 60.0);
        let cols: Vec<(usize, f64)> = (0..self.p.said.cols)
            .map(|c| (c, self.p.col_s(c) + self.p.said.around_m / 2.0))
            .filter(|(_, s)| self.p.round(s - self.v.s).abs() <= span)
            .collect();
        let mut out = Vec::new();
        for r in 0..self.p.said.rows {
            let x = self.p.row_x(r) + self.p.said.along_m / 2.0;
            if (x - self.v.x).abs() > long {
                continue;
            }
            out.extend(cols.iter().map(|(c, s)| (self.p.index(r, *c), r, *c, self.to(*s, x))));
        }
        out
    }

    /// Far off: a point of light a plot. A taken one is larger and square, so it reads without its
    /// colour; free ones shine like stars do, not all alike.
    fn dots(&self, seen: &[(usize, usize, usize, Pos2)], dots: f64) {
        let th = self.theme;
        let m = (self.p.said.around_m * self.k.0).min(self.p.said.along_m * self.k.1);
        let (r, q) = ((0.24 * m).max(0.6), (0.34 * m).max(1.1));
        let mut under: Vec<Shape> = Vec::new();
        let mut over: Vec<Shape> = Vec::with_capacity(seen.len());
        let mut top: Vec<Shape> = Vec::new();
        let point = |at: Pos2, size: f64, c: Color32, on: f64| {
            let c = fade(c, on * dots);
            if size < 1.2 {
                Shape::rect_filled(Rect::from_center_size(at, egui::Vec2::splat(size as f32 * 2.0)), CornerRadius::ZERO, c)
            } else {
                Shape::circle_filled(at, size as f32, c)
            }
        };
        for (i, row, col, at) in seen {
            match self.st[*i] {
                Standing::Shut => over.push(point(*at, r * 0.7, th.map_label_minor(), 0.35)),
                Standing::Shared => {
                    let kind = self.p.kind(*i);
                    let quiet = matches!(kind, b'r' | b'l');
                    over.push(point(*at, if quiet { r } else { q }, kind_colour(th, kind), if quiet { 0.55 } else { 0.85 }));
                }
                Standing::Free => {
                    let b = grain(*row as i32, *col as i32);
                    let (size, on) = if b < 0.45 { (r * 0.95, 0.42) } else if b < 0.85 { (r, 0.72) } else { (r * 1.12, 1.0) };
                    if b >= 0.85 {
                        under.push(point(*at, r * 2.2, th.map_home_free(), 0.20));
                    }
                    over.push(point(*at, size, th.map_home_free(), on));
                }
                Standing::Taken | Standing::Never => {
                    under.push(point(*at, q * 1.7, th.map_home_taken(), 0.22));
                    top.push(Shape::rect_filled(Rect::from_center_size(*at, egui::Vec2::splat(q as f32 * 2.0)), CornerRadius::ZERO, fade(th.map_home_taken(), dots)));
                }
                // Not to be had either, and nobody there: the same colour, standing on its corner.
                Standing::Prize => {
                    let d = q as f32 * std::f32::consts::SQRT_2;
                    top.push(diamond(*at, d, fade(th.map_home_taken(), dots)));
                }
                Standing::Mine => {}
            }
        }
        self.paint.extend(under.into_iter().chain(over).chain(top));
    }

    /// Near: each plot with its fence, its house and garden, and its number.
    fn plots(&self, seen: &[(usize, usize, usize, Pos2)], plots: f64) {
        let (th, p, cell) = (self.theme, self.p, self.cell);
        let (around, along) = (p.said.around_m, p.said.along_m);
        let (homes, numbers, names) = (smooth(20.0, 34.0, cell), smooth(24.0, 36.0, cell), smooth(30.0, 44.0, cell));
        let mut named: Vec<(u8, Pos2, Color32)> = Vec::new();
        for (i, r, c, _) in seen {
            let (s, kind) = (self.st[*i], p.kind(*i));
            let (colour, fill, line) = match s {
                Standing::Shared => (kind_colour(th, kind), 0.18, 0.55),
                Standing::Free => (th.map_home_free(), 0.05, 0.55),
                Standing::Taken | Standing::Never => (th.map_home_taken(), 0.20, 0.8),
                Standing::Prize => (th.map_home_taken(), 0.05, 0.8),
                Standing::Mine => (th.map_home_yours(), 0.30, 1.0),
                Standing::Shut => (th.map_label_minor(), 0.02, 0.22),
            };
            let (s0, x1) = (p.col_s(*c), p.row_x(*r));
            let fence = self.floor(s0 + 0.9, x1 + 0.9, around - 1.8, along - 1.8);
            let wide: f32 = if s == Standing::Mine { 2.5 } else { 1.2 };
            self.paint.rect(fence, CornerRadius::same((0.08 * cell).min(6.0) as u8), fade(colour, fill * plots), Stroke::new(wide, fade(colour, line * plots)), StrokeKind::Middle);
            if s == Standing::Shared && names > 0.01 && p.squares().all(|q| q != *i) {
                named.push((kind, fence.center(), colour));
            }
            if homes < 0.01 {
                continue;
            }
            if matches!(kind, b'p' | b'a' | b'm') {
                let h = u64::from(plot_hash(*r, *c));
                for n in 0..14u64 {
                    let at = self.to(s0 + 5.0 + (((h >> (n % 7)) * 5 + n * 17) % 45) as f64, x1 + 4.0 + (((h >> (n % 9)) * 7 + n * 11) % 26) as f64);
                    self.paint.circle_filled(at, (1.9 * self.k.0) as f32, fade(th.map_home_park(), 0.55 * homes));
                }
                continue;
            }
            if s == Standing::Shared {
                continue;
            }
            // Metres from the plot's own street: the aft row's is on its far side.
            let from_street = |d: f64, deep: f64| if r % 2 == 1 { x1 + along - d - deep } else { x1 + d };
            let part = |q: [f64; 4]| self.floor(s0 + q[1], from_street(q[0], q[2]), q[3], q[2]);
            let parts = house_parts(*r, *c);
            let on = homes * if s == Standing::Shut { 0.35 } else { 1.0 };
            let roof = if matches!(s, Standing::Free | Standing::Prize) { 0.22 } else { 0.65 };
            self.paint.rect(part(parts.house), CornerRadius::ZERO, fade(colour, roof * on), Stroke::new(1.2_f32, fade(colour, 0.9 * on)), StrokeKind::Middle);
            self.paint.rect_stroke(part(parts.glass), CornerRadius::ZERO, Stroke::new(0.8_f32, fade(colour, 0.6 * on)), StrokeKind::Middle);
            for bed in parts.beds {
                self.paint.rect_filled(part(bed), CornerRadius::ZERO, fade(th.map_home_park(), 0.45 * on));
            }
            for tree in parts.trees {
                self.paint.circle_filled(self.to(s0 + tree[1], from_street(tree[0], 0.0)), (tree[2] * self.k.0) as f32, fade(th.map_home_park(), 0.5 * on));
            }
            if numbers > 0.01 {
                let ink = if matches!(s, Standing::Free | Standing::Shut) { th.map_label() } else { colour };
                let on = numbers * if s == Standing::Shut { 0.4 } else { 1.0 };
                self.paint.text(self.to(s0 + 8.5, from_street(8.5, 0.0)), Align2::CENTER_CENTER, p.address(*i).number.to_string(), FontId::proportional((0.2 * cell).clamp(9.0, 26.0) as f32), fade(ink, on));
            }
        }
        for (kind, at, colour) in named {
            self.label(kind_word(kind), at, Align2::CENTER_CENTER, (0.17 * cell).clamp(10.0, 17.0), fade(colour, names * plots), self.v.tall);
        }
    }

    /// Words over the drawing, with the dark edge that keeps them readable on anything.
    fn label(&self, words: &str, at: Pos2, anchor: Align2, size: f64, colour: Color32, turned: bool) {
        let font = FontId::proportional(size as f32);
        let put = |ink: Color32, by: egui::Vec2| {
            let galley = self.paint.layout_no_wrap(words.to_string(), font.clone(), ink);
            let min = anchor.anchor_size(at + by, galley.size()).min;
            let mut shape = egui::epaint::TextShape::new(min, galley, ink);
            if turned {
                shape = shape.with_angle_and_anchor(-std::f32::consts::FRAC_PI_2, anchor);
            }
            self.paint.add(shape);
        };
        let halo = self.theme.map_label_halo().gamma_multiply(f32::from(colour.a()) / 255.0);
        for by in [vec2(-1.0, 0.0), vec2(1.0, 0.0), vec2(0.0, -1.0), vec2(0.0, 1.0)] {
            put(halo, by);
        }
        put(colour, egui::Vec2::ZERO);
    }

    /// Main Street's name, which end is the glass front, and the streets' names.
    fn names(&self, dots: f64) {
        let (gold, tall, at) = (self.theme.map_home_street(), self.v.tall, self.at);
        // At the top of the box where it crosses it; upright, over its right-hand end.
        let m = self.to(0.0, self.v.x);
        let main = t("ship_zones.spine");
        if tall && m.y > at.top() + 30.0 && m.y < at.bottom() - 30.0 {
            self.label(main, pos2(at.right() - 10.0, m.y - 11.0), Align2::RIGHT_CENTER, 13.0, gold, false);
        } else if !tall && m.x > at.left() + 30.0 && m.x < at.right() - 30.0 {
            self.label(main, pos2(m.x, at.top() + 11.0), Align2::CENTER_CENTER, 13.0, gold, false);
        }
        let box_of = |words: &str, at: Pos2, size: f32| Align2::CENTER_CENTER.anchor_size(at, self.paint.layout_no_wrap(words.to_string(), FontId::proportional(size), gold).size());
        let main_box = box_of(main, pos2(m.x, at.top() + 11.0), 13.0);
        // Far off: which end is the ship's glass front, and every ninth street down the side.
        if dots > 0.2 {
            // A town square that stands at the box's edge leaves no room there for its street's name, nor does its own name, over it or under it.
            let squares: Vec<Pos2> = self.p.squares().map(|i| self.middle(i)).collect();
            let full = |x: f32, y: f32| squares.iter().any(|q| (q.x - x).abs() < 60.0 && (q.y - y).abs() < 32.0);
            for n in (1..=self.p.streets).step_by(9) {
                let q = self.to(0.0, self.p.street_x(n));
                let (x, y) = if tall { (q.x, at.top() + 8.0) } else { (at.left() + 31.0, q.y) };
                if full(x, y) {
                    continue;
                }
                let ink = fade(gold, dots);
                match (tall, n) {
                    (true, 1) => self.label(t("home_map.front"), pos2(q.x.max(at.left() + 6.0), at.center().y), Align2::CENTER_CENTER, 11.0, ink, true),
                    (true, _) => self.label(&n.to_string(), pos2(q.x, at.top() + 8.0), Align2::CENTER_CENTER, 11.0, ink, false),
                    (false, 1) => self.label(t("home_map.front"), pos2(at.left() + 6.0, q.y - 7.0), Align2::LEFT_CENTER, 11.0, ink, false),
                    (false, _) => self.label(&tf("ship_zones.street_n", &[("n", &n)]), pos2(at.left() + 6.0, q.y), Align2::LEFT_CENTER, 11.0, ink, false),
                }
            }
        }
        let near = 1.0 - dots;
        if near < 0.2 {
            return;
        }
        // Along each street, once a block in the middle of it, so the name goes with the street and
        // not with the box.
        let size = (5.2 * self.k.1).clamp(10.0, 15.0);
        for n in 1..=self.p.streets {
            let words = tf("ship_zones.street_n", &[("n", &n)]);
            for b in 0..self.p.blocks {
                let q = self.to((b as f64 + 0.5) * self.p.pitch_s, self.p.street_x(n));
                // Not over Main Street's name, which is longer in some languages ("Calle Principal").
                if at.shrink(8.0).contains(q) && (tall || !box_of(&words, q, size as f32).intersects(main_box)) {
                    self.label(&words, q, Align2::CENTER_CENTER, size, fade(gold, near), tall);
                }
            }
        }
    }

    /// Which way a place out of the box is: an arrow at the box's edge with its name. Returns where
    /// it stands. Two places the same way off stand one under the other (`beside`).
    fn point_to(&self, words: &str, to: Pos2, colour: Color32, beside: Option<Pos2>) -> Option<Pos2> {
        let room = self.at.shrink(14.0);
        let mut q = room.clamp(to);
        if (q - to).abs().x + (q - to).abs().y < 14.0 {
            return None;
        }
        let mid = self.at.center();
        if let Some(b) = beside.filter(|b| (b.y - q.y).abs() < 22.0 && (b.x - q.x).abs() < 170.0) {
            q.y = b.y + if b.y < mid.y { 22.0 } else { -22.0 };
        }
        let turn = egui::emath::Rot2::from_angle((to - mid).angle());
        let tip = [vec2(12.0, 0.0), vec2(-7.0, 5.5), vec2(-7.0, -5.5)].map(|d| q + turn * d);
        self.paint.add(Shape::convex_polygon(tip.to_vec(), colour, Stroke::new(1.5_f32, self.theme.map_label_halo())));
        let across = (q.x - self.at.left()) / self.at.width();
        let (at, anchor) = if across < 0.3 {
            (q + vec2(14.0, 0.0), Align2::LEFT_CENTER)
        } else if across > 0.7 {
            (q - vec2(14.0, 0.0), Align2::RIGHT_CENTER)
        } else {
            (q + vec2(0.0, if q.y < mid.y { 18.0 } else { -18.0 }), Align2::CENTER_CENTER)
        };
        self.label(words, at, anchor, 13.0, colour, false);
        Some(q)
    }

    /// The town squares, the person's own home, the one picked and the one under the pointer.
    fn marks(&self, marks: Marks) {
        let (th, p, tall) = (self.theme, self.p, self.v.tall);
        let square = t("home_map.square");
        // The one nearest the middle of the box comes first: it is always named, and the one an arrow
        // points to.
        let mut squares: Vec<(usize, Pos2)> = p.squares().map(|i| (i, self.middle(i))).collect();
        let off = |at: &Pos2| (*at - self.at.center()).length();
        squares.sort_by(|a, b| off(&a.1).total_cmp(&off(&b.1)));
        let roomy = p.round_m * self.k.0 / squares.len() as f64 > if tall { 60.0 } else { 100.0 };
        for (n, (i, sq)) in squares.iter().copied().enumerate() {
            if self.cell >= 20.0 {
                self.label(square, sq, Align2::CENTER_CENTER, (0.16 * self.cell).clamp(11.0, 18.0), th.map_label(), tall);
                continue;
            }
            let d = 4.5 * std::f32::consts::SQRT_2;
            self.paint.add(diamond(sq, d, th.map_home_street()));
            if n > 0 && !roomy {
                continue;
            }
            // Its name over it or under it, on the side away from the person's own home, and inside
            // the box.
            let (s, x) = p.middle(i);
            let under = marks.mine.map(|m| p.middle(m)).is_none_or(|home| if tall { p.round(home.0 - s) } else { home.1 - x } < 0.0);
            let at = pos2(sq.x.max(self.at.left() + 46.0).min(self.at.right() - 46.0), sq.y + if under { 17.0 } else { -17.0 });
            self.label(square, at, Align2::CENTER_CENTER, 13.0, th.map_label(), false);
        }
        if self.cell >= 20.0 {
            let first = squares.first().and_then(|(_, at)| self.point_to(square, *at, th.map_label(), None));
            if let Some(m) = marks.mine {
                self.point_to(t("home_map.find_mine"), self.middle(m), th.map_home_yours(), first);
            }
        }
        let far = 1.0 - smooth(9.0, 15.0, self.cell);
        if let Some(m) = marks.mine.filter(|_| far > 0.01) {
            let (a, pink) = (self.middle(m), th.map_home_yours());
            // A glow that fades to nothing at its edge.
            let mut glow = Mesh::default();
            glow.colored_vertex(a, fade(pink, 0.75 * far));
            for n in 0..32u32 {
                glow.colored_vertex(a + egui::Vec2::angled(n as f32 / 32.0 * std::f32::consts::TAU) * 26.0, Color32::TRANSPARENT);
                glow.add_triangle(0, 1 + n, 1 + (n + 1) % 32);
            }
            self.paint.add(Shape::mesh(glow));
            self.paint.circle_filled(a, 3.2, fade(th.map_label(), far));
            self.paint.circle_stroke(a, 9.0, Stroke::new(2.0_f32, fade(pink, far)));
            let left = a.x > self.at.left() + self.at.width() * 0.7;
            let (at, anchor) = if left { (a - vec2(15.0, 0.0), Align2::RIGHT_CENTER) } else { (a + vec2(15.0, 0.0), Align2::LEFT_CENTER) };
            self.label(t("home_map.find_mine"), at, anchor, 13.0, fade(pink, far), false);
        }
        let ring = |i: usize, wide: f32, grow: f32| {
            let half = vec2((p.said.around_m * self.k.0 / 2.0) as f32, (p.said.along_m * self.k.1 / 2.0) as f32);
            let half = if tall { vec2(half.y, half.x) } else { half } + egui::Vec2::splat(grow);
            let r = Rect::from_center_size(self.middle(i), half * 2.0);
            self.paint.rect_stroke(r, CornerRadius::same(half.x.min(8.0) as u8), Stroke::new(wide, th.map_label()), StrokeKind::Middle);
        };
        if let Some(u) = marks.under.filter(|u| Some(*u) != marks.chosen && self.cell > 9.0) {
            ring(u, 1.5, 0.0);
        }
        if let Some(c) = marks.chosen {
            ring(c, 2.5, if self.cell < 9.0 { 5.0 } else { 1.0 });
        }
    }
}

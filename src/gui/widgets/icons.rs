//! The app's icons.
//!
//! An icon with a file in `data/gui/icons/` is drawn from it ([`pictures`], 2026-12-22): one drawing
//! for the app and the website. Every painter below that has one draws the file first and its own
//! simple geometric shapes only without it (a bare exe, a file that is no picture); the small marks
//! inside a control (a triangle, a check, a plus, an arrow, three dots) have only their shapes.
//! None of it is a font's glyph: egui's fonts lack most icons.

use egui::{Color32, Pos2, Rect, Stroke, Vec2};

pub mod look;
pub mod pictures;

/// Paints one icon in the middle of a square, in one colour.
pub type Painter = fn(&egui::Painter, Rect, Color32);

/// An icon to paint: its file by name, and the app's own drawing where that is all there is.
#[derive(Clone)]
pub struct Icon {
    file: Option<String>,
    painted: Option<Painter>,
}

impl Icon {
    pub fn paint(&self, painter: &egui::Painter, rect: Rect, color: Color32) {
        self.paint_as(painter, rect, color, false);
    }

    /// [`Self::paint`], as the icon of what is `chosen` when it is ([`pictures::paint_as`]).
    pub fn paint_as(&self, painter: &egui::Painter, rect: Rect, color: Color32, chosen: bool) {
        if self.file.as_deref().is_some_and(|name| pictures::paint_as(painter, rect, color, name, chosen)) {
            return;
        }
        if let Some(own) = self.painted {
            own(painter, rect, color);
        }
    }

    /// Is it a picture, round and in its own colours ([`pictures::is_picture`])? A corner shows one larger.
    pub fn is_picture(&self) -> bool {
        self.file.as_deref().is_some_and(pictures::is_picture)
    }

    /// [`Self::paint`], turned by `angle` (radians, clockwise) round the middle of `rect`: the bell on its
    /// slanted band. The app's own shapes, which stand in without the icon's file, stay upright.
    pub fn paint_turned(&self, painter: &egui::Painter, rect: Rect, color: Color32, angle: f32) {
        if self.file.as_deref().is_some_and(|name| pictures::paint_turned(painter, rect, color, name, angle)) {
            return;
        }
        if let Some(own) = self.painted {
            own(painter, rect, color);
        }
    }
}

impl From<Painter> for Icon {
    fn from(own: Painter) -> Self {
        Self { file: None, painted: Some(own) }
    }
}

/// The icon a data file calls `name` (data/gui/navigation.json, data/how_to/categories.json): the
/// drawing in `data/gui/icons/<name>.svg`, else the app's own ([`painted`]); None when there is neither.
pub fn named(name: &str) -> Option<Icon> {
    let (file, own) = (pictures::has(name), painted(name));
    (file || own.is_some()).then(|| Icon { file: file.then(|| name.to_string()), painted: own })
}

/// A crescent moon inside `rect` (2026-09-28): the HUD clock's night icon.
/// The U+263E glyph it replaces is in none of the UI fonts and drew as a box.
/// A thick arc open to the right: egui fills only convex shapes, and a
/// crescent is not one, so it is stroked rather than filled.
pub fn paint_moon(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "moon") {
        return;
    }
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.5;
    let n = 14;
    let points: Vec<Pos2> = (0..=n)
        .map(|i| {
            let a = (70.0 + 220.0 * i as f32 / n as f32).to_radians();
            c + Vec2::new(a.cos(), -a.sin()) * (r * 0.62)
        })
        .collect();
    painter.add(egui::Shape::line(points, Stroke::new((r * 0.55).max(1.5), color)));
}

/// A bell inside `rect` (rung 2, 2026-10-31): a notice (docs/design/notifications.md), on the
/// in-world banner (widgets/notice_banner.rs); the header's bell became the chat button on
/// 2026-12-18. Stroked, so it reads at 12 px; the same outline as [`paint_bell_off`].
pub fn paint_bell(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "bell") {
        return;
    }
    let (l, t, w, h) = (rect.left(), rect.top(), rect.width(), rect.height());
    let p = |x: f32, y: f32| Pos2::new(l + w * x, t + h * y);
    let s = Stroke::new((w.min(h) * 0.11).max(1.0), color);
    // The bell: a rounded crown flaring to a flat lip, and its clapper below.
    let body = vec![p(0.20, 0.72), p(0.24, 0.42), p(0.34, 0.22), p(0.50, 0.14), p(0.66, 0.22), p(0.76, 0.42), p(0.80, 0.72)];
    painter.add(egui::Shape::line(body, s));
    painter.line_segment([p(0.10, 0.74), p(0.90, 0.74)], s);
    painter.circle_filled(p(0.50, 0.87), w.min(h) * 0.08, color);
}

/// An open door with an arrow going in, inside `rect` (2026-12-15): the four corners' way straight
/// into the world (pages/menu/door.rs, docs/design/navigation-redesign.md 13.14). The doorway's frame
/// stroked, its door swung open outward and filled, and the arrow from the left into the doorway.
/// Stroked lines, so it reads at 12 px.
pub fn paint_door(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "door") {
        return;
    }
    let (l, t, w, h) = (rect.left(), rect.top(), rect.width(), rect.height());
    let p = |x: f32, y: f32| Pos2::new(l + w * x, t + h * y);
    let s = Stroke::new((w.min(h) * 0.1).max(1.0), color);
    // The doorway: up, across and down.
    painter.add(egui::Shape::line(vec![p(0.30, 0.94), p(0.30, 0.06), p(0.70, 0.06), p(0.70, 0.94)], s));
    // The door, hinged on the doorway's right side and swung open toward you.
    painter.add(egui::Shape::convex_polygon(vec![p(0.70, 0.06), p(0.94, 0.16), p(0.94, 1.00), p(0.70, 0.94)], color, Stroke::NONE));
    // The arrow going in.
    painter.line_segment([p(0.02, 0.55), p(0.54, 0.55)], s);
    painter.add(egui::Shape::line(vec![p(0.40, 0.41), p(0.54, 0.55), p(0.40, 0.69)], s));
}

/// A bell with a slash through it inside `rect` (2026-10-30): something whose notifications are
/// muted (a server row in Chat, docs/design/notifications.md). Stroked, so it reads at 12 px.
pub fn paint_bell_off(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "bell-off") {
        return;
    }
    paint_bell(painter, rect, color);
    let (l, t, w, h) = (rect.left(), rect.top(), rect.width(), rect.height());
    let p = |x: f32, y: f32| Pos2::new(l + w * x, t + h * y);
    let s = Stroke::new((w.min(h) * 0.11).max(1.0), color);
    // The slash: muted.
    painter.line_segment([p(0.08, 0.08), p(0.92, 0.94)], s);
}

/// Draw a gear/cog icon inside `rect`.
pub fn paint_cog(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "settings") {
        return;
    }
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.5;
    let inner_r = r * 0.55;
    let tooth_r = r * 0.95;
    let tooth_w = 0.38; // radians half-width of each tooth

    // Draw 6 teeth as short thick line segments radiating outward
    let teeth = 6;
    for i in 0..teeth {
        let angle = (i as f32) * std::f32::consts::TAU / (teeth as f32);
        let cos = angle.cos();
        let sin = angle.sin();
        let from = Pos2::new(c.x + cos * inner_r, c.y + sin * inner_r);
        let to = Pos2::new(c.x + cos * tooth_r, c.y + sin * tooth_r);
        painter.line_segment([from, to], Stroke::new(r * 0.35, color));

        // Small angled lines for tooth edges
        let a1 = angle + tooth_w;
        let a2 = angle - tooth_w;
        let tip1 = Pos2::new(c.x + a1.cos() * tooth_r, c.y + a1.sin() * tooth_r);
        let tip2 = Pos2::new(c.x + a2.cos() * tooth_r, c.y + a2.sin() * tooth_r);
        painter.line_segment([tip1, tip2], Stroke::new(1.0_f32, color));
    }

    // Outer ring
    painter.circle_stroke(c, inner_r * 1.1, Stroke::new(r * 0.18, color));
    // Inner hole
    painter.circle_filled(c, inner_r * 0.4, color);
    painter.circle_filled(c, inner_r * 0.2, Color32::from_rgb(30, 30, 36)); // theme-exempt: fixed dark knockout punched into the cog hub; icons.rs painter helpers get no Theme handle
}

/// Helper: a point at fractional (fx, fy) inside `rect` (0..1).
#[inline]
fn frac(rect: Rect, fx: f32, fy: f32) -> Pos2 {
    Pos2::new(rect.left() + fx * rect.width(), rect.top() + fy * rect.height())
}

/// Lightning bolt (power). Drawn as two filled triangles forming the classic Z.
pub fn paint_bolt(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "bolt") {
        return;
    }
    let upper = vec![frac(rect, 0.62, 0.05), frac(rect, 0.28, 0.56), frac(rect, 0.52, 0.56)];
    let lower = vec![frac(rect, 0.48, 0.44), frac(rect, 0.72, 0.44), frac(rect, 0.38, 0.95)];
    painter.add(egui::Shape::convex_polygon(upper, color, Stroke::NONE));
    painter.add(egui::Shape::convex_polygon(lower, color, Stroke::NONE));
}

/// Water droplet: round bottom + pointed top.
pub fn paint_droplet(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "droplet") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let r = w * 0.30;
    painter.circle_filled(Pos2::new(c.x, c.y + w * 0.12), r, color);
    let tip = vec![
        Pos2::new(c.x, c.y - w * 0.42),
        Pos2::new(c.x - r * 0.98, c.y + w * 0.12),
        Pos2::new(c.x + r * 0.98, c.y + w * 0.12),
    ];
    painter.add(egui::Shape::convex_polygon(tip, color, Stroke::NONE));
}

/// Flame (heat): a 5-point upward teardrop, distinct from the round droplet.
pub fn paint_flame(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "flame") {
        return;
    }
    let pts = vec![
        frac(rect, 0.5, 0.05),
        frac(rect, 0.74, 0.52),
        frac(rect, 0.60, 0.95),
        frac(rect, 0.40, 0.95),
        frac(rect, 0.26, 0.52),
    ];
    painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

/// Leaf (nutrient/organic): an almond with a center vein.
pub fn paint_leaf(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "leaf") {
        return;
    }
    let pts = vec![
        frac(rect, 0.12, 0.78),
        frac(rect, 0.82, 0.18),
        frac(rect, 0.88, 0.46),
        frac(rect, 0.40, 0.90),
    ];
    painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
    painter.line_segment(
        [frac(rect, 0.20, 0.74), frac(rect, 0.78, 0.24)],
        Stroke::new(1.0_f32, Color32::from_black_alpha(90)),
    );
}

/// Draw a microphone icon inside `rect`.
pub fn paint_mic(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "mic") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.12).max(1.0), color);

    // Mic head (rounded capsule shape)
    let head_w = w * 0.28;
    let head_h = w * 0.42;
    let head_top = c.y - w * 0.32;
    let head_rect = Rect::from_min_size(
        Pos2::new(c.x - head_w, head_top),
        Vec2::new(head_w * 2.0, head_h),
    );
    painter.rect_stroke(head_rect, head_w, stroke, egui::StrokeKind::Outside);

    // Curved cradle below head
    let cradle_y = head_top + head_h;
    let cradle_r = w * 0.35;
    // Approximate half-circle with line segments
    let segments = 8;
    for i in 0..segments {
        let a1 = std::f32::consts::PI * (i as f32) / (segments as f32);
        let a2 = std::f32::consts::PI * ((i + 1) as f32) / (segments as f32);
        let p1 = Pos2::new(c.x - a1.cos() * cradle_r, cradle_y - w * 0.06 + a1.sin() * cradle_r);
        let p2 = Pos2::new(c.x - a2.cos() * cradle_r, cradle_y - w * 0.06 + a2.sin() * cradle_r);
        painter.line_segment([p1, p2], stroke);
    }

    // Stem
    let stem_top = cradle_y + cradle_r - w * 0.06;
    let stem_bot = c.y + w * 0.42;
    painter.line_segment(
        [Pos2::new(c.x, stem_top), Pos2::new(c.x, stem_bot)],
        stroke,
    );
    // Base
    painter.line_segment(
        [Pos2::new(c.x - w * 0.2, stem_bot), Pos2::new(c.x + w * 0.2, stem_bot)],
        stroke,
    );
}

/// Draw a right-pointing triangle (collapsed state).
pub fn paint_triangle_right(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "triangle-right") {
        return;
    }
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.35;
    let points = vec![
        Pos2::new(c.x - s * 0.5, c.y - s),
        Pos2::new(c.x + s, c.y),
        Pos2::new(c.x - s * 0.5, c.y + s),
    ];
    painter.add(egui::Shape::convex_polygon(points, color, Stroke::NONE));
}

/// Draw a down-pointing triangle (expanded state).
pub fn paint_triangle_down(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "triangle-down") {
        return;
    }
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.35;
    let points = vec![
        Pos2::new(c.x - s, c.y - s * 0.5),
        Pos2::new(c.x + s, c.y - s * 0.5),
        Pos2::new(c.x, c.y + s),
    ];
    painter.add(egui::Shape::convex_polygon(points, color, Stroke::NONE));
}

/// Draw a lock (locked) icon inside `rect`.
pub fn paint_lock(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "lock") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.1).max(1.0), color);

    // Lock body (rectangle)
    let body_w = w * 0.5;
    let body_h = w * 0.35;
    let body_top = c.y;
    let body_rect = Rect::from_min_size(
        Pos2::new(c.x - body_w * 0.5, body_top),
        Vec2::new(body_w, body_h),
    );
    painter.rect_filled(body_rect, 2.0, color);

    // Shackle (arc above body)
    let shackle_r = body_w * 0.35;
    let shackle_cy = body_top;
    let segments = 8;
    for i in 0..segments {
        let a1 = std::f32::consts::PI + std::f32::consts::PI * (i as f32) / (segments as f32);
        let a2 = std::f32::consts::PI + std::f32::consts::PI * ((i + 1) as f32) / (segments as f32);
        let p1 = Pos2::new(c.x + a1.cos() * shackle_r, shackle_cy + a1.sin() * shackle_r);
        let p2 = Pos2::new(c.x + a2.cos() * shackle_r, shackle_cy + a2.sin() * shackle_r);
        painter.line_segment([p1, p2], Stroke::new(stroke.width * 1.5, color));
    }
}

/// Draw an unlock icon inside `rect`.
pub fn paint_unlock(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "unlock") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.1).max(1.0), color);

    // Lock body
    let body_w = w * 0.5;
    let body_h = w * 0.35;
    let body_top = c.y;
    let body_rect = Rect::from_min_size(
        Pos2::new(c.x - body_w * 0.5, body_top),
        Vec2::new(body_w, body_h),
    );
    painter.rect_stroke(body_rect, 2.0, stroke, egui::StrokeKind::Outside);

    // Open shackle (arc shifted left, not closing on right side)
    let shackle_r = body_w * 0.35;
    let shackle_cy = body_top;
    let segments = 6;
    for i in 0..segments {
        let a1 = std::f32::consts::PI + std::f32::consts::PI * (i as f32) / (segments as f32 + 2.0);
        let a2 = std::f32::consts::PI + std::f32::consts::PI * ((i + 1) as f32) / (segments as f32 + 2.0);
        let offset_x = -w * 0.08;
        let p1 = Pos2::new(c.x + offset_x + a1.cos() * shackle_r, shackle_cy + a1.sin() * shackle_r);
        let p2 = Pos2::new(c.x + offset_x + a2.cos() * shackle_r, shackle_cy + a2.sin() * shackle_r);
        painter.line_segment([p1, p2], Stroke::new(stroke.width * 1.5, color));
    }
}

/// Draw a speaker/audio icon inside `rect` (sound waves emanating right).
pub fn paint_speaker(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "speaker") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.1).max(1.0), color);

    // Speaker cone (trapezoid)
    let left = c.x - w * 0.3;
    let mid = c.x - w * 0.05;
    let top_narrow = c.y - w * 0.12;
    let bot_narrow = c.y + w * 0.12;
    let top_wide = c.y - w * 0.3;
    let bot_wide = c.y + w * 0.3;

    let cone = vec![
        Pos2::new(left, top_narrow),
        Pos2::new(mid, top_wide),
        Pos2::new(mid, bot_wide),
        Pos2::new(left, bot_narrow),
    ];
    painter.add(egui::Shape::convex_polygon(cone, color, Stroke::NONE));

    // Sound waves (arcs to the right)
    let wave_cx = mid + w * 0.05;
    for wave in 1..=2 {
        let r = w * 0.15 * (wave as f32);
        let segments = 6;
        for i in 0..segments {
            let a1 = -std::f32::consts::FRAC_PI_4 + std::f32::consts::FRAC_PI_2 * (i as f32) / (segments as f32);
            let a2 = -std::f32::consts::FRAC_PI_4 + std::f32::consts::FRAC_PI_2 * ((i + 1) as f32) / (segments as f32);
            let p1 = Pos2::new(wave_cx + a1.cos() * r, c.y + a1.sin() * r);
            let p2 = Pos2::new(wave_cx + a2.cos() * r, c.y + a2.sin() * r);
            painter.line_segment([p1, p2], stroke);
        }
    }
}

/// Draw a plus icon inside `rect`.
pub fn paint_plus(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "plus") {
        return;
    }
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.35;
    let stroke = Stroke::new((s * 0.3).max(1.5), color);
    painter.line_segment([Pos2::new(c.x - s, c.y), Pos2::new(c.x + s, c.y)], stroke);
    painter.line_segment([Pos2::new(c.x, c.y - s), Pos2::new(c.x, c.y + s)], stroke);
}

/// Draw a right-arrow icon inside `rect` (for "join").
pub fn paint_arrow_right(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "arrow-right") {
        return;
    }
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.35;
    let stroke = Stroke::new((s * 0.3).max(1.5), color);
    // Shaft
    painter.line_segment([Pos2::new(c.x - s, c.y), Pos2::new(c.x + s, c.y)], stroke);
    // Arrowhead
    painter.line_segment([Pos2::new(c.x + s * 0.3, c.y - s * 0.6), Pos2::new(c.x + s, c.y)], stroke);
    painter.line_segment([Pos2::new(c.x + s * 0.3, c.y + s * 0.6), Pos2::new(c.x + s, c.y)], stroke);
}

/// Draw a left-arrow icon inside `rect`. Mirror of `paint_arrow_right` —
/// added (v0.721) because the U+2190 "←" TEXT glyph renders as tofu in the
/// app font (screenshot-confirmed on the members-row follow badge).
pub fn paint_arrow_left(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "arrow-left") {
        return;
    }
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.35;
    let stroke = Stroke::new((s * 0.3).max(1.5), color);
    // Shaft
    painter.line_segment([Pos2::new(c.x - s, c.y), Pos2::new(c.x + s, c.y)], stroke);
    // Arrowhead
    painter.line_segment([Pos2::new(c.x - s * 0.3, c.y - s * 0.6), Pos2::new(c.x - s, c.y)], stroke);
    painter.line_segment([Pos2::new(c.x - s * 0.3, c.y + s * 0.6), Pos2::new(c.x - s, c.y)], stroke);
}

/// Three dots one above another inside `rect`: a menu of more choices (the chat's room menu and
/// message tools on a phone, 2026-11-27). Painted: the font has no glyph for it that does not tofu.
pub fn paint_dots_vertical(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "dots-vertical") {
        return;
    }
    let c = rect.center();
    let s = rect.width().min(rect.height());
    let r = (s * 0.09).max(1.5);
    for dy in [-0.32, 0.0, 0.32] {
        painter.circle_filled(Pos2::new(c.x, c.y + dy * s), r, color);
    }
}

/// Draw a double-headed (both-ways) arrow inside `rect` — the "mutual
/// follow" badge (v0.721). Heads on both ends of one shaft.
pub fn paint_arrow_both(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "arrow-both") {
        return;
    }
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.35;
    let stroke = Stroke::new((s * 0.3).max(1.5), color);
    // Shaft
    painter.line_segment([Pos2::new(c.x - s, c.y), Pos2::new(c.x + s, c.y)], stroke);
    // Right head
    painter.line_segment([Pos2::new(c.x + s * 0.3, c.y - s * 0.6), Pos2::new(c.x + s, c.y)], stroke);
    painter.line_segment([Pos2::new(c.x + s * 0.3, c.y + s * 0.6), Pos2::new(c.x + s, c.y)], stroke);
    // Left head
    painter.line_segment([Pos2::new(c.x - s * 0.3, c.y - s * 0.6), Pos2::new(c.x - s, c.y)], stroke);
    painter.line_segment([Pos2::new(c.x - s * 0.3, c.y + s * 0.6), Pos2::new(c.x - s, c.y)], stroke);
}

/// Draw a person/user icon inside `rect` (head circle + body arc).
pub fn paint_person(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "user") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());

    // Head (circle)
    let head_r = w * 0.2;
    let head_cy = c.y - w * 0.15;
    painter.circle_filled(Pos2::new(c.x, head_cy), head_r, color);

    // Body (half-ellipse / arc below head)
    let body_top = head_cy + head_r + w * 0.05;
    let body_w = w * 0.35;
    let body_h = w * 0.25;
    let segments = 8;
    for i in 0..segments {
        let a1 = std::f32::consts::PI * (i as f32) / (segments as f32);
        let a2 = std::f32::consts::PI * ((i + 1) as f32) / (segments as f32);
        let p1 = Pos2::new(c.x + a1.cos() * body_w, body_top + a1.sin() * body_h);
        let p2 = Pos2::new(c.x + a2.cos() * body_w, body_top + a2.sin() * body_h);
        painter.line_segment([p1, p2], Stroke::new((w * 0.12).max(1.5), color));
    }
    // Close the bottom with a flat line
    painter.line_segment(
        [Pos2::new(c.x - body_w, body_top), Pos2::new(c.x + body_w, body_top)],
        Stroke::new((w * 0.12).max(1.5), color),
    );
}

/// Allocate a small square for an icon and return (rect, response).
/// Use the rect to paint an icon, and the response for click/hover detection.
pub fn icon_button(ui: &mut egui::Ui, size: f32) -> (Rect, egui::Response) {
    ui.allocate_exact_size(Vec2::splat(size), egui::Sense::click())
}

// ─────────────────────────── Nav item icons (v0.196.0) ───────────────────────
// Operator 2026-05-08: every main-menu nav button should have an icon
// alongside its label. egui's bundled font has spotty icon coverage
// (icon_glyph_lint enforces this), so we paint simple geometric shapes
// directly. The shapes are intentionally minimal — they need to be
// distinguishable at 12-14 px and theme-color-able. Crisp at any DPI
// because they're vector primitives going straight to the GPU.
//
// Since 2026-12-22 these are the stand-ins: each draws its file in data/gui/icons/ (one drawing for
// both apps, `pictures`) and its own shapes only where there is none. Adding a new nav target? Add its
// SVG file and its name in data/gui/navigation.json.

/// Speech bubble — Chat.
pub fn paint_chat(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "chat") {
        return;
    }
    let r = rect.width().min(rect.height()) * 0.4;
    let c = rect.center();
    let stroke = Stroke::new((r * 0.18).max(1.0), color);
    // Rounded rect body
    let body = Rect::from_center_size(Pos2::new(c.x, c.y - r * 0.1), Vec2::new(r * 1.7, r * 1.2));
    painter.rect_stroke(body, egui::CornerRadius::same(((r * 0.35) as u8).max(2)), stroke, egui::StrokeKind::Inside);
    // Tail (small triangle pointing down-left)
    let tail_top = Pos2::new(c.x - r * 0.4, body.bottom() - 0.5);
    let tail_bot = Pos2::new(c.x - r * 0.7, body.bottom() + r * 0.45);
    let tail_right = Pos2::new(c.x - r * 0.1, body.bottom() - 0.5);
    painter.line_segment([tail_top, tail_bot], stroke);
    painter.line_segment([tail_bot, tail_right], stroke);
}

/// Wallet — rectangle with a small coin slot.
pub fn paint_wallet(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "wallet") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.1).max(1.0), color);
    let body = Rect::from_center_size(c, Vec2::new(w * 0.85, w * 0.6));
    painter.rect_stroke(body, egui::CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
    // Coin slot circle on the right
    painter.circle_filled(Pos2::new(body.right() - w * 0.12, c.y), w * 0.06, color);
}

/// Heart — Donate.
pub fn paint_heart(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "heart") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height()) * 0.4;
    // Two top circles for the lobes
    painter.circle_filled(Pos2::new(c.x - w * 0.45, c.y - w * 0.15), w * 0.45, color);
    painter.circle_filled(Pos2::new(c.x + w * 0.45, c.y - w * 0.15), w * 0.45, color);
    // Triangle for the bottom
    use egui::epaint::PathShape;
    let pts = vec![
        Pos2::new(c.x - w * 0.85, c.y),
        Pos2::new(c.x + w * 0.85, c.y),
        Pos2::new(c.x, c.y + w * 0.85),
    ];
    painter.add(PathShape::convex_polygon(pts, color, Stroke::NONE));
}

/// Key — Identity.
pub fn paint_key(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "key") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.1).max(1.0), color);
    let r = w * 0.18;
    // Bow (circle on the left)
    painter.circle_stroke(Pos2::new(c.x - w * 0.25, c.y), r, stroke);
    // Shaft
    painter.line_segment([Pos2::new(c.x - w * 0.25 + r, c.y), Pos2::new(c.x + w * 0.4, c.y)], stroke);
    // Teeth (two short downward strokes)
    painter.line_segment([Pos2::new(c.x + w * 0.2, c.y), Pos2::new(c.x + w * 0.2, c.y + w * 0.15)], stroke);
    painter.line_segment([Pos2::new(c.x + w * 0.35, c.y), Pos2::new(c.x + w * 0.35, c.y + w * 0.15)], stroke);
}

/// Scroll / document — Governance.
pub fn paint_scroll(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "journal") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.08).max(1.0), color);
    let body = Rect::from_center_size(c, Vec2::new(w * 0.6, w * 0.8));
    painter.rect_stroke(body, egui::CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
    // Three text lines inside
    for i in 0..3 {
        let y = body.top() + body.height() * (0.3 + 0.2 * i as f32);
        painter.line_segment([Pos2::new(body.left() + w * 0.08, y), Pos2::new(body.right() - w * 0.08, y)], stroke);
    }
}

/// Lifebuoy — Recovery.
pub fn paint_lifebuoy(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "lifebuoy") {
        return;
    }
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.4;
    let stroke = Stroke::new((r * 0.18).max(1.0), color);
    painter.circle_stroke(c, r, stroke);
    painter.circle_stroke(c, r * 0.45, stroke);
    // Four cross marks at compass points
    for i in 0..4 {
        let a = i as f32 * std::f32::consts::FRAC_PI_2;
        let from = Pos2::new(c.x + a.cos() * r * 0.45, c.y + a.sin() * r * 0.45);
        let to = Pos2::new(c.x + a.cos() * r, c.y + a.sin() * r);
        painter.line_segment([from, to], stroke);
    }
}

/// Checklist — Tasks.
pub fn paint_checklist(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "tasklist") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.1).max(1.0), color);
    // Three rows of (small box + line)
    for i in 0..3 {
        let y = c.y + (i as f32 - 1.0) * w * 0.25;
        let box_left = c.x - w * 0.3;
        let box_size = w * 0.15;
        let bx = Rect::from_min_size(Pos2::new(box_left, y - box_size * 0.5), Vec2::splat(box_size));
        painter.rect_stroke(bx, egui::CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
        // Line to the right of the box
        painter.line_segment(
            [Pos2::new(box_left + box_size + w * 0.05, y), Pos2::new(c.x + w * 0.35, y)],
            stroke,
        );
    }
}

/// Stairs: three steps rising to the right, How-to (2026-10-23): a procedure is steps.
pub fn paint_stairs(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "steps") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.1).max(1.0), color);
    let (left, bottom, step) = (c.x - w * 0.36, c.y + w * 0.32, w * 0.24);
    let mut pts = vec![Pos2::new(left, bottom)];
    for i in 0..3 {
        let x = left + step * i as f32;
        let y = bottom - step * (i + 1) as f32 * 0.85;
        pts.push(Pos2::new(x, y));
        pts.push(Pos2::new(x + step, y));
    }
    pts.push(Pos2::new(left + step * 3.0, bottom));
    pts.push(Pos2::new(left, bottom));
    painter.add(egui::epaint::PathShape::line(pts, stroke));
}

/// A warning triangle with its mark, outlined: a hazard (How-to, 2026-10-23). Always drawn beside
/// the hazard's word, never alone.
pub fn paint_warning(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "warning") {
        return;
    }
    let (top, left, right) = warning_corners(rect);
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.09).max(1.0), color);
    painter.add(egui::epaint::PathShape::closed_line(vec![top, right, left], stroke));
    warning_mark(painter, rect, color);
}

/// The same triangle filled, its mark in `mark`: the gravest hazard (Can kill you if done wrong).
pub fn paint_warning_filled(painter: &egui::Painter, rect: Rect, color: Color32, mark: Color32) {
    if pictures::paint(painter, rect, color, "warning-filled") {
        return;
    }
    let (top, left, right) = warning_corners(rect);
    painter.add(egui::epaint::PathShape::convex_polygon(vec![top, right, left], color, Stroke::NONE));
    warning_mark(painter, rect, mark);
}

fn warning_corners(rect: Rect) -> (Pos2, Pos2, Pos2) {
    let c = rect.center();
    let w = rect.width().min(rect.height());
    (Pos2::new(c.x, c.y - w * 0.42), Pos2::new(c.x - w * 0.46, c.y + w * 0.38), Pos2::new(c.x + w * 0.46, c.y + w * 0.38))
}

fn warning_mark(painter: &egui::Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.1).max(1.0), color);
    painter.line_segment([Pos2::new(c.x, c.y - w * 0.16), Pos2::new(c.x, c.y + w * 0.1)], stroke);
    painter.circle_filled(Pos2::new(c.x, c.y + w * 0.24), (w * 0.06).max(0.8), color);
}

/// Open box — Inventory.
pub fn paint_box(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "box") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.1).max(1.0), color);
    let body = Rect::from_center_size(c, Vec2::new(w * 0.7, w * 0.6));
    painter.rect_stroke(body, egui::CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
    // Lid line across the top
    painter.line_segment(
        [Pos2::new(body.left(), body.top() + body.height() * 0.3), Pos2::new(body.right(), body.top() + body.height() * 0.3)],
        stroke,
    );
}

/// Picture: a frame holding a mountain and a sun (2026-10-11), the Media page's nav icon and the
/// mark of a picture tile that has no thumbnail yet.
pub fn paint_picture(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "image") {
        return;
    }
    use egui::epaint::PathShape;
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.09).max(1.0), color);
    let frame = Rect::from_center_size(c, Vec2::new(w * 0.8, w * 0.64));
    painter.rect_stroke(frame, egui::CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
    // The mountain: a filled triangle standing on the frame's floor.
    let floor = frame.bottom() - w * 0.08;
    let pts = vec![
        Pos2::new(frame.left() + w * 0.1, floor),
        Pos2::new(frame.left() + w * 0.36, frame.top() + w * 0.24),
        Pos2::new(frame.left() + w * 0.6, floor),
    ];
    painter.add(PathShape::convex_polygon(pts, color, Stroke::NONE));
    painter.circle_filled(Pos2::new(frame.right() - w * 0.18, frame.top() + w * 0.17), w * 0.07, color);
}

/// Apps (2026-10-19): four rounded squares, two by two, the usual mark for "all your apps"; the
/// Apps page's nav icon (games, HumanityOS's own tools, other programs, help and services).
pub fn paint_apps(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "apps") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let side = w * 0.34;
    let gap = w * 0.1;
    let corner = egui::CornerRadius::same((side * 0.25) as u8);
    for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let at = Pos2::new(c.x + dx * (side + gap) / 2.0, c.y + dy * (side + gap) / 2.0);
        painter.rect_filled(Rect::from_center_size(at, Vec2::splat(side)), corner, color);
    }
}

/// A sunflower: twelve petals round a ring, for Life's picture where its file is not there.
pub fn paint_sunflower(painter: &egui::Painter, rect: Rect, color: Color32) {
    let (c, r) = (rect.center(), rect.width().min(rect.height()) / 2.0);
    for k in 0..12 {
        let out = Vec2::angled(k as f32 * std::f32::consts::TAU / 12.0);
        painter.line_segment([c + out * r * 0.5, c + out * r * 0.92], Stroke::new(r * 0.2, color));
    }
    painter.circle_stroke(c, r * 0.36, Stroke::new(r * 0.14, color));
}

/// Play — a right-pointing filled triangle (the universal "play / start"
/// glyph). Marks the dedicated nav button that drops into the 3D first-person
/// game world (operator 2026-06-07: "add a dedicated button for the FPS game
/// part ... Click Play to start FPS game mode").
pub fn paint_play(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "play") {
        return;
    }
    use egui::epaint::PathShape;
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let s = w * 0.5;
    let pts = vec![
        Pos2::new(c.x - s * 0.55, c.y - s * 0.7),
        Pos2::new(c.x - s * 0.55, c.y + s * 0.7),
        Pos2::new(c.x + s * 0.75, c.y),
    ];
    painter.add(PathShape::convex_polygon(pts, color, Stroke::NONE));
}

/// Check mark: a painted tick, for "done" markers inline with text. The
/// U+2713 glyph comes from a fallback font whose metrics differ from Noto
/// Sans, so it sat well above the text's centre line (the Quests page's
/// completed list, 2026-09-27 snapshot review). Painted, it centres on the
/// rect like every other icon here.
pub fn paint_check(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "check") {
        return;
    }
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.32;
    let stroke = Stroke::new((s * 0.35).max(1.2), color);
    let a = Pos2::new(c.x - s, c.y);
    let b = Pos2::new(c.x - s * 0.3, c.y + s * 0.7);
    let d = Pos2::new(c.x + s, c.y - s * 0.6);
    painter.line_segment([a, b], stroke);
    painter.line_segment([b, d], stroke);
}

/// Watch: a screen outline with a play triangle inside and a short stand
/// under it, "a stream on a monitor". Distinct from the bare play triangle
/// the Play button carries, so the two never read as the same thing.
pub fn paint_watch(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "watch") {
        return;
    }
    use egui::epaint::PathShape;
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.09).max(1.0), color);
    // Screen: a wide rectangle sitting slightly above centre, leaving room
    // for the stand below it.
    let screen = Rect::from_center_size(
        Pos2::new(c.x, c.y - w * 0.06),
        Vec2::new(w * 0.84, w * 0.58),
    );
    painter.rect_stroke(screen, egui::CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
    // Play triangle centred in the screen.
    let s = w * 0.15;
    let sc = screen.center();
    let tri = vec![
        Pos2::new(sc.x - s * 0.7, sc.y - s),
        Pos2::new(sc.x - s * 0.7, sc.y + s),
        Pos2::new(sc.x + s * 0.9, sc.y),
    ];
    painter.add(PathShape::convex_polygon(tri, color, Stroke::NONE));
    // Stand: a short neck and a foot bar under the screen.
    let foot_y = screen.bottom() + w * 0.12;
    painter.line_segment([Pos2::new(c.x, screen.bottom()), Pos2::new(c.x, foot_y)], stroke);
    painter.line_segment(
        [Pos2::new(c.x - w * 0.18, foot_y), Pos2::new(c.x + w * 0.18, foot_y)],
        stroke,
    );
}

/// House — the Home tab (your homestead). An outlined square body with a
/// triangular roof.
pub fn paint_house(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "home") {
        return;
    }
    use egui::epaint::PathShape;
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let s = w * 0.42;
    let stroke = Stroke::new((w * 0.1).max(1.0), color);
    // Body (lower square).
    let body = Rect::from_min_max(
        Pos2::new(c.x - s * 0.7, c.y - s * 0.1),
        Pos2::new(c.x + s * 0.7, c.y + s * 0.8),
    );
    painter.rect_stroke(body, egui::CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
    // Roof (triangle outline on top).
    let roof = vec![
        Pos2::new(c.x - s * 0.9, c.y - s * 0.1),
        Pos2::new(c.x + s * 0.9, c.y - s * 0.1),
        Pos2::new(c.x, c.y - s * 0.9),
    ];
    painter.add(PathShape::closed_line(roof, stroke));
}

/// Crown — marks a P2P group the current user created/owns (vs joined).
/// Built from a filled band rect + three convex triangle spikes so the fill
/// is correct (a single concave crown polygon wouldn't tessellate cleanly).
pub fn paint_crown(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "crown") {
        return;
    }
    use egui::epaint::PathShape;
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let s = w * 0.42;
    let band_top = c.y + s * 0.10;
    let base_y = c.y + s * 0.62;
    // Jeweled band (bottom rectangle).
    painter.rect_filled(
        Rect::from_min_max(Pos2::new(c.x - s, band_top), Pos2::new(c.x + s, base_y)),
        egui::CornerRadius::same(0),
        color,
    );
    // Three spikes rising from the band (each a convex triangle).
    let spike = |a: Pos2, b: Pos2, apex: Pos2| {
        painter.add(PathShape::convex_polygon(vec![a, b, apex], color, Stroke::NONE));
    };
    spike(
        Pos2::new(c.x - s, band_top),
        Pos2::new(c.x - s * 0.34, band_top),
        Pos2::new(c.x - s * 0.66, c.y - s * 0.62),
    );
    spike(
        Pos2::new(c.x - s * 0.34, band_top),
        Pos2::new(c.x + s * 0.34, band_top),
        Pos2::new(c.x, c.y - s * 0.80),
    );
    spike(
        Pos2::new(c.x + s * 0.34, band_top),
        Pos2::new(c.x + s, band_top),
        Pos2::new(c.x + s * 0.66, c.y - s * 0.62),
    );
}

/// Map pin — Maps.
pub fn paint_pin(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "mappin") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let r = w * 0.25;
    // Drop shape: circle on top, triangle below
    painter.circle_filled(Pos2::new(c.x, c.y - w * 0.1), r, color);
    use egui::epaint::PathShape;
    let pts = vec![
        Pos2::new(c.x - r * 0.7, c.y),
        Pos2::new(c.x + r * 0.7, c.y),
        Pos2::new(c.x, c.y + w * 0.4),
    ];
    painter.add(PathShape::convex_polygon(pts, color, Stroke::NONE));
    // Inner hole
    painter.circle_filled(Pos2::new(c.x, c.y - w * 0.1), r * 0.4, Color32::from_rgb(20, 20, 26)); // theme-exempt: fixed dark knockout for the map-pin hole; icons.rs painter helpers get no Theme handle
}

/// Shopping bag — Market.
pub fn paint_bag(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "inventory") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.1).max(1.0), color);
    let body = Rect::from_center_size(Pos2::new(c.x, c.y + w * 0.05), Vec2::new(w * 0.6, w * 0.55));
    painter.rect_stroke(body, egui::CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
    // Handle (arc above the body)
    let handle_y = body.top() - w * 0.05;
    let handle_w = body.width() * 0.5;
    painter.line_segment([Pos2::new(c.x - handle_w * 0.5, handle_y), Pos2::new(c.x - handle_w * 0.5, body.top())], stroke);
    painter.line_segment([Pos2::new(c.x + handle_w * 0.5, handle_y), Pos2::new(c.x + handle_w * 0.5, body.top())], stroke);
    painter.line_segment([Pos2::new(c.x - handle_w * 0.5, handle_y), Pos2::new(c.x + handle_w * 0.5, handle_y)], stroke);
}

/// Hammer — Crafting.
pub fn paint_hammer(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "hammer") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.12).max(1.0), color);
    // Head: horizontal rectangle on top
    let head = Rect::from_center_size(Pos2::new(c.x, c.y - w * 0.2), Vec2::new(w * 0.55, w * 0.2));
    painter.rect_filled(head, egui::CornerRadius::same(1), color);
    // Handle: diagonal line going down-right
    painter.line_segment(
        [Pos2::new(c.x + w * 0.05, c.y - w * 0.1), Pos2::new(c.x + w * 0.3, c.y + w * 0.35)],
        stroke,
    );
}

/// Palette — Studio.
pub fn paint_palette(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "palette") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.08).max(1.0), color);
    // Oval body
    painter.circle_stroke(c, w * 0.4, stroke);
    // Three paint dots inside
    painter.circle_filled(Pos2::new(c.x - w * 0.18, c.y - w * 0.05), w * 0.06, color);
    painter.circle_filled(Pos2::new(c.x + w * 0.05, c.y - w * 0.18), w * 0.06, color);
    painter.circle_filled(Pos2::new(c.x + w * 0.18, c.y + w * 0.05), w * 0.06, color);
}

/// Compass — Onboarding.
pub fn paint_compass(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "compass") {
        return;
    }
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.4;
    let stroke = Stroke::new((r * 0.18).max(1.0), color);
    painter.circle_stroke(c, r, stroke);
    // Arrow pointing up-right (compass needle)
    use egui::epaint::PathShape;
    let pts = vec![
        Pos2::new(c.x - r * 0.3, c.y + r * 0.3),
        Pos2::new(c.x + r * 0.5, c.y - r * 0.5),
        Pos2::new(c.x + r * 0.15, c.y - r * 0.05),
    ];
    painter.add(PathShape::convex_polygon(pts, color, Stroke::NONE));
}

/// Robot head — Agents.
pub fn paint_robot(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "robot") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.1).max(1.0), color);
    let body = Rect::from_center_size(c, Vec2::new(w * 0.6, w * 0.55));
    painter.rect_stroke(body, egui::CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
    // Two eye dots
    painter.circle_filled(Pos2::new(c.x - w * 0.12, c.y - w * 0.05), w * 0.05, color);
    painter.circle_filled(Pos2::new(c.x + w * 0.12, c.y - w * 0.05), w * 0.05, color);
    // Antenna
    painter.line_segment([Pos2::new(c.x, body.top()), Pos2::new(c.x, body.top() - w * 0.15)], stroke);
    painter.circle_filled(Pos2::new(c.x, body.top() - w * 0.18), w * 0.04, color);
}

/// Bar chart — AI Usage.
pub fn paint_chart(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "chart") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.1).max(1.0), color);
    // Three bars of increasing height
    let bar_w = w * 0.15;
    let xs = [-0.25, 0.0, 0.25];
    let hs = [0.3, 0.5, 0.7];
    for (i, &dx) in xs.iter().enumerate() {
        let h = w * hs[i];
        let bar = Rect::from_min_size(
            Pos2::new(c.x + dx * w - bar_w * 0.5, c.y + w * 0.35 - h),
            Vec2::new(bar_w, h),
        );
        painter.rect_filled(bar, egui::CornerRadius::same(1), color);
    }
    // Baseline
    painter.line_segment(
        [Pos2::new(c.x - w * 0.4, c.y + w * 0.36), Pos2::new(c.x + w * 0.4, c.y + w * 0.36)],
        stroke,
    );
}

/// Wrench — Tools.
pub fn paint_wrench(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "wrench") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.13).max(1.0), color);
    // Diagonal handle
    painter.line_segment(
        [Pos2::new(c.x - w * 0.3, c.y + w * 0.3), Pos2::new(c.x + w * 0.2, c.y - w * 0.2)],
        stroke,
    );
    // Open jaw at the top
    painter.circle_stroke(Pos2::new(c.x + w * 0.25, c.y - w * 0.25), w * 0.13, stroke);
}

/// Bug — BugReport.
pub fn paint_bug(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "bug") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.1).max(1.0), color);
    // Body oval
    painter.circle_filled(c, w * 0.25, color);
    // Two antennae
    painter.line_segment([Pos2::new(c.x - w * 0.12, c.y - w * 0.18), Pos2::new(c.x - w * 0.25, c.y - w * 0.35)], stroke);
    painter.line_segment([Pos2::new(c.x + w * 0.12, c.y - w * 0.18), Pos2::new(c.x + w * 0.25, c.y - w * 0.35)], stroke);
    // Three legs each side
    for i in 0..3 {
        let y = c.y - w * 0.1 + i as f32 * w * 0.12;
        painter.line_segment([Pos2::new(c.x - w * 0.2, y), Pos2::new(c.x - w * 0.4, y + w * 0.05)], stroke);
        painter.line_segment([Pos2::new(c.x + w * 0.2, y), Pos2::new(c.x + w * 0.4, y + w * 0.05)], stroke);
    }
}

/// Clipboard — Testing.
pub fn paint_clipboard(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "clipboard") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.08).max(1.0), color);
    let body = Rect::from_center_size(c, Vec2::new(w * 0.55, w * 0.7));
    painter.rect_stroke(body, egui::CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
    // Tab at the top
    let tab = Rect::from_center_size(Pos2::new(c.x, body.top() - w * 0.02), Vec2::new(w * 0.25, w * 0.1));
    painter.rect_filled(tab, egui::CornerRadius::same(1), color);
    // Lines inside
    for i in 0..3 {
        let y = body.top() + body.height() * (0.35 + 0.2 * i as f32);
        painter.line_segment([Pos2::new(body.left() + w * 0.08, y), Pos2::new(body.right() - w * 0.08, y)], stroke);
    }
}

/// Globe: Websites.
pub fn paint_globe(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "globe") {
        return;
    }
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.4;
    let stroke = Stroke::new((r * 0.16).max(1.0), color);
    painter.circle_stroke(c, r, stroke);
    // Vertical meridian
    painter.line_segment([Pos2::new(c.x, c.y - r), Pos2::new(c.x, c.y + r)], stroke);
    // Equator
    painter.line_segment([Pos2::new(c.x - r, c.y), Pos2::new(c.x + r, c.y)], stroke);
    // Two latitude curves (approximate as horizontal ellipse arcs)
    painter.line_segment([Pos2::new(c.x - r * 0.85, c.y - r * 0.45), Pos2::new(c.x + r * 0.85, c.y - r * 0.45)], stroke);
    painter.line_segment([Pos2::new(c.x - r * 0.85, c.y + r * 0.45), Pos2::new(c.x + r * 0.85, c.y + r * 0.45)], stroke);
}

/// Server rack — Relay Control Center. Two stacked units, each with a status
/// LED on the left, reads as "servers/relays I run".
pub fn paint_server(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "server") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.08).max(1.0), color);
    let unit_w = w * 0.62;
    let unit_h = w * 0.24;
    let gap = w * 0.12;
    for i in 0..2 {
        let top = c.y - unit_h - gap * 0.5 + (i as f32) * (unit_h + gap);
        let unit = Rect::from_min_size(
            Pos2::new(c.x - unit_w * 0.5, top),
            Vec2::new(unit_w, unit_h),
        );
        painter.rect_stroke(unit, egui::CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
        // Status LED near the left edge of each unit.
        painter.circle_filled(
            Pos2::new(unit.left() + unit_w * 0.16, top + unit_h * 0.5),
            (w * 0.05).max(1.0),
            color,
        );
    }
}

/// `page`'s icon, by the name the menu file (data/gui/navigation.json) gives its button: the Apps
/// page draws it for HumanityOS's own tools. (Until 2026-12-24 a list here copied the menu's names,
/// and Calculator, Calendar and Notes, added to the menu since, had none.)
pub fn nav_icon(page: crate::gui::GuiPage) -> Option<Icon> {
    let menu = crate::gui::navigation::menu();
    let mut buttons = menu.desktop.iter().flat_map(|c| std::iter::once(&c.button).chain(&c.items)).chain(&menu.outside);
    match buttons.find(|b| b.page == page && b.section.is_none()) {
        Some(b) => named(&b.icon),
        // You in the game: the rows hold the world itself, not this page of it.
        None if page == crate::gui::GuiPage::Avatar => named("games"),
        None => None,
    }
}

/// Every icon name [`painted`] draws, read from this file's own arms of it (the tests), so a name
/// added there is walked with no second list to keep (2026-12-10).
#[cfg(test)]
pub(crate) fn names_in_source() -> Vec<String> {
    let src = std::fs::read_to_string("src/gui/widgets/icons.rs").expect("src/gui/widgets/icons.rs is there");
    // Both found at a line's start, so these two searches never find their own words.
    let body = &src[src.find("\npub fn painted(").expect("painted is in icons.rs")..];
    let body = &body[..body.find("\n        _ => return None").expect("painted ends in its catch-all")];
    body.lines()
        .map(str::trim)
        .filter(|l| l.starts_with('"') && l.contains("=>"))
        .flat_map(|l| l.split("=>").next().unwrap_or("").split('|').map(|n| n.trim().trim_matches('"').to_string()).collect::<Vec<_>>())
        .collect()
}

/// The app's own drawing for an icon NAME of data/gui/navigation.json (navigation rung 2, 2026-11-03),
/// which stands in for its file in `data/gui/icons/` ([`named`]). The menu file is refused when a
/// category or a corner names an icon with neither (gui/navigation.rs), so every icon that file names
/// has its drawing here too: the exe alone, without its data folder, still has its menu.
pub fn painted(name: &str) -> Option<Painter> {
    Some(match name {
        "humanity" => paint_humanity,
        "games" | "helmet" | "helmet-seal" => paint_play,
        "sunflower-ship" => paint_sunflower,
        "chat" => paint_chat,
        "home" => paint_house,
        "apps" => paint_apps,
        "journal" => paint_scroll,
        "wrench" => paint_wrench,
        "settings" => paint_cog,
        // Cheats (2026-12-11): an open lock, the game's rules unlocked.
        "unlock" => paint_unlock,
        // The pages' own icons that a picture here already means (the Menu page's rows and the
        // breadcrumb, 2026-11-30); a name with none is drawn as words alone, never a wrong picture.
        "key" => paint_key,
        "check" => paint_check,
        "heart" => paint_heart,
        "user" | "profile" => paint_person,
        "globe" | "website" => paint_globe,
        "compass" => paint_compass,
        "inventory" => paint_bag,
        // Stuff (2026-12-10): a cardboard box of your things, unlike the game Inventory's bag.
        "box" => paint_box,
        "crafting" => paint_hammer,
        "image" => paint_picture,
        "tasklist" => paint_checklist,
        "coin" => paint_wallet,
        "bug" => paint_bug,
        "clipboard" => paint_clipboard,
        "mappin" => paint_pin,
        "lock" => paint_lock,
        "steps" => paint_stairs,
        "robot" => paint_robot,
        // The menu file's other page icons (2026-12-10, after the title screen's table of contents
        // showed thirteen pages with an empty icon column), each drawn on the website's 48 grid from
        // the same numbers as its SVG; music keeps the note it already wears on Profile's links.
        "shield" => paint_shield,
        "rocket" => paint_rocket,
        "video" => paint_video,
        "monitor" => paint_monitor,
        "users" => paint_users,
        "map" => paint_map,
        "market" => paint_market,
        "edit" => paint_pencil,
        "calendar" => paint_calendar,
        "grid" => paint_grid,
        "music" => paint_music,
        "search" => paint_search,
        "weather" => paint_weather,
        // The Humanity row's pages the desktop built on 2026-12-17: Mission (a star), Rules (an i in
        // a circle) and the Devlog (a turning arrow), from the website's SVGs on the same 48 grid.
        "star" => paint_star,
        "info" => paint_info,
        "refresh" => paint_refresh,
        // Organisations (2026-12-21): with the icons alone it and People showed the same two heads.
        "building" => paint_building,
        // The language button (2026-12-22), drawn on the website's 48 grid from the same numbers.
        "translate" => paint_translate,
        // The four corners' other bands: the door into the world and the bell.
        "door" => paint_door,
        "bell" => paint_bell,
        // Servers, one button for the ones you run and their settings: the website's `network` is two
        // speech bubbles, Chat's sign, so the button names this one.
        "server" => paint_server,
        // Home plans: Your home, Life's corner and it were three of the same house.
        "plan" => paint_plan,
        // The How-to page's categories (data/how_to/categories.json).
        "house" => paint_house,
        "leaf" => paint_leaf,
        "droplet" => paint_droplet,
        "hammer" => paint_hammer,
        "bolt" => paint_bolt,
        "lifebuoy" => paint_lifebuoy,
        "wallet" => paint_wallet,
        // The Theme page (2026-12-23).
        "palette" => paint_palette,
        _ => return None,
    })
}

/// The desktop's NEUTRAL picture for a site's icon NAME in data/social/sites.json (2026-11-29, the
/// Profile page's Social links): the website draws the same names from web/shared/icons.js. `link`
/// is the picture for an address on a site the file does not know. A site's real logo is not drawn
/// here but from its file (`logo_tile`): the four hand-drawn look-alikes of Twitch, YouTube, GitHub
/// and Discord went when the real logos came (2026-11-29). A test holds every name the file uses to
/// a picture here (pages/profile_links.rs).
pub fn social(name: &str) -> Option<Painter> {
    Some(match name {
        "video" => paint_play,
        "chat" => paint_chat,
        "users" => paint_person,
        "image" => paint_picture,
        "heart" => paint_heart,
        "music" => paint_music,
        "box" => paint_box,
        "globe" => paint_globe,
        "link" => paint_link,
        _ => return None,
    })
}

/// A chain link: two rounded links overlapping on a slant, for an address on any site.
pub fn paint_link(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "link") {
        return;
    }
    let (l, t, w, h) = (rect.left(), rect.top(), rect.width(), rect.height());
    let s = Stroke::new((w.min(h) * 0.1).max(1.0), color);
    let p = |x: f32, y: f32| Pos2::new(l + w * x, t + h * y);
    let r = egui::CornerRadius::same((w.min(h) * 0.14) as u8);
    // Each link a rounded box, the second up and to the right of the first, sharing a middle.
    painter.rect_stroke(Rect::from_min_max(p(0.10, 0.42), p(0.58, 0.82)), r, s, egui::StrokeKind::Middle);
    painter.rect_stroke(Rect::from_min_max(p(0.42, 0.18), p(0.90, 0.58)), r, s, egui::StrokeKind::Middle);
}

/// A music note: a filled head and a stem with a flag.
pub fn paint_music(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "music") {
        return;
    }
    let (l, t, w, h) = (rect.left(), rect.top(), rect.width(), rect.height());
    let s = Stroke::new((w.min(h) * 0.1).max(1.0), color);
    let p = |x: f32, y: f32| Pos2::new(l + w * x, t + h * y);
    painter.circle_filled(p(0.36, 0.76), w.min(h) * 0.15, color);
    painter.line_segment([p(0.50, 0.76), p(0.50, 0.14)], s);
    painter.line_segment([p(0.50, 0.14), p(0.78, 0.30)], s);
}

// ── The menu file's other page pictures (2026-12-10) ──────────────────────────────────────────
// The title screen's table of contents showed thirteen pages with an empty icon column: their icon
// names had no picture here. Each picture below is drawn on the website's 48 grid from the same
// numbers as its SVG in web/shared/icons.js, so one name is one picture in both apps.

/// The website's icon grid: web/shared/icons.js draws every icon name on a 48 by 48 viewBox. Maps a
/// point of that grid into `rect`, square and centred.
fn grid48(rect: Rect) -> impl Fn(f32, f32) -> Pos2 {
    let side = rect.width().min(rect.height());
    let origin = rect.center() - Vec2::splat(side * 0.5);
    move |x, y| origin + Vec2::new(x, y) * (side / 48.0)
}

/// A length of the 48 grid in points, for a radius or a corner's rounding.
fn len48(rect: Rect, n: f32) -> f32 {
    rect.width().min(rect.height()) * n / 48.0
}

/// The line of a picture on the 48 grid: the weight of the desktop's other pictures.
fn stroke48(rect: Rect, color: Color32) -> Stroke {
    Stroke::new((rect.width().min(rect.height()) * 0.09).max(1.0), color)
}

/// A rectangle of the 48 grid from its corner (x, y), width and height, outlined with corners
/// rounded by `round` (all as the SVG's `<rect>` writes them).
fn rect48(painter: &egui::Painter, rect: Rect, color: Color32, (x, y, w, h): (f32, f32, f32, f32), round: f32) {
    let g = grid48(rect);
    let r = egui::CornerRadius::same(len48(rect, round).round() as u8);
    painter.rect_stroke(Rect::from_min_max(g(x, y), g(x + w, y + h)), r, stroke48(rect, color), egui::StrokeKind::Middle);
}

/// A line through points of the 48 grid (an SVG `<polyline>` or `<line>`).
fn line48(painter: &egui::Painter, rect: Rect, color: Color32, points: &[(f32, f32)]) {
    let g = grid48(rect);
    let pts: Vec<Pos2> = points.iter().map(|&(x, y)| g(x, y)).collect();
    painter.add(egui::epaint::PathShape::line(pts, stroke48(rect, color)));
}

/// Points along an arc of the 48 grid around (cx, cy), radius r, from `a0` to `a1` degrees (0 to
/// the right; the angle grows clockwise on screen, so 270 is straight up), added to `out`.
fn arc48(g: &impl Fn(f32, f32) -> Pos2, (cx, cy): (f32, f32), r: f32, a0: f32, a1: f32, out: &mut Vec<Pos2>) {
    let n = (((a1 - a0).abs() / 12.0).ceil() as usize).max(2);
    for i in 0..=n {
        let a = (a0 + (a1 - a0) * i as f32 / n as f32).to_radians();
        out.push(g(cx + r * a.cos(), cy + r * a.sin()));
    }
}

/// Points along a quadratic curve of the 48 grid from `a`, pulled toward `c`, to `b` (an SVG `Q`),
/// added to `out` without `a`, which the path already ends at.
fn quad48(g: &impl Fn(f32, f32) -> Pos2, a: (f32, f32), c: (f32, f32), b: (f32, f32), out: &mut Vec<Pos2>) {
    const STEPS: usize = 8;
    for i in 1..=STEPS {
        let t = i as f32 / STEPS as f32;
        let u = 1.0 - t;
        out.push(g(u * u * a.0 + 2.0 * u * t * c.0 + t * t * b.0, u * u * a.1 + 2.0 * u * t * c.1 + t * t * b.1));
    }
}

/// Points along a cubic curve of the 48 grid from `a` to `b` pulled by `c1` then `c2` (an SVG `C`),
/// added to `out` without `a`.
fn cubic48(g: &impl Fn(f32, f32) -> Pos2, a: (f32, f32), c1: (f32, f32), c2: (f32, f32), b: (f32, f32), out: &mut Vec<Pos2>) {
    const STEPS: usize = 10;
    for i in 1..=STEPS {
        let t = i as f32 / STEPS as f32;
        let u = 1.0 - t;
        let (k0, k1, k2, k3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
        out.push(g(k0 * a.0 + k1 * c1.0 + k2 * c2.0 + k3 * b.0, k0 * a.1 + k1 * c1.1 + k2 * c2.1 + k3 * b.1));
    }
}

/// A shield with a tick in it: the `shield` name (Laws).
pub fn paint_shield(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "shield") {
        return;
    }
    let g = grid48(rect);
    // Flat shoulders from the top point, straight sides, curving in to the point at the bottom.
    let mut outline = vec![g(24.0, 4.0), g(42.0, 12.0), g(42.0, 24.0)];
    cubic48(&g, (42.0, 24.0), (42.0, 36.0), (24.0, 44.0), (24.0, 44.0), &mut outline);
    cubic48(&g, (24.0, 44.0), (24.0, 44.0), (6.0, 36.0), (6.0, 24.0), &mut outline);
    outline.push(g(6.0, 12.0));
    painter.add(egui::epaint::PathShape::closed_line(outline, stroke48(rect, color)));
    line48(painter, rect, color, &[(16.0, 24.0), (22.0, 30.0), (32.0, 18.0)]);
}

/// A rocket, nose up, with a round window, two fins and a flame: the `rocket` name (Ship status).
pub fn paint_rocket(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "rocket") {
        return;
    }
    let g = grid48(rect);
    let s = stroke48(rect, color);
    // The body: the nose curving out to straight sides, then in to a point over the flame.
    let mut body = vec![g(24.0, 8.0)];
    quad48(&g, (24.0, 8.0), (18.0, 18.0), (18.0, 32.0), &mut body);
    body.push(g(24.0, 38.0));
    body.push(g(30.0, 32.0));
    quad48(&g, (30.0, 32.0), (30.0, 18.0), (24.0, 8.0), &mut body);
    body.pop(); // the nose again, where the closed outline already joins
    painter.add(egui::epaint::PathShape::closed_line(body, s));
    painter.circle_stroke(g(24.0, 22.0), len48(rect, 3.0), s);
    for (a, c, b) in [((18.0, 28.0), (12.0, 30.0), (10.0, 36.0)), ((30.0, 28.0), (36.0, 30.0), (38.0, 36.0))] {
        let mut fin = vec![g(a.0, a.1)];
        quad48(&g, a, c, b, &mut fin);
        painter.add(egui::epaint::PathShape::line(fin, s));
    }
    line48(painter, rect, color, &[(20.0, 38.0), (24.0, 44.0), (28.0, 38.0)]);
}

/// A five-pointed star, outlined: the `star` name (Mission). web/shared/icons.js's polygon.
pub fn paint_star(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "star") {
        return;
    }
    let g = grid48(rect);
    let pts = [(24.0, 4.0), (29.0, 18.0), (44.0, 18.0), (32.0, 28.0), (36.0, 42.0), (24.0, 34.0), (12.0, 42.0), (16.0, 28.0), (4.0, 18.0), (19.0, 18.0)];
    painter.add(egui::epaint::PathShape::closed_line(pts.iter().map(|&(x, y)| g(x, y)).collect(), stroke48(rect, color)));
}

/// An i in a circle: the `info` name (Rules). The circle, the stem, and the dot filled.
pub fn paint_info(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "info") {
        return;
    }
    let g = grid48(rect);
    painter.circle_stroke(g(24.0, 24.0), len48(rect, 18.0), stroke48(rect, color));
    line48(painter, rect, color, &[(24.0, 20.0), (24.0, 34.0)]);
    painter.circle_filled(g(24.0, 14.0), len48(rect, 2.5), color);
}

/// A turning arrow, three quarters of a circle with its head at the top: the `refresh` name (the
/// Devlog, the releases as they come). The SVG's arc from (38, 24) round to (24, 10), and the head.
pub fn paint_refresh(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "refresh") {
        return;
    }
    let g = grid48(rect);
    let mut arc = Vec::new();
    // From the right (0 degrees) clockwise on screen round through the bottom and left to the top.
    arc48(&g, (24.0, 24.0), 14.0, 0.0, 270.0, &mut arc);
    painter.add(egui::epaint::PathShape::line(arc, stroke48(rect, color)));
    line48(painter, rect, color, &[(24.0, 4.0), (24.0, 10.0), (30.0, 10.0)]);
}

/// A video camera: a box with a lens funnel to its right. The `video` name (Watch).
pub fn paint_video(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "video") {
        return;
    }
    rect48(painter, rect, color, (4.0, 12.0, 26.0, 24.0), 2.0);
    line48(painter, rect, color, &[(30.0, 20.0), (44.0, 12.0), (44.0, 36.0), (30.0, 28.0)]);
}

/// A screen on a stand: the `monitor` name (Studio).
pub fn paint_monitor(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "monitor") {
        return;
    }
    rect48(painter, rect, color, (6.0, 6.0, 36.0, 28.0), 2.0);
    line48(painter, rect, color, &[(24.0, 34.0), (24.0, 42.0)]);
    line48(painter, rect, color, &[(14.0, 42.0), (34.0, 42.0)]);
}

/// Two people, one in front: the `users` name (Organisations).
pub fn paint_users(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "users") {
        return;
    }
    let g = grid48(rect);
    let s = stroke48(rect, color);
    painter.circle_stroke(g(18.0, 16.0), len48(rect, 8.0), s);
    let mut front = Vec::new();
    arc48(&g, (18.0, 42.0), 14.0, 180.0, 360.0, &mut front);
    painter.add(egui::epaint::PathShape::line(front, s));
    painter.circle_stroke(g(34.0, 18.0), len48(rect, 6.0), s);
    // The one behind: shoulders from x 32 to 44 on a circle of radius 10 (the SVG's small arc).
    let mut behind = Vec::new();
    arc48(&g, (38.0, 50.0), 10.0, 233.13, 306.87, &mut behind);
    painter.add(egui::epaint::PathShape::line(behind, s));
}

/// A folded map in three panels: the `map` name (Maps).
pub fn paint_map(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "map") {
        return;
    }
    let g = grid48(rect);
    let outline = [(4.0, 8.0), (16.0, 14.0), (32.0, 8.0), (44.0, 14.0), (44.0, 40.0), (32.0, 34.0), (16.0, 40.0), (4.0, 34.0)];
    painter.add(egui::epaint::PathShape::closed_line(outline.iter().map(|&(x, y)| g(x, y)).collect(), stroke48(rect, color)));
    line48(painter, rect, color, &[(16.0, 14.0), (16.0, 40.0)]);
    line48(painter, rect, color, &[(32.0, 8.0), (32.0, 34.0)]);
}

/// A shop front: a scalloped awning over a building with a door. The `market` name (Market), unlike
/// the game Inventory's bag.
pub fn paint_market(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "market") {
        return;
    }
    let g = grid48(rect);
    rect48(painter, rect, color, (6.0, 22.0, 36.0, 22.0), 1.0);
    line48(painter, rect, color, &[(6.0, 22.0), (6.0, 12.0), (42.0, 12.0), (42.0, 22.0)]);
    let mut awning = vec![g(6.0, 12.0)];
    quad48(&g, (6.0, 12.0), (14.0, 20.0), (22.0, 12.0), &mut awning);
    quad48(&g, (22.0, 12.0), (30.0, 20.0), (38.0, 12.0), &mut awning);
    quad48(&g, (38.0, 12.0), (42.0, 16.0), (42.0, 22.0), &mut awning);
    painter.add(egui::epaint::PathShape::line(awning, stroke48(rect, color)));
    rect48(painter, rect, color, (18.0, 30.0, 12.0, 14.0), 1.0);
}

/// A house drawn on a sheet: the `plan` name (Home plans), from the website's SVG on the same 48 grid.
pub fn paint_plan(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "plan") {
        return;
    }
    rect48(painter, rect, color, (4.0, 7.0, 40.0, 34.0), 3.0);
    line48(painter, rect, color, &[(13.0, 25.0), (24.0, 14.0), (35.0, 25.0)]);
    line48(painter, rect, color, &[(17.0, 22.0), (17.0, 34.0), (31.0, 34.0), (31.0, 22.0)]);
}

/// A tall building with lit floors and a lower wing: the `building` name (Organisations), from the
/// website's SVG on the same 48 grid.
pub fn paint_building(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "building") {
        return;
    }
    rect48(painter, rect, color, (8.0, 6.0, 22.0, 38.0), 2.0);
    line48(painter, rect, color, &[(30.0, 20.0), (40.0, 20.0), (40.0, 44.0), (30.0, 44.0)]);
    for y in [14.0, 22.0, 30.0] {
        line48(painter, rect, color, &[(15.0, y), (23.0, y)]);
    }
}

/// Two scripts side by side, the usual sign for a choice of language: the Chinese character for
/// writing at the upper left and an A at the lower right. The `translate` name (the language button).
pub fn paint_translate(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "translate") {
        return;
    }
    line48(painter, rect, color, &[(15.0, 4.0), (15.0, 10.0)]);
    line48(painter, rect, color, &[(3.0, 10.0), (27.0, 10.0)]);
    line48(painter, rect, color, &[(22.0, 10.0), (18.5, 18.0), (12.5, 25.0), (4.0, 30.0)]);
    line48(painter, rect, color, &[(8.0, 10.0), (11.5, 18.0), (16.0, 24.0), (21.0, 28.0)]);
    line48(painter, rect, color, &[(22.0, 45.0), (32.5, 19.0), (43.0, 45.0)]);
    line48(painter, rect, color, &[(25.5, 36.5), (39.5, 36.5)]);
}

/// A pencil on a slant, its tip at the lower left: the `edit` name (Notes).
pub fn paint_pencil(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "edit") {
        return;
    }
    let g = grid48(rect);
    let outline = [(6.0, 42.0), (12.0, 26.0), (36.0, 4.0), (44.0, 12.0), (20.0, 36.0)];
    painter.add(egui::epaint::PathShape::closed_line(outline.iter().map(|&(x, y)| g(x, y)).collect(), stroke48(rect, color)));
    line48(painter, rect, color, &[(30.0, 10.0), (38.0, 18.0)]);
}

/// A wall calendar: two rings on top, a header band and a grid of days. The `calendar` name.
pub fn paint_calendar(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "calendar") {
        return;
    }
    rect48(painter, rect, color, (6.0, 8.0, 36.0, 36.0), 3.0);
    for line in [
        [(6.0, 18.0), (42.0, 18.0)],
        [(16.0, 8.0), (16.0, 4.0)],
        [(32.0, 8.0), (32.0, 4.0)],
        [(18.0, 18.0), (18.0, 44.0)],
        [(30.0, 18.0), (30.0, 44.0)],
        [(6.0, 28.0), (42.0, 28.0)],
        [(6.0, 36.0), (42.0, 36.0)],
    ] {
        line48(painter, rect, color, &line);
    }
}

/// A three by three grid: the `grid` name (Calculator's keys).
pub fn paint_grid(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "grid") {
        return;
    }
    rect48(painter, rect, color, (6.0, 6.0, 36.0, 36.0), 2.0);
    for line in [[(6.0, 18.0), (42.0, 18.0)], [(6.0, 30.0), (42.0, 30.0)], [(18.0, 6.0), (18.0, 42.0)], [(30.0, 6.0), (30.0, 42.0)]] {
        line48(painter, rect, color, &line);
    }
}

/// A magnifying glass: the `search` name (Performance, where you look into what each frame costs).
pub fn paint_search(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "search") {
        return;
    }
    let g = grid48(rect);
    painter.circle_stroke(g(20.0, 20.0), len48(rect, 14.0), stroke48(rect, color));
    line48(painter, rect, color, &[(30.0, 30.0), (42.0, 42.0)]);
}

/// The sun with its rays, a cloud in front of its lower right: the `weather` name (Planet Tuner).
pub fn paint_weather(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "weather") {
        return;
    }
    let g = grid48(rect);
    let s = stroke48(rect, color);
    painter.circle_stroke(g(16.0, 16.0), len48(rect, 6.0), s);
    // Rays every 45 degrees, but not the one toward the cloud.
    for deg in [0.0_f32, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0] {
        let (dx, dy) = (deg.to_radians().cos(), deg.to_radians().sin());
        line48(painter, rect, color, &[(16.0 + 9.0 * dx, 16.0 + 9.0 * dy), (16.0 + 12.0 * dx, 16.0 + 12.0 * dy)]);
    }
    // The cloud: three bumps (circles at (17, 35) r 5, (26, 31) r 8 and (35, 34) r 6, joined where
    // they cross) over a flat base at y 40.
    let mut cloud = Vec::new();
    arc48(&g, (17.0, 35.0), 5.0, 90.0, 282.1, &mut cloud);
    arc48(&g, (26.0, 31.0), 8.0, 186.4, 339.5, &mut cloud);
    arc48(&g, (35.0, 34.0), 6.0, 255.4, 450.0, &mut cloud);
    painter.add(egui::epaint::PathShape::closed_line(cloud, s));
}

/// The Humanity tab's icon: the brand "H" itself.
fn paint_humanity(painter: &egui::Painter, rect: Rect, color: Color32) {
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, "H", egui::FontId::proportional(rect.height()), color);
}

/// Eye — "read-only / view-only" channel marker (operator-requested
/// 2026-05-15: "Read only could be a simple eye design"). An almond
/// outline (two arcs approximated by a stroked ellipse) with a filled
/// pupil. Reads as "you can look but not write here."
pub fn paint_eye(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "eye") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.09).max(1.0), color);
    // Almond shape — a stroked polyline forming a lens (two curved lids).
    use egui::epaint::PathShape;
    let hw = w * 0.42; // half-width of the eye
    let hh = w * 0.26; // lid bulge
    let n = 14;
    // Upper lid (left → right, bulging up) then lower lid (right → left,
    // bulging down): one closed almond outline.
    let mut pts: Vec<Pos2> = Vec::with_capacity(n * 2);
    for i in 0..=n {
        let t = i as f32 / n as f32; // 0..1
        let x = c.x - hw + 2.0 * hw * t;
        let y = c.y - hh * (std::f32::consts::PI * t).sin();
        pts.push(Pos2::new(x, y));
    }
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let x = c.x + hw - 2.0 * hw * t;
        let y = c.y + hh * (std::f32::consts::PI * t).sin();
        pts.push(Pos2::new(x, y));
    }
    painter.add(PathShape::closed_line(pts, stroke));
    // Pupil.
    painter.circle_filled(c, w * 0.13, color);
}

/// Federation — "this channel/server gossips to peer servers." A small
/// node-graph: a central hub with three satellite nodes connected by
/// lines. Reads as "networked / spreads across the mesh." Operator was
/// unsure on a federated icon (2026-05-15) — this is the proposed one;
/// node-graph is the clearest "federated/mesh" metaphor and stays
/// visually distinct from the eye.
pub fn paint_federation(painter: &egui::Painter, rect: Rect, color: Color32) {
    if pictures::paint(painter, rect, color, "federation") {
        return;
    }
    let c = rect.center();
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.07).max(1.0), color);
    let hub_r = w * 0.13;
    let node_r = w * 0.10;
    let orbit = w * 0.34;
    // Three satellites at 90°, 210°, 330° (one up, two lower) so it
    // doesn't read as a perfect triangle / play button.
    let sats = [
        Pos2::new(c.x, c.y - orbit),
        Pos2::new(c.x - orbit * 0.87, c.y + orbit * 0.5),
        Pos2::new(c.x + orbit * 0.87, c.y + orbit * 0.5),
    ];
    for s in &sats {
        painter.line_segment([c, *s], stroke);
    }
    painter.circle_filled(c, hub_r, color);
    for s in &sats {
        painter.circle_filled(*s, node_r, color);
    }
}

#[cfg(test)]
#[path = "icons_tests.rs"]
mod tests;

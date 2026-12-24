//! What the theme does to every word and every line of the app, in one place (docs/design/theme-page.md,
//! step 4): a border and a shadow under the words (text_look.rs), and how thick, dashed, faded or glowing
//! the lines round boxes, panels and buttons are (line_look.rs).
//!
//! HOW. An egui plugin looks through what a frame drew just before it is handed to the painter. Words get
//! copies of themselves underneath, a pixel apart; a line in one of the theme's edge colours is drawn
//! again as a band of its own. So a page draws its words and its boxes as it always did, and not one of
//! the app's two thousand places that do knows about it.
//!
//! WHAT IT COSTS. Nothing while both looks are plain: the plugin returns at once. A border or a shadow
//! draws each letter again for each copy (`tests::what_a_border_costs` prints how many); a line is one
//! small mesh.
//!
//! `leave_plain` keeps one place out of it, for this pass: Back to the start is drawn as the app comes.
//!
//! The control under the pointer gets its glow and its shade here too (pointed.rs).

use egui::epaint::{Mesh, RectShape, TextShape, Vertex, WHITE_UV};
use egui::{Color32, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};

use super::line_look::{LineLook, Pattern};
use super::pointed::{self, Pointed, Pose};
use super::ready::ReadyMade;
use super::text_look::TextLook;
use super::Theme;

/// The widest stroke that is a line round something. Wider ones are pictures.
const WIDEST: f32 = 3.0;

/// One context's looks, already in points and colours.
#[derive(Clone, PartialEq)]
struct Drawn {
    text: TextLook,
    lines: LineLook,
    /// The colours of the lines round boxes and between things.
    lines_in: Vec<Color32>,
    /// The colours of the edges a person finds a control by: at rest, pointed at, chosen, and one that says
    /// something is wrong. Never thinner than the code draws them, so a thickness of 0 hides no button.
    controls_in: Vec<Color32>,
}

#[derive(Default)]
struct Dresser {
    drawn: Option<Drawn>,
    pointed: Option<Pointed>,
    /// The samples drawn as pointed at or pressed, asked for again every pass.
    posed: Vec<(Rect, Pose)>,
    /// The places left as they were drawn, asked for again every pass.
    plain: Vec<Rect>,
}

/// Draw `ctx`'s words and lines by `theme` from now on; the plain look draws them as they are.
pub fn set(ctx: &egui::Context, theme: &Theme) {
    let (text, lines) = (theme.text.sane(), theme.lines.sane());
    let drawn = (text.has_border() || text.has_shadow() || !lines.is_plain()).then(|| {
        let separator = ctx.global_style().visuals.widgets.noninteractive.bg_stroke.color;
        Drawn {
            text,
            lines,
            lines_in: vec![theme.border(), separator],
            controls_in: vec![
                theme.border_focus(),
                theme.accent(),
                theme.accent_hover(),
                theme.text_muted(),
                theme.hover_stroke().color,
                theme.danger(),
                theme.warning(),
                theme.success(),
                theme.info(),
            ],
        }
    });
    let pointed = Pointed::of(theme);
    let kept = ctx.with_plugin(|d: &mut Dresser| {
        d.drawn.clone_from(&drawn);
        d.pointed = pointed;
    });
    if kept.is_none() && (drawn.is_some() || pointed.is_some()) {
        ctx.add_plugin(Dresser { drawn, pointed, ..Default::default() });
    }
}

/// Draw the control in `rect` as pointed at or pressed in this pass, for a sample of it.
pub fn pose(ctx: &egui::Context, rect: Rect, pose: Pose) {
    ctx.with_plugin(|d: &mut Dresser| d.posed.push((rect, pose)));
}

/// Leave what is drawn inside `rect` in this pass as it is.
pub fn leave_plain(ctx: &egui::Context, rect: Rect) {
    ctx.with_plugin(|d: &mut Dresser| d.plain.push(rect));
}

impl egui::Plugin for Dresser {
    fn debug_name(&self) -> &'static str {
        "hos_theme_drawing"
    }

    fn output_hook(&mut self, ctx: &egui::Context, output: &mut egui::FullOutput) {
        let (plain, posed) = (std::mem::take(&mut self.plain), std::mem::take(&mut self.posed));
        if let Some(pointed) = &self.pointed {
            let under = pointed::control(ctx).filter(|c| !plain.contains(&c.rect));
            let under = under.map(|c| (c.rect, if c.pressed { Pose::Pressed } else { Pose::Pointed }));
            for (rect, pose) in posed.into_iter().chain(under) {
                pointed.draw(&mut output.shapes, rect, pose == Pose::Pressed);
            }
        }
        let Some(drawn) = &self.drawn else { return };
        let work = Work::new(drawn, 1.0 / output.pixels_per_point.max(0.1), plain);
        for clipped in &mut output.shapes {
            if work.dress(&mut clipped.shape) && drawn.lines.has_glow() {
                // A box that fills its page's width has no room of its own for the glow beside it.
                clipped.clip_rect = clipped.clip_rect.expand2(Vec2::new(drawn.lines.glow, 0.0));
            }
        }
    }
}

/// One frame's work: the copies' places are the same for every word.
struct Work<'a> {
    drawn: &'a Drawn,
    /// One pixel, in points.
    px: f32,
    plain: Vec<Rect>,
    border: Vec<Vec2>,
    /// Where each copy lies, and its colour.
    shadow: Vec<(Vec2, Color32)>,
}

impl<'a> Work<'a> {
    fn new(drawn: &'a Drawn, px: f32, plain: Vec<Rect>) -> Self {
        let text = &drawn.text;
        let border = if text.has_border() { disk(text.border / px) } else { Vec::new() };
        let soft = if text.has_shadow() { blur(text.shadow_blur / px) } else { Vec::new() };
        let away = Vec2::new(text.shadow_x, text.shadow_y);
        Work {
            drawn,
            px,
            plain,
            border: border.into_iter().map(|at| at * px).collect(),
            shadow: soft.into_iter().map(|(at, share)| (away + at * px, opaque(&text.shadow_color).gamma_multiply(share * text.shadow_color.3))).collect(),
        }
    }

    /// Dress `shape` and whatever is in it. True when a line was drawn again.
    fn dress(&self, shape: &mut Shape) -> bool {
        let new = match shape {
            Shape::Vec(inner) => return inner.iter_mut().fold(false, |any, s| self.dress(s) | any),
            Shape::Text(text) if !(self.border.is_empty() && self.shadow.is_empty()) => {
                let mut under = self.under(text);
                if under.is_empty() {
                    return false;
                }
                under.push(Shape::Text(text.clone()));
                *shape = Shape::Vec(under);
                return false;
            }
            Shape::Rect(rect) => self.edge(rect),
            Shape::LineSegment { points, stroke } => self.between(*points, *stroke),
            _ => None,
        };
        match new {
            Some(new) => {
                *shape = new;
                true
            }
            None => false,
        }
    }

    fn left_plain(&self, at: Rect) -> bool {
        self.plain.iter().any(|r| r.expand(1.0).contains_rect(at))
    }

    /// The copies that lie under `text`: the shadow's, then the border's.
    fn under(&self, text: &TextShape) -> Vec<Shape> {
        if text.galley.is_empty() || self.left_plain(text.visual_bounding_rect()) {
            return Vec::new();
        }
        // As faint as the words are: a button that is off, a page that fades in, words not shown at all.
        let inks: Vec<Color32> = match text.override_text_color {
            Some(c) => vec![c],
            None => text.galley.job.sections.iter().map(|s| if s.format.color == Color32::PLACEHOLDER { text.fallback_color } else { s.format.color }).collect(),
        };
        let solid = inks.iter().map(|c| c.a()).max().unwrap_or(0);
        if solid == 0 {
            return Vec::new();
        }
        let faint = f32::from(solid) / 255.0;
        let galley = letters_alone(&text.galley);
        let copy = |at: &Vec2, color: Color32| {
            Shape::Text(TextShape { pos: text.pos + *at, galley: galley.clone(), underline: Stroke::NONE, override_text_color: Some(color.gamma_multiply(faint)), ..text.clone() })
        };
        let border = opaque(&self.drawn.text.border_color).gamma_multiply(self.drawn.text.border_color.3);
        // A border of the words' own colour only smears them: black ones on an orange button, in a black border.
        let bordered = inks.iter().any(|c| apart(*c, border) >= TextLook::BORDER_APART);
        let round = if bordered { self.border.as_slice() } else { &[] };
        self.shadow.iter().map(|(at, color)| copy(at, *color)).chain(round.iter().map(|at| copy(at, border))).collect()
    }

    /// `rect` with its line drawn by the look, when it has one.
    fn edge(&self, rect: &RectShape) -> Option<Shape> {
        let stroke = rect.stroke;
        let lines = &self.drawn.lines;
        if lines.is_plain() || rect.angle != 0.0 || !rect.rect.is_finite() {
            return None;
        }
        let width = if is_line(stroke, &self.drawn.lines_in) {
            stroke.width * lines.width
        } else if is_line(stroke, &self.drawn.controls_in) {
            stroke.width.max(lines.width)
        } else {
            return None;
        };
        if self.left_plain(rect.visual_bounding_rect()) {
            return None;
        }
        let out = match rect.stroke_kind {
            StrokeKind::Inside => 0.0,
            StrokeKind::Middle => width / 2.0,
            StrokeKind::Outside => width,
        };
        let filled = Shape::Rect(RectShape { stroke: Stroke::NONE, ..rect.clone() });
        let snap = |v: f32| (v / self.px).round() * self.px;
        let r = Rect::from_min_max(Pos2::new(snap(rect.rect.left() - out), snap(rect.rect.top() - out)), Pos2::new(snap(rect.rect.right() + out), snap(rect.rect.bottom() + out)));
        let most = r.width().min(r.height()) / 2.0;
        let ring = Ring::out(r, rect.corner_radius, out);
        let mut mesh = Mesh::default();
        let glow = self.glow(0.0, stroke.color);
        if !glow.is_empty() {
            ring.band(&mut mesh, &ring.path(), &glow);
        }
        let width = width.min(most);
        if width > 0.0 {
            match lines.pattern {
                Pattern::Solid => ring.band(&mut mesh, &ring.path(), &self.line(width, stroke.color)),
                pattern => {
                    for piece in pieces(&ring.path(), |at| ring.at(at, width / 2.0), pattern, width) {
                        ring.band(&mut mesh, &piece, &self.line(width, stroke.color));
                    }
                }
            }
        }
        Some(Shape::Vec(vec![filled, Shape::mesh(mesh)]))
    }

    /// A line between two things (a separator), drawn by the look: its fade runs to both sides.
    fn between(&self, points: [Pos2; 2], stroke: Stroke) -> Option<Shape> {
        let lines = &self.drawn.lines;
        let straight = points[0].x == points[1].x || points[0].y == points[1].y;
        if lines.is_plain() || !straight || !is_line(stroke, &self.drawn.lines_in) || self.left_plain(Rect::from_two_pos(points[0], points[1])) {
            return None;
        }
        let width = stroke.width * lines.width;
        let across = (points[1] - points[0]).normalized().rot90();
        // Its side on a whole pixel, so a line of one pixel is one pixel and not two at half strength.
        let side = points[0].to_vec2().dot(across) - width / 2.0;
        let start = ((side / self.px).round() * self.px - points[0].to_vec2().dot(across)) * across;
        let at = |along: f32, inset: f32| points[0] + (points[1] - points[0]) * along + start + across * inset;
        let mut mesh = Mesh::default();
        for (from, sign) in [(0.0, 1.0), (width, -1.0)] {
            let glow: Vec<Stop> = self.glow(0.0, stroke.color).into_iter().map(|s| Stop { inset: from + sign * s.inset, ..s }).collect();
            strip(&mut mesh, &[0.0, 1.0], |along, inset| at(*along, inset), &glow);
        }
        if width > 0.0 {
            let half = width / 2.0;
            let stops: Vec<Stop> = if lines.fade > 0.0 {
                // Solid in the middle, and the fade from there to either side.
                let one = &self.line(half, stroke.color)[1..];
                let side = |sign: f32| one.iter().map(move |s| Stop { inset: half + sign * s.inset, ..*s });
                side(-1.0).rev().chain(side(1.0)).collect()
            } else {
                self.line(width, stroke.color)
            };
            let long = points[0].distance(points[1]).max(self.px);
            for (a, b) in dashes(long, lines.pattern, width) {
                strip(&mut mesh, &[a / long, b / long], |along, inset| at(*along, inset), &stops);
            }
        }
        Some(Shape::mesh(mesh))
    }

    /// The line itself across its width, from the outer edge inward: as solid as its colour, then its fade.
    fn line(&self, width: f32, color: Color32) -> Vec<Stop> {
        let half = self.px / 2.0;
        let fade = self.drawn.lines.fade * width;
        let stop = |inset: f32, share: f32| Stop { inset, color: color.gamma_multiply(share) };
        let mut stops = vec![stop(-half, 0.0), stop(half.min(width / 2.0), 1.0)];
        if fade > self.px {
            stops.push(stop((width - fade).max(half), 1.0));
            stops.push(stop(width, 0.0));
        } else {
            stops.push(stop((width - half).max(width / 2.0), 1.0));
            stops.push(stop(width + half, 0.0));
        }
        stops
    }

    /// The glow outside the edge at `edge`, falling off as light does; none when the look has none.
    fn glow(&self, edge: f32, line: Color32) -> Vec<Stop> {
        let lines = &self.drawn.lines;
        if !lines.has_glow() {
            return Vec::new();
        }
        let color = opaque(&lines.glow_color).gamma_multiply(lines.glow_color.3 * f32::from(line.a()) / 255.0);
        falloff(lines.glow, color).into_iter().map(|s| Stop { inset: edge + s.inset, ..s }).collect()
    }
}

/// A glow `wide` points outside an edge, falling off as light does.
pub(super) fn falloff(wide: f32, color: Color32) -> Vec<Stop> {
    [1.0_f32, 0.75, 0.5, 0.25, 0.0].iter().map(|t| Stop { inset: -t * wide, color: color.gamma_multiply((1.0 - t).powi(2)) }).collect()
}

/// A place across a band, and the colour there.
#[derive(Clone, Copy)]
pub(super) struct Stop {
    inset: f32,
    color: Color32,
}

/// `color`'s red, green and blue, solid.
fn opaque(color: &super::C) -> Color32 {
    Theme::c32(&(color.0, color.1, color.2, 1.0))
}

/// Is `stroke` a line round or between things: as thin as one, in one of `colors`, whatever its strength
/// (a page that fades in, a control that is off)?
fn is_line(stroke: Stroke, colors: &[Color32]) -> bool {
    let near = |a: u8, b: u8| a.abs_diff(b) <= 2;
    stroke.width > 0.0
        && stroke.width <= WIDEST
        && stroke.color.a() > 0
        && colors.iter().any(|c| {
            let as_faint = if c.a() == 0 { *c } else { c.gamma_multiply((f32::from(stroke.color.a()) / f32::from(c.a())).min(1.0)) };
            let (a, b) = (as_faint.to_array(), stroke.color.to_array());
            a.iter().zip(b).all(|(a, b)| near(*a, b))
        })
}

/// Every whole pixel within `radius` pixels: the letters laid at each make them that much wider all round.
/// Past two pixels the middle is left out, since a letter's own lines are over a pixel wide.
fn disk(radius: f32) -> Vec<Vec2> {
    let radius = radius.max(0.75);
    let far = radius.ceil() as i32;
    let mut at = Vec::new();
    for y in -far..=far {
        for x in -far..=far {
            let d = ((x * x + y * y) as f32).sqrt();
            if (x, y) != (0, 0) && d <= radius + 0.35 && (radius <= 2.0 || d > radius - 1.0 || (d - radius / 2.0).abs() < 0.5) {
                at.push(Vec2::new(x as f32, y as f32));
            }
        }
    }
    at
}

/// How far apart two colours are: their red, green and blue next to each other, 0 to 3.
fn apart(a: Color32, b: Color32) -> f32 {
    let (a, b) = (a.to_srgba_unmultiplied(), b.to_srgba_unmultiplied());
    (0..3).map(|i| (f32::from(a[i]) - f32::from(b[i])).abs() / 255.0).sum()
}

/// The copies of a shadow `radius` pixels soft: where each lies, and its share of the shadow's strength. The
/// shares are a bell curve's and make one whole, as in a web browser (CSS Text Decoration 3: a deviation of
/// half the radius), so the softer a shadow is the fainter it is, and never a slab behind the words.
fn blur(radius: f32) -> Vec<(Vec2, f32)> {
    let mut at = vec![(Vec2::ZERO, 1.0)];
    if radius >= 0.5 {
        // Three rings, each standing for the band around it.
        at[0].1 = 0.175_f32.powi(2);
        for (ring, inner, outer, count) in [(0.35_f32, 0.175_f32, 0.525_f32, 6), (0.7, 0.525, 0.85, 10), (1.0, 0.85, 1.15, 12)] {
            let share = (outer.powi(2) - inner.powi(2)) * (-2.0 * ring * ring).exp() / count as f32;
            for i in 0..count {
                let to = (Vec2::angled(std::f32::consts::TAU * (i as f32 + ring) / count as f32) * radius * ring).round();
                match at.iter_mut().find(|(p, _)| *p == to) {
                    Some((_, s)) => *s += share,
                    None => at.push((to, share)),
                }
            }
        }
        let whole: f32 = at.iter().map(|(_, s)| s).sum();
        at.iter_mut().for_each(|(_, s)| *s /= whole);
    }
    at
}

/// The text without what is behind and under its letters (a selection, a link's line), which are not to be
/// drawn again.
fn letters_alone(galley: &std::sync::Arc<egui::Galley>) -> std::sync::Arc<egui::Galley> {
    let whole = |v: &egui::epaint::text::RowVisuals| v.glyph_vertex_range == (0..v.mesh.vertices.len());
    if galley.rows.iter().all(|r| whole(&r.visuals)) {
        return galley.clone();
    }
    let mut alone = (**galley).clone();
    for row in &mut alone.rows {
        if !whole(&row.visuals) {
            let row = std::sync::Arc::make_mut(&mut row.row);
            let letters = row.visuals.glyph_vertex_range.clone();
            for (at, v) in row.visuals.mesh.vertices.iter_mut().enumerate() {
                if !letters.contains(&at) {
                    v.color = Color32::TRANSPARENT;
                }
            }
        }
    }
    std::sync::Arc::new(alone)
}

/// Where a line `long` is drawn, from and to, for a dashed or dotted one: a whole number of them, spread
/// evenly, as a web browser does.
fn dashes(long: f32, pattern: Pattern, width: f32) -> Vec<(f32, f32)> {
    let (on, off) = match pattern {
        Pattern::Solid => return vec![(0.0, long)],
        Pattern::Dashed => (width * 3.0, width * 2.0),
        Pattern::Dotted => (width, width),
    };
    let count = (long / (on + off)).round().max(1.0);
    let step = long / count;
    let on = (on / (on + off)) * step;
    (0..count as usize).map(|i| (i as f32 * step, i as f32 * step + on)).collect()
}

/// The closed `path` cut into the pieces a dashed or dotted line draws; `at` says where a place of it is.
fn pieces(path: &[Along], at: impl Fn(&Along) -> Pos2, pattern: Pattern, width: f32) -> Vec<Vec<Along>> {
    let mut reach = vec![0.0_f32];
    for two in path.windows(2) {
        reach.push(reach[reach.len() - 1] + at(&two[0]).distance(at(&two[1])));
    }
    let long = reach[reach.len() - 1];
    let place = |along: f32| -> Along {
        let i = reach.partition_point(|r| *r <= along).clamp(1, path.len() - 1);
        let piece = reach[i] - reach[i - 1];
        path[i - 1].toward(&path[i], if piece > 0.0 { ((along - reach[i - 1]) / piece).clamp(0.0, 1.0) } else { 0.0 })
    };
    dashes(long, pattern, width)
        .into_iter()
        .map(|(a, b)| {
            let mut piece = vec![place(a)];
            piece.extend(path.iter().zip(&reach).filter(|(_, r)| **r > a && **r < b).map(|(p, _)| p.clone()));
            piece.push(place(b));
            piece
        })
        .collect()
}

/// A box's edge: its corners, each as round as it is.
pub(super) struct Ring {
    rect: Rect,
    /// Top left, top right, bottom right, bottom left.
    radius: [f32; 4],
}

/// A place along a [`Ring`]: on one corner's arc, or part of the way from one to the next.
#[derive(Clone)]
pub(super) struct Along {
    from: (usize, Vec2),
    to: (usize, Vec2),
    share: f32,
}

impl Along {
    fn on(corner: usize, facing: Vec2) -> Self {
        Along { from: (corner, facing), to: (corner, facing), share: 0.0 }
    }

    /// `share` of the way to `next`, both being places on a corner.
    fn toward(&self, next: &Along, share: f32) -> Along {
        Along { from: self.from, to: next.from, share }
    }
}

impl Ring {
    pub(super) fn new(rect: Rect, corners: egui::CornerRadius) -> Self {
        Self::out(rect, corners, 0.0)
    }

    /// `rect`'s edge, its round corners `out` points rounder.
    fn out(rect: Rect, c: egui::CornerRadius, out: f32) -> Self {
        let most = rect.width().min(rect.height()) / 2.0;
        Ring { rect, radius: [c.nw, c.ne, c.se, c.sw].map(|r| if r == 0 { 0.0 } else { (f32::from(r) + out).min(most) }) }
    }

    /// Once round from the top left corner, ending where it began.
    pub(super) fn path(&self) -> Vec<Along> {
        let mut path = Vec::new();
        for corner in 0..4 {
            // About a pixel off the true arc at most, for a radius of any size the app has.
            let steps = if self.radius[corner] == 0.0 { 2 } else { (self.radius[corner].sqrt() * 2.0).ceil().clamp(3.0, 16.0) as usize };
            let first = std::f32::consts::PI + corner as f32 * std::f32::consts::FRAC_PI_2;
            for step in 0..=steps {
                path.push(Along::on(corner, Vec2::angled(first + std::f32::consts::FRAC_PI_2 * step as f32 / steps as f32)));
            }
        }
        path.push(path[0].clone());
        path
    }

    /// The place `inset` points inside the edge (outside, when less than 0) at `along`. Inside a corner's
    /// radius the corner is square, so a thick line never folds over itself.
    fn at(&self, along: &Along, inset: f32) -> Pos2 {
        let one = |(corner, facing): (usize, Vec2)| {
            let (r, radius) = (self.rect, self.radius[corner]);
            let (at, inward) = match corner {
                0 => (r.left_top(), Vec2::new(1.0, 1.0)),
                1 => (r.right_top(), Vec2::new(-1.0, 1.0)),
                2 => (r.right_bottom(), Vec2::new(-1.0, -1.0)),
                _ => (r.left_bottom(), Vec2::new(1.0, -1.0)),
            };
            at + inward * radius.max(inset) + facing * (radius - inset).max(0.0)
        };
        one(along.from).lerp(one(along.to), along.share)
    }

    pub(super) fn band(&self, mesh: &mut Mesh, path: &[Along], stops: &[Stop]) {
        strip(mesh, path, |along, inset| self.at(along, inset), stops);
    }
}

/// A band along `path`, its colour changing across it from stop to stop.
fn strip<P>(mesh: &mut Mesh, path: &[P], at: impl Fn(&P, f32) -> Pos2, stops: &[Stop]) {
    let first = mesh.vertices.len() as u32;
    let across = stops.len() as u32;
    if across < 2 {
        return;
    }
    for along in path {
        mesh.vertices.extend(stops.iter().map(|s| Vertex { pos: at(along, s.inset), uv: WHITE_UV, color: s.color }));
    }
    for i in 1..path.len() as u32 {
        for j in 1..across {
            let (a, b) = (first + (i - 1) * across + j - 1, first + i * across + j - 1);
            mesh.add_triangle(a, a + 1, b);
            mesh.add_triangle(b, b + 1, a + 1);
        }
    }
}

#[cfg(test)]
#[path = "drawing_tests.rs"]
mod tests;

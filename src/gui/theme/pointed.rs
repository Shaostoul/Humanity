//! What a control of the app does under the pointer beyond its own shade and outline (docs/design/theme-page.md,
//! step 5): a glow round it (`hover_glow`, `hover_glow_color`), and a shade over it while it is held down
//! (`pressed_fill`).
//!
//! drawing.rs calls this with what a frame drew, before it draws the lines again. The control is the one egui
//! says a press would land on, and its box is the last one drawn in its place, so no page and no widget knows
//! about it. A link, a slider or a text field has no such box, or is dragged: nothing is added to those.

use egui::epaint::{ClippedShape, Mesh, RectShape};
use egui::{Color32, CornerRadius, LayerId, Rect, Shape, Vec2};

use super::drawing::{falloff, Ring, Stop};
use super::Theme;

/// The largest part of the window a control may cover. Past that it is a map or a page that takes a click.
const LARGEST: f32 = 1.0 / 8.0;
/// How far a control's box may lie from the room it takes, in points (egui grows some under the pointer).
const NEAR: f32 = 3.0;

/// The control under the pointer.
pub struct Control {
    pub rect: Rect,
    pub layer: LayerId,
    pub pressed: bool,
}

/// The control the pointer is on, when there is one and it is on.
pub fn control(ctx: &egui::Context) -> Option<Control> {
    let (widget, window) = ctx.viewport(|v| (v.hits.click, v.input.viewport_rect()));
    let widget = widget.filter(|w| w.enabled && !w.sense.senses_drag() && w.rect.area() <= window.area() * LARGEST)?;
    let response = ctx.read_response(widget.id)?;
    let pressed = response.is_pointer_button_down_on();
    (response.hovered() || pressed).then_some(Control { rect: widget.rect, layer: widget.layer_id, pressed })
}

/// A control drawn as if it were pointed at, or pressed: a sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pose {
    Pointed,
    Pressed,
}

/// One context's glow and shade, in points and colours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Pointed {
    glow: f32,
    glow_color: Color32,
    pressed: Color32,
}

impl Pointed {
    /// None: neither, so nothing is looked for.
    pub fn of(theme: &Theme) -> Option<Pointed> {
        let color = Theme::c32(&theme.hover_glow_color);
        let glow = if color.a() == 0 { 0.0 } else { theme.hover_glow.clamp(0.0, 16.0) };
        let pressed = Theme::c32(&theme.pressed_fill);
        (glow > 0.0 || pressed.a() > 0).then_some(Pointed { glow, glow_color: color, pressed })
    }

    /// Draw it for the control in `rect`.
    pub fn draw(&self, shapes: &mut Vec<ClippedShape>, rect: Rect, pressed: bool) {
        let shade = pressed && self.pressed.a() > 0;
        if !shade && self.glow <= 0.0 {
            return;
        }
        let Some((first, ground, radius)) = drawn_in(shapes, rect) else { return };
        let (clip, place) = (shapes[first].clip_rect, shapes[first].shape.visual_bounding_rect());
        // A popup that is still opening is drawn smaller, and this with it.
        let beside = |clip_rect: Rect, shape: Shape| ClippedShape { transform_after_tessellation: shapes[first].transform_after_tessellation, ..ClippedShape::new(clip_rect, shape) };
        let shaded = shade.then(|| beside(clip, Shape::Rect(RectShape::filled(rect, radius, self.pressed))));
        let glowing = (self.glow > 0.0 && place.is_positive()).then(|| {
            let ring = Ring::new(rect, radius);
            let stops: Vec<Stop> = falloff(self.glow, self.glow_color);
            let mut mesh = Mesh::default();
            ring.band(&mut mesh, &ring.path(), &stops);
            // A button at the edge of a list has no room of its own for the glow beside it.
            beside(clip.expand2(Vec2::new(self.glow, 0.0)), Shape::mesh(mesh))
        });
        if let Some(shade) = shaded {
            shapes.insert(ground, shade);
        }
        if let Some(glow) = glowing {
            shapes.insert(first, glow);
        }
    }
}

/// What was drawn for the control in `rect`, which a widget draws in one go: where it begins, where its ground
/// ends (what it is filled with, before its words), and how round it is. None when it has no box.
fn drawn_in(shapes: &[ClippedShape], rect: Rect) -> Option<(usize, usize, CornerRadius)> {
    let boxed = |s: &ClippedShape| match &s.shape {
        Shape::Rect(r) if [r.rect.min - rect.min, r.rect.max - rect.max].iter().all(|d| d.abs().max_elem() <= NEAR) => Some(r.corner_radius),
        _ => None,
    };
    let last = shapes.iter().rposition(|s| boxed(s).is_some())?;
    let inside = |s: &ClippedShape| {
        let seen = s.shape.visual_bounding_rect();
        !seen.is_positive() || rect.expand(NEAR).contains_rect(seen.intersect(s.clip_rect))
    };
    let first = shapes[..last].iter().rposition(|s| !inside(s)).map_or(0, |before| before + 1);
    // What the painter kept a place for and never filled is no part of it.
    let first = (first..=last).find(|&i| !matches!(shapes[i].shape, Shape::Noop))?;
    let ground = (first..last).find(|&i| !matches!(shapes[i].shape, Shape::Noop) && boxed(&shapes[i]).is_none()).unwrap_or(last);
    let radius = (first..=last).find_map(|i| boxed(&shapes[i])).unwrap_or_default();
    Some((first, ground.max(first), radius))
}

#[cfg(test)]
#[path = "pointed_tests.rs"]
mod tests;

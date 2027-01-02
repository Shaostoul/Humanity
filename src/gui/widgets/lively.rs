//! WHAT THE LIVELY CONTROLS SHARE (2027-01-01, docs/design/ui-system.md, "Lively controls"). The operator: "we can
//! use a larger variety of widgets that could make the pages more appealing. ... We like simple and clean but, not
//! bland." The two-picture slider, the picture cards, the slider with marks, the dial and the others move, glow
//! and catch the light, all by the few functions here, so they all follow the same three rules:
//!
//! 1. Nothing moves with Theme > Movement off or Reduce motion on ([`moves`]): a thing is then where it is going.
//! 2. Nothing moves by itself. A movement answers a person's hand and is over within half a second, so a page one
//!    reads stands still and the app stops drawing it.
//! 3. Nothing flashes: a light swells and goes, once.

use egui::{Color32, Context, CornerRadius, Id, Mesh, Painter, Pos2, Rect, Shape, TextureId, Vec2};

use crate::gui::theme::Theme;

/// Where a context keeps that Reduce motion is on.
const STILL: &str = "hos_still";

/// Say once a frame whether Reduce motion is on, before the pages are drawn.
pub fn set_still(ctx: &Context, still: bool) {
    ctx.data_mut(|d| d.insert_temp(Id::unique(STILL), still));
}

/// May a control move?
pub fn moves(ctx: &Context, theme: &Theme) -> bool {
    theme.animations_enabled && !ctx.data(|d| d.get_temp::<bool>(Id::unique(STILL))).unwrap_or(false)
}

/// The share of the way left that a movement of `seconds` covers in `dt`: quick at first, soft at its end.
fn step(dt: f32, seconds: f32) -> f32 {
    1.0 - (-dt.max(0.0) * 5.0 / seconds.max(0.001)).exp()
}

/// The value `id` shows on its way to `to`, there after about `seconds`. The first time it is asked for it is there.
pub fn toward(ctx: &Context, theme: &Theme, id: Id, to: f32, seconds: f32) -> f32 {
    let at = ctx.data(|d| d.get_temp::<f32>(id)).filter(|v| v.is_finite()).unwrap_or(to);
    let now = if moves(ctx, theme) { at + (to - at) * step(ctx.input(|i| i.stable_dt).min(0.05), seconds) } else { to };
    // Within a five-hundredth of the way a whole control goes, it is there.
    let now = if (to - now).abs() <= 0.002 * to.abs().max(1.0) { to } else { now };
    if now != to {
        ctx.request_repaint();
    }
    ctx.data_mut(|d| d.insert_temp(id, now));
    now
}

/// Put the value `id` shows at `at` without a movement: a hand holds it.
pub fn put(ctx: &Context, id: Id, at: f32) {
    ctx.data_mut(|d| d.insert_temp(id, at));
}

/// 0 to 1 and back, as `on` comes and goes.
pub fn eased(ctx: &Context, theme: &Theme, id: Id, on: bool) -> f32 {
    toward(ctx, theme, id, if on { 1.0 } else { 0.0 }, 0.22)
}

/// A soft light round `rect`, `wide` points deep, as strong as `how` (0 to 1).
pub fn glow(painter: &Painter, rect: Rect, round: CornerRadius, color: Color32, wide: f32, how: f32) {
    if how > 0.01 && wide > 0.0 {
        painter.add(egui::epaint::RectShape::filled(rect.expand(wide * 0.3), round, color.gamma_multiply(how.min(1.0))).with_blur_width(wide));
    }
}

/// A round light on a surface, `radius` wide, brightest at `at`, kept inside `rect`. None where nothing of it shows.
pub fn light_shape(rect: Rect, at: Pos2, radius: f32, color: Color32, how: f32) -> Option<Shape> {
    let part = rect.intersect(Rect::from_center_size(at, Vec2::splat(2.0 * radius)));
    if how <= 0.01 || radius <= 0.0 || !part.is_positive() {
        return None;
    }
    // A net of points over the part it reaches, each as bright as its distance from the middle says.
    const ACROSS: u32 = 20;
    let mut mesh = Mesh::default();
    for j in 0..=ACROSS {
        for i in 0..=ACROSS {
            let p = part.lerp_inside(Vec2::new(i as f32, j as f32) / ACROSS as f32);
            let near = (1.0 - (p - at).length() / radius).max(0.0);
            mesh.colored_vertex(p, color.gamma_multiply(how * near * near));
        }
    }
    for j in 0..ACROSS {
        for i in 0..ACROSS {
            let k = j * (ACROSS + 1) + i;
            mesh.add_triangle(k, k + 1, k + ACROSS + 1);
            mesh.add_triangle(k + 1, k + ACROSS + 2, k + ACROSS + 1);
        }
    }
    Some(Shape::mesh(mesh))
}

/// [`light_shape`], painted.
pub fn light(painter: &Painter, rect: Rect, at: Pos2, radius: f32, color: Color32, how: f32) {
    if let Some(shape) = light_shape(rect, at, radius, color, how) {
        painter.add(shape);
    }
}

/// A box shaded from one colour at its left to another at its right.
pub fn shaded(painter: &Painter, rect: Rect, left: Color32, right: Color32) {
    let mut mesh = Mesh::default();
    for (p, c) in [(rect.left_top(), left), (rect.right_top(), right), (rect.right_bottom(), right), (rect.left_bottom(), left)] {
        mesh.colored_vertex(p, c);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}

/// What a control shows as its picture.
#[derive(Clone, Copy)]
pub enum Picture<'a> {
    /// A picture of `size` pixels. It fills its room, cut at the sides or at the top and bottom alike.
    Texture(TextureId, Vec2),
    /// Drawn by the page, in the box it is given.
    Painted(&'a dyn Fn(&Painter, Rect)),
    /// Not read yet.
    Waiting,
}

/// The part of a picture of `size` that fills a box of `room`, `zoom` times as near (1: all that fits).
fn part_shown(size: Vec2, room: Vec2, zoom: f32) -> Rect {
    let (wide, tall) = (size.x.max(1.0) / size.y.max(1.0), room.x.max(1.0) / room.y.max(1.0));
    let part = if wide > tall { Vec2::new(tall / wide, 1.0) } else { Vec2::new(1.0, wide / tall) };
    Rect::from_center_size(Pos2::new(0.5, 0.5), part / zoom.max(1.0))
}

impl Picture<'_> {
    /// Paint it over the whole of `rect`, `zoom` times as near.
    pub fn paint(&self, painter: &Painter, theme: &Theme, rect: Rect, round: CornerRadius, zoom: f32) {
        match self {
            Picture::Texture(id, size) => {
                let uv = part_shown(*size, rect.size(), zoom);
                painter.add(egui::epaint::RectShape::filled(rect, round, Color32::WHITE).with_texture(*id, uv));
            }
            Picture::Painted(draw) => {
                painter.rect_filled(rect, round, theme.bg_tertiary());
                draw(&painter.with_clip_rect(rect.intersect(painter.clip_rect())), rect);
            }
            Picture::Waiting => {
                painter.rect_filled(rect, round, theme.bg_tertiary());
            }
        }
    }
}

/// A picture that ships in data/, by its path there ("gui/setting_pictures/leaf_light/full.webp"): read on a thread
/// of its own the first time it is asked for, [`Picture::Waiting`] until then. reuse: the image cache's own.
pub fn shipped(cache: &mut super::image_cache::ImageCache, path: &str) -> Picture<'static> {
    let key = format!("data:{path}");
    let file = humanity_core::storage::data_dir().join(path);
    cache.request_bytes(&key, move || std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display())));
    cache.get_texture(&key).map_or(Picture::Waiting, |t| Picture::Texture(t.id(), t.resolution_vec2()))
}

/// A drawing that ships in data/gui/pictures/, by its name there without the ".svg": drawn once, at twice a card's size.
pub fn drawing(ctx: &Context, name: &str) -> Picture<'static> {
    super::drawing::drawn(ctx, name, Vec2::new(640.0, 360.0)).map_or(Picture::Waiting, |t| Picture::Texture(t.id(), t.resolution_vec2()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frames(still: bool, movement: bool, n: usize) -> Vec<f32> {
        let ctx = Context::default();
        let theme = Theme { animations_enabled: movement, ..Theme::as_shipped().clone() };
        let id = Id::unique("moving");
        set_still(&ctx, still);
        put(&ctx, id, 0.0);
        (0..n).map(|_| toward(&ctx, &theme, id, 1.0, 0.2)).collect()
    }

    /// A movement gets nearer with every frame and ends; with Reduce motion on, or Movement off, there is none.
    #[test]
    fn a_control_moves_there_or_is_there_at_once() {
        let moving = frames(false, true, 60);
        assert!(moving[0] > 0.0 && moving[0] < 0.9, "{}", moving[0]);
        assert!(moving.windows(2).all(|w| w[1] >= w[0]));
        assert_eq!(*moving.last().unwrap(), 1.0);
        assert_eq!(frames(true, true, 1), vec![1.0], "Reduce motion");
        assert_eq!(frames(false, false, 1), vec![1.0], "Movement off");
    }

    /// What is asked for the first time does not come sliding in.
    #[test]
    fn nothing_moves_when_a_page_opens() {
        let ctx = Context::default();
        assert_eq!(toward(&ctx, Theme::as_shipped(), Id::unique("new"), 0.7, 0.2), 0.7);
    }

    /// A picture fills its box without being stretched, and the same of it is cut on both sides.
    #[test]
    fn a_picture_fills_its_box_and_is_not_stretched() {
        for (size, room) in [((1600.0, 900.0), (200.0, 200.0)), ((300.0, 900.0), (320.0, 180.0)), ((64.0, 36.0), (480.0, 270.0))] {
            let (size, room) = (Vec2::from(size), Vec2::from(room));
            let uv = part_shown(size, room, 1.0);
            let shown = uv.size() * size;
            assert!((shown.x / shown.y - room.x / room.y).abs() < 0.001, "{size:?} in {room:?}");
            assert!(uv.width().max(uv.height()) > 0.999 && uv.min.x >= -0.001 && uv.min.y >= -0.001);
            assert!((uv.center() - Pos2::new(0.5, 0.5)).length() < 0.001);
        }
    }
}

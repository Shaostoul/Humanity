//! A FIELD TO TRY THE MOUSE SPEED IN (2027-01-01, docs/design/ui-system.md, "Lively controls"): a little of the world
//! that turns under the mouse exactly as the game does, with a ring to bring to the cross. Press in it and hold: the
//! pointer is gone and the mouse looks round, by the speed chosen now, until it is let go.
//!
//! It turns by the same rule as the game's own eyes (`CameraController::update_first_person`) from the same counts of
//! the mouse ([`moved`], called with what the window is told), so what feels right here feels right there. It shows
//! the same width of view as the game: a ring at the edge is as many turns of the hand away here as there.

use egui::{Align2, Color32, CornerRadius, FontId, Id, Mesh, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2};

use super::{lively, touches};
use crate::gui::theme::Theme;

/// What the game would turn by.
pub struct Look<'a> {
    /// Settings > Controls' mouse speed, and whether up and down are changed over.
    pub speed: f32,
    pub invert_y: bool,
    /// How high the view is, in degrees, as in the game.
    pub fov: f32,
    /// What to do, written in the field until it is pressed.
    pub how: &'a str,
}

/// Where the eyes look, in radians, which ring comes next, and how many were reached.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Eyes {
    yaw: f32,
    pitch: f32,
    ring: usize,
}

/// The rings, in degrees to the right and up, one after the other: near and far, both ways.
const RINGS: [[f32; 2]; 6] = [[22.0, 3.0], [-35.0, 9.0], [55.0, -6.0], [-12.0, 14.0], [-78.0, 0.0], [30.0, -11.0]];
/// How near the cross has to come to a ring's middle, in degrees.
const NEAR: f32 = 2.0;
/// How far up and down one looks in the field, in degrees.
const MOST_PITCH: f32 = 30.0;

/// Radians for one count of the mouse at speed 1, as `CameraController` has it.
const TURN: f32 = 0.01;

fn held_id() -> Id {
    Id::unique("hos_look_field_held")
}

/// The mouse moved by so many counts: kept while a field is held, for it to turn by. The engine calls it while a page
/// is open.
pub fn moved(ctx: &egui::Context, counts: (f64, f64)) {
    ctx.data_mut(|d| {
        if let Some(sum) = d.get_temp_mut_or_default::<Option<Vec2>>(held_id()) {
            *sum += Vec2::new(counts.0 as f32, counts.1 as f32);
        }
    });
}

/// The eyes after the mouse moved by `counts`.
fn turned(eyes: Eyes, counts: Vec2, look: &Look) -> Eyes {
    let up = if look.invert_y { 1.0 } else { -1.0 };
    let most = MOST_PITCH.to_radians();
    Eyes { yaw: eyes.yaw + counts.x * look.speed * TURN, pitch: (eyes.pitch + up * counts.y * look.speed * TURN).clamp(-most, most), ..eyes }
}

/// Where ring `n` is from the cross, in radians to the right and up.
fn ring_from(eyes: Eyes) -> Vec2 {
    let [x, y] = RINGS[eyes.ring % RINGS.len()];
    Vec2::new(x.to_radians() - eyes.yaw, y.to_radians() - eyes.pitch)
}

/// How high a line of hills stands at `yaw`, in radians: whole waves round the circle, so it closes.
fn hill(yaw: f32, near: bool) -> f32 {
    let waves: [(f32, f32, f32); 3] = if near { [(5.0, 0.030, 0.4), (11.0, 0.016, 2.1), (23.0, 0.006, 4.0)] } else { [(3.0, 0.045, 1.3), (8.0, 0.030, 0.2), (19.0, 0.012, 5.1)] };
    let middle = if near { 0.030 } else { 0.115 };
    waves.iter().fold(middle, |h, (times, high, from)| h + high * (times * yaw + from).sin())
}

/// A band across `rect` from the line `top` (the points' heights, by how far across) to `down`, shaded from one color to another.
fn band(painter: &Painter, rect: Rect, top: impl Fn(f32) -> f32, down: f32, colors: [Color32; 2]) {
    const ACROSS: u32 = 96;
    let mut mesh = Mesh::default();
    for i in 0..=ACROSS {
        let x = egui::lerp(rect.left()..=rect.right(), i as f32 / ACROSS as f32);
        mesh.colored_vertex(Pos2::new(x, top(x).min(down)), colors[0]);
        mesh.colored_vertex(Pos2::new(x, down), colors[1]);
    }
    for i in 0..ACROSS {
        let k = 2 * i;
        mesh.add_triangle(k, k + 1, k + 2);
        mesh.add_triangle(k + 1, k + 3, k + 2);
    }
    painter.add(Shape::mesh(mesh));
}

/// The land round one: a sky, two lines of hills, a meadow and its trees, in the theme's own colors. `wide`: points a radian.
fn country(painter: &Painter, theme: &Theme, rect: Rect, eyes: Eyes, wide: f32) {
    let round = CornerRadius::same(theme.border_radius_lg as u8);
    let (ground, sky, green) = (theme.bg_card(), theme.info(), theme.success());
    let horizon = rect.center().y + eyes.pitch * wide;
    let yaw_at = |x: f32| eyes.yaw + (x - rect.center().x) / wide;
    painter.rect_filled(rect, round, ground.lerp_to_gamma(sky, 0.10));
    let inside = rect.shrink(1.0);
    band(painter, inside, |_| horizon - 0.75 * wide, horizon, [ground.lerp_to_gamma(sky, 0.10), ground.lerp_to_gamma(sky, 0.48)]);
    let far = ground.lerp_to_gamma(sky, 0.26);
    band(painter, inside, |x| horizon - hill(yaw_at(x), false) * wide, horizon, [far, ground.lerp_to_gamma(sky, 0.34)]);
    let near = ground.lerp_to_gamma(green, 0.22);
    band(painter, inside, |x| horizon - hill(yaw_at(x), true) * wide, horizon, [near, ground.lerp_to_gamma(green, 0.30)]);
    band(painter, inside, |_| horizon, inside.bottom().max(horizon), [ground.lerp_to_gamma(green, 0.36), ground.lerp_to_gamma(green, 0.12)]);
    // A tree about every eight degrees, no two beside each other alike, the larger the nearer: something to see turn.
    const TREES: i32 = 45;
    let every = std::f32::consts::TAU / TREES as f32;
    let half = rect.width() / 2.0 / wide + 0.1;
    for k in ((eyes.yaw - half) / every).floor() as i32..=((eyes.yaw + half) / every).ceil() as i32 {
        let die = |what: u32| touches::of_star(k.rem_euclid(TREES) as u32, what);
        let size = (0.035 + 0.075 * die(5) * die(5)) * wide;
        let foot = Pos2::new(rect.center().x + ((k as f32 + 0.7 * die(6)) * every - eyes.yaw) * wide, horizon + 0.55 * size);
        let crown = ground.lerp_to_gamma(green, 0.42 + 0.30 * die(7));
        painter.line_segment([foot, foot - Vec2::new(0.0, size)], Stroke::new((0.11 * size).max(1.0), ground.lerp_to_gamma(theme.accent(), 0.30)));
        for (x, y, r) in [(-0.26, 1.02, 0.36), (0.26, 1.08, 0.34), (0.0, 1.38, 0.40)] {
            painter.circle_filled(foot + Vec2::new(x, -y) * size, r * size, crown);
        }
    }
}

/// Draw it in `size`.
pub fn show(ui: &mut Ui, theme: &Theme, id_salt: impl egui::AsIdSalt, size: Vec2, look: &Look) -> Response {
    let id = Id::unique(("hos_look_field", id_salt));
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let resp = super::hint::apply_pending(ui, ui.interact(rect, id, Sense::drag()));
    let ctx = ui.ctx().clone();
    let mut eyes = ctx.data(|d| d.get_temp::<Eyes>(id)).unwrap_or_default();
    let reached = id.with("reached");
    if resp.drag_started() {
        ctx.data_mut(|d| d.insert_temp(held_id(), Some(Vec2::ZERO)));
    }
    if resp.dragged() {
        let counts = ctx.data_mut(|d| d.get_temp_mut_or_default::<Option<Vec2>>(held_id()).as_mut().map(std::mem::take)).unwrap_or(Vec2::ZERO);
        eyes = turned(eyes, counts, look);
        if ring_from(eyes).length() < NEAR.to_radians() {
            eyes.ring += 1;
            ctx.data_mut(|d| d.insert_temp(reached, eyes.ring));
        }
        ctx.set_cursor_icon(egui::CursorIcon::None);
    } else if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::Grab);
    }
    if resp.drag_stopped() {
        ctx.data_mut(|d| d.insert_temp::<Option<Vec2>>(held_id(), None));
    }
    ctx.data_mut(|d| d.insert_temp(id, eyes));
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, ui.is_enabled(), look.how));
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    let round = CornerRadius::same(theme.border_radius_lg as u8);
    // As many points a radian as the game has of its window's height.
    let wide = rect.height() / look.fov.clamp(30.0, 140.0).to_radians();
    let at = |yaw: f32, pitch: f32| rect.center() + Vec2::new(yaw - eyes.yaw, eyes.pitch - pitch) * wide;
    country(&painter, theme, rect, eyes, wide);
    // The ring, or at the edge a mark that says which way it is.
    let ring = rect.center() + ring_from(eyes) * Vec2::new(1.0, -1.0) * wide;
    let r = NEAR.to_radians() * wide;
    let seen = rect.shrink(r);
    if seen.contains(ring) {
        painter.circle_stroke(ring, r.max(5.0) * 1.6, Stroke::new(5.0_f32, theme.bg_primary().gamma_multiply(0.55)));
        painter.circle_stroke(ring, r.max(5.0) * 1.6, Stroke::new(2.5_f32, theme.accent()));
        painter.circle_filled(ring, 2.5, theme.accent());
    } else {
        let edge = Pos2::new(ring.x.clamp(rect.left() + 12.0, rect.right() - 12.0), ring.y.clamp(rect.top() + 12.0, rect.bottom() - 12.0));
        painter.circle_filled(edge, 5.0, theme.accent());
    }
    let (c, arm) = (rect.center(), 7.0);
    for to in [Vec2::X, Vec2::Y] {
        painter.line_segment([c - arm * to, c + arm * to], Stroke::new(1.5_f32, theme.text_strong()));
    }
    let count = ctx.data(|d| d.get_temp::<usize>(reached)).unwrap_or(0);
    let small = FontId::proportional(theme.font_size_small);
    if count > 0 {
        painter.text(rect.right_top() + Vec2::new(-theme.spacing_sm, theme.spacing_sm), Align2::RIGHT_TOP, count, FontId::proportional(theme.font_size_body), theme.accent());
    }
    let asks = 1.0 - lively::eased(&ctx, theme, id.with("held"), resp.dragged());
    if asks > 0.01 {
        let g = painter.layout(look.how.to_string(), small, Color32::PLACEHOLDER, rect.width() - 2.0 * theme.spacing_md);
        let room = Vec2::new(theme.spacing_sm, theme.spacing_xs);
        let words = Align2::CENTER_BOTTOM.anchor_size(rect.center_bottom() - Vec2::new(0.0, theme.spacing_sm), g.size() + 2.0 * room);
        painter.rect_filled(words, theme.border_radius, theme.bg_primary().gamma_multiply(0.75 * asks));
        painter.galley(words.min + room, g, theme.text_primary().gamma_multiply(asks));
    }
    painter.rect_stroke(rect, round, Stroke::new(1.0_f32, theme.border()), egui::StrokeKind::Inside);
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(speed: f32, invert_y: bool) -> Look<'static> {
        Look { speed, invert_y, fov: 75.0, how: "" }
    }

    /// The field turns by the game's own rule: as far, and the same way.
    #[test]
    fn it_turns_as_the_games_eyes_do() {
        for invert_y in [false, true] {
            let mut game = crate::renderer::camera::CameraController::new(3.0, 0.25);
            game.invert_y = invert_y;
            let mut camera = crate::renderer::camera::Camera::new();
            let (yaw, pitch) = (camera.yaw, camera.pitch);
            game.process_mouse_motion(30.0, 12.0);
            game.update_camera(&mut camera, 0.0);
            let here = turned(Eyes::default(), Vec2::new(30.0, 12.0), &look(0.25, invert_y));
            assert!((here.yaw - (camera.yaw - yaw)).abs() < 1e-5, "{} and {}", here.yaw, camera.yaw - yaw);
            assert!((here.pitch - (camera.pitch - pitch)).abs() < 1e-5, "{} and {}", here.pitch, camera.pitch - pitch);
        }
    }

    /// The land closes round one: no step where the circle begins again.
    #[test]
    fn the_hills_close_round_one() {
        for near in [false, true] {
            assert!((hill(0.0, near) - hill(std::f32::consts::TAU, near)).abs() < 1e-4);
            assert!((0..360).all(|d| hill((d as f32).to_radians(), near) < 0.25));
        }
    }

    /// Every ring can be reached: none is higher than one can look.
    #[test]
    fn every_ring_can_be_reached() {
        for ring in 0..RINGS.len() {
            let [x, y] = RINGS[ring].map(f32::to_radians);
            let eyes = turned(Eyes { ring, ..Default::default() }, Vec2::new(x, -y) / (0.25 * TURN), &look(0.25, false));
            assert!(ring_from(eyes).length() < NEAR.to_radians(), "{ring}: {:?}", ring_from(eyes));
        }
    }

    /// Nothing is kept of the mouse but while a field is held.
    #[test]
    fn the_mouse_is_counted_only_while_it_is_held() {
        let ctx = egui::Context::default();
        let sum = || ctx.data_mut(|d| *d.get_temp_mut_or_default::<Option<Vec2>>(held_id()));
        moved(&ctx, (3.0, 4.0));
        assert_eq!(sum(), None);
        ctx.data_mut(|d| d.insert_temp(held_id(), Some(Vec2::ZERO)));
        moved(&ctx, (3.0, 4.0));
        moved(&ctx, (1.0, -4.0));
        assert_eq!(sum(), Some(Vec2::new(4.0, 0.0)));
    }
}

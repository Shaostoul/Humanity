//! THE HUD'S MARKERS: a ring, a name and a distance on what you track (a station, a place picked on the
//! Map) and on where the game guides you ("Guide me" on the Map, a crew member's "Show me the way":
//! engine/guide.rs works out the next turn and what comes after it as you move). Moved out of hud.rs
//! whole on 2026-12-22, when the guide was looked at in the game (BUG-661).
//!
//! Placed by DIRECTION, never through the camera's depth range (BUG-148, `marker_placement`): the
//! station you track is about 36,000 km up and the far plane is the Render distance. Out of view, the
//! ring stands at the edge you should turn toward, with an arrow, and always clear of the hotbar
//! (`room`). The guide's words win over the machines' cards: `guide_rect` says where they stand, and a
//! card or a name that would touch them is left out, its dot kept.

use egui::{Align2, Color32, FontId, Pos2, Rect, Vec2};
use glam::{Mat4, Vec3};
use humanity_core::i18n::tf;

use super::text_shadowed;
use crate::gui::theme::Theme;
use crate::gui::{Guide, GuiState};

/// The ring's radius, and the size of the words beside it, points.
const RING_R: f32 = 14.0;
const WORDS: f32 = 12.0;
/// How far under a marker's name its second line stands, points.
const SECOND_LINE: Vec2 = Vec2::new(0.0, 16.0);

/// Draw every marker: a ring and a dot on the thing, its name and how far, and for the guide what comes
/// next. Brighter when you look near it.
pub(super) fn draw(painter: &egui::Painter, theme: &Theme, state: &GuiState, view_proj: Mat4, cam_pos: Vec3, screen: Rect) {
    let guide = state.world.guide.as_ref();
    let guided = guide.and_then(|g| g.mark.map(|(p, d)| (g.label.clone(), p, d)));
    let next = guide.and_then(next_words);
    let marks = state.world.target_markers.iter().map(|m| (m, None)).chain(guided.iter().map(|m| (m, next.as_deref())));
    // Focus: 1 when looking straight at it. The way you look, from the inverse view-projection, is
    // approximate but monotonic: good enough to brighten the ring as you turn to it.
    let look = (view_proj.inverse() * glam::Vec4::new(0.0, 0.0, 1.0, 0.0)).truncate().normalize_or_zero();
    let mut taken = Vec::new();
    for ((name, pos, dist_m), next) in marks {
        let Some(mark) = marker_placement(*pos, view_proj, screen) else { continue };
        let ring = mark.pos;
        let focused = (*pos - cam_pos).normalize_or_zero().dot(-look).clamp(0.0, 1.0).powi(8) > 0.5;
        let ring_col = if focused { theme.accent() } else { crate::gui::theme::translucent(Color32::WHITE, 140) };
        painter.circle_stroke(ring, RING_R, egui::Stroke::new(1.6_f32, ring_col));
        painter.circle_stroke(ring, 2.0, egui::Stroke::new(1.2_f32, ring_col));
        if let Some(dir) = mark.off_screen {
            // Out of view: a small arrow just outside the ring, pointing the way to turn (`room`
            // leaves it space).
            let side = Vec2::new(-dir.y, dir.x);
            let base = ring + dir * 17.0;
            painter.add(egui::Shape::convex_polygon(vec![ring + dir * 25.0, base + side * 6.0, base - side * 6.0], ring_col, egui::Stroke::NONE));
        }
        let (at, align) = words_at(ring, screen);
        let whole = words(name, *dist_m);
        let mut takes = text_rect(painter, at, align, &whole, WORDS);
        if next.is_some() {
            takes.max.y += SECOND_LINE.y;
        }
        let up = clear_of(&taken, takes);
        taken.push(takes.translate(up));
        let at = at + up;
        text_shadowed(painter, at, align, &whole, WORDS, if focused { theme.accent() } else { Color32::WHITE });
        if let Some(next) = next {
            text_shadowed(painter, at + SECOND_LINE, align, next, WORDS, theme.text_secondary());
        }
    }
}

/// A marker's own words: what it is and how far.
fn words(name: &str, dist_m: f64) -> String {
    format!("{name} · {}", marker_distance(dist_m))
}

/// What comes after the walk you are on, in words ("Next: Lift down to Your home pod, 18 s").
fn next_words(guide: &Guide) -> Option<String> {
    let leg = guide.way.as_ref()?.next.as_ref()?;
    Some(tf("maps.find.guide_next", &[("leg", leg)]))
}

/// Where the words of a ring go: on its side that faces the middle of the screen, so a marker at the
/// right edge keeps its words on the screen rather than running off it.
fn words_at(ring: Pos2, screen: Rect) -> (Pos2, Align2) {
    if ring.x > screen.center().x + screen.width() * 0.25 {
        (ring - Vec2::new(18.0, 0.0), Align2::RIGHT_CENTER)
    } else {
        (ring + Vec2::new(18.0, 0.0), Align2::LEFT_CENTER)
    }
}

/// How far words that take this room go up to stand on none of the words there already: two things near each other, as seen from
/// here, have their names one over the other and not one on the other.
fn clear_of(taken: &[Rect], words: Rect) -> Vec2 {
    let mut up = Vec2::ZERO;
    // Each step clears at least one of them for good.
    for _ in 0..=taken.len() {
        match taken.iter().filter(|t| t.intersects(words.translate(up))).map(|t| t.top()).reduce(f32::min) {
            Some(top) => up.y = top - 1.0 - words.bottom(),
            None => break,
        }
    }
    up
}

/// The room a line of text takes.
pub(super) fn text_rect(painter: &egui::Painter, at: Pos2, align: Align2, text: &str, size: f32) -> Rect {
    align.anchor_size(at, painter.layout_no_wrap(text.to_string(), FontId::proportional(size), Color32::WHITE).size())
}

/// Where the guide's ring and words stand, for the machines' cards and names to keep off (None while
/// nothing guides you).
pub(super) fn guide_rect(painter: &egui::Painter, state: &GuiState, view_proj: Mat4, screen: Rect) -> Option<Rect> {
    let guide = state.world.guide.as_ref()?;
    let (pos, dist_m) = guide.mark?;
    let ring = marker_placement(pos, view_proj, screen)?.pos;
    let (at, align) = words_at(ring, screen);
    let mut taken = Rect::from_center_size(ring, Vec2::splat(RING_R * 2.0)).union(text_rect(painter, at, align, &words(&guide.label, dist_m), WORDS));
    if let Some(next) = next_words(guide) {
        taken = taken.union(text_rect(painter, at + SECOND_LINE, align, &next, WORDS));
    }
    Some(taken)
}

/// How far in from the screen's edge a tracked marker that is out of view is
/// pinned, in points: room for its 14-point ring and the arrow beyond it.
pub(crate) const TARGET_MARKER_MARGIN: f32 = 48.0;

/// Where a marker's ring may stand: the margin in from the edges, and at the bottom clear of the hotbar,
/// with room between for the arrow under the ring and the second line of its words (BUG-661: a guide
/// behind you was pinned on top of the hotbar, where nothing could be read).
pub(crate) fn room(screen: Rect) -> Rect {
    let mut room = screen.shrink(TARGET_MARKER_MARGIN);
    room.max.y = super::hotbar_top(screen) - 28.0;
    room
}

/// Where a tracked marker goes on the screen (BUG-148, `marker_placement`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct MarkerPlacement {
    /// The ring's centre, in screen points.
    pub pos: Pos2,
    /// When the target is off screen or behind the camera and the ring is
    /// pinned to the edge: the way to turn, as a unit screen direction (x to
    /// the right, y down). None when the target is in view.
    pub off_screen: Option<Vec2>,
}

/// Place a tracked marker by DIRECTION, at any distance (BUG-148, 2026-10-04).
///
/// `world_to_screen` drops anything outside the camera's depth range. That
/// is right for a machine label a few metres away and wrong for a waypoint:
/// the gameplay camera's far plane is the Render distance (500 m by default,
/// 2,000 m at most) and the UHS Mothership is about 36,000 km up, so its
/// marker was dropped on every frame, from the ground and from anywhere else
/// farther than that.
///
/// A perspective projection builds clip x, y and w from the view alone;
/// only clip z involves the near and far planes. So this reads x, y and w and
/// never z. In front of the camera (w > 0) and inside the `room` markers
/// have, the marker goes where the target projects. Otherwise it is
/// pinned to that room's edge along the way to turn. Clip x and y keep their
/// signs behind the eye (it is only the divide by a negative w that mirrors
/// them), so they point toward the target whether it is off to one side or
/// behind; a target dead behind goes to the bottom edge. None only when the
/// projection is not finite.
pub(crate) fn marker_placement(world: Vec3, view_proj: Mat4, screen: Rect) -> Option<MarkerPlacement> {
    let clip = view_proj * world.extend(1.0);
    if !clip.is_finite() {
        return None;
    }
    let centre = screen.center();
    let half = screen.size() * 0.5;
    let inner = room(screen);
    if clip.w > 0.0 {
        let p = centre + Vec2::new(clip.x / clip.w * half.x, -clip.y / clip.w * half.y);
        if inner.contains(p) {
            return Some(MarkerPlacement { pos: p, off_screen: None });
        }
    }
    // Off screen or behind. The lateral part of the clip position, scaled to
    // screen points (y down), is the way to turn. Next to nothing of it, with
    // the target behind, means dead behind: point down, the usual "turn
    // around" cue.
    let lateral = Vec2::new(clip.x * half.x, -clip.y * half.y);
    let dead_behind = Vec2::new(clip.x, clip.y).length() <= 1e-5 * clip.w.abs();
    let dir = if dead_behind || lateral.length() == 0.0 { Vec2::new(0.0, 1.0) } else { lateral.normalized() };
    // Walk from the centre along `dir` to the room's edge on that side (a
    // window narrower than two margins pins it to the centre line).
    let reach = |towards: f32, low: f32, high: f32| (if towards < 0.0 { -low } else { high }).max(0.0) / towards.abs().max(1e-6);
    let t = reach(dir.x, inner.left() - centre.x, inner.right() - centre.x).min(reach(dir.y, inner.top() - centre.y, inner.bottom() - centre.y));
    Some(MarkerPlacement { pos: centre + dir * t, off_screen: Some(dir) })
}

/// The distance a tracked marker shows: metres below a kilometre, tenths of a
/// kilometre below ten, then whole kilometres in groups of three ("36,000
/// km", about how far the UHS Mothership is from the ground).
pub(crate) fn marker_distance(dist_m: f64) -> String {
    if dist_m < 1_000.0 {
        format!("{:.0} m", dist_m.max(0.0))
    } else if dist_m < 10_000.0 {
        format!("{:.1} km", dist_m / 1_000.0)
    } else {
        format!("{} km", crate::gui::pages::settings::thousands((dist_m / 1_000.0) as f32))
    }
}

/// The pure rules: where a tracked marker goes (BUG-148) and what its distance reads. The markers as
/// drawn are in hud.rs, `marker_and_mode_tests`.
#[cfg(test)]
mod tests {
    use super::{marker_distance, marker_placement, room, MarkerPlacement, TARGET_MARKER_MARGIN};
    use crate::gui::pages::hud::world_to_screen;
    use crate::renderer::camera::Camera;
    use egui::{pos2, vec2, Rect};
    use glam::Vec3;

    fn screen() -> Rect {
        Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 900.0))
    }

    /// The gameplay camera with the default Render distance (500 m) as its
    /// far plane.
    fn ground_camera() -> Camera {
        let mut cam = Camera::new();
        cam.far = 500.0;
        cam.aspect = 1280.0 / 900.0;
        cam
    }

    /// A target 36,000 km away along `dir`, placed for `cam`.
    fn place(cam: &Camera, dir: Vec3) -> MarkerPlacement {
        marker_placement(dir.normalize() * 3.6e7, cam.view_projection_matrix(), screen())
            .expect("a finite projection is always placed")
    }

    /// NO NAME ON ANOTHER: words that would stand on others go up until they stand on none, over a whole pile of them too; words with room of
    /// their own stay beside their ring. Seen in the game 2026-12-23: "The yard gun: its cabinet" and "Switches" as one line of ink.
    ///
    /// RED 2026-12-23 with each of: names stand on each other; every name goes up.
    /// Red again 2026-12-23 with only the first is cleared.
    #[test]
    fn no_name_stands_on_another() {
        let words = |x: f32, y: f32| Rect::from_min_size(pos2(x, y), vec2(150.0, 14.0));
        let mut taken: Vec<Rect> = Vec::new();
        for (x, y) in [(100.0, 500.0), (120.0, 503.0), (90.0, 495.0), (110.0, 484.0), (115.0, 512.0), (600.0, 500.0)] {
            let r = words(x, y);
            let r = r.translate(super::clear_of(&taken, r));
            assert!(!taken.iter().any(|t| t.intersects(r)), "{r:?} on one of {taken:?}");
            taken.push(r);
        }
        assert_eq!((taken[0], taken[5]), (words(100.0, 500.0), words(600.0, 500.0)));
        // The fifth stands on the first alone, and going up from there it comes to the others one by one.
        assert!(taken[..5].iter().all(|r| r.top() > 430.0), "{taken:?}");
    }

    /// Dead ahead and 72,000 times past the far plane: the middle of the
    /// screen, in view. The depth-range projection drops the same point,
    /// which is the whole of BUG-148.
    #[test]
    fn a_target_far_past_the_far_plane_projects_to_where_it_is() {
        let cam = ground_camera();
        let p = place(&cam, cam.forward());
        assert!((p.pos - screen().center()).length() < 0.5, "{p:?}");
        assert_eq!(p.off_screen, None, "in view");
        assert!(
            world_to_screen(cam.forward() * 3.6e7, cam.view_projection_matrix(), screen()).is_none(),
            "the depth-range projection drops it"
        );
        // A little up and to the right, still in view: up and to the right
        // of the middle.
        let p = place(&cam, cam.forward() + cam.right() * 0.2 + cam.up * 0.1);
        assert!(p.off_screen.is_none() && p.pos.x > 700.0 && p.pos.y < 420.0, "{p:?}");
    }

    /// Out of view, the ring is pinned TARGET_MARKER_MARGIN in from the edge
    /// on the side to turn toward, pointing that way: far right in front,
    /// behind on the right, straight overhead, and dead behind (the bottom,
    /// "turn around"), where it stands clear of the hotbar, words and arrow and all (BUG-661).
    ///
    /// Seen red 2026-12-22 with the margin all round: "the ring and its arrow stand over the
    /// hotbar: MarkerPlacement { pos: [640.0 852.0], off_screen: Some([0.0 1.0]) }".
    #[test]
    fn a_target_out_of_view_is_pinned_to_the_edge_it_is_toward() {
        let cam = ground_camera();
        let s = screen();
        let m = TARGET_MARKER_MARGIN;
        let (f, r, u) = (cam.forward(), cam.right(), cam.up);
        let near = |a: f32, b: f32| (a - b).abs() < 0.5;

        let p = place(&cam, f * 0.17 + r); // 80 degrees right of ahead
        let d = p.off_screen.expect("out of view");
        assert!(near(p.pos.x, s.right() - m) && d.x > 0.99, "far right: {p:?}");

        let p = place(&cam, -f * 3.0 + r); // behind, on the right
        let d = p.off_screen.expect("behind");
        assert!(near(p.pos.x, s.right() - m) && d.x > 0.99, "behind on the right: {p:?}");

        let p = place(&cam, u); // straight overhead
        let d = p.off_screen.expect("overhead");
        assert!(near(p.pos.y, s.top() + m) && d.y < -0.99, "overhead: {p:?}");

        let p = place(&cam, -f); // dead behind
        assert_eq!(p.off_screen, Some(vec2(0.0, 1.0)), "dead behind points down");
        assert!(near(p.pos.x, s.center().x), "dead behind: {p:?}");
        assert!(p.pos.y + 25.0 <= super::super::hotbar_top(s), "the ring and its arrow stand over the hotbar: {p:?}");

        for target in [f * 0.17 + r, -f * 3.0 + r, u, -f, -f + u * 0.3 - r] {
            let p = place(&cam, target);
            assert!(room(s).expand(0.5).contains(p.pos), "always in the markers' room: {p:?}");
        }
    }

    #[test]
    fn the_distance_reads_in_metres_then_kilometres() {
        assert_eq!(marker_distance(850.0), "850 m");
        assert_eq!(marker_distance(1_520.0), "1.5 km");
        assert_eq!(marker_distance(3.6e7), "36,000 km");
        assert_eq!(marker_distance(3.844e8), "384,400 km");
    }
}

//! PORTALS (2026-12-22, docs/design/visual-effects.md, block 8): a doorway that shows the place it leads to.
//!
//! A teleporter whose pair stands somewhere on the ship is one: what you see in its frame is what you
//! will see once you have walked through it, because a jump moves you and does not turn you
//! ([`crate::engine::move_check::teleporter_tick`]). So the picture is the scene seen from your eye, moved
//! by exactly as much as the jump would move it, through the same opening there.
//!
//! It is drawn as a mirror's is (engine/mirrors.rs, renderer/mirror.rs `through_view`), into the same
//! texture, and the two take turns: the nearest mirror or portal in view has a picture, and only at the
//! level Settings > Graphics > Mirrors and portals has. What shimmers over it, and is there without a
//! picture too, is an effect (`open` in `data/effects_when.ron`).
//!
//! The effects row has a pair of its own at its two ends (`doors` in `data/dev/effects_row.ron`). It is no
//! part of the ship, so in the shared world, where the relay checks every jump against the ship, it only
//! shows and does not carry.

use glam::{Quat, Vec3};
use humanity_ship::structure::{frame_post_width, structure_type};

use crate::engine::screens::QuadGeom;
use crate::engine::state::EngineState;

/// The structure type whose frame is a portal, and the name it has in `data/effects_when.ron`.
pub(crate) const KIND: &str = "teleporter";

/// How far from its middle, along the way through, a person on foot is in it, metres.
const REACH_M: f32 = 0.25;

/// How far behind the opening, as you look at it, its picture stands, metres. What shimmers in the opening
/// is an effect, and in one plane with the picture the two would show through each other in stripes.
const BEHIND_M: f32 = 0.05;

/// A way through: where it stands, how it is turned, and the floor its other side stands on. Home metres.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Opening {
    pub id: String,
    pub foot: Vec3,
    pub yaw: f32,
    pub to: Vec3,
    /// How wide and how high it is between its posts.
    pub size: (f32, f32),
}

/// An opening seen from one of its two sides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Door {
    pub geom: QuadGeom,
    pub foot: Vec3,
    pub yaw: f32,
    pub size: (f32, f32),
    /// How far away the place it shows is.
    pub off: Vec3,
}

impl Opening {
    fn side(&self, yaw: f32) -> Door {
        let (turn, (w, h)) = (Quat::from_rotation_y(yaw), self.size);
        let foot = self.foot - turn * Vec3::Z * BEHIND_M;
        let geom = QuadGeom { origin: foot + turn * Vec3::new(-w * 0.5, h, 0.0), u_axis: turn * Vec3::X * w, v_axis: Vec3::NEG_Y * h, normal: turn * Vec3::Z };
        Door { geom, foot, yaw, size: self.size, off: self.to - self.foot }
    }

    /// Both of its sides.
    pub fn sides(&self) -> [Door; 2] {
        [self.side(self.yaw), self.side(self.yaw + std::f32::consts::PI)]
    }

    /// Whether somebody whose eye is at `eye` stands in it.
    fn holds(&self, eye: Vec3) -> bool {
        let at = Quat::from_rotation_y(-self.yaw) * (eye - self.foot);
        at.x.abs() <= self.size.0 * 0.5 && at.z.abs() <= REACH_M && (0.0..=self.size.1).contains(&at.y)
    }
}

/// How wide and how high the opening of a teleporter's frame is.
fn size() -> (f32, f32) {
    structure_type(KIND).map_or((1.0, 2.4), |ty| (ty.size.0 - 2.0 * frame_post_width(ty), ty.size.1 - frame_post_width(ty)))
}

/// The effects row's own pair, while the row is there.
fn of_the_row(state: &EngineState) -> Vec<Opening> {
    let Some([a, b]) = crate::engine::effects_row::doors(state) else { return Vec::new() };
    [("row/1", a, b), ("row/2", b, a)].map(|(id, foot, to)| Opening { id: id.into(), foot, yaw: 0.0, to, size: size() }).into()
}

/// Every way through there is.
pub(crate) fn openings(state: &EngineState) -> Vec<Opening> {
    let mut out = of_the_row(state);
    if let Some(ship) = state.gui_state.build.ship_zones() {
        out.extend(humanity_ship::transit::links_of(ship).into_iter().map(|l| Opening { id: format!("{}/{}", l.zone, l.from), foot: l.from_at, yaw: l.from_yaw, to: l.to_at, size: size() }));
    }
    out
}

/// Where the row's pair takes somebody whose eye is at `eye`: the floor of its other side.
pub(crate) fn row_leads_to(state: &EngineState, eye: Vec3) -> Option<Vec3> {
    if state.game_joined {
        return None;
    }
    of_the_row(state).into_iter().find(|o| o.holds(eye)).map(|o| o.to)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opening() -> Opening {
        Opening { id: "a".into(), foot: Vec3::new(10.0, 3.0, 5.0), yaw: std::f32::consts::FRAC_PI_2, to: Vec3::new(40.0, 6.0, 5.0), size: (1.0, 2.4) }
    }

    /// Both sides are the same opening, each facing its own way, right-handed for whoever looks at it, and
    /// each with its picture a little behind what shimmers in the opening.
    /// Seen red 2026-12-23 with both sides facing the same way, and with the picture in the opening itself.
    #[test]
    fn a_portal_has_two_sides_of_one_opening() {
        let o = opening();
        let [front, back] = o.sides();
        for d in [front, back] {
            let g = d.geom;
            assert!((g.v_axis.cross(g.u_axis).normalize() - g.normal).length() < 1e-5, "{g:?}");
            assert!((g.origin + (g.u_axis + g.v_axis) * 0.5 - (d.foot + Vec3::Y * 1.2)).length() < 1e-5, "{g:?}");
            assert!((o.foot - d.foot - g.normal * BEHIND_M).length() < 1e-5, "behind the opening: {d:?}");
            assert_eq!(d.off, Vec3::new(30.0, 3.0, 0.0));
        }
        assert!((front.geom.normal + back.geom.normal).length() < 1e-5);
        assert!((front.geom.normal - Vec3::X).length() < 1e-5);
    }

    /// Somebody is in it between its posts, in the way through, and on its floor.
    /// Seen red 2026-12-23 with its reach a metre: somebody 0.6 m in front was in it.
    #[test]
    fn a_person_is_in_it_only_between_its_posts() {
        let o = opening();
        // Turned a quarter: its width runs along z, the way through along x.
        let eye = |x: f32, y: f32, z: f32| o.holds(o.foot + Vec3::new(x, y, z));
        assert!(eye(0.0, 1.6, 0.0) && eye(0.2, 1.6, 0.45));
        assert!(!eye(0.45, 1.6, 0.0) && !eye(0.0, 1.6, 0.6) && !eye(0.0, 4.6, 0.0));
    }
}

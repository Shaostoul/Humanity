//! WHOSE HAIR IS DRAWN HAIR BY HAIR this frame, and how much of it (2026-12-25; docs/design/bodies-from-bones.md, "Single
//! hairs up close"): whoever the eye is close to, as far as the picture shows them, and the player in a mirror. The numbers
//! are `data/characters/hair.ron`'s (`single`), the most there may be is Settings' (Graphics, Single hairs), and
//! renderer/strands.rs draws them.

use crate::renderer::skinning::strands::{HairDraw, Hairs};
use glam::Vec3;
use humanity_core::hair_recipe::{Single, SingleLevel};

/// The tangent of half of what a plain view shows from top to bottom (65 degrees): `near_m` and `gone_m` are for it.
const PLAIN_HALF: f32 = 0.637;

/// The eye a frame's hair is drawn for.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Eye {
    at: Vec3,
    /// The tangent of half of what it sees from top to bottom: smaller when zoomed in.
    half: f32,
    /// Where it stands behind the mirror that reflects, if one does.
    behind_glass: Option<Vec3>,
}

/// `p` on the other side of the glass through `origin`, square to `normal`.
fn mirrored(p: Vec3, origin: Vec3, normal: Vec3) -> Vec3 {
    let n = normal.normalize_or_zero();
    p - 2.0 * (p - origin).dot(n) * n
}

impl Eye {
    pub(crate) fn of(state: &crate::engine::state::EngineState) -> Self {
        let at = state.camera.effective_position();
        let glass = state.mirrors.active.and_then(|a| match a.pane {
            crate::engine::mirrors::Pane::Mirror(i) => state.mirrors.quads.get(i).map(|q| (q.geom.origin, q.geom.normal)),
            crate::engine::mirrors::Pane::Door(_) => None,
        });
        Eye { at, half: (state.camera.fov_degrees.to_radians() * 0.5).tan().max(0.01), behind_glass: glass.map(|(o, n)| mirrored(at, o, n)) }
    }

    /// How far off this eye sees a head at `head`, metres; nothing where it does not. `in_mirror`: their own eye is this one.
    pub(crate) fn how_far(&self, head: Vec3, in_mirror: bool) -> Option<f32> {
        Some(head.distance(if in_mirror { self.behind_glass? } else { self.at }))
    }

    /// Somebody's hair as this eye sees it, their head at `head`: nothing past where strips do for all of it. `in_mirror`:
    /// their own eye is this one, which sees them in the glass alone. Whose body, material and place it is, the caller says.
    pub(crate) fn sees(&self, def: &Single, head: Vec3, wide_m: f32, in_mirror: bool) -> Option<HairDraw> {
        let m = self.how_far(head, in_mirror)?;
        let share = def.share(m * self.half / PLAIN_HALF);
        (share > 0.0).then_some(HairDraw { hairs: Hairs::Head, body: 0, material: 0, model_index: 0, share, springs: false, wide_m, at: head, tall_m: 2.0 * self.half * m, in_mirror })
    }
}

/// What the file and Settings (or the showcase's pin) say of single hairs.
pub(crate) fn chosen(def: &Single, pin: Option<&str>, setting: &str) -> SingleLevel {
    def.level(pin.unwrap_or(setting)).clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn single() -> Single {
        // Distances of its own: the file's are nearer than any mirror for as long as BUG-850 is open.
        let file = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/characters/hair.ron"));
        Single { near_m: 1.6, gone_m: 2.4, ..humanity_core::hair_recipe::HairRecipe::parse(file).unwrap().single }
    }

    /// CLOSE, ZOOMED IN, OR IN THE GLASS: a head all of whose hair is single hairs at `near_m` has them at twice as far
    /// with the view zoomed in twice, has none of them there without, and one's own is as far off as the way to the glass
    /// and back.
    #[test]
    fn hairs_are_for_whoever_the_picture_shows_close() {
        let def = single();
        let eye = Eye { at: Vec3::new(0.0, 1.7, 0.0), half: PLAIN_HALF, behind_glass: None };
        let zoomed = Eye { half: PLAIN_HALF * 0.5, ..eye };
        let head = |m: f32| Vec3::new(0.0, 1.7, -m);
        let share = |e: &Eye, m: f32, own: bool| e.sees(&def, head(m), 0.02, own).map_or(0.0, |d| d.share);
        assert_eq!((share(&eye, def.near_m, false), share(&eye, def.near_m * 2.0, false), share(&zoomed, def.near_m * 1.99, false)), (1.0, 0.0, 1.0));
        assert_eq!(share(&eye, 0.1, true), 0.0, "without a mirror nobody sees their own");
        // A mirror 0.7 m ahead: a head at the eye is 1.4 m off in it.
        let glass = Eye { behind_glass: Some(mirrored(eye.at, Vec3::new(3.0, 0.2, -0.7), Vec3::new(0.0, 0.0, 2.0))), ..eye };
        assert!((glass.behind_glass.unwrap() - Vec3::new(0.0, 1.7, -1.4)).length() < 1.0e-5);
        let own = glass.sees(&def, eye.at, 0.02, true).expect("close enough");
        assert!(own.share == 1.0 && (own.tall_m - 2.0 * PLAIN_HALF * 1.4).abs() < 1.0e-4, "{own:?}");
    }
}

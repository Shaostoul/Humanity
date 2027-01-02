//! ONLY WHAT IS IN VIEW IS DRAWN (2026-12-25, docs/design/concurrency-roadmap.md). Until then the scene pass
//! sent every object of its list to the graphics card, seen or not: 3,180 at home on 2026-12-23, and the card
//! worked out every corner of every one of them only to find it off the screen.
//!
//! THE RULE. Each object is held in a sphere that contains every place its vertices can be, and an object
//! whose sphere is wholly outside one of the view's six sides is not drawn. Every question that is not
//! plainly answered is answered "draw it": a mesh of unknown bounds, a body whose pose is worked out on
//! the card, the shells and the water, whose vertices the shader carries far from where the mesh has them.
//!
//! EACH PASS ASKS WITH THE MATRIX IT DRAWS WITH (`CameraUniforms::view_proj`, the one just written for
//! it), so a mirror, a camera screen, a portal and a map tile each keep what THEY see. And only the draw
//! is left out, never the object: the list, its slots in the object buffer and the last frame's matrices
//! (renderer/taa.rs) stay whole, and the shadows, the room probes and the other views read the same lists
//! as before. What stands behind the player still throws its shadow in front of them: `render_shadow_atlas` is
//! given the frame's whole lists and asks for each lamp and for the Sun by itself (`face_keeps`, `sun_keeps`),
//! and a mirror takes the whole list and asks with its own view (engine/mirrors.rs). The sea and still water
//! mirror the sky, the ring and the lamps, and glass its room's light probes: none of them reads this list.
//! `what_stands_behind_you_still_throws_its_shadow_and_stands_in_the_mirror` holds it.
//!
//! NOT KEPT between frames, so nothing can go stale. The twin a picture is held against is the Dev page's
//! "Draw what is out of view too" (Performance), or `{"draw_unseen":"1"}` in a showcase request.

use std::sync::atomic::{AtomicBool, Ordering};

use glam::{Mat4, Vec3, Vec4};

use super::gpu_costs::SceneView;
use super::pipeline::ShaderClass;
use super::{local_shadows, pipeline, RenderObject, Renderer};

/// Whether everything is drawn, seen or not (the Dev page's switch, for this run only).
static DRAW_UNSEEN: AtomicBool = AtomicBool::new(false);

pub fn draws_unseen() -> bool {
    DRAW_UNSEEN.load(Ordering::Relaxed)
}

pub fn set_draws_unseen(on: bool) {
    DRAW_UNSEEN.store(on, Ordering::Relaxed);
    log::info!("Drawing: {}", if on { "everything, in view or not" } else { "only what is in view" });
}

/// The check's own fault: every thing taken for a point, so that what reaches into the picture from its
/// edge is lost (src/engine/same_picture.rs, which must be seen to find it).
static AS_POINTS: AtomicBool = AtomicBool::new(false);

/// Both at once without a word in the log, for that check, which changes them many times a second.
#[cfg(feature = "native")]
pub(crate) fn hold(draw_unseen: bool, as_points: bool) {
    DRAW_UNSEEN.store(draw_unseen, Ordering::Relaxed);
    AS_POINTS.store(as_points, Ordering::Relaxed);
}

/// How much wider than the picture the view is taken, as a share of it: temporal anti-aliasing moves the
/// whole picture by up to half a pixel each frame (`taa_jitter`, after the matrix), a hundredth covers it
/// on any window wider than 100 pixels.
const WIDER: f32 = 1.01;

/// THE WIND'S REACH, metres sideways for each metre of a plant's height, at its strongest: the lean, the
/// calm air's sway and the wind's (`wind_displace`, assets/shaders/pbr/00-bindings-vertex.wgsl, whose
/// numbers the tests read back out of the shader). The gust only ever makes it less.
const SWAY: f32 = 0.30 + 0.020 + 0.55 * 0.30;
/// The most a leaf flutters besides, metres: the three directions added up, in the strongest wind.
const FLUTTER_M: f32 = 3.0 * (0.055 + 0.030 + 0.040);

/// The view's six sides, a little wider than the picture (`WIDER`).
pub(super) fn sides(view_proj: Mat4) -> [Vec4; 6] {
    local_shadows::frustum_planes(&(Mat4::from_scale(Vec3::new(1.0 / WIDER, 1.0 / WIDER, 1.0)) * view_proj))
}

/// Whether the wind may move this material's vertices: the types the vertex shader can sway (19 to 22).
/// Type 19 sways only when it asks to and type 20 can ask to stand still, but both ask through a number
/// that can change after the material is made, so here both always sway: a still one is only held in a
/// sphere a little too large.
fn may_sway(material_type: f32) -> bool {
    (18.5..22.5).contains(&material_type)
}

/// Whether the shader puts this material's vertices where they belong, not its mesh: the sea, the ground
/// patches, the air, the clouds, and a grass blade (type 23, which has buffers of its own and should never
/// be in these lists).
fn placed_by_shader(material_type: f32) -> bool {
    use ShaderClass::{Cloud, Shell, Terrain, Water};
    matches!(pipeline::shader_class(material_type), Terrain | Water | Shell | Cloud) || (22.5..23.5).contains(&material_type)
}

/// The sphere that holds everywhere the object's vertices can be drawn, in render space. None: unknown.
fn held_in(bounds: [f32; 4], sways: bool, o: &RenderObject) -> Option<(Vec3, f32)> {
    let [x, y, z, r] = bounds;
    if r < 0.0 {
        return None;
    }
    let widest = o.scale.abs().max_element();
    let mut radius = r * widest;
    if sways {
        // The shader works in metres of height over the plant's own foot, along its first axis's scale,
        // and puts the answer back through the whole scale.
        let along = o.scale.x.abs().max(1.0e-4);
        let height_m = (y + r).max(0.0) * along;
        radius += (height_m * SWAY + FLUTTER_M) * widest / along;
    }
    Some((o.position + o.rotation * (o.scale * Vec3::new(x, y, z)), radius))
}

/// Whether the object may show inside `sides`. A place or a size that is no number is drawn: the test
/// would answer "outside" for it, and what is wrong with it should be seen.
fn may_show(sides: &[Vec4; 6], bounds: [f32; 4], sways: bool, o: &RenderObject) -> bool {
    held_in(bounds, sways, o).is_none_or(|(c, r)| !c.is_finite() || local_shadows::sphere_in(sides, c, r))
}

/// MEASURING ONLY: how far the object's nearest point can be, metres; 0 for one of unknown size.
pub(super) fn nearest_m(bounds: [f32; 4], o: &RenderObject, eye: Vec3) -> f32 {
    held_in(bounds, false, o).map_or(0.0, |(c, r)| (c.distance(eye) - r).max(0.0))
}

/// Which objects of a list one view draws, and the sides it was asked with, for whoever is in no list. None: everything.
pub(super) struct InView(Option<(Vec<bool>, [Vec4; 6])>);

impl InView {
    /// Whether the view draws object `i`.
    pub(super) fn has(&self, i: usize) -> bool {
        self.0.as_ref().is_none_or(|(seen, _)| seen.get(i).copied().unwrap_or(true))
    }

    /// Whether the view may see anything of a ball: the people past the nearest, whom the card moves and who stand in no list
    /// (renderer/skinning.rs `draw_skinned_middle`). Until 2027-01-01 each of them was drawn whole, behind the eye too.
    pub(super) fn has_ball(&self, centre: Vec3, radius: f32) -> bool {
        let radius = if AS_POINTS.load(Ordering::Relaxed) { 0.0 } else { radius };
        self.0.as_ref().is_none_or(|(_, sides)| !centre.is_finite() || local_shadows::sphere_in(sides, centre, radius))
    }
}

impl Renderer {
    /// Which of `objects` a pass drawing with `view_proj` has to draw. `count` names the live window's
    /// two lists for the Performance page: how many were sent, of how many.
    pub(super) fn in_view(&self, objects: &[RenderObject], view_proj: &[[f32; 4]; 4], who: SceneView, count: [&'static str; 2]) -> InView {
        let seen = (!draws_unseen()).then(|| {
            let sides = sides(Mat4::from_cols_array_2d(view_proj));
            (objects.iter().map(|o| self.shows_in(&sides, o)).collect::<Vec<bool>>(), sides)
        });
        if who == SceneView::Main {
            let sent = seen.as_ref().map_or(objects.len(), |(s, _)| s.iter().filter(|&&s| s).count());
            humanity_core::frame_costs::set_count(count[0], sent as u64);
            humanity_core::frame_costs::set_count(count[1], objects.len() as u64);
        }
        InView(seen)
    }

    /// Whether `o` may show inside `sides`: true whenever it is not certain that it does not.
    pub(super) fn shows_in(&self, sides: &[Vec4; 6], o: &RenderObject) -> bool {
        // Neither is drawn at all; the loops skip them on their own.
        let (Some(mesh), Some(material)) = (self.meshes.get(o.mesh), self.materials.get(o.material)) else { return true };
        // A body near the eye is posed on the card (renderer/skinning.rs): its ball there is the whole person's, lying down or
        // reaching up (`BODY_BOUNDS`), the one its shadow is asked with.
        let t = material.material_type;
        if AS_POINTS.load(Ordering::Relaxed) {
            let [x, y, z, _] = mesh.bounds;
            return may_show(sides, [x, y, z, 0.0], false, o);
        }
        placed_by_shader(t) || may_show(sides, mesh.bounds, may_sway(t), o)
    }
}

#[cfg(test)]
#[path = "in_view_tests.rs"]
mod tests;

//! THE FENCE ROUND THE HERDS' GRASS, DRAWN (docs/design/ship-animals.md rung 3, 2026-12-23): the panels of
//! `humanity_ship::pasture_fence` near the eye, placed with the homes that stand on the far plots (engine/plot_copies.rs):
//! one draw a kind of panel. Nothing of it is drawn, or looked for, farther off than its file's `drawn_m`.
//!
//! BUDGET: under 0.05 ms of graphics time beside the fence (about 700 panels of 36 to 60 triangles) and none elsewhere;
//! 48 bytes a panel a frame; nothing sent or saved.

use std::sync::Arc;

use glam::{DQuat, DVec3};
use humanity_core::vertex::Vertex;
use humanity_ship::floor::{Floor, Pose};
use humanity_ship::pasture_fence::{Kind, PastureFence, RingFence};
use humanity_ship::plot_copies::fading_at;
use humanity_ship::ship_gen::{GenRules, ShipPlan};
use humanity_terrain::planet_chunks::FrustumPlanes;

use crate::renderer::copies::{CopyDraw, CopyInstance};
use crate::renderer::mesh::Mesh;
use crate::renderer::Renderer;

/// What the world ship's files say of its fences.
pub(crate) struct Fences {
    /// One mesh a `Kind`.
    meshes: [(Vec<Vertex>, Vec<u32>); 4],
    /// The fence's colour and roughness, and the gates'.
    paints: [([f32; 3], f32); 2],
    drawn_m: f64,
    height_m: f64,
    /// Each ring's floor and the panels on it.
    rings: Vec<(Floor, RingFence)>,
}

impl Fences {
    /// The fences of the ship `plan`; `paint` finds a look's colour and roughness.
    pub(crate) fn new(f: &PastureFence, plan: &ShipPlan, rules: &GenRules, paint: impl Fn(&str) -> ([f32; 3], f32)) -> Self {
        Fences {
            meshes: f.meshes(rules),
            paints: [&f.look, &f.gate_look].map(|l| paint(l)),
            drawn_m: f64::from(f.drawn_m),
            height_m: f64::from(f.height_m),
            rings: plan.rings.iter().filter_map(|r| Some((Floor::new(r, r.x0)?, f.of(&r.grid, rules)))).collect(),
        }
    }
}

/// Where a ring of the ship and the eye are this frame: the eye and the view in that ring's plan's metres, and the way from
/// there into render space.
pub(crate) struct Seen<'a> {
    pub eye: DVec3,
    pub view: &'a FrustumPlanes,
    pub to_render: Pose,
}

impl Seen<'_> {
    /// A thing at `foot` on ground turned `angle` from straight down, as it is drawn.
    pub fn stand(&self, foot: DVec3, angle: f64) -> (glam::Vec3, glam::Quat) {
        self.placed(foot, DQuat::from_rotation_x(-angle))
    }

    /// A thing at `foot` turned by `turn`, as it is drawn.
    pub fn placed(&self, foot: DVec3, turn: DQuat) -> (glam::Vec3, glam::Quat) {
        (self.to_render.point(foot).as_vec3(), (self.to_render.turn * turn).as_quat())
    }
}

/// The fences as the renderer holds them.
#[derive(Default)]
pub(crate) struct Drawn {
    /// What the meshes and materials were made from: made again when the files are read again.
    of: Option<Arc<Fences>>,
    slots: Option<([usize; 4], [usize; 2])>,
    /// This frame's panels a kind, the memory kept.
    groups: [Vec<CopyInstance>; 4],
}

impl Drawn {
    /// Add this frame's panels to the frame's copies, `seen` from each ring. How many there are, and their triangles.
    pub(crate) fn place(&mut self, renderer: &mut Renderer, fences: &Arc<Fences>, seen: &[Seen], placed: &mut Vec<CopyInstance>, draws: &mut Vec<CopyDraw>) -> (usize, usize) {
        self.groups.iter_mut().for_each(Vec::clear);
        for ((floor, panels), seen) in fences.rings.iter().zip(seen) {
            panels.near(floor, seen.eye, fences.drawn_m, |kind, s| {
                let Some(fade) = fading_at(s.from_eye_m, fences.drawn_m).filter(|_| seen.view.sphere_visible(s.foot, fences.height_m + 2.0)) else { return };
                let (at, turned) = seen.stand(s.foot, s.angle);
                self.groups[kind as usize].push(CopyInstance::new(at, turned, [1.0; 3], fade));
            });
        }
        let count: usize = self.groups.iter().map(Vec::len).sum();
        if count == 0 {
            return (0, 0);
        }
        let (meshes, materials) = self.ready(renderer, fences);
        let mut triangles = 0;
        for kind in Kind::ALL {
            let group = &self.groups[kind as usize];
            if group.is_empty() {
                continue;
            }
            let first = placed.len() as u32;
            placed.extend_from_slice(group);
            triangles += fences.meshes[kind as usize].1.len() / 3 * group.len();
            draws.push(CopyDraw { mesh: meshes[kind as usize], material: materials[usize::from(kind.is_gate())], at: first..placed.len() as u32, see_through: false });
        }
        (count, triangles)
    }

    /// The meshes and materials, made the first time a fence is near and again when its files were read again.
    fn ready(&mut self, renderer: &mut Renderer, fences: &Arc<Fences>) -> ([usize; 4], [usize; 2]) {
        if let (Some(slots), true) = (self.slots, self.of.as_ref().is_some_and(|f| Arc::ptr_eq(f, fences))) {
            return slots;
        }
        let made = [0, 1, 2, 3].map(|k: usize| Mesh::from_vertices(&renderer.device, &fences.meshes[k].0, &fences.meshes[k].1));
        let rgba = |k: usize| {
            let ([r, g, b], rough) = fences.paints[k];
            ([r, g, b, 1.0], rough)
        };
        let slots = match self.slots {
            Some((meshes, materials)) => {
                made.into_iter().zip(meshes).for_each(|(m, slot)| renderer.replace_mesh(slot, m));
                for (k, slot) in materials.into_iter().enumerate() {
                    let (colour, rough) = rgba(k);
                    renderer.update_material_full(slot, colour, 0.0, rough, 0.0, 0.0);
                }
                (meshes, materials)
            }
            None => {
                let meshes = made.map(|m| renderer.add_mesh(m));
                let materials = [0, 1].map(|k| {
                    let (colour, rough) = rgba(k);
                    renderer.add_material_full(colour, 0.0, rough, 0.0, 0.0)
                });
                (meshes, materials)
            }
        };
        (self.of, self.slots) = (Some(fences.clone()), Some(slots));
        slots
    }
}

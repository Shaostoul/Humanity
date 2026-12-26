//! THE HOUSE NUMBERS BY THE GATES, DRAWN (2026-12-25, docs/design/ship-homes-and-logistics.md question 19, 9): the board beside
//! each front walk near you, with the home's number and address on it. What they are is `humanity_ship::house_sign`; they ride
//! the frame's list of copies, with the streets' lamp posts (engine/plot_copies.rs `place`).
//!
//! BUDGET (stated before it was built): at most a dozen signs within their 60 m, at most sixteen draws and 12,000 triangles,
//! under 0.02 ms of processor time and under 0.05 ms of graphics time; 60 KB of meshes; nothing sent, saved or kept across runs.

use std::sync::Arc;

use humanity_ship::home_cells::RingMap;
use humanity_ship::house_sign::Signs;
use humanity_ship::plot_copies::{fading_at, Cells};

use crate::engine::pasture::Seen;
use crate::renderer::copies::{CopyDraw, CopyInstance};
use crate::renderer::mesh::Mesh;
use crate::renderer::Renderer;

/// The signs as the renderer holds them.
#[derive(Default)]
pub(crate) struct Drawn {
    /// What the meshes and materials were made from: made again when the files are read again.
    of: Option<Arc<Signs>>,
    meshes: Vec<usize>,
    materials: Option<[usize; 2]>,
    /// How brightly the letters shine, as they were last given.
    glow: f32,
    /// This frame's copies a mesh, the memory kept.
    groups: Vec<Vec<CopyInstance>>,
    // reuse: site: each ring's numbers, with what they were counted on: counted again when the ship's map is another, and on
    // every frame with the switch off (two sorts of 16,000 homes).
    counted: Vec<(((f64, f64), String), Vec<u32>)>,
}

impl Drawn {
    /// Add the signs near the eye to the frame's copies: how many there are, and their triangles. `lit`: how far the streets'
    /// lamps are up, 0 to 1. `maps`: the ship's rings, whose homes' numbers the signs say. `written`: a ring's numbers as the
    /// server wrote them down, where it told of them.
    pub(crate) fn place(&mut self, renderer: &mut Renderer, signs: &Arc<Signs>, rings: &[(Cells, f64)], maps: &[RingMap], seen: &[Seen], lit: f32, written: Option<(usize, &[u32])>, placed: &mut Vec<CopyInstance>, draws: &mut Vec<CopyDraw>) -> (usize, usize) {
        self.groups.iter_mut().for_each(Vec::clear);
        self.groups.resize_with(signs.meshes.len(), Vec::new);
        let reuse = humanity_core::reuse::enabled();
        self.counted.resize_with(maps.len(), Default::default);
        for (n, (((cells, _), map), seen)) in rings.iter().zip(maps).zip(seen).enumerate() {
            let ((hall, kinds), numbers) = &mut self.counted[n];
            if !reuse || *hall != map.hall_m || *kinds != map.kinds {
                (*hall, *kinds, *numbers) = (map.hall_m, map.kinds.clone(), map.numbers());
            }
            let numbers = written.filter(|(ring, w)| *ring == n && w.len() == numbers.len()).map_or(numbers.as_slice(), |(_, w)| w);
            signs.near(n as u64, cells, seen.eye, numbers, |s| {
                let Some(fade) = fading_at(s.from_eye_m, signs.sign.drawn_m).filter(|_| seen.view.sphere_visible(s.foot, f64::from(signs.sign.post_m.1) + 0.5)) else { return };
                let (at, turned) = seen.placed(s.foot, s.turn);
                self.groups[0].push(CopyInstance::new(at, turned, [1.0; 3], fade));
                for l in signs.letters(s.number, s.plot) {
                    self.groups[l.mesh].push(CopyInstance::new(at + turned * l.at, turned, [1.0; 3], fade).stretched(glam::Vec3::new(1.0, l.times, l.times)));
                }
            });
        }
        let count = self.groups[0].len();
        if count == 0 {
            return (0, 0);
        }
        let materials = self.ready(renderer, signs, signs.sign.glow * lit);
        let mut triangles = 0;
        for (n, group) in self.groups.iter().enumerate().filter(|(_, g)| !g.is_empty()) {
            let first = placed.len() as u32;
            placed.extend_from_slice(group);
            triangles += signs.meshes[n].1.len() / 3 * group.len();
            draws.push(CopyDraw { mesh: self.meshes[n], material: materials[usize::from(n > 0)], at: first..placed.len() as u32, see_through: false });
        }
        (count, triangles)
    }

    /// The two materials, with the meshes made the first time a sign is near and again when its files were read again.
    fn ready(&mut self, renderer: &mut Renderer, signs: &Arc<Signs>, glow: f32) -> [usize; 2] {
        let new = !self.of.as_ref().is_some_and(|s| Arc::ptr_eq(s, signs));
        if new {
            for (n, (v, i)) in signs.meshes.iter().enumerate() {
                let mesh = if i.is_empty() { Mesh::placeholder(&renderer.device) } else { Mesh::from_vertices(&renderer.device, v, i) };
                match self.meshes.get(n) {
                    Some(&slot) => renderer.replace_mesh(slot, mesh),
                    None => self.meshes.push(renderer.add_mesh(mesh)),
                }
            }
            self.of = Some(signs.clone());
        }
        let paint = |k: usize| {
            let ([r, g, b], rough) = signs.paints[k];
            ([r, g, b, 1.0], rough)
        };
        let slots = *self.materials.get_or_insert_with(|| [0, 1].map(|k| renderer.add_material_full(paint(k).0, 0.0, paint(k).1, 1.0, 0.0)));
        if new || self.glow != glow {
            for (k, shine) in [(0, 0.0), (1, glow)] {
                renderer.update_material_full(slots[k], paint(k).0, 0.0, paint(k).1, 1.0, shine);
            }
            self.glow = glow;
        }
        slots
    }
}

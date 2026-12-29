//! A PLAINER SHAPE WHERE A SHADOW MAP IS COARSE (2026-12-26, docs/design/local-light-shadows.md section 10).
//!
//! A plant near you is made of up to 90,000 triangles, and every lamp near it drew all of them into each side of its map, whose points
//! lie centimetres apart there. A thing that has a plainer shape for being seen from afar casts with that one wherever a map's points
//! are farther apart than its level says (`coarse_from_m` in data/gui/shadow_levels.json): as much of a thing as the map can show, the
//! rule virtual shadow maps are drawn by. Up close to a lamp, and in the Sun's near view, it casts as fine as it is.
//!
//! Who has a plainer shape is said anew every frame (`engine/home_meshes.rs` `tell_plainer_shapes`), so nothing here can go stale.
//! Showcase `plainer_shapes`: "0" everything casts as fine as it is drawn, metres in place of the level's, "auto" the level's.

use super::mesh::Mesh;
use super::RenderObject;
use glam::Vec3;

/// Which of a thing's two shapes a caster is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    /// The thing's middle and how far it reaches from there, the same for both its shapes: so wherever the one stops, the other starts.
    pub middle: Vec3,
    pub reach: f32,
    /// How far apart a map's points are from where on the plainer one casts, metres.
    pub from_m: f32,
    pub plain: bool,
}

impl Shape {
    /// Whether it is this one that casts into a view whose points are `texel_m` apart; in a lamp's view that is for every metre from
    /// `lamp`, and the nearer half of the thing is what counts. The graphics card asks the same (`right_shape` in shadow_cull.wgsl).
    pub fn casts(&self, lamp: Option<Vec3>, texel_m: f32) -> bool {
        let apart = lamp.map_or(texel_m, |l| texel_m * (self.middle.distance(l) - self.reach * 0.5).max(0.05));
        (apart >= self.from_m) == self.plain
    }

    /// As the graphics card is told: which of the two (1 the fine one, 2 the plain), from where on, and the sphere.
    pub(super) fn told(shape: Option<Shape>) -> ([u32; 2], [f32; 4]) {
        shape.map_or(([0; 2], [0.0; 4]), |s| ([1 + u32::from(s.plain), s.from_m.to_bits()], s.middle.extend(s.reach).to_array()))
    }
}

/// The plainer shape of one mesh's thing.
struct Plainer {
    /// Its meshes with their materials; on the first of the thing's fine meshes alone, so that they cast once.
    shape: Vec<(usize, usize)>,
    /// The thing's sphere in its own metres.
    sphere: [f32; 4],
}

/// Which meshes have a plainer shape this frame.
#[derive(Default)]
pub struct PlainerShapes {
    /// By mesh, one more than its place in `all`; 0 for none.
    at: Vec<u32>,
    all: Vec<Plainer>,
    /// The showcase's `plainer_shapes`, in place of the level's.
    pub pin: Option<f32>,
}

impl PlainerShapes {
    pub fn clear(&mut self) {
        self.at.clear();
        self.all.clear();
    }

    /// The thing drawn near by as the meshes `fine` (each with its material) is drawn from afar as `plain`. Neither may be empty, and
    /// `fine` must have a size.
    pub fn pair(&mut self, meshes: &[Mesh], fine: &[(usize, usize)], plain: &[(usize, usize)]) {
        let there = |of: &[(usize, usize)]| of.iter().any(|&(m, _)| meshes.get(m).is_some_and(|m| m.index_count > 0));
        let Some(sphere) = fine.iter().filter_map(|&(m, _)| meshes.get(m)).filter(|m| m.index_count > 0).map(|m| m.bounds).max_by(|a, b| a[3].total_cmp(&b[3])) else { return };
        if sphere[3] > 0.0 && there(plain) {
            self.pair_in(sphere, fine, plain);
        }
    }

    fn pair_in(&mut self, sphere: [f32; 4], fine: &[(usize, usize)], plain: &[(usize, usize)]) {
        for (n, &(mesh, _)) in fine.iter().enumerate() {
            if self.at.len() <= mesh {
                self.at.resize(mesh + 1, 0);
            }
            self.all.push(Plainer { shape: if n == 0 { plain.to_vec() } else { Vec::new() }, sphere });
            self.at[mesh] = self.all.len() as u32;
        }
    }

    /// What `o` (moved by `off`) casts with: its own mesh and material, and those of its plainer shape, each with where it does.
    pub(super) fn shapes<'a>(&'a self, o: &'a RenderObject, off: Vec3, from_m: f32) -> impl Iterator<Item = (usize, usize, Option<Shape>)> + 'a {
        let plainer = self.at.get(o.mesh).filter(|&&n| n > 0 && from_m > 0.0).map(|&n| &self.all[n as usize - 1]);
        let own = plainer.map(|p| {
            let [x, y, z, r] = p.sphere;
            Shape { middle: o.position + off + o.rotation * (o.scale * Vec3::new(x, y, z)), reach: r * o.scale.abs().max_element(), from_m, plain: false }
        });
        let then = plainer.into_iter().flat_map(|p| &p.shape).map(move |&(mesh, material)| (mesh, material, own.map(|s| Shape { plain: true, ..s })));
        std::iter::once((o.mesh, o.material, own)).chain(then)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Quat;

    fn tree(mesh: usize) -> RenderObject {
        RenderObject { position: Vec3::new(10.0, 0.0, 0.0), rotation: Quat::IDENTITY, scale: Vec3::ONE, mesh, material: 1, fade: 0.0 }
    }

    /// Wherever a lamp stands and however fine its map is, a thing casts once: as fine as it is near the lamp, plainer farther off.
    #[test]
    fn a_thing_casts_with_one_of_its_two_shapes() {
        let mut shapes = PlainerShapes::default();
        shapes.pair_in([0.0, 2.0, 0.0, 2.0], &[(7, 1), (8, 2)], &[(9, 1), (12, 2)]);
        let all: Vec<_> = [7, 8].iter().flat_map(|&m| shapes.shapes(&tree(m), Vec3::ZERO, 0.02).collect::<Vec<_>>()).collect();
        assert_eq!(all.iter().map(|s| s.0).collect::<Vec<_>>(), [7, 9, 12, 8], "both fine meshes, and the plain ones once");
        let casts = |lamp: Option<Vec3>, texel: f32| all.iter().filter(|s| s.2.expect("a shape").casts(lamp, texel)).map(|s| s.0).collect::<Vec<_>>();
        for m in 0..60 {
            let far = casts(Some(Vec3::new(10.0 + m as f32 * 0.25, 2.0, 0.0)), 0.004);
            // A point of the map is 2 cm across 5 m off, and the tree's nearer half begins a metre before its middle.
            let want = if m as f32 * 0.25 < 6.0 { vec![7, 8] } else { vec![9, 12] };
            assert_eq!(far, want, "{} m off", m as f32 * 0.25);
        }
        assert_eq!((casts(None, 0.016), casts(None, 0.06)), (vec![7, 8], vec![9, 12]), "the Sun's near view, and its next");
    }

    /// Nothing changes for what has no plainer shape, nor for anything while the level asks for none.
    #[test]
    fn what_has_no_plainer_shape_casts_as_it_is() {
        let mut shapes = PlainerShapes::default();
        assert_eq!(shapes.shapes(&tree(7), Vec3::ZERO, 0.02).collect::<Vec<_>>(), [(7, 1, None)]);
        shapes.pair_in([0.0, 2.0, 0.0, 2.0], &[(7, 1)], &[(9, 1)]);
        assert_eq!(shapes.shapes(&tree(7), Vec3::ZERO, 0.0).collect::<Vec<_>>(), [(7, 1, None)]);
        assert_eq!(shapes.shapes(&tree(9), Vec3::ZERO, 0.02).collect::<Vec<_>>(), [(9, 1, None)], "the plain one, drawn by itself from afar");
        shapes.clear();
        assert_eq!(shapes.shapes(&tree(7), Vec3::ZERO, 0.02).collect::<Vec<_>>(), [(7, 1, None)]);
    }
}

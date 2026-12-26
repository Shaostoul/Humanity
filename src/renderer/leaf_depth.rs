//! HOW OPEN A LEAF STANDS (2026-12-25, docs/design/lighting.md section 2.4e): a leaf on the outside of a plant sees the
//! whole sky, one deep in it next to none. That is most of what makes a bush look like a bush, and it was one number for every
//! leaf. Here it is worked out once, when a plant's mesh is built (engine/plant_pass.rs, on its worker), and told to the mesh's
//! corners, so it costs a frame nothing.
//!
//! HOW. The space round the plants is counted in small cells, each with how much leaf it holds. Light from a direction gets
//! through a cell as Beer and Lambert's law says, `exp(-shades * leaf area in a cubic metre * way)`; with leaves that lie every
//! way, half of their area stands in it (`shades` 0.5). For each of nine directions over the upper half of the sky one walk through
//! the cells, from the side the light comes from, adds that up for all of them at once. Then the same from below: what comes up is
//! the ground's light, and the ground under a thick plant is as dark as the leaves over it leave it.
//!
//! EVERY PLANT OF A BED IS COUNTED TOGETHER, so the middle of a full bed is darker than its rim, and a plant beside another
//! darker on that side.
//!
//! WHERE IT GOES. Into the corner's own direction, as a wall's edges do (`soft_edges.rs`: the packing is the same, and
//! 00-bindings-vertex.wgsl `corner_of` reads both): four numbers, how open to above and to below in front of the corner, then
//! both behind it, because light that comes through a leaf fell on its far side. The far plants' pictures read them too
//! (plant_impostor_bake.wgsl).

use glam::Vec3;
use humanity_core::vertex::Vertex;

use super::leaves::Inside;
use super::soft_edges::{pack_normal, pack_two};

/// The most cells the plants of one garden are counted in: a larger one is counted more coarsely.
const MOST_CELLS: f32 = 1_000_000.0;
/// The directions the light from above is asked along: from which cell of the layer over it, how much of the upper half of the sky
/// it stands for, and which of `LONG` its step is. Straight up for what is within 22.5 degrees of that, 45 degrees to 50, and 70.5 for
/// the rest down to the horizon. Together 1. A wide layer of leaves lets through 0.33 of the light with them where it should 0.33,
/// and 0.13 where it should 0.15 (leaves of one and of two square metres over each of ground: `leaf_depth_tests.rs`).
const WAYS: [([i32; 2], f32, usize); 9] = [
    ([0, 0], 0.076, 0),
    ([1, 0], 0.0703, 1),
    ([-1, 0], 0.0703, 1),
    ([0, 1], 0.0703, 1),
    ([0, -1], 0.0703, 1),
    ([2, 2], 0.1607, 2),
    ([2, -2], 0.1607, 2),
    ([-2, 2], 0.1607, 2),
    ([-2, -2], 0.1607, 2),
];
/// How long a step to the next layer is, in cells.
const LONG: [f32; 3] = [1.0, std::f32::consts::SQRT_2, 3.0];

/// The cells round some plants, and how open each is to above and to below.
struct Cells {
    low: Vec3,
    side: f32,
    n: [usize; 3],
    open: Vec<[f32; 2]>,
}

impl Cells {
    /// Round `vertices`, with a cell to spare on every side.
    fn round(vertices: &[Vertex], how: &Inside) -> Option<Self> {
        let (lo, hi) = vertices.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), v| (lo.min(v.position.into()), hi.max(v.position.into())));
        if !(lo.is_finite() && hi.is_finite()) {
            return None;
        }
        let mut side = how.cell_m;
        let count = |side: f32| ((hi - lo) / side).ceil() + 3.0;
        // Coarser until they fit.
        while count(side).element_product() > MOST_CELLS {
            side *= 1.1;
        }
        let n = count(side);
        // Nothing grows under the lowest leaf's cell, so the ground is the lowest layer's.
        Some(Self { low: lo - Vec3::splat(side), side, n: [n.x as usize, n.y as usize, n.z as usize], open: Vec::new() })
    }

    fn at(&self, x: usize, y: usize, z: usize) -> usize {
        (y * self.n[2] + z) * self.n[0] + x
    }

    /// The eight cells round `p` and how much each counts there.
    fn near(&self, p: Vec3) -> [(usize, f32); 8] {
        let q = (p - self.low) / self.side - 0.5;
        let most = Vec3::new(self.n[0] as f32 - 2.0, self.n[1] as f32 - 2.0, self.n[2] as f32 - 2.0);
        let base = q.floor().clamp(Vec3::ZERO, most);
        let f = (q - base).clamp(Vec3::ZERO, Vec3::ONE);
        let [x, y, z] = [base.x as usize, base.y as usize, base.z as usize];
        std::array::from_fn(|k| {
            let up = [k & 1, k >> 1 & 1, k >> 2];
            let share = |f: f32, up: usize| if up == 1 { f } else { 1.0 - f };
            (self.at(x + up[0], y + up[1], z + up[2]), share(f.x, up[0]) * share(f.y, up[1]) * share(f.z, up[2]))
        })
    }

    /// Counts the leaves and walks the light through them.
    fn light(&mut self, vertices: &[Vertex], indices: &[u32], how: &Inside) {
        let [nx, ny, nz] = self.n;
        // Square metres of leaf in each cell. A leaf's two faces are two triangles, and a stem's skin goes all round it: of any
        // such surface half is what stands in the light.
        let mut leaf = vec![0.0f32; nx * ny * nz];
        for t in indices.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(vertices[i as usize].position));
            let area = (b - a).cross(c - a).length() * 0.25;
            // One wider than a cell is counted in several places.
            let pieces = ((area / (self.side * self.side)).ceil() as usize).clamp(1, 32);
            for k in 0..pieces {
                let (mut u, mut v) = if pieces == 1 { (1.0 / 3.0, 1.0 / 3.0) } else { ((k as f32 + 0.5) / pieces as f32, (k as f32 * 0.618_034 + 0.5).fract()) };
                if u + v > 1.0 {
                    (u, v) = (1.0 - u, 1.0 - v);
                }
                for (cell, share) in self.near(a + (b - a) * u + (c - a) * v) {
                    leaf[cell] += area / pieces as f32 * share;
                }
            }
        }
        // What half a step lets through, by how long it is.
        let thick = 0.5 * how.shades / (self.side * self.side);
        let lets: Vec<[f32; 3]> = leaf.iter().map(|a| LONG.map(|way| (-a * thick * way).exp())).collect();
        self.open = vec![[0.0; 2]; leaf.len()];
        let mut layer = vec![0.0f32; nx * nz];
        let mut next = layer.clone();
        for below in [false, true] {
            for ([dx, dz], share, long) in WAYS {
                for step in 0..ny {
                    let y = if below { step } else { ny - 1 - step };
                    for z in 0..nz {
                        for x in 0..nx {
                            let cell = self.at(x, y, z);
                            // The cell the light comes from; past the outermost ones nothing is in its way.
                            let (fx, fz) = (x as i32 + dx, z as i32 + dz);
                            let inside = (0..nx as i32).contains(&fx) && (0..nz as i32).contains(&fz);
                            let comes = match (step, inside) {
                                // From below at the bottom: the ground's own light, which is what came down to it.
                                (0, _) if below => self.open[cell][0],
                                (0, _) | (_, false) => 1.0,
                                _ => layer[fz as usize * nx + fx as usize],
                            };
                            let here = comes * lets[cell][long];
                            self.open[cell][usize::from(below)] += share * here;
                            next[z * nx + x] = here * lets[cell][long];
                        }
                    }
                    std::mem::swap(&mut layer, &mut next);
                }
            }
        }
    }

    fn open_at(&self, p: Vec3, least: f32) -> [f32; 2] {
        let mut sum = [0.0f32; 2];
        for (cell, share) in self.near(p) {
            let o = self.open[cell];
            sum = [sum[0] + o[0] * share, sum[1] + o[1] * share];
        }
        sum.map(|v| v.clamp(least, 1.0))
    }
}

/// How open each corner of some plants stands: to above and to below in front of it, then both behind it, 0 to 1. Empty for
/// no plants.
pub fn openness(vertices: &[Vertex], indices: &[u32], how: &Inside) -> Vec<[f32; 4]> {
    let Some(mut cells) = Cells::round(vertices, how) else { return Vec::new() };
    cells.light(vertices, indices, how);
    // Half a cell off its face, so that a leaf's two sides differ.
    vertices
        .iter()
        .map(|v| {
            let (p, out) = (Vec3::from(v.position), Vec3::from(v.normal) * (cells.side * 0.5));
            let (front, back) = (cells.open_at(p + out, how.least), cells.open_at(p - out, how.least));
            [front[0], front[1], back[0], back[1]]
        })
        .collect()
}

/// Tells each corner of some finished plants how open it stands.
pub fn tell(vertices: &mut [Vertex], indices: &[u32], how: &Inside) {
    let open = openness(vertices, indices, how);
    for (v, o) in vertices.iter_mut().zip(open) {
        v.normal = [pack_normal(v.normal.into()), pack_two(o[0], o[1]), pack_two(o[2], o[3])];
    }
}

/// What marks a leaf in a living thing's packed colour (`planet_surface::pack_color_to_uv`).
const LEAF: u32 = 524_288;

/// Marks the blades of a lawn's patch, so that the vertex stage knows their direction for their own faces' and works out from it
/// what they are lit by (00-bindings-vertex.wgsl, type 23). The ground between them and a flower stay as they are.
pub fn tell_blades(vertices: &mut [Vertex]) {
    for v in vertices.iter_mut().filter(|v| v.uv[0].max(0.0).round() as u32 & LEAF != 0) {
        v.normal = [pack_normal(v.normal.into()), pack_two(1.0, 1.0), pack_two(1.0, 1.0)];
    }
}

/// What a corner was told, read back: the four shares of `openness`.
#[cfg(all(test, feature = "native"))]
pub(crate) fn told(v: &Vertex) -> [f32; 4] {
    let half = |b: u32| if b == 0 { 0.0 } else { (1.0 + (b & 1023) as f32 / 1024.0) * 2f32.powi((b >> 10 & 31) as i32 - 15) };
    let [a, b] = [v.normal[1].to_bits(), v.normal[2].to_bits()];
    [half(a & 0xffff), half(a >> 16), half(b & 0xffff), half(b >> 16)]
}

#[cfg(all(test, feature = "native"))]
#[path = "leaf_depth_tests.rs"]
mod tests;

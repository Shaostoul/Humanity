//! HOW MUCH LIGHT REACHES EACH PLACE IN A HEAD OF HAIR (docs/design/bodies-from-bones.md, "Light through hair").
//!
//! Hair is no wall: each hair a ray meets takes a part of it and passes the rest on, much of it in fair hair and little in black.
//! A shadow picture knows only walls, so hair lay in its own hard shade. Here the hair is counted into a coarse grid, and from
//! each of its points rays go out every way: past how many hairs, and does the head stand in between? What comes of it is kept
//! as four numbers a point, the way it is most open and how much of the light comes from there and from the other side, which every
//! lamp is then multiplied by in the shader (`hair_lets` in pbr/88-surface-finishes.wgsl). It is worked out once, when somebody is dressed.
//!
//! That light among hairs can be counted by how many of them it has passed is Zinke, Yuksel, Weber and Keyser's "Dual
//! Scattering Approximation for Fast Multiple Scattering in Hair" (2008).

use glam::Vec3;

/// The grid's cells, metres.
const CELL: f32 = 0.006;
/// How many hairs a ray meets that goes square through one strip of hair. A head's 100,000 hairs of 0.08 mm, 40 cm long, are 3.2
/// square metres side by side, and the 700 strips they are drawn with 7.
const HITS_A_LAYER: f32 = 0.45;
/// The share one hair takes, in the hair the numbers are kept for: what is left past `n` of them is exp(-n * TAKES). (The
/// shader raises it to a power by the hair's colour. LOCKSTEP with HAIR_TAKES there.)
pub const TAKES: f32 = 0.4;
/// Past this many nothing is left.
const MOST_HITS: f32 = 12.0;
/// In how many parts the hair is laid into the grid, on as many cores.
const PARTS: usize = 6;
/// The first steps of a ray that the skin does not stop: hair lies on it.
const OFF_THE_SKIN: usize = 3;
const WAYS: usize = 32;
const QUICK_WAYS: usize = 12;

/// Triangles of hair, each with how many times it is there (hair is drawn from both sides), or of what stands in the light.
pub type Triangle = [Vec3; 3];

pub(crate) struct Grid {
    low: Vec3,
    size: [usize; 3],
    /// Hairs met along a metre.
    hits: Vec<f32>,
    solid: Vec<bool>,
}

/// Points spread evenly over a triangle, no two further apart than half a cell, and the area each stands for.
fn spread(t: &Triangle, mut put: impl FnMut(Vec3, f32)) {
    let (a, b) = (t[1] - t[0], t[2] - t[0]);
    let longest = a.length().max(b.length()).max((t[2] - t[1]).length());
    let n = ((longest / (CELL * 0.5)).ceil() as usize).clamp(1, 200);
    let share = a.cross(b).length() * 0.5 / (n * n) as f32;
    let at = |i: usize, j: usize, o: f32| t[0] + a * ((i as f32 + o) / n as f32) + b * ((j as f32 + o) / n as f32);
    for i in 0..n {
        for j in 0..n - i {
            put(at(i, j, 1.0 / 3.0), share);
            if i + j + 1 < n {
                put(at(i, j, 2.0 / 3.0), share);
            }
        }
    }
}

impl Grid {
    pub(crate) fn new(hair: &[(Triangle, f32)], solid: &[Triangle]) -> Option<Self> {
        let (mut low, mut high) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        for p in hair.iter().flat_map(|(t, _)| t) {
            (low, high) = (low.min(*p), high.max(*p));
        }
        let room = Vec3::splat(3.0 * CELL);
        (low, high) = (low - room, high + room);
        let wide = high - low;
        // (Nobody's hair is three metres long: a broken mesh.)
        if !wide.is_finite() || wide.max_element() > 3.0 {
            return None;
        }
        let size = wide.to_array().map(|w| (w / CELL).ceil() as usize + 1);
        let cells = size[0] * size[1] * size[2];
        let mut grid = Grid { low, size, hits: vec![0.0; cells], solid: vec![false; cells] };
        let volume = CELL * CELL * CELL;
        // (Always in so many parts, however many cores there are: a sum in another order is another number in its last place.)
        let parts: Vec<&[(Triangle, f32)]> = hair.chunks(hair.len().div_ceil(PARTS).max(1)).collect();
        let hits = crate::cores::few(&parts, |part| {
            let mut hits = vec![0.0f32; cells];
            for (t, times) in *part {
                spread(t, |p, area| {
                    if let Some(c) = grid.cell(p) {
                        hits[c] += area * times * HITS_A_LAYER / volume;
                    }
                });
            }
            hits
        });
        let parts: Vec<&[Triangle]> = solid.chunks(solid.len().div_ceil(PARTS).max(1)).collect();
        let solid = crate::cores::few(&parts, |part| {
            let mut solid = vec![false; cells];
            for t in *part {
                let (least, most) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
                if least.cmpgt(high).any() || most.cmplt(low).any() {
                    continue;
                }
                spread(t, |p, _| {
                    if let Some(c) = grid.cell(p) {
                        solid[c] = true;
                    }
                });
            }
            solid
        });
        hits.iter().for_each(|part| grid.hits.iter_mut().zip(part).for_each(|(all, mine)| *all += mine));
        solid.iter().for_each(|part| grid.solid.iter_mut().zip(part).for_each(|(all, mine)| *all |= mine));
        grid.soften();
        grid.fill();
        Some(grid)
    }

    fn cell(&self, p: Vec3) -> Option<usize> {
        let c = (p - self.low) / CELL;
        if c.min_element() < 0.0 {
            return None;
        }
        let c = [c.x as usize, c.y as usize, c.z as usize];
        (0..3).all(|k| c[k] < self.size[k]).then(|| self.at(c))
    }

    fn at(&self, c: [usize; 3]) -> usize {
        c[0] + self.size[0] * (c[1] + self.size[1] * c[2])
    }

    /// Each cell takes from its neighbours, so that no edge of the grid shows in the light.
    fn soften(&mut self) {
        let step = [1, self.size[0], self.size[0] * self.size[1]];
        for (k, step) in step.into_iter().enumerate() {
            let was = self.hits.clone();
            for (i, hits) in self.hits.iter_mut().enumerate() {
                let along = i / step % self.size[k];
                let below = if along > 0 { was[i - step] } else { 0.0 };
                let above = if along + 1 < self.size[k] { was[i + step] } else { 0.0 };
                *hits = 0.5 * was[i] + 0.25 * (below + above);
            }
        }
    }

    /// The inside of the head is solid too: whatever the air over the hair does not come to.
    fn fill(&mut self) {
        let [nx, ny, nz] = self.size;
        let mut air = vec![false; self.solid.len()];
        let step = [1, nx, nx * ny];
        // (Each cell goes on the list once, with its number.)
        let mut open: Vec<([usize; 3], usize)> = Vec::new();
        let mut put = |open: &mut Vec<([usize; 3], usize)>, c: [usize; 3], i: usize| {
            if !self.solid[i] && !std::mem::replace(&mut air[i], true) {
                open.push((c, i));
            }
        };
        for (x, z) in (0..nx).flat_map(|x| (0..nz).map(move |z| (x, z))) {
            put(&mut open, [x, ny - 1, z], self.at([x, ny - 1, z]));
        }
        while let Some((c, i)) = open.pop() {
            for k in 0..3 {
                if c[k] > 0 {
                    let mut n = c;
                    n[k] -= 1;
                    put(&mut open, n, i - step[k]);
                }
                if c[k] + 1 < self.size[k] {
                    let mut n = c;
                    n[k] += 1;
                    put(&mut open, n, i + step[k]);
                }
            }
        }
        self.solid = air.into_iter().map(|a| !a).collect();
    }

    /// What is left of light that comes to `from` from the way `to_light`.
    pub(crate) fn left(&self, from: Vec3, to_light: Vec3, stops: bool) -> f32 {
        let mut hits = 0.0;
        // (From the next cell on: of the hair in its own it is as likely the outermost.)
        for k in 1.. {
            let Some(c) = self.cell(from + to_light * (CELL * k as f32)) else { break };
            if stops && k > OFF_THE_SKIN && self.solid[c] {
                return 0.0;
            }
            hits += self.hits[c] * CELL;
            if hits > MOST_HITS {
                return 0.0;
            }
        }
        (-hits * TAKES).exp()
    }
}

/// `N` directions, spread evenly.
pub(crate) fn ways<const N: usize>() -> [Vec3; N] {
    std::array::from_fn(|i| {
        let y = 1.0 - (2.0 * i as f32 + 1.0) / N as f32;
        let (s, c) = (i as f32 * 2.399_963).sin_cos();
        let r = (1.0 - y * y).sqrt();
        Vec3::new(r * c, y, r * s)
    })
}

/// For each point: `[least, x, y, z]`. (x, y, z) is the way it is most open, as long as how much more of the light arrives from
/// there than the `least` that comes from the other side (`from`). Nothing for hair that is not there.
pub fn reaches(points: &[Vec3], hair: &[(Triangle, f32)], solid: &[Triangle]) -> Vec<[f32; 4]> {
    Grid::new(hair, solid).map_or_else(Vec::new, |grid| reaches_in::<WAYS>(points, &grid))
}

/// The same in a grid made before, the points shared over the cores.
fn reaches_in<const N: usize>(points: &[Vec3], grid: &Grid) -> Vec<[f32; 4]> {
    let ways = ways::<N>();
    crate::cores::each(points, |&p| {
        let left = ways.map(|way| grid.left(p, way, true));
        let open = ways.iter().zip(left).map(|(w, l)| *w * l).sum::<Vec3>().normalize_or(Vec3::Y);
        // What comes from that side and from the other, the middle of each counting most.
        let mut sides = [(0.0, 0.0); 2];
        for (way, left) in ways.iter().zip(left) {
            let c = way.dot(open);
            let side = &mut sides[usize::from(c < 0.0)];
            *side = (side.0 + left * c * c, side.1 + c * c);
        }
        let [most, least] = sides.map(|(sum, n)| sum / n.max(1.0e-6));
        let more = open * (most - least).max(0.0);
        [least, more.x, more.y, more.z]
    })
}

/// How much of the light from the way `l` arrives. LOCKSTEP with `hair_reached` in pbr/88-surface-finishes.wgsl.
pub fn from(t: [f32; 4], l: Vec3) -> f32 {
    let more = Vec3::new(t[1], t[2], t[3]);
    let c = more.dot(l) / more.length().max(1.0e-4);
    let x = (c + 0.5).clamp(0.0, 1.0);
    t[0] + more.length() * x * x * (3.0 - 2.0 * x)
}

/// The parts of somebody's mesh that are hair, and all of it laid out in a grid among their skin and clothes; None without any.
pub(crate) fn laid_out(mesh: &crate::look::PersonMesh, look: &crate::look::LookLibrary) -> Option<(Vec<usize>, Grid)> {
    use crate::look::{GarmentKind as K, Part};
    let kind = |part: &Part| match *part {
        Part::Garment(g) => look.garments.get(g).map(|g| (g.def.kind, g.def.two_sided || g.grown.is_some())),
        _ => None,
    };
    let triangles = |k: usize| {
        let q = &mesh.model.primitives[k];
        q.indices.chunks_exact(3).map(move |t| [t[0], t[1], t[2]].map(|i| Vec3::from(q.vertices[i as usize].position)))
    };
    let (mut hair, mut solid, mut told) = (Vec::new(), Vec::new(), Vec::new());
    for (k, part) in mesh.parts.iter().enumerate().take(mesh.model.primitives.len()) {
        match kind(part) {
            Some((K::Hair, both_sides)) => {
                hair.extend(triangles(k).map(|t| (t, if both_sides { 0.5 } else { 1.0 })));
                told.push(k);
            }
            Some((K::Brows | K::Lashes, _)) => {}
            _ => solid.extend(triangles(k)),
        }
    }
    Some((told, Grid::new(&hair, &solid)?))
}

/// What every point of those parts is told. (One grid for all of them: a grown head of hair is two parts, and until 2027-01-01 each
/// made the same one.) `quick`: from fewer ways, for a mesh that is shown until the whole one is there.
pub(crate) fn of(mesh: &crate::look::PersonMesh, parts: &[usize], grid: &Grid, quick: bool) -> Vec<(usize, Vec<[f32; 4]>)> {
    parts
        .iter()
        .map(|&k| {
            let points: Vec<Vec3> = mesh.model.primitives[k].vertices.iter().map(|v| Vec3::from(v.position)).collect();
            (k, if quick { reaches_in::<QUICK_WAYS>(&points, grid) } else { reaches_in::<WAYS>(&points, grid) })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ball of 8 cm as triangles, and round it `layers` thinner ones of hair out to 14 cm.
    fn ball(r: f32) -> Vec<Triangle> {
        let at = |i: usize, j: usize| {
            let (a, b) = (std::f32::consts::PI * i as f32 / 24.0, std::f32::consts::TAU * j as f32 / 48.0);
            Vec3::new(a.sin() * b.cos(), a.cos(), a.sin() * b.sin()) * r
        };
        (0..24).flat_map(|i| (0..48).flat_map(move |j| [[at(i, j), at(i + 1, j), at(i, j + 1)], [at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]])).collect()
    }

    fn afro(layers: usize) -> Vec<(Triangle, f32)> {
        (0..layers).flat_map(|k| ball(0.085 + 0.055 * k as f32 / (layers - 1) as f32)).map(|t| (t, 1.0)).collect()
    }

    /// THE OUTSIDE IS LIT, THE INSIDE LESS, AND NOTHING COMES THROUGH THE HEAD.
    #[test]
    fn light_reaches_the_outside_of_an_afro_and_not_through_the_head() {
        let (head, hair) = (ball(0.08), afro(6));
        let told = reaches(&[Vec3::Y * 0.14, Vec3::Y * 0.11, Vec3::Y * 0.086, Vec3::X * 0.14], &hair, &head);
        let [top, half, root] = [0, 1, 2].map(|k| from(told[k], Vec3::Y));
        assert!(top > 0.8 && half < top - 0.1 && root < half - 0.05, "from above: {top:.2} at the outside, {half:.2} half way in, {root:.2} at the root");
        for (k, l) in [(0, -Vec3::Y), (1, -Vec3::Y), (2, -Vec3::Y), (3, -Vec3::X)] {
            assert!(from(told[k], l) < 0.1, "through the head: {:.2} at point {k}", from(told[k], l));
        }
    }

    /// A lock that hangs free is lit from behind as well, less than from its own side, and thick hair lets less by than thin.
    #[test]
    fn a_lock_lets_light_through_by_how_thick_it_is() {
        let sheet = |z: f32| {
            let at = |x: f32, y: f32| Vec3::new(x, y, z);
            vec![([at(-0.1, -0.2), at(0.1, -0.2), at(0.1, 0.2)], 1.0), ([at(-0.1, -0.2), at(0.1, 0.2), at(-0.1, 0.2)], 1.0)]
        };
        let lock = |n: usize| (0..n).flat_map(|k| sheet(-0.008 * k as f32)).collect::<Vec<_>>();
        let behind = [2, 5, 10].map(|n| from(reaches(&[Vec3::Z * 0.004], &lock(n), &[])[0], -Vec3::Z));
        assert!(behind[0] > behind[1] + 0.05 && behind[1] > behind[2] + 0.05, "from behind, through 2, 5 and 10 layers: {behind:?}");
        let front = from(reaches(&[Vec3::Z * 0.004], &lock(5), &[])[0], Vec3::Z);
        assert!(front > behind[1] + 0.2, "from its own side {front:.2}");
    }

    #[test]
    fn no_hair_is_told_nothing() {
        assert!(reaches(&[Vec3::ZERO], &[], &ball(0.08)).is_empty());
    }
}

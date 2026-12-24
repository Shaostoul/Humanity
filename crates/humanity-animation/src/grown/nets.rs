//! A field turned into a mesh: surface nets (Gibson 1998, as Lysenko describes them). One point in every cell of a grid
//! that the skin passes through, joined to its neighbours, then settled onto the skin itself.

use std::collections::HashMap;
use std::rc::Rc;

use glam::{IVec3, Vec3};

use super::field::{field, near, outward, Cone};

/// Cells along a side of the blocks that are looked at whole before any of their cells is.
const BLOCK: i32 = 4;

/// A place where the mesh is finer than elsewhere (a face, a foot).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fine {
    pub at: Vec3,
    /// How far round it, metres.
    pub r: f32,
    /// How much finer in the middle of it: 0 not at all, 0.5 half the cell.
    pub by: f32,
}

/// A mesh of the skin, with the pieces of flesh that are near each point.
#[derive(Debug, Clone, Default)]
pub struct Net<'a> {
    pub at: Vec<Vec3>,
    pub out: Vec<Vec3>,
    pub near: Vec<Rc<Vec<&'a Cone>>>,
    pub triangles: Vec<[u32; 3]>,
}

/// Where the grid's `q` lies in the body: the grid is even, and is drawn together round each fine place.
fn drawn(fine: &[Fine], q: Vec3) -> Vec3 {
    fine.iter().fold(q, |o, f| {
        let d = q - f.at;
        o - d * ((-d.length_squared() / (f.r * f.r)).exp() * f.by)
    })
}

/// Every corner in a box of `n` corners.
fn each(n: IVec3) -> impl Iterator<Item = IVec3> {
    (0..n.z).flat_map(move |z| (0..n.y).flat_map(move |y| (0..n.x).map(move |x| IVec3::new(x, y, z))))
}

/// The grid a body lies in, and how far each of its corners is from the skin.
struct Grid<'a, 'f> {
    fine: &'f [Fine],
    cell: f32,
    lo: Vec3,
    n: IVec3,
    away: Vec<f32>,
    /// The pieces near each block that the skin may pass through.
    nearby: HashMap<IVec3, Rc<Vec<&'a Cone>>>,
}

impl<'a, 'f> Grid<'a, 'f> {
    fn of(cones: &'a [Cone], cell: f32, fine: &'f [Fine]) -> Grid<'a, 'f> {
        // The most that a fine place moves anything, d * exp(-(d / r)^2) * by at its highest.
        let moved = fine.iter().map(|f| f.r * f.by * 0.43).sum::<f32>();
        let lo = cones.iter().fold(Vec3::MAX, |m, c| m.min(c.lo)) - Vec3::splat(2.0 * cell + moved);
        let hi = cones.iter().fold(Vec3::MIN, |m, c| m.max(c.hi)) + Vec3::splat(2.0 * cell + moved);
        let blocks = ((hi - lo) / (cell * BLOCK as f32)).ceil().as_ivec3() + IVec3::ONE;
        let n = blocks * BLOCK;
        let mut g = Grid { fine, cell, lo, n, away: vec![0.0; (n.x * n.y * n.z) as usize], nearby: HashMap::new() };
        // A block well away from the skin is asked once.
        let reach = cell * BLOCK as f32 * 0.5 * 3.0_f32.sqrt();
        for b in each(blocks) {
            let first = b * BLOCK;
            let middle = g.place(first.as_vec3() + Vec3::splat(BLOCK as f32 * 0.5));
            let d = field(cones, middle);
            // Flattened pieces and fine places both make the field steeper than one metre a metre.
            let here = (d.abs() <= reach * 1.6).then(|| Rc::new(near(cones, middle - Vec3::splat(reach), middle + Vec3::splat(reach))));
            for c in each(IVec3::splat(BLOCK)).map(|c| first + c) {
                let i = g.at(c);
                g.away[i] = here.as_ref().map_or(d, |here| field(here.iter().copied(), g.place(c.as_vec3())));
            }
            if let Some(here) = here {
                g.nearby.insert(b, here);
            }
        }
        g
    }

    fn at(&self, c: IVec3) -> usize {
        (c.x + self.n.x * (c.y + self.n.y * c.z)) as usize
    }

    /// Where a corner of it lies in the body, or a point between corners.
    fn place(&self, c: Vec3) -> Vec3 {
        drawn(self.fine, self.lo + c * self.cell)
    }
}

/// What the skin of `cones` holds, in cubic metres, weighed in cells `cell` wide: a cell that the skin passes through counts
/// for the share of it that is inside.
pub fn volume(cones: &[Cone], cell: f32) -> f32 {
    Grid::of(cones, cell, &[]).away.iter().map(|d| (0.5 - d / cell).clamp(0.0, 1.0)).sum::<f32>() * cell.powi(3)
}

/// The skin of `cones` in cells `cell` wide, smaller round each of `fine`.
pub fn net<'a>(cones: &'a [Cone], cell: f32, fine: &[Fine]) -> Net<'a> {
    let mut net = Net::default();
    if cones.is_empty() {
        return net;
    }
    let grid = Grid::of(cones, cell, fine);
    let (n, away) = (grid.n, &grid.away);
    let at = |c: IVec3| grid.at(c);

    // A point in each cell the skin passes through: the middle of where it crosses the cell's edges.
    let corner = |i: i32| IVec3::new(i & 1, i >> 1 & 1, i >> 2);
    let mut point = vec![u32::MAX; away.len()];
    for c in each(n - IVec3::ONE) {
        let v: [f32; 8] = std::array::from_fn(|i| away[at(c + corner(i as i32))]);
        let inside = v.iter().filter(|d| **d < 0.0).count();
        if inside == 0 || inside == 8 {
            continue;
        }
        let (mut sum, mut crossed) = (Vec3::ZERO, 0.0);
        for (i, b) in (0..8_i32).flat_map(|i| [1, 2, 4].map(|b| (i, b))).filter(|(i, b)| i & b == 0) {
            let (d, e) = (v[i as usize], v[(i | b) as usize]);
            if (d < 0.0) != (e < 0.0) {
                sum += corner(i).as_vec3().lerp(corner(i | b).as_vec3(), d / (d - e));
                crossed += 1.0;
            }
        }
        let p = grid.place(c.as_vec3() + sum / crossed);
        point[at(c)] = net.at.len() as u32;
        net.at.push(p);
        // A cell on a block's far side can be of a block that was only asked once.
        let here = grid.nearby.get(&(c / BLOCK)).cloned();
        net.near.push(here.unwrap_or_else(|| Rc::new(near(cones, p - Vec3::splat(cell), p + Vec3::splat(cell)))));
    }

    // Two triangles for each edge of the grid that the skin crosses, between the four cells round it.
    for c in each(n - IVec3::ONE).filter(|c| c.min_element() > 0) {
        let inside = away[at(c)] < 0.0;
        for (along, u, v) in [(IVec3::X, IVec3::Y, IVec3::Z), (IVec3::Y, IVec3::Z, IVec3::X), (IVec3::Z, IVec3::X, IVec3::Y)] {
            if inside == (away[at(c + along)] < 0.0) {
                continue;
            }
            let q = [c - u - v, c - v, c, c - u].map(|c| point[at(c)]);
            let q = if inside { q } else { [q[0], q[3], q[2], q[1]] };
            net.triangles.extend([[q[0], q[1], q[2]], [q[0], q[2], q[3]]]);
        }
    }
    for (p, here) in net.at.iter_mut().zip(&net.near) {
        for _ in 0..2 {
            let step = field(here.iter().copied(), *p).clamp(-cell * 0.5, cell * 0.5);
            *p -= outward(here, *p, cell * 0.25) * step;
        }
        net.out.push(outward(here, *p, cell * 0.35));
    }
    net
}

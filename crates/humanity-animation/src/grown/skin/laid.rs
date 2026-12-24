//! A skin laid flat, so that it can be painted: the mesh is cut into pieces that each face one way, and the pieces are laid
//! side by side on one square picture. The cuts never show, because what is painted is worked out in space on the body and
//! not on the picture (`paint`).

use std::collections::{HashMap, HashSet, VecDeque};

use glam::{IVec2, Vec2, Vec3};

/// A triangle goes with a piece while it faces its way by at least this much (the cosine): nothing is drawn out to more than
/// 1.8 times its size.
const FACES: f32 = 0.55;
/// Texels kept free round every piece, for what the smaller copies of the picture run together.
const APART: f32 = 3.0;

#[derive(Debug, Clone, Default)]
pub struct Laid {
    /// The points of the skin, those along a cut once for each side of it: which point of the mesh each is, and where it lies on
    /// the picture, in texels.
    pub of: Vec<u32>,
    pub at: Vec<Vec2>,
    pub triangles: Vec<[u32; 3]>,
    /// Which piece each triangle is on, and which way that piece's picture runs over the body: along x, and along y.
    pub piece: Vec<u16>,
    pub ways: Vec<(Vec3, Vec3)>,
    /// Texels to a metre.
    pub scale: f32,
}

/// The texels whose middles lie in a triangle. Two triangles that share an edge never both have one.
pub fn texels(t: [Vec2; 3]) -> impl Iterator<Item = IVec2> {
    let area = (t[1] - t[0]).perp_dot(t[2] - t[0]);
    let t = if area < 0.0 { [t[0], t[2], t[1]] } else { t };
    let (lo, hi) = (t[0].min(t[1]).min(t[2]).floor().as_ivec2(), t[0].max(t[1]).max(t[2]).floor().as_ivec2());
    let inside = move |c: IVec2| {
        let p = c.as_vec2() + 0.5;
        area != 0.0
            && (0..3).all(|i| {
                let (a, b) = (t[i], t[(i + 1) % 3]);
                let side = (b - a).perp_dot(p - a);
                // One that is on the edge itself belongs to the triangle on one side of it.
                side > 0.0 || (side == 0.0 && (b.y < a.y || (b.y == a.y && b.x > a.x)))
            })
    };
    (lo.y..=hi.y).flat_map(move |y| (lo.x..=hi.x).map(move |x| IVec2::new(x, y))).filter(move |c| inside(*c))
}

/// Each triangle's neighbour over each of its edges.
fn neighbours(triangles: &[[u32; 3]]) -> Vec<[Option<u32>; 3]> {
    let mut open: HashMap<(u32, u32), (usize, usize)> = HashMap::new();
    let mut next = vec![[None; 3]; triangles.len()];
    for (t, p) in triangles.iter().enumerate() {
        for e in 0..3 {
            let (a, b) = (p[e], p[(e + 1) % 3]);
            // Over an edge that it shares, the other runs the other way.
            if let Some((u, f)) = open.remove(&(b, a)) {
                (next[t][e], next[u][f]) = (Some(u as u32), Some(t as u32));
            } else {
                open.insert((a, b), (t, e));
            }
        }
    }
    next
}

/// Lay a mesh out on a picture `px` texels wide and high.
pub fn lay(points: &[Vec3], triangles: &[[u32; 3]], px: u32) -> Laid {
    let corner = |t: usize| triangles[t].map(|i| points[i as usize]);
    let across: Vec<Vec3> = (0..triangles.len()).map(|t| { let [a, b, c] = corner(t); (b - a).cross(c - a) }).collect();
    let faces: Vec<Vec3> = across.iter().map(|n| n.normalize_or_zero()).collect();
    let next = neighbours(triangles);
    // About what one texel will be, in metres.
    let grain = (across.iter().map(|n| n.length() * 0.5).sum::<f32>() * 2.0).sqrt().max(1e-6) / px as f32;

    // The pieces: each grows from a triangle that faces squarely to one side, over its neighbours, and never over itself.
    let mut order: Vec<usize> = (0..triangles.len()).collect();
    let square = |t: &usize| faces[*t].abs().max_element();
    order.sort_by(|a, b| square(b).total_cmp(&square(a)));
    const NONE: u16 = u16::MAX;
    let (mut piece, mut ways) = (vec![NONE; triangles.len()], Vec::new());
    for seed in order {
        if piece[seed] != NONE || ways.len() >= usize::from(NONE) {
            continue;
        }
        let toward = faces[seed].normalize_or(Vec3::Y);
        let u = toward.any_orthonormal_vector();
        let v = toward.cross(u);
        let mine = ways.len() as u16;
        let mut taken: HashSet<IVec2> = HashSet::new();
        let mut line = VecDeque::from([seed]);
        while let Some(t) = line.pop_front() {
            if piece[t] != NONE || (t != seed && faces[t].dot(toward) < FACES) {
                continue;
            }
            let covers: Vec<IVec2> = texels(corner(t).map(|p| Vec2::new(p.dot(u), p.dot(v)) / grain)).collect();
            // Rounding may give one on an edge to both; more than that is a fold over what is there.
            if covers.iter().filter(|c| taken.contains(c)).count() * 8 > covers.len() {
                continue;
            }
            piece[t] = mine;
            taken.extend(covers);
            line.extend(next[t].iter().flatten().map(|n| *n as usize).filter(|n| piece[*n] == NONE));
        }
        ways.push((u, v));
    }

    // Each turned so that its box is small, and lying.
    let mut of: Vec<Vec<usize>> = vec![Vec::new(); ways.len()];
    for (t, p) in piece.iter().enumerate() {
        of[usize::from(*p)].push(t);
    }
    let size = |ways: (Vec3, Vec3), of: &[usize]| {
        let flat = |p: Vec3| Vec2::new(p.dot(ways.0), p.dot(ways.1));
        let (lo, hi) = of.iter().flat_map(|t| corner(*t)).map(flat).fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
        (lo, hi - lo)
    };
    let mut boxes: Vec<(Vec2, Vec2)> = Vec::with_capacity(ways.len());
    for (w, of) in ways.iter_mut().zip(&of) {
        let (u, v) = *w;
        let turned = |k: i32| { let (sin, cos) = (k as f32 * std::f32::consts::PI / 18.0).sin_cos(); (u * cos + v * sin, v * cos - u * sin) };
        let all = (0..18).map(turned).filter(|w| { let s = size(*w, of).1; s.x >= s.y });
        *w = all.min_by(|a, b| { let area = |w: &(Vec3, Vec3)| { let s = size(*w, of).1; s.x * s.y }; area(a).total_cmp(&area(b)) }).unwrap_or((u, v));
        boxes.push(size(*w, of));
    }

    // Laid in rows, the high ones first, as large as they all go in.
    let mut high: Vec<usize> = (0..boxes.len()).collect();
    high.sort_by(|a, b| boxes[*b].1.y.total_cmp(&boxes[*a].1.y));
    let rows = |scale: f32| -> Option<Vec<Vec2>> {
        let mut at = vec![Vec2::ZERO; boxes.len()];
        let (mut x, mut y, mut row) = (0.0_f32, 0.0_f32, 0.0_f32);
        for i in &high {
            let s = (boxes[*i].1 * scale).ceil() + 2.0 * APART;
            if x + s.x > px as f32 {
                (x, y, row) = (0.0, y + row, 0.0);
            }
            if s.x > px as f32 || y + s.y > px as f32 {
                return None;
            }
            at[*i] = Vec2::new(x, y) + APART;
            (x, row) = (x + s.x, row.max(s.y));
        }
        Some(at)
    };
    let (mut fits, mut most) = (0.0, 1.5 / grain);
    for _ in 0..16 {
        let k = (fits + most) * 0.5;
        if rows(k).is_some() { fits = k } else { most = k }
    }
    let places = rows(fits).unwrap_or_else(|| vec![Vec2::ZERO; boxes.len()]);

    let mut laid = Laid { scale: fits, ..Default::default() };
    let mut had: HashMap<(u16, u32), u32> = HashMap::new();
    for (t, p) in piece.iter().enumerate() {
        let i = usize::from(*p);
        let mine = triangles[t].map(|q| {
            *had.entry((*p, q)).or_insert_with(|| {
                let at = points[q as usize];
                laid.of.push(q);
                laid.at.push((Vec2::new(at.dot(ways[i].0), at.dot(ways[i].1)) - boxes[i].0) * fits + places[i]);
                laid.of.len() as u32 - 1
            })
        });
        laid.triangles.push(mine);
    }
    (laid.piece, laid.ways) = (piece, ways);
    laid
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ball of `n` rings: its points, and its triangles facing outward.
    fn ball(n: u32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
        let (mut points, mut triangles) = (Vec::new(), Vec::new());
        for i in 0..=n {
            for k in 0..2 * n {
                let (up, round) = (i as f32 / n as f32 * std::f32::consts::PI, k as f32 / n as f32 * std::f32::consts::PI);
                points.push(Vec3::new(up.sin() * round.cos(), up.cos(), up.sin() * round.sin()));
            }
        }
        for i in 0..n {
            for k in 0..2 * n {
                let at = |i: u32, k: u32| i * 2 * n + k % (2 * n);
                triangles.extend([[at(i, k), at(i, k + 1), at(i + 1, k + 1)], [at(i, k), at(i + 1, k + 1), at(i + 1, k)]]);
            }
        }
        triangles.retain(|t| { let [a, b, c] = t.map(|i| points[i as usize]); (b - a).cross(c - a).length() > 1e-6 });
        (points, triangles)
    }

    /// EVERY PIECE HAS A PLACE OF ITS OWN: no texel is claimed by two pieces, nothing lies outside the picture, no triangle is
    /// drawn out to more than twice its size, and the pieces use a fair share of the picture.
    ///
    /// RED 2026-12-23: with the rows closer than they are high, two pieces on one texel.
    #[test]
    fn a_skin_laid_flat_never_covers_itself() {
        let (points, triangles) = ball(24);
        let px = 256;
        let laid = lay(&points, &triangles, px);
        assert_eq!(laid.triangles.len(), triangles.len());
        let mut owner: HashMap<IVec2, u16> = HashMap::new();
        let mut twice = 0;
        for (t, piece) in laid.triangles.iter().zip(&laid.piece) {
            for c in texels(t.map(|i| laid.at[i as usize])) {
                assert!(c.min_element() >= 0 && c.max_element() < px as i32, "{c} is outside");
                if let Some(other) = owner.insert(c, *piece) {
                    assert_eq!(other, *piece, "two pieces at {c}");
                    twice += 1;
                }
            }
        }
        assert!(twice * 200 < owner.len(), "{twice} of {} texels lie under two triangles", owner.len());
        assert!(owner.len() as f32 > 0.3 * (px * px) as f32, "only {} texels used", owner.len());
        for (t, was) in laid.triangles.iter().zip(&triangles) {
            assert_eq!(t.map(|i| laid.of[i as usize]), *was, "the same triangle of the same points");
            let [a, b, c] = was.map(|i| points[i as usize]);
            let [d, e, f] = t.map(|i| laid.at[i as usize]);
            let (on_body, on_picture) = ((b - a).cross(c - a).length(), (e - d).perp_dot(f - d).abs() / (laid.scale * laid.scale));
            assert!(on_picture > 0.5 * on_body && on_picture < 1.02 * on_body, "{on_picture} for {on_body}");
        }
    }

    /// WHAT WINDS OVER ITSELF IS CUT: a ramp of three turns, one over the other and all facing up, is laid out in pieces that do
    /// not lie on each other. The bodies grown so far have no such place, so a fault here showed on none of them.
    ///
    /// RED 2026-12-23 with it left in one piece: 47885 of its 25562 texels lay under two triangles.
    #[test]
    fn a_ramp_that_winds_over_itself_is_cut() {
        const ROUND: u32 = 24;
        let (mut points, mut triangles) = (Vec::new(), Vec::new());
        for i in 0..=3 * ROUND {
            let turn = i as f32 / ROUND as f32 * std::f32::consts::TAU;
            points.extend([0.5, 1.0].map(|r| Vec3::new(r * turn.cos(), turn * 0.05, r * turn.sin())));
        }
        for i in 0..3 * ROUND {
            let a = 2 * i;
            triangles.extend([[a, a + 3, a + 1], [a, a + 2, a + 3]]);
        }
        let laid = lay(&points, &triangles, 256);
        let mut taken: HashSet<IVec2> = HashSet::new();
        let twice = laid.triangles.iter().flat_map(|t| texels(t.map(|i| laid.at[i as usize]))).filter(|c| !taken.insert(*c)).count();
        assert!(twice * 50 < taken.len(), "{twice} of {} texels lie under two triangles", taken.len());
        assert!(laid.ways.len() >= 3, "three turns over each other in {} pieces", laid.ways.len());
    }
}

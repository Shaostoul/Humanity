//! The path over the navigation mesh (crowd navigation rung 1; docs/design/crowd-navigation.md, section 4): the
//! shortest walk there is, found in one search over the rectangles.
//!
//! THE METHOD is Polyanya (Cui, Harabor and Grastien, "Compromise-free Pathfinding on a Navigation Mesh", IJCAI 2017).
//! It keeps no guess of where an opening is passed: it looks through each opening from the last corner on the way, as a
//! person standing there would, and what they see of the next openings is what it looks through next. What lies out of
//! sight is reached round a corner, and only a blocked cell's corner is worth turning at.
//!
//! WHY THE SHORTEST AND NOT A NEARLY SHORTEST ONE (2026-12-24). Until then each rectangle was entered at the middle of
//! its opening (A*) and the row of rectangles pulled tight after (the funnel). A way was up to 45% longer than it had
//! to be, and a person who asked again a step later could be sent back past the gate they were walking to. On the
//! shortest walk the rest of it is the shortest walk from wherever they are, so asking again never turns anybody round.

use super::mesh::NavMesh;
use glam::{DVec2, Vec2};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

/// How near two places are one, in cells: the search works in the mesh's own cells, whose corners are whole numbers.
const EPS: f64 = 1e-6;

/// How near a line between two cells an end of the way is on it, in cells: farther than the world's numbers round it by.
const ON_LINE: f64 = 1e-3;

/// No look before this one.
const NONE: u32 = u32::MAX;

/// The 2D cross product of `a` and `b` (x, z): above 0 when `b` turns counter-clockwise from `a`.
fn cross(a: DVec2, b: DVec2) -> f64 {
    a.x * b.y - a.y * b.x
}

/// A stretch of an opening, looked through from the last corner on the way.
#[derive(Clone, Copy)]
struct Look {
    /// That corner (or the start of the way), and how far it is along the way to it.
    corner: DVec2,
    gone: f64,
    /// The stretch's two ends.
    a: DVec2,
    b: DVec2,
    /// The rectangle it leads into, and the one it leads out of.
    into: u32,
    out_of: u32,
    /// The look this one was seen from.
    came: u32,
}

/// A look still to go through, ordered so the heap pops the shortest way first: `f` is the least the whole way can be.
#[derive(Clone, Copy, PartialEq)]
struct Open {
    f: f64,
    look: u32,
}

impl Eq for Open {}

impl Ord for Open {
    fn cmp(&self, o: &Self) -> Ordering {
        o.f.total_cmp(&self.f).then_with(|| o.look.cmp(&self.look))
    }
}

impl PartialOrd for Open {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

struct Search<'a> {
    mesh: &'a NavMesh,
    to: DVec2,
    looks: Vec<Look>,
    open: BinaryHeap<Open>,
    /// The way to the corner of each look there has been: the same one again is only worth it by a shorter way.
    seen: HashMap<[i64; 7], f64>,
    /// The shortest way found to each corner turned at.
    turned: HashMap<[i64; 2], f64>,
}

/// The shortest walk from `from` to `to` over `mesh`, as its corners, `from` first and `to` last;
/// None when either end is off the walkable floor or no walk joins them.
pub fn find_path(mesh: &NavMesh, from: Vec2, to: Vec2) -> Option<Vec<Vec2>> {
    let start = mesh.poly_at(from)?;
    let goal = mesh.poly_at(to)?;
    if mesh.component(start) != mesh.component(goal) {
        return None;
    }
    if start == goal {
        return Some(vec![from, to]);
    }
    // Where an end stands in the rectangle that holds it. A door's middle often is the very line between two cells: worked
    // out a hair past it, its own rectangle's openings would be seen from behind.
    let cells = |p: Vec2, poly: u32| {
        let c = (p.as_dvec2() - mesh.origin.as_dvec2()) / f64::from(mesh.cell);
        let on = c.round();
        let p = &mesh.polys[poly as usize];
        let (lo, hi) = (DVec2::new(f64::from(p.x0), f64::from(p.z0)), DVec2::new(f64::from(p.x1), f64::from(p.z1)));
        DVec2::select((c - on).abs().cmplt(DVec2::splat(ON_LINE)), on, c).clamp(lo, hi)
    };
    let corner = cells(from, start);
    let mut s = Search { mesh, to: cells(to, goal), looks: Vec::new(), open: BinaryHeap::new(), seen: HashMap::new(), turned: HashMap::new() };
    for l in mesh.links(start) {
        s.look(Look { corner, gone: 0.0, a: l.a.as_dvec2(), b: l.b.as_dvec2(), into: l.to, out_of: start, came: NONE });
    }
    while let Some(Open { look, .. }) = s.open.pop() {
        if s.looks[look as usize].into == goal {
            let mut path = vec![from];
            path.extend(s.corners(look).into_iter().map(|c| mesh.origin + c.as_vec2() * mesh.cell));
            path.push(to);
            path.dedup_by(|q, p| q.distance_squared(*p) < 1e-10);
            return Some(path);
        }
        s.go_through(look);
    }
    None
}

/// How much of an opening is in sight past one edge of a look: from what share of it to what share. `past`: how far past
/// that edge each of the opening's ends lies, above 0 out of sight.
fn in_sight(past: [f64; 2]) -> (f64, f64) {
    let [u, v] = past;
    if u <= EPS && v <= EPS {
        return (0.0, 1.0);
    }
    if u > EPS && v > EPS {
        return (0.0, 0.0);
    }
    let t = (u / (u - v)).clamp(0.0, 1.0);
    if u > v {
        (t, 1.0)
    } else {
        (0.0, t)
    }
}

impl Search<'_> {
    /// Where the shortest line from `corner` through the stretch from `a` to `b` to the end of the way passes it: straight
    /// on, or its nearer end.
    fn passes(&self, corner: DVec2, a: DVec2, b: DVec2) -> DVec2 {
        // The stretch lies along one axis (`k`) of the grid.
        let (k, o) = if a.x == b.x { (1, 0) } else { (0, 1) };
        let (before, after) = ((corner[o] - a[o]).abs(), (self.to[o] - a[o]).abs());
        let at = if before + after < EPS { corner[k] } else { (corner[k] * after + self.to[k] * before) / (before + after) };
        let mut p = a;
        p[k] = at.clamp(a[k].min(b[k]), a[k].max(b[k]));
        p
    }

    /// Put a look with the others, unless it is empty or the same was had by a way no longer.
    fn look(&mut self, l: Look) {
        if l.a.distance(l.b) < EPS {
            return;
        }
        let key = |v: f64| (v * 1e5).round() as i64;
        let id = [key(l.corner.x), key(l.corner.y), key(l.a.x), key(l.a.y), key(l.b.x), key(l.b.y), i64::from(l.into)];
        if self.seen.get(&id).is_some_and(|gone| *gone <= l.gone + EPS) {
            return;
        }
        self.seen.insert(id, l.gone);
        let p = self.passes(l.corner, l.a, l.b);
        self.open.push(Open { f: l.gone + l.corner.distance(p) + p.distance(self.to), look: self.looks.len() as u32 });
        self.looks.push(l);
    }

    /// The way turns at `at`, an end of look `n`'s stretch, and goes on through the stretch from `a` to `b` into `into`.
    fn turn(&mut self, n: u32, at: DVec2, a: DVec2, b: DVec2, into: u32) {
        let corner = at.round();
        if a.distance(b) < EPS || at.distance(corner) > EPS || !self.mesh.blocked_corner(corner.x as u32, corner.y as u32) {
            return;
        }
        let l = self.looks[n as usize];
        let gone = l.gone + l.corner.distance(corner);
        let best = self.turned.entry([corner.x as i64, corner.y as i64]).or_insert(f64::INFINITY);
        if gone > *best + EPS {
            return;
        }
        *best = best.min(gone);
        self.look(Look { corner, gone, a, b, into, out_of: l.into, came: n });
    }

    /// Go through look `n` into its rectangle, and look through every opening on from there.
    fn go_through(&mut self, n: u32) {
        let (mesh, l) = (self.mesh, self.looks[n as usize]);
        // The two edges of what is seen, the left one counter-clockwise of the right.
        let (mut left, mut right) = (l.a - l.corner, l.b - l.corner);
        let wide = cross(right, left);
        if wide < 0.0 {
            std::mem::swap(&mut left, &mut right);
        }
        // Seen edge on, the stretch hides the rectangle, unless the corner is on the rectangle itself: from there all of it
        // is in sight.
        let edge_on = wide.abs() < EPS;
        let p = &mesh.polys[l.into as usize];
        let (lo, hi) = (DVec2::new(f64::from(p.x0), f64::from(p.z0)) - EPS, DVec2::new(f64::from(p.x1), f64::from(p.z1)) + EPS);
        let on_it = l.corner.cmpge(lo).all() && l.corner.cmple(hi).all();
        for link in mesh.links(l.into).iter().filter(|k| k.to != l.out_of) {
            let (a, b) = (link.a.as_dvec2(), link.b.as_dvec2());
            if edge_on {
                if on_it {
                    self.look(Look { a, b, into: link.to, out_of: l.into, came: n, ..l });
                } else {
                    let near = if left.length_squared() < right.length_squared() { left } else { right };
                    self.turn(n, l.corner + near, a, b, link.to);
                }
                continue;
            }
            let (to_a, to_b) = (a - l.corner, b - l.corner);
            let by_left = in_sight([cross(left, to_a), cross(left, to_b)]);
            let by_right = in_sight([-cross(right, to_a), -cross(right, to_b)]);
            let at = |share: f64| a + (b - a) * share;
            let (from, to) = (by_left.0.max(by_right.0), by_left.1.min(by_right.1));
            if to > from {
                self.look(Look { a: at(from), b: at(to), into: link.to, out_of: l.into, came: n, ..l });
            }
            // What is hidden behind an edge is reached round it.
            for (edge, (from, to)) in [(left, by_left), (right, by_right)] {
                self.turn(n, l.corner + edge, a, at(from), link.to);
                self.turn(n, l.corner + edge, at(to), b, link.to);
            }
        }
    }

    /// The corners of the way that comes through look `n` to the end, in the order they are walked, without its two ends.
    fn corners(&self, n: u32) -> Vec<DVec2> {
        let l = self.looks[n as usize];
        let p = self.passes(l.corner, l.a, l.b);
        let mut back = Vec::new();
        if cross(p - l.corner, self.to - l.corner).abs() > EPS {
            back.push(p);
        }
        let mut at = n;
        while at != NONE {
            let l = self.looks[at as usize];
            if back.last() != Some(&l.corner) {
                back.push(l.corner);
            }
            at = l.came;
        }
        // The last is where the way starts.
        back.pop();
        back.reverse();
        back
    }
}

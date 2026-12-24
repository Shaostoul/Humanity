//! THE HARD PARTS OF A MACHINE (alien invasions rung 8b, 2026-12-23; docs/design/alien-invasions.md, section 10): blocks whose edges
//! are cut off, drums and rods, each fixed to one bone, so that nothing of it bends but the frame inside. The cut edges are a
//! part of their own where the plan says so, because that is where paint wears off first, and a machine is known by its edges
//! from further away than by anything else. A crystal (`Block::point`) is hard too: six flat sides that run together to a point.

use std::collections::BTreeMap;

use glam::{Vec2, Vec3};

use super::plan::{look_of, Block};
use super::skin::shell::SHEET;
use super::{drawn, on_side, Frame, Growing, Mesh};

/// How many sides a drum has from near, and from further off; and how large a bolt head is, in body sizes.
const SIDES: (usize, usize) = (18, 9);
const BOLT: f32 = 0.011;
/// How far off its middle the point of a crystal is, as a share of how wide it is: in life hardly one has it in the middle.
const OFF_MIDDLE: f32 = 0.14;

/// One block where it is, in metres.
struct Hewn {
    from: Vec3,
    /// Along it, across it, and up from it; and how long it is.
    along: Vec3,
    across: Vec3,
    up: Vec3,
    long: f32,
    wide: (f32, f32),
    high: (f32, f32),
    cut: f32,
}

impl Hewn {
    fn new(b: &Block, from: Vec3, to: Vec3, size: f32) -> Hewn {
        let along = (to - from).normalize_or(Vec3::Z);
        // Wide is across the body, or up it for one that lies across.
        let x = if along.x.abs() > 0.8 { Vec3::Y } else { Vec3::X };
        let across = (x - along * x.dot(along)).normalize_or(Vec3::Y);
        let times = |v: (f32, f32)| (v.0 * size, v.1 * size);
        Hewn { from, along, across, up: along.cross(across), long: from.distance(to), wide: times(b.wide), high: times(b.high), cut: b.cut * size }
    }

    /// Half as wide and high as it is at the share `t` of the way.
    fn half(&self, t: f32) -> Vec2 {
        let at = |v: (f32, f32)| (v.0 + (v.1 - v.0) * t) * 0.5;
        Vec2::new(at(self.wide), at(self.high))
    }

    fn at(&self, t: f32, p: Vec2) -> Vec3 {
        self.from + self.along * (t * self.long) + self.across * p.x + self.up * p.y
    }

    /// Its outlines, from one end to the other: four, each end drawn in by the cut; or two, with square ends, for a `plain` one.
    fn outlines(&self, plain: bool, of: impl Fn(Vec2) -> Vec<Vec2>) -> Vec<Vec<Vec3>> {
        let e = (self.cut / self.long.max(1e-6)).min(0.45);
        let at = [(0.0, true), (e, false), (1.0 - e, false), (1.0, true)];
        let square = [(0.0, false), (1.0, false)];
        let outline = |(t, end): &(f32, bool)| {
            let (t, end) = (*t, *end);
            let half = self.half(t);
            let half = if end { half - self.cut.min(half.min_element() * 0.8) } else { half };
            of(half).into_iter().map(|p| self.at(t, p)).collect()
        };
        if plain { square.iter().map(outline).collect() } else { at.iter().map(outline).collect() }
    }
}

fn fixed(bone: u16) -> ([u16; 4], [u16; 4]) {
    ([bone, 0, 0, 0], [65535, 0, 0, 0])
}

/// A flat face with these corners, which go round to the left as it is looked at. `on` says where a point is in the picture of its look.
fn flat(mesh: &mut Mesh, corners: &[Vec3], on: impl Fn(Vec3) -> Vec2, bone: u16) {
    let out = (corners[1] - corners[0]).cross(corners[2] - corners[0]).normalize_or(Vec3::Y);
    let (first, by) = (mesh.vertices.len() as u32, fixed(bone));
    for p in corners {
        mesh.point(*p, out, on(*p), by.0, by.1);
    }
    mesh.indices.extend((1..corners.len() as u32 - 1).flat_map(|j| [first, first + j, first + j + 1]));
}

/// A band round it from one outline to the next, smooth, leaning `lean` along it.
fn band(mesh: &mut Mesh, h: &Hewn, (a, b): (&[Vec3], &[Vec3]), lean: f32, on: &impl Fn(Vec3) -> Vec2, bone: u16) {
    let (first, n, by) = (mesh.vertices.len() as u32, a.len(), fixed(bone));
    for ring in [a, b] {
        for k in 0..=n {
            let p = ring[k % n];
            let off = p - h.from;
            let out = (off - h.along * off.dot(h.along)).normalize_or(h.up);
            mesh.point(p, (out + h.along * lean).normalize_or(out), on(p), by.0, by.1);
        }
    }
    mesh.rings(first, 2, n as u32);
}

impl Mesh {
    fn take_in(&mut self, other: Mesh) {
        let first = self.vertices.len() as u32;
        self.vertices.extend(other.vertices);
        self.indices.extend(other.indices.into_iter().map(|i| i + first));
    }
}

impl Growing<'_> {
    /// Every block of it, by what it is of. `plain`: for one seen from further off, with square ends and without its bolts.
    pub(super) fn blocks(&self, parts: &mut BTreeMap<String, Mesh>, plain: bool) {
        let left_out = |b: &&Block| !self.changes.iter().any(|c| c.without.contains(&b.is));
        let all = self.plan.blocks.iter().filter(left_out).chain(self.changes.iter().flat_map(|c| &c.blocks));
        for (n, b) in all.enumerate() {
            let twice = b.both || b.on.contains('.');
            for side in [1.0, -1.0].into_iter().take(if twice { 2 } else { 1 }) {
                let bone = self.bone(&on_side(&b.on, side));
                let f = self.frames[bone];
                // A leg's own frame knows its side.
                let put = |p: [f32; 3]| f.place(if matches!(f, Frame::Leg { .. }) { Vec3::from(p) } else { Vec3::new(p[0] * side, p[1], p[2]) });
                let h = Hewn::new(b, put(b.from), put(b.to), f.size());
                let edge = self.plan.looks.get(look_of(&b.of)).and_then(|l| l.edge.as_deref()).unwrap_or(&b.of);
                // Each lies somewhere else on the picture, so no two have the same scratches.
                let off = Vec2::new(drawn(n as u64, "x"), drawn(n as u64, "y")) * 0.4;
                if b.point > 0.0 {
                    let lean = Vec2::from_angle(drawn(n as u64, "lean") * std::f32::consts::TAU) * OFF_MIDDLE;
                    self.crystal(parts, b, &h, bone as u16, off, lean);
                } else {
                    self.block(parts, (b, edge), &h, bone as u16, off, plain);
                }
            }
        }
    }

    /// Six sides, and as many that meet in its point: the same from near and from far, for there is nothing to leave out.
    fn crystal(&self, parts: &mut BTreeMap<String, Mesh>, b: &Block, h: &Hewn, bone: u16, off: Vec2, lean: Vec2) {
        let size = self.frames[usize::from(bone)].size();
        let on = |p: Vec3| {
            let d = p - h.from;
            off + Vec2::new(d.dot(h.across) + d.dot(h.up) + h.wide.0.max(h.wide.1), d.dot(h.along)) / (size * SHEET) * 0.6
        };
        let around = |t: f32| (0..6).map(|k| h.at(t, Vec2::from_angle(k as f32 / 6.0 * std::f32::consts::TAU) * h.half(t))).collect::<Vec<_>>();
        let (foot, shoulder) = (around(0.0), around(1.0 - b.point));
        let tip = h.at(1.0, lean * Vec2::new(h.wide.1, h.high.1));
        let mut faces = Mesh::default();
        for i in 0..6 {
            let j = (i + 1) % 6;
            flat(&mut faces, &[foot[i], foot[j], shoulder[j], shoulder[i]], on, bone);
            flat(&mut faces, &[shoulder[i], shoulder[j], tip], on, bone);
        }
        let under: Vec<Vec3> = foot.into_iter().rev().collect();
        flat(&mut faces, &under, on, bone);
        parts.entry(b.of.clone()).or_default().take_in(faces);
    }

    fn block(&self, parts: &mut BTreeMap<String, Mesh>, (b, edge): (&Block, &str), h: &Hewn, bone: u16, off: Vec2, plain: bool) {
        let size = self.frames[usize::from(bone)].size();
        let in_picture = |p: Vec2| off + p / (size * SHEET) * 0.6;
        // Round it and along it, or on an end of it across and up.
        let beside = |p: Vec3| {
            let d = p - h.from;
            in_picture(Vec2::new(d.dot(h.across) + d.dot(h.up) + h.wide.0.max(h.wide.1), d.dot(h.along)))
        };
        let end = |p: Vec3| in_picture(Vec2::new((p - h.from).dot(h.across) + h.wide.0.max(h.wide.1), (p - h.from).dot(h.up) + h.high.0.max(h.high.1)));
        let (mut faces, mut edges) = (Mesh::default(), Mesh::default());
        let rings = if b.round {
            let sides = if plain { SIDES.1 } else { SIDES.0 };
            h.outlines(plain, |half| (0..sides).map(|k| Vec2::from_angle(k as f32 / sides as f32 * std::f32::consts::TAU) * half).collect())
        } else {
            h.outlines(plain, |half| {
                let c = h.cut.min(half.min_element() * 0.9);
                let (x, y) = (half.x, half.y);
                [(x - c, -y), (x, c - y), (x, y - c), (x - c, y), (c - x, y), (-x, y - c), (-x, c - y), (c - x, -y)].map(Vec2::from).to_vec()
            })
        };
        let last = rings.len() - 1;
        for s in 0..last {
            let (a, z) = (&rings[s], &rings[s + 1]);
            let side = plain || s == 1;
            if b.round {
                let lean = if side { 0.0 } else if s == 0 { -1.0 } else { 1.0 };
                band(if side { &mut faces } else { &mut edges }, h, (a, z), lean, &beside, bone);
                continue;
            }
            for i in 0..a.len() {
                let j = (i + 1) % a.len();
                // Every other side is a corner that was cut off.
                let to = if side && i % 2 == 1 { &mut faces } else { &mut edges };
                flat(to, &[a[i], a[j], z[j], z[i]], beside, bone);
            }
        }
        let first: Vec<Vec3> = rings[0].iter().rev().copied().collect();
        flat(&mut faces, &first, end, bone);
        flat(&mut faces, &rings[last], end, bone);
        parts.entry(b.of.clone()).or_default().take_in(faces);
        parts.entry(edge.to_string()).or_default().take_in(edges);
        if b.bolts > 0 && !plain {
            let mut heads = Mesh::default();
            self.bolts(&mut heads, b, h, bone, size);
            parts.entry(if self.plan.looks.contains_key("steel") { "steel" } else { edge }.to_string()).or_default().take_in(heads);
        }
    }

    /// Bolt heads along its two sides, near the edges.
    fn bolts(&self, mesh: &mut Mesh, b: &Block, h: &Hewn, bone: u16, size: f32) {
        let (r, by) = (BOLT * size, fixed(bone));
        for i in 0..b.bolts {
            let t = 0.07 + (i as f32 + 0.5) / b.bolts as f32 * 0.86;
            let half = h.half(t);
            let up = half.y - h.cut - 1.6 * r;
            // No room for two of them one over the other.
            if up < r {
                continue;
            }
            for (x, y) in [(1.0, up), (1.0, -up), (-1.0, up), (-1.0, -up)] {
                let out = h.across * x;
                let foot = h.at(t, Vec2::new(half.x * x, y));
                let corner = |k: usize| {
                    let turn = Vec2::from_angle(k as f32 / 6.0 * std::f32::consts::TAU);
                    h.along * turn.x + h.up * (turn.y * x)
                };
                let first = mesh.vertices.len() as u32;
                // Its side, and its top a little smaller.
                for (high, wide) in [(-0.2, 1.0), (0.7, 0.86)] {
                    for k in 0..6 {
                        mesh.point(foot + corner(k) * (r * wide) + out * (r * high), (corner(k) + out * 0.3).normalize(), Vec2::ZERO, by.0, by.1);
                    }
                }
                for k in 0..6 {
                    mesh.point(foot + corner(k) * (r * 0.86) + out * (r * 0.7), out, Vec2::ZERO, by.0, by.1);
                }
                // Seen from outside, the corners go round to the right.
                for k in 0..6 {
                    let j = (k + 1) % 6;
                    mesh.indices.extend([first + j, first + k, first + 6 + k, first + j, first + 6 + k, first + 6 + j]);
                }
                for k in 1..5 {
                    mesh.indices.extend([first + 12, first + 13 + k, first + 12 + k]);
                }
            }
        }
    }
}

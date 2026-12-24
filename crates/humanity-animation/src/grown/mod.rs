//! BODIES GROWN FROM A PLAN (alien invasions rung 6b, 2026-12-23; docs/design/alien-invasions.md, section 10).
//!
//! A species made from parts has no model file, because there is no end of them. Its body is grown: a plan
//! (`data/species/bodies/`) says where the bones are and what flesh lies on them, the species says how large it is, how
//! high it stands and which parts it has, and its code draws the proportions the plan lets vary. The flesh is one smooth
//! field (`field`), so there is no seam at a joint however many legs there are; the field becomes one mesh (`nets`), and
//! each of its points moves with the bones whose flesh it lies on. Teeth, claws, horn and eyes are hard: each is fixed to one bone.
//! So is all of a machine but the frame inside it (`made`).
//!
//! The result is what a file of a person's body gives (`SkinnedModelData`, `Skeleton`), so it is drawn the same way. It
//! takes a moment to grow, so it is made beside the game and never in a frame.

pub mod field;
mod made;
pub mod nets;
pub mod plan;
pub mod skin;
pub mod steps;

use std::collections::{BTreeMap, HashMap};

use glam::{Mat4, Quat, Vec2, Vec3};
use humanity_core::skin_data::{SkinJointData, SkinnedModelData, SkinnedPrimitiveData};
use humanity_core::vertex::SkinnedVertex;

use crate::Skeleton;
use field::{field, Cone};
use nets::{net, volume, Fine, Net};
use plan::{BodyPlan, Change, Flesh, HardKind, LEG_BONES};
use skin::shapes::Row;

/// A cell of the grid the skin is found in, in body sizes: 8,000 points or so on an animal with four legs.
const CELL: f32 = 0.045;
/// The thinnest that cells can hold, as a share of one, from near and from further off: a leg any thinner falls between their
/// corners here and there, and comes off in pieces. Straight between four of them it is 0.71 from each.
const HELD: (f32, f32) = (0.55, 0.72);
/// How large the pattern of a leg's skin is on each of its bones: 1 as on the back.
const LEG_GRAIN: [f32; 4] = [0.75, 0.48, 0.38, 0.32];

/// Which body is wanted.
#[derive(Debug, Clone, PartialEq)]
pub struct Ask {
    /// The side of a cube that weighs what it weighs, metres.
    pub size_m: f32,
    /// How high its hips stand, metres.
    pub hips_m: f32,
    /// The ids of its species' parts.
    pub parts: Vec<String>,
    /// What its proportions are drawn from: its species' code.
    pub code: u64,
}

/// One leg of a grown body, by the places of its bones among the joints.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leg {
    /// Which pair, as the plan lists them, and which side: 1 is its left (+x).
    pub pair: usize,
    pub side: f32,
    /// Hip, knee, ankle, and the ball of the foot, where the toes begin.
    pub joints: [usize; 4],
    /// Where its foot is on the floor when it stands.
    pub foot: Vec3,
    /// Which way its knee points.
    pub pole: Vec3,
    /// How far its hip slides after its foot, forward and back, as a share of how far the foot goes.
    pub glide: f32,
}

/// A body ready to be drawn.
#[derive(Debug, Clone)]
pub struct Grown {
    /// Its feet are on the floor at 0 and it looks along +z. Its parts are named `skin`, `tooth`, `claw`, `horn` and `eye`, and those
    /// of a machine by what its blocks are `of`.
    pub model: SkinnedModelData,
    /// Its bones, none of them turned when it stands.
    pub skeleton: Skeleton,
    pub legs: Vec<Leg>,
    /// The bones of its back, from the hips to the head, those of its tail, and how many bones are not a leg's: they come first.
    pub back: Vec<usize>,
    pub tail: Vec<usize>,
    pub trunk: usize,
    /// How far its back swings from side to side as it goes, radians.
    pub sway: f32,
    /// How high its hips stand, metres.
    pub hips_m: f32,
    /// The box round its chest and belly as it stands, for how it lies when it is down.
    pub barrel: (Vec3, Vec3),
    /// The side of a cube that weighs what it weighs, metres.
    pub size_m: f32,
    /// How much thicker its flesh is than its plan says, so that it weighs what it does.
    pub girth: f32,
    /// What its skin is painted by (`skin`): its flesh, how large the skin's pattern is on each bone, where its eyes are, and
    /// where rows of plates would lie.
    pub flesh: Vec<Cone>,
    pub grain: Vec<f32>,
    pub eyes: Vec<Vec3>,
    pub rows: Vec<Row>,
}

/// Where something is said to be: a bone of the trunk by its place, turn and size, or a part of a leg from one joint to
/// the next, where `y` is the share of it.
#[derive(Debug, Clone, Copy)]
enum Frame {
    Trunk { at: Vec3, turn: Quat, size: f32 },
    Leg { at: Vec3, down: Vec3, fore: Vec3, side: f32, size: f32 },
}

impl Frame {
    fn place(&self, p: Vec3) -> Vec3 {
        match *self {
            Frame::Trunk { at, turn, size } => at + turn * (p * size),
            Frame::Leg { at, down, fore, side, size } => at + down * p.y + Vec3::X * (p.x * side * size) + fore * (p.z * size),
        }
    }

    fn at(&self) -> Vec3 {
        match *self {
            Frame::Trunk { at, .. } | Frame::Leg { at, .. } => at,
        }
    }

    fn size(&self) -> f32 {
        match *self {
            Frame::Trunk { size, .. } | Frame::Leg { size, .. } => size,
        }
    }
}

/// A number from 0 to 1 out of a code and a name: the same for everybody who sees that species.
fn drawn(code: u64, name: &str) -> f32 {
    let mut h = name.bytes().fold(code ^ 0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((h ^ (h >> 31)) >> 40) as f32 / (1_u64 << 24) as f32
}

/// Where the knee is between a hip and an ankle, for an upper leg `a` long and a lower one `b`: out toward `pole`. A leg too
/// short for it is straight.
fn knee(hip: Vec3, ankle: Vec3, a: f32, b: f32, pole: Vec3) -> Vec3 {
    let line = ankle - hip;
    let far = line.length().min((a + b) * 0.999);
    let u = line.normalize_or(Vec3::NEG_Y);
    let along = (a * a - b * b + far * far) / (2.0 * far);
    let out = (a * a - along * along).max(0.0).sqrt();
    hip + u * along + (pole - u * pole.dot(u)).normalize_or(Vec3::Z) * out
}

/// The name of a bone on one side: a leg's on the right has a `~`.
fn on_side(id: &str, side: f32) -> String {
    if side < 0.0 { id.replacen('.', "~.", 1) } else { id.to_string() }
}

struct Growing<'a> {
    plan: &'a BodyPlan,
    changes: Vec<&'a Change>,
    /// Each proportion of this one.
    of: HashMap<&'a str, f32>,
    names: Vec<String>,
    parents: Vec<Option<usize>>,
    frames: Vec<Frame>,
    grain: Vec<f32>,
    legs: Vec<Leg>,
}

impl<'a> Growing<'a> {
    fn new(plan: &'a BodyPlan, ask: &Ask) -> Growing<'a> {
        let changes: Vec<&Change> = ask.parts.iter().filter_map(|p| plan.when.get(p)).collect();
        let of = plan
            .vary
            .iter()
            .map(|(k, (lo, hi))| (k.as_str(), (lo + (hi - lo) * drawn(ask.code, k)) * changes.iter().filter_map(|c| c.set.get(k)).product::<f32>()))
            .collect();
        let mut g = Growing { plan, changes, of, names: Vec::new(), parents: Vec::new(), frames: Vec::new(), grain: Vec::new(), legs: Vec::new() };
        g.bones(ask);
        g
    }

    fn bone(&self, id: &str) -> usize {
        self.names.iter().position(|n| n == id).expect("the plan was checked")
    }

    fn add(&mut self, name: String, under: Option<usize>, frame: Frame, grain: f32) -> usize {
        self.grain.push(grain);
        self.names.push(name);
        self.parents.push(under);
        self.frames.push(frame);
        self.names.len() - 1
    }

    fn bones(&mut self, ask: &Ask) {
        for b in &self.plan.bones {
            let under = (!b.under.is_empty()).then(|| self.bone(&b.under));
            let (at, turn, size) = match under.map(|u| self.frames[u]) {
                Some(f @ Frame::Trunk { turn, size, .. }) => (f.place(Vec3::from(b.at)), turn, size),
                _ => (Vec3::Y * ask.hips_m + Vec3::from(b.at) * ask.size_m, Quat::IDENTITY, ask.size_m),
            };
            let pitch = self.changes.iter().filter_map(|c| c.pitch.get(&b.id)).next_back().copied().unwrap_or(b.pitch);
            let size = b.size_by.iter().fold(size, |s, (k, by)| s * (1.0 + (self.of[k.as_str()] - 1.0) * by));
            self.add(b.id.clone(), under, Frame::Trunk { at, turn: turn * Quat::from_rotation_x(pitch.to_radians()), size }, b.grain);
        }
        for (pair, l) in self.plan.legs.iter().enumerate() {
            for side in [1.0, -1.0] {
                let on = self.bone(&l.on);
                let across = |p: [f32; 3]| Vec3::new(p[0] * side, p[1], p[2]);
                let hip = self.frames[on].place(across(l.hip));
                let foot = Vec3::new(l.foot.0 * ask.size_m * side, 0.0, hip.z + l.foot.1 * ask.size_m);
                let above = |(up, ahead): (f32, f32)| foot + Vec3::new(0.0, up, ahead) * ask.hips_m;
                let (ankle, ball) = (above(l.ankle), above(l.ball));
                let knee = knee(hip, ankle, l.upper * ask.hips_m, l.lower * ask.hips_m, across(l.knee));
                let mut joints = [0; 4];
                let mut under = on;
                for (k, (a, b)) in [(hip, knee), (knee, ankle), (ankle, ball), (ball, foot)].into_iter().enumerate() {
                    let down = b - a;
                    let u = down.normalize_or(Vec3::NEG_Y);
                    let fore = (Vec3::Z - u * u.z).normalize_or(Vec3::Z);
                    let name = on_side(&format!("{}.{}", l.id, LEG_BONES[k]), side);
                    under = self.add(name, Some(under), Frame::Leg { at: a, down, fore, side, size: ask.size_m }, LEG_GRAIN[k]);
                    joints[k] = under;
                }
                self.legs.push(Leg { pair, side, joints, foot, pole: across(l.knee), glide: l.glide });
            }
        }
    }

    /// A piece of flesh on one side, at `girth` times its thickness.
    fn piece(&self, f: &Flesh, side: f32, girth: f32) -> Cone {
        let to_on = if f.to_on.is_empty() { &f.on } else { &f.to_on };
        let (a, b) = (self.bone(&on_side(&f.on, side)), self.bone(&on_side(to_on, side)));
        let (mut from, mut to, mut thick) = (Vec3::from(f.from), Vec3::from(f.to), girth);
        for (k, by) in &f.by {
            let more = self.of[k.as_str()] - 1.0;
            from += Vec3::from(by.from) * more;
            to += Vec3::from(by.to) * more;
            thick *= 1.0 + by.thick * more;
        }
        // A leg's own frame knows its side.
        let put = |bone: usize, p: Vec3| match self.frames[bone] {
            Frame::Trunk { .. } => self.frames[bone].place(Vec3::new(p.x * side, p.y, p.z)),
            Frame::Leg { .. } => self.frames[bone].place(p),
        };
        let (sa, sb) = (self.frames[a].size(), self.frames[b].size());
        Cone::new(put(a, from), put(b, to), (f.r.0 * sa * thick, f.r.1 * sb * thick), f.flat, f.soft * (sa + sb) * 0.5, (a as u16, b as u16))
    }

    /// How big a leg's toes are, and how long its claws.
    fn toes(&self, t: &plan::Toes) -> (f32, f32) {
        self.changes.iter().filter_map(|c| c.toes.get(&t.leg)).next_back().copied().unwrap_or((t.big, t.claw))
    }

    fn cones(&self, girth: f32) -> Vec<Cone> {
        let mut all = Vec::new();
        for f in self.plan.flesh.iter().chain(self.changes.iter().flat_map(|c| &c.flesh)) {
            let twice = f.both || f.on.contains('.') || f.to_on.contains('.');
            all.extend([1.0, -1.0].into_iter().take(if twice { 2 } else { 1 }).map(|side| self.piece(f, side, girth)));
        }
        for leg in &self.legs {
            let t = self.toes_of(leg);
            let (big, _) = self.toes(t);
            let (bone, s) = (leg.joints[3] as u16, self.frames[leg.joints[3]].size());
            let ball = self.frames[leg.joints[3]].at();
            let mut add = |a: Vec3, b: Vec3, r: (f32, f32), flat: f32, soft: f32| {
                all.push(Cone::new(a, b, (r.0 * s * big * girth, r.1 * s * big * girth), flat, soft * s, (bone, bone)));
            };
            for toe in self.each_toe(leg, t, big) {
                add(ball + toe.root * s, leg.foot + toe.knuckle * s, (0.036, 0.030), 1.0, 0.022);
                add(leg.foot + toe.knuckle * s, leg.foot + toe.tip * s, (0.030, 0.026), 1.0, 0.015);
            }
            add(leg.foot + Vec3::new(0.0, 0.036 * big, -0.018) * s, leg.foot + Vec3::new(0.0, 0.034 * big, 0.065 * big) * s, (0.044, 0.046), 1.3, 0.03);
        }
        all
    }

    fn toes_of(&self, leg: &Leg) -> &'a plan::Toes {
        self.plan.toes.iter().find(|t| t.leg == self.plan.legs[leg.pair].id).expect("the plan was checked")
    }

    fn each_toe(&self, leg: &Leg, t: &'a plan::Toes, big: f32) -> impl Iterator<Item = Toe> + 'a {
        let side = leg.side;
        t.each.iter().map(move |&(out, ahead)| {
            let (x, z) = (out * side * big, ahead * big);
            Toe {
                root: Vec3::new(x * 0.032, -0.02, 0.015),
                knuckle: Vec3::new(x * 0.046, 0.052 * big, z * 0.72),
                tip: Vec3::new(x * 0.052, 0.027 * big, z),
                turned: x,
            }
        })
    }

    /// The girth at which it weighs what a body of its size weighs: as much as water.
    fn girth(&self, ask: &Ask) -> f32 {
        if self.plan.made {
            return 1.0;
        }
        let (mut lo, mut hi) = (0.5, 1.8);
        for _ in 0..9 {
            let g = (lo + hi) * 0.5;
            if volume(&self.cones(g), ask.size_m * CELL * 1.5) > ask.size_m.powi(3) {
                hi = g;
            } else {
                lo = g;
            }
        }
        (lo + hi) * 0.5
    }

    fn fine(&self, ask: &Ask) -> Vec<Fine> {
        let faces = self.plan.fine.iter().map(|f| {
            let b = self.frames[self.bone(&f.on)];
            Fine { at: b.place(Vec3::from(f.at)), r: f.r * b.size(), by: f.by }
        });
        let feet = self.legs.iter().map(|l| Fine { at: l.foot + Vec3::new(0.0, 0.05, 0.10) * ask.size_m, r: 0.24 * ask.size_m, by: 0.45 });
        faces.chain(feet).collect()
    }

    /// Everything hard on it but its eyes.
    fn hard(&self, parts: &mut Parts) {
        let none = |k: HardKind| self.changes.iter().any(|c| c.no.contains(&k));
        let given = self.plan.hard.iter().filter(|h| !none(h.kind)).chain(self.changes.iter().flat_map(|c| &c.hard));
        for h in given {
            let bone = self.bone(&h.on);
            let f = self.frames[bone];
            for side in [1.0, -1.0].into_iter().take(if h.both { 2 } else { 1 }) {
                let at = |p: Vec3| f.place(Vec3::new(p.x * side, p.y, p.z));
                let (a, to) = (Vec3::from(h.at), Vec3::from(h.to));
                let r = |t: f32| (h.r.0 + (h.r.1 - h.r.0) * t) * f.size();
                let path = [0.0, 0.4, 0.75, 1.0].map(|t| (at(a + to * t), r(t)));
                parts.of(h.kind).tube(&path, h.flat, bone as u16);
            }
        }
        if none(HardKind::Claw) {
            return;
        }
        for leg in &self.legs {
            let t = self.toes_of(leg);
            let (big, claw) = self.toes(t);
            let (bone, s) = (leg.joints[3], self.frames[leg.joints[3]].size());
            for toe in self.each_toe(leg, t, big) {
                // A long claw lies flatter, so its point clears the floor.
                let (first, last) = if claw > 0.1 { (-0.10, -0.5) } else { (-0.34, -0.75) };
                let root = leg.foot + (toe.tip + Vec3::new(0.0, 0.006, 0.008)) * s;
                let bend = root + Vec3::new(toe.turned * 0.08, first, 1.0).normalize() * (claw * 0.55 * s);
                let end = bend + Vec3::new(toe.turned * 0.05, last, 1.0).normalize() * (claw * 0.5 * s);
                parts.of(HardKind::Claw).tube(&[(root, 0.017 * big * s), (bend, 0.0125 * big * s), (end, 0.002 * s)], 1.0, bone as u16);
            }
        }
    }

    /// Rows of plates, for a skin that has them.
    fn rows(&self, s: f32) -> Vec<Row> {
        let mut all = Vec::new();
        for r in &self.plan.plates {
            let to_on = if r.to_on.is_empty() { &r.on } else { &r.to_on };
            let leg = r.on.contains('.');
            for side in [1.0, -1.0].into_iter().take(if leg { 2 } else { 1 }) {
                let (a, b) = (self.bone(&on_side(&r.on, side)), self.bone(&on_side(to_on, side)));
                let (from, to) = (self.frames[a].place(Vec3::from(r.from)), self.frames[b].place(Vec3::from(r.to)));
                // What is between two bones goes with the one the other hangs on.
                let bone = if self.parents[a] == Some(b) { b } else { a };
                all.push(Row {
                    from,
                    to,
                    toward: Vec3::new(r.toward[0] * side, r.toward[1], r.toward[2]),
                    bone: bone as u16,
                    plates: r.plates,
                    shields: r.shields,
                    round: r.round.to_radians(),
                    lift: r.lift * s,
                    leg: self.legs.iter().position(|l| l.joints.contains(&a)),
                });
            }
        }
        all
    }

    /// Where its eyes are, how large, and on which bone.
    fn eyes(&self, cones: &[Cone]) -> Vec<(Vec3, f32, u16)> {
        let mut all = Vec::new();
        for e in &self.plan.eyes {
            let bone = self.bone(&e.on);
            let Frame::Trunk { turn, size, .. } = self.frames[bone] else { continue };
            for side in [1.0, -1.0] {
                let out = turn * Vec3::new(e.out[0] * side, e.out[1], e.out[2]).normalize_or(Vec3::X);
                let mut at = self.frames[bone].place(Vec3::new(e.from[0] * side, e.from[1], e.from[2]));
                for _ in 0..200 {
                    if field(cones, at) >= 0.0 {
                        break;
                    }
                    at += out * (0.004 * size);
                }
                all.push((at - out * (e.r * e.sunk * size), e.r * size, bone as u16));
            }
        }
        all
    }

    /// It all together.
    fn grown(self, ask: &Ask, model: SkinnedModelData, girth: f32, flesh: Vec<Cone>, eyes: Vec<Vec3>) -> Grown {
        let trunk = self.plan.bones.len();
        let head = self.bone(self.plan.eyes.first().map_or(&self.plan.head, |e| &e.on));
        let mut back = vec![head];
        while let Some(p) = self.parents[back[0]] {
            back.insert(0, p);
        }
        let mut tail: Vec<usize> = Vec::new();
        while let Some(next) = (0..trunk).find(|j| self.parents[*j] == Some(tail.last().copied().unwrap_or(back[0])) && !back.contains(j)) {
            tail.push(next);
        }
        let skeleton = self.skeleton(&self.plan.id);
        let of_it = |b: u16| back[..back.len() - 1].contains(&usize::from(b));
        let round = |(lo, hi): (Vec3, Vec3), c: &Cone| (lo.min(c.lo), hi.max(c.hi));
        let barrel = flesh.iter().filter(|c| of_it(c.bones.0) && of_it(c.bones.1)).fold((Vec3::MAX, Vec3::MIN), round);
        let (rows, sway) = (self.rows(ask.size_m), self.plan.sway.to_radians());
        Grown { barrel, model, skeleton, back, tail, trunk, sway, hips_m: ask.hips_m, size_m: ask.size_m, girth, flesh, eyes, rows, grain: self.grain, legs: self.legs }
    }

    fn skeleton(&self, id: &str) -> Skeleton {
        let at: Vec<Vec3> = self.frames.iter().map(Frame::at).collect();
        let n = at.len();
        let rest = (0..n).map(|j| crate::Trs { t: at[j] - self.parents[j].map_or(Vec3::ZERO, |p| at[p]), ..crate::Trs::IDENTITY }).collect();
        Skeleton {
            rig: id.to_string(),
            names: self.names.clone(),
            parents: self.parents.clone(),
            rest,
            inverse_bind: at.iter().map(|p| Mat4::from_translation(-*p)).collect(),
            outer: vec![Mat4::IDENTITY; n],
            // Each bone was put after the one it hangs on.
            order: (0..n).collect(),
            roles: vec![None; n],
            joint_of_role: Vec::new(),
            rest_model: at.iter().map(|p| Mat4::from_translation(*p)).collect(),
        }
    }
}

/// One toe of a foot, from the ball of it or from where it stands, in body sizes.
struct Toe {
    root: Vec3,
    knuckle: Vec3,
    tip: Vec3,
    turned: f32,
}

/// The meshes of a body, by what they are made of.
#[derive(Default)]
struct Parts {
    skin: Mesh,
    tooth: Mesh,
    claw: Mesh,
    horn: Mesh,
    eye: Mesh,
    /// A machine's, by what they are of.
    blocks: BTreeMap<String, Mesh>,
}

impl Parts {
    fn of(&mut self, kind: HardKind) -> &mut Mesh {
        match kind {
            HardKind::Tooth => &mut self.tooth,
            HardKind::Claw => &mut self.claw,
            HardKind::Horn => &mut self.horn,
        }
    }
}

#[derive(Default)]
struct Mesh {
    vertices: Vec<SkinnedVertex>,
    indices: Vec<u32>,
}

impl Mesh {
    fn point(&mut self, at: Vec3, out: Vec3, uv: Vec2, joints: [u16; 4], weights: [u16; 4]) {
        self.vertices.push(SkinnedVertex { position: at.to_array(), normal: out.to_array(), uv: uv.to_array(), joints, weights });
    }

    /// Rings joined into a grid, `sides` round, the last closed to a point.
    fn rings(&mut self, first: u32, rings: u32, sides: u32) {
        for r in 0..rings - 1 {
            for k in 0..sides {
                let (a, b) = (first + r * (sides + 1) + k, first + (r + 1) * (sides + 1) + k);
                self.indices.extend([a, a + 1, b + 1, a, b + 1, b]);
            }
        }
    }

    /// A tooth, a claw or a horn: round a path, thinner toward its end. Its root is inside the flesh, so it is left open.
    fn tube(&mut self, path: &[(Vec3, f32)], flat: f32, bone: u16) {
        const SIDES: u32 = 8;
        let first = self.vertices.len() as u32;
        let along = |i: usize| (path[(i + 1).min(path.len() - 1)].0 - path[i.saturating_sub(1)].0).normalize_or(Vec3::Z);
        let fixed = ([bone, 0, 0, 0], [65535, 0, 0, 0]);
        for (i, &(at, r)) in path.iter().enumerate() {
            let d = along(i);
            // Across the body as near as the path lets it be, so that `flat` widens it across.
            let u = (Vec3::X - d * d.x).normalize_or(Vec3::Y);
            let v = d.cross(u);
            for k in 0..=SIDES {
                let (sin, cos) = (k as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
                let out = (u * cos / flat + v * sin).normalize_or(d);
                self.point(at + u * (cos * r * flat) + v * (sin * r), out, Vec2::new(k as f32 / SIDES as f32, i as f32), fixed.0, fixed.1);
            }
        }
        // The end, drawn in to one point.
        let (end, r) = path[path.len() - 1];
        let d = along(path.len() - 1);
        for k in 0..=SIDES {
            self.point(end + d * r * 0.5, d, Vec2::new(k as f32 / SIDES as f32, path.len() as f32), fixed.0, fixed.1);
        }
        self.rings(first, path.len() as u32 + 1, SIDES);
    }

    fn ball(&mut self, at: Vec3, r: f32, bone: u16) {
        const SIDES: u32 = 10;
        const RINGS: u32 = 7;
        let first = self.vertices.len() as u32;
        for i in 0..RINGS {
            let (up, round) = (i as f32 / (RINGS - 1) as f32 * std::f32::consts::PI).sin_cos();
            for k in 0..=SIDES {
                let (sin, cos) = (k as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
                let out = Vec3::new(up * cos, up * sin, round);
                self.point(at + out * r, out, Vec2::new(k as f32 / SIDES as f32, i as f32 / (RINGS - 1) as f32), [bone, 0, 0, 0], [65535, 0, 0, 0]);
            }
        }
        // Its rings run from the front to the back, so they wind the other way round from a tube's.
        let from = self.indices.len();
        self.rings(first, RINGS, SIDES);
        self.indices[from..].chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
    }

    /// Give the points from `first` on the way out that their triangles face.
    fn face_out(&mut self, first: usize) {
        let mut out = vec![Vec3::ZERO; self.vertices.len() - first];
        for t in self.indices.chunks_exact(3).filter(|t| t[0] as usize >= first) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(self.vertices[i as usize].position));
            t.iter().for_each(|i| out[*i as usize - first] += (b - a).cross(c - a));
        }
        for (v, out) in self.vertices[first..].iter_mut().zip(out) {
            v.normal = out.normalize_or(Vec3::Y).to_array();
        }
    }

    fn primitive(self, material: &str) -> SkinnedPrimitiveData {
        SkinnedPrimitiveData { material: material.into(), vertices: self.vertices, indices: self.indices, morphs: Vec::new() }
    }
}

/// How much each bone moves a point of the skin: the flesh it lies on, and what is nearly as near.
fn bones_of(cones: &[&Cone], p: Vec3) -> ([u16; 4], [u16; 4]) {
    let away: Vec<(f32, f32)> = cones.iter().map(|c| c.away(p)).collect();
    let nearest = away.iter().map(|a| a.0).fold(f32::MAX, f32::min);
    let mut by: Vec<(u16, f32)> = Vec::new();
    let mut give = |bone: u16, w: f32| match by.iter_mut().find(|b| b.0 == bone) {
        Some(b) => b.1 += w,
        None => by.push((bone, w)),
    };
    for (c, (d, t)) in cones.iter().zip(away) {
        let w = (1.0 - (d - nearest) / c.softness()).max(0.0);
        give(c.bones.0, w * w * (1.0 - t));
        give(c.bones.1, w * w * t);
    }
    by.retain(|b| b.1 > 0.0);
    by.sort_by(|a, b| b.1.total_cmp(&a.1));
    by.truncate(4);
    let all: f32 = by.iter().map(|b| b.1).sum();
    let (mut joints, mut weights) = ([0; 4], [0_u16; 4]);
    for (i, (bone, w)) in by.iter().enumerate() {
        joints[i] = *bone;
        weights[i] = (w / all * 65535.0) as u16;
    }
    // What rounding left goes to the first, so that they come to the whole.
    weights[0] += 65535 - weights.iter().sum::<u16>();
    (joints, weights)
}

fn skin_of(net: Net, size: f32) -> Mesh {
    let mut skin = Mesh::default();
    for ((p, out), near) in net.at.iter().zip(&net.out).zip(&net.near) {
        let (joints, weights) = bones_of(near, *p);
        skin.point(*p, *out, Vec2::new(p.z, p.y) / size, joints, weights);
    }
    skin.indices = net.triangles.into_iter().flatten().collect();
    skin
}

/// The body that is asked for, as it is seen from near. It takes a second or so: call it beside the game.
pub fn grow(plan: &BodyPlan, ask: &Ask) -> Grown {
    grow_with(plan, ask, 1.0, None)
}

/// The same with cells `coarse` times as large, for one that is seen from further off. `girth`: what the same body had when it
/// was grown before (`Grown::girth`), which takes most of the time to find.
pub fn grow_with(plan: &BodyPlan, ask: &Ask, coarse: f32, girth: Option<f32>) -> Grown {
    let g = Growing::new(plan, ask);
    let girth = girth.unwrap_or_else(|| g.girth(ask));
    let cones = g.cones(girth);
    let cell = ask.size_m * CELL * coarse;
    let least = cell * if coarse > 1.0 { HELD.1 } else { HELD.0 };
    let held: Vec<Cone> = cones.iter().map(|c| c.no_thinner(least)).collect();
    let mut parts = Parts { skin: skin_of(net(&held, cell, &g.fine(ask)), ask.size_m), ..Default::default() };
    g.hard(&mut parts);
    let eyes = g.eyes(&cones);
    for (at, r, bone) in &eyes {
        parts.eye.ball(*at, *r, *bone);
    }
    g.blocks(&mut parts.blocks, coarse > 1.0);
    let skeleton = g.skeleton(&plan.id);
    let joints = (0..skeleton.joint_count())
        .map(|j| SkinJointData {
            name: skeleton.names[j].clone(),
            parent: skeleton.parents[j],
            translation: skeleton.rest[j].t.to_array(),
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0; 3],
            inverse_bind: skeleton.inverse_bind[j].to_cols_array_2d(),
            outer: None,
        })
        .collect();
    let Parts { skin, tooth, claw, horn, eye, blocks } = parts;
    let primitives = [(skin, "skin"), (tooth, "tooth"), (claw, "claw"), (horn, "horn"), (eye, "eye")]
        .into_iter()
        .map(|(m, name)| (m, name.to_string()))
        .chain(blocks.into_iter().map(|(name, m)| (m, name)))
        .filter(|(m, _)| !m.indices.is_empty())
        .map(|(m, name)| m.primitive(&name))
        .collect();
    g.grown(ask, SkinnedModelData { joints, primitives, ..Default::default() }, girth, cones, eyes.iter().map(|e| e.0).collect())
}

#[cfg(test)]
mod tests;

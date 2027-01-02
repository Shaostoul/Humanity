//! CLOTHES THAT MOVE (docs/design/bodies-from-bones.md, "Clothes that move").
//!
//! Cloth went with the bones under it as if it were painted on. Now a couple of hundred points of what somebody wears, wherever
//! it stands off the skin, move by themselves: each is pulled to where the body would have it, late and a little past it, held
//! by the points round it, never into the body and no further out than the cloth is wide there. The cloth between them goes with
//! the nearest four. Where cloth goes round both legs, a skirt or a coat, its front lies on the leg that is further forward and
//! its back on the other one (`lead`), and a leg that would still come through pushes it out (`Limb`): made, its middle goes
//! with both legs by halves, and the leading knee came out of it in every stride.
//!
//! (A most distance and a stop behind each point, in place of finding where cloth meets body, is how games
//! dress their people: Müller and Chentanez, "Wrinkle Meshes", 2010, hold their cloth to its body the same way.)
//!
//! As with hair (`hair_moves`) the graphics card takes the points for joints, after the body's, the face's and the hair's.

use glam::{Mat4, Vec3};
use humanity_core::skin_data::SkinnedModelData;
use serde::Deserialize;

/// `data/characters/cloth.ron`, which says what each number does.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ClothMoves {
    pub on: bool,
    pub from_mm: f32,
    pub apart_mm: f32,
    pub most: u32,
    pub swing: f32,
    pub most_mm: f32,
    pub held: (f32, f32),
    pub rub: f32,
    pub air: f32,
    pub stir: f32,
    pub lead: f32,
    pub leg_mm: f32,
}

impl ClothMoves {
    pub fn read(text: &str) -> Result<Self, String> {
        let r: Self = crate::parse_ron(text, "data/characters/cloth.ron")?;
        for (what, v, lo, hi) in [
            ("from_mm", r.from_mm, 1.0, 200.0),
            ("apart_mm", r.apart_mm, 10.0, 300.0),
            ("most", r.most as f32, 0.0, 2000.0),
            ("swing", r.swing, 0.0, 10.0),
            ("most_mm", r.most_mm, 0.0, 500.0),
            ("held", r.held.0, 0.5, 100.0),
            ("held, 10 cm off", r.held.1, 0.5, 100.0),
            ("rub", r.rub, 0.0, 3.0),
            ("air", r.air, 0.0, 20.0),
            ("stir", r.stir, 0.0, 5.0),
            ("lead", r.lead, 0.0, 1.0),
            ("leg_mm", r.leg_mm, 0.0, 50.0),
        ] {
            if !(lo..=hi).contains(&v) {
                return Err(format!("data/characters/cloth.ron: {what} is {v}; it goes from {lo} to {hi}"));
            }
        }
        Ok(r)
    }
}

/// A step of time is no longer than this, seconds, and no frame is worth more than so many.
const STEP_S: f32 = 1.0 / 90.0;
const MOST_STEPS: u32 = 9;
/// Whoever goes further than this in a frame was moved, metres.
const JUMP_M: f32 = 0.6;

/// A leg pushes cloth no further than this, metres.
const PUSH_M: f32 = 0.4;

/// The legs are as far apart as makes the front go with the one and the back with the other when a knee is this much further forward than the other,
/// as a share of the thigh's length.
const APART: f32 = 0.5;

/// What of somebody's clothes goes round both legs (`round`: primitives), and what it goes round: the hips' joint, each joint of the left leg with the
/// right one's same, and the two thighs and shins, left first, each its joint, all the joints that carry it and its two ends as made.
#[derive(Debug, Clone, Default)]
pub struct Legs {
    pub round: Vec<usize>,
    pub hips: usize,
    pub pairs: Vec<(u16, u16)>,
    pub parts: Vec<(usize, Vec<usize>, [Vec3; 2])>,
}

/// A thigh or a shin under cloth that goes round both legs: the joint it goes with, its two ends as made, and how thick it and what is worn on it are,
/// at five places from the first end to the second and in eight directions round it (from `side`, a way across it), metres.
#[derive(Debug, Clone)]
pub struct Limb {
    joint: usize,
    ends: [Vec3; 2],
    side: Vec3,
    thick: [[f32; 8]; 5],
    /// The thickest of them.
    most: f32,
}

impl Limb {
    /// From `from` to `to`, as thick as what `model` draws on the joints `of`, apart from the primitives `round`. None where nothing is drawn.
    fn new(model: &SkinnedModelData, round: &[usize], (joint, of): (usize, &[usize]), ends: [Vec3; 2]) -> Option<Self> {
        let along = (ends[1] - ends[0]).normalize_or_zero();
        let side = (Vec3::Z - along * along.z).normalize_or_zero();
        let mut l = Self { joint, ends, side, thick: [[0.0; 8]; 5], most: 0.0 };
        let long = ends[0].distance(ends[1]);
        if long < 0.05 || side == Vec3::ZERO {
            return None;
        }
        let prims = model.primitives.iter().enumerate().filter(|(k, _)| !round.contains(k)).map(|(_, p)| p);
        for v in prims.flat_map(|p| &p.vertices) {
            if v.joints.iter().zip(v.weights).filter(|(j, _)| of.contains(&(**j as usize))).map(|(_, w)| u32::from(w)).sum::<u32>() > 32767 {
                let p = Vec3::from(v.position) - ends[0];
                let (t, across) = (p.dot(along) / long, p - along * p.dot(along));
                if (0.0..=1.0).contains(&t) {
                    let (r, c) = ((t * 4.0).round() as usize, l.turn(along, across).round() as usize % 8);
                    l.thick[r][c] = l.thick[r][c].max(across.length());
                }
            }
        }
        // (Where nothing was drawn, as thick as round it.)
        let all: Vec<f32> = l.thick.iter().flatten().copied().filter(|t| *t > 0.0).collect();
        let mean = all.iter().sum::<f32>() / all.len().max(1) as f32;
        l.thick.iter_mut().flatten().filter(|t| **t == 0.0).for_each(|t| *t = mean);
        l.most = all.iter().copied().fold(0.0, f32::max);
        (all.len() >= 8).then_some(l)
    }

    /// How far round it `across` points, in eighths.
    fn turn(&self, along: Vec3, across: Vec3) -> f32 {
        (across.dot(along.cross(self.side)).atan2(across.dot(self.side)) / std::f32::consts::TAU).rem_euclid(1.0) * 8.0
    }

    /// How thick it is at `t` of its length, `turn` eighths round.
    fn at(&self, t: f32, turn: f32) -> f32 {
        let (row, c) = (t.clamp(0.0, 1.0) * 4.0, turn.floor() as usize % 8);
        let (r, k) = ((row as usize).min(3), turn.fract());
        let of = |r: usize| self.thick[r][c] * (1.0 - k) + self.thick[r][(c + 1) % 8] * k;
        of(r) + (of(r + 1) - of(r)) * (row - r as f32)
    }

    /// How far cloth at `p` has to go along `out` so that this limb is `off` inside it, all as made: 0 where it is already.
    fn push(&self, p: Vec3, out: Vec3, off: f32) -> f32 {
        let (long, along) = (self.ends[0].distance(self.ends[1]), (self.ends[1] - self.ends[0]).normalize());
        let (from, o) = (p - self.ends[0], out - along * out.dot(along));
        let (w, oo) = (from - along * from.dot(along), o.length_squared());
        if w.length_squared() > (self.most + off).powi(2) {
            return 0.0;
        }
        let mut by = 0.0;
        // (How thick it is depends on where the way out leaves it, so it is looked for again from there.)
        for _ in 0..3 {
            let here = from + out * by;
            let t = here.dot(along) / long;
            let past = (t - t.clamp(0.0, 1.0)) * long;
            let r = self.at(t, self.turn(along, here - along * here.dot(along))) + off;
            let (b, left) = (w.dot(o), r * r - past * past);
            let inside = b * b - oo * (w.length_squared() - left);
            if oo < 0.05 || left <= 0.0 || inside <= 0.0 {
                return 0.0;
            }
            by = (inside.sqrt() - b) / oo;
            if by <= 0.0 {
                return 0.0;
            }
        }
        by.min(PUSH_M)
    }
}

/// A point of cloth that moves by itself, as made.
#[derive(Debug, Clone, Copy)]
struct Point {
    at: Vec3,
    /// Out of the body there.
    out: Vec3,
    joints: [u16; 4],
    shares: [f32; 4],
    /// How far it may swing, and how far of that toward the body, metres.
    most: f32,
    room: f32,
    /// How strongly it is held, 1 over seconds squared.
    held: f32,
    /// On cloth that goes round both legs: the way out from between them, and nothing on other cloth.
    round: Option<Vec3>,
    /// How far it goes with the leg before (1, the front) or the one behind (-1, the back): not at all at the hips, where a thigh that swings forward
    /// would lift it into a fold, and all the way two thirds down the thigh.
    lies: f32,
}

/// What of somebody's clothes moves, made with their mesh.
#[derive(Debug, Clone)]
pub struct ClothRig {
    points: Vec<Point>,
    /// Neighbours in the cloth.
    pairs: Vec<(u16, u16)>,
    /// The legs under what goes round both: their parts, which joint of the one is which of the other, and the hips'.
    limbs: Vec<Limb>,
    legs: Vec<(u16, u16)>,
    hips: usize,
    /// How far cloth stays off them, metres, and how much of the front goes with the leg before.
    off: f32,
    share: f32,
    /// The first of its joints.
    pub first: usize,
}

impl ClothRig {
    /// The points of the primitives that `cloth` names, and those primitives' own points hung on them. `over` tells how far off
    /// the skin a place is and which way out is there. `legs`: what of it goes round both legs.
    pub fn new(model: &mut SkinnedModelData, def: &ClothMoves, first: usize, cloth: &[usize], over: impl Fn(Vec3) -> Option<(f32, Vec3)>, legs: &Legs) -> Option<Self> {
        let Legs { round, hips, pairs: two, parts } = legs;
        let limbs: Vec<Limb> = if round.is_empty() { Vec::new() } else { parts.iter().filter_map(|(j, of, ends)| Limb::new(model, round, (*j, of), *ends)).collect() };
        // (Not without all four of them.)
        let limbs = if limbs.len() == 4 { limbs } else { Vec::new() };
        let on_legs = |v: &humanity_core::vertex::SkinnedVertex| v.joints.iter().zip(v.weights).any(|(&j, w)| w > 0 && parts.iter().any(|(_, of, _)| of.contains(&(j as usize))));
        let middle = parts.iter().flat_map(|(_, _, e)| e).sum::<Vec3>() / (parts.len() * 2).max(1) as f32;
        let down = |y: f32| {
            let t = parts.first().map_or(0.0, |(_, _, [hip, knee])| ((hip.y - y) / (0.67 * (hip.y - knee.y)).max(0.01)).clamp(0.0, 1.0));
            t * t * (3.0 - 2.0 * t)
        };
        // The way out from between the legs, for what goes round both of them. (The skin next to it may be the inside of a thigh.)
        let way = |p: usize, v: &humanity_core::vertex::SkinnedVertex| -> Option<Vec3> {
            (!limbs.is_empty() && round.contains(&p) && on_legs(v)).then(|| Vec3::new(v.position[0] - middle.x, 0.0, v.position[2] - middle.z).normalize_or(Vec3::Z))
        };
        let (from, apart) = (def.from_mm * 0.001, def.apart_mm * 0.001);
        // Every loose point of the cloth.
        let mut loose: Vec<(usize, usize, Vec3, Vec3, f32)> = Vec::new();
        for &p in cloth {
            for (i, v) in model.primitives[p].vertices.iter().enumerate() {
                let at = Vec3::from(v.position);
                // (What is so far from the skin that none is found near is a wide hem.)
                let (off, out) = over(at).unwrap_or((0.1, Vec3::from(v.normal)));
                // (Round both legs it is loose wherever it is on them: a raised thigh comes through where it lay on it.)
                let way = way(p, v);
                if (off >= from || way.is_some()) && v.joints.iter().zip(v.weights).all(|(&j, w)| w == 0 || (j as usize) < first) {
                    loose.push((p, i, at, way.unwrap_or(out.normalize_or(Vec3::from(v.normal))), off));
                }
            }
        }
        if loose.len() < 8 || def.most == 0 {
            return None;
        }
        // The loosest first, then each time the one furthest from all that are chosen. (Two sides of a gap, a trouser leg and the
        // other, face each other: they are not near.)
        let apart_sq = |a: usize, b: usize| loose[a].2.distance_squared(loose[b].2) + if loose[a].3.dot(loose[b].3) < 0.0 { apart * apart * 4.0 } else { 0.0 };
        let mut chosen = vec![(0..loose.len()).max_by(|&a, &b| loose[a].4.total_cmp(&loose[b].4))?];
        let mut far: Vec<f32> = (0..loose.len()).map(|k| apart_sq(k, chosen[0])).collect();
        while chosen.len() < def.most as usize {
            let next = (0..loose.len()).max_by(|&a, &b| far[a].total_cmp(&far[b]))?;
            if far[next] < apart * apart {
                break;
            }
            chosen.push(next);
            for (k, f) in far.iter_mut().enumerate() {
                *f = f.min(apart_sq(k, next));
            }
        }
        // (Too few of them for so much cloth: each reaches further.)
        let apart = far.iter().copied().fold(apart * apart, f32::max).sqrt();
        let points: Vec<Point> = chosen
            .iter()
            .map(|&c| {
                let (p, i, at, out, off) = loose[c];
                let v = &model.primitives[p].vertices[i];
                let held = def.held.0 + (def.held.1 - def.held.0) * ((off - from) / (0.1 - from).max(0.01)).clamp(0.0, 1.0);
                Point { at, out, joints: v.joints, shares: v.weights.map(|w| f32::from(w) / 65535.0), most: ((off - from * 0.8).max(0.0) * def.swing).min(def.most_mm * 0.001), round: way(p, v), lies: way(p, v).map_or(0.0, |w| w.z * down(at.y)), room: (off - from * 0.8).max(0.0), held: held * held }
            })
            .collect();
        let near = |a: &Point, at: Vec3, out: Vec3, reach: f32| a.at.distance(at) < reach && a.out.dot(out) > 0.2;
        let mut pairs = Vec::new();
        for (i, a) in points.iter().enumerate() {
            pairs.extend(points.iter().enumerate().skip(i + 1).filter(|(_, b)| near(a, b.at, b.out, apart * 1.6)).map(|(j, _)| (i as u16, j as u16)));
        }
        // How much of one point's bones another goes with too, 0 to 1: under an arm the sleeve and the shirt's side are near
        // each other and face the same way, and a sleeve that hung on the side was drawn into the arm in a stride.
        let alike = |a: &Point, joints: [u16; 4], weights: [u16; 4]| -> f32 {
            let share = |j: u16| a.joints.iter().zip(&a.shares).filter(|(k, _)| **k == j).map(|(_, w)| w).sum::<f32>();
            joints.iter().zip(weights).filter(|(_, w)| *w > 0).map(|(&j, w)| (f32::from(w) / 65535.0).min(share(j))).sum()
        };
        // The cloth's own points, each on the four nearest of them.
        for &(p, i, at, out, _) in &loose {
            let reach = apart * 1.7;
            let own = &model.primitives[p].vertices[i];
            let (joints, weights) = (own.joints, own.weights);
            let pull = |a: &Point| (1.0 - a.at.distance(at) / reach).powi(2) * ((alike(a, joints, weights) - 0.4) / 0.4).clamp(0.0, 1.0);
            let mut on: Vec<(f32, usize)> = points.iter().enumerate().filter(|(_, a)| near(a, at, out, reach)).map(|(k, a)| (pull(a), k)).filter(|(w, _)| *w > 0.0).collect();
            on.sort_by(|a, b| b.0.total_cmp(&a.0));
            // (The fifth's share is taken from each of the four, so that none comes or goes with a jump.)
            let rest = on.get(4).map_or(0.0, |o| o.0);
            on.truncate(4);
            let whole: f32 = on.iter().map(|o| o.0 - rest).sum();
            if whole <= 1.0e-6 {
                continue;
            }
            let v = &mut model.primitives[p].vertices[i];
            let (mut joints, mut weights, mut left) = ([0u16; 4], [0u16; 4], u16::MAX);
            for (k, (w, at)) in on.iter().enumerate() {
                joints[k] = (first + at) as u16;
                weights[k] = (((w - rest) / whole * 65535.0).round() as u16).min(left);
                left -= weights[k];
            }
            weights[0] += left;
            (v.joints, v.weights) = (joints, weights);
        }
        Some(Self { points, pairs, limbs, legs: two.clone(), hips: *hips, off: def.leg_mm * 0.001, share: def.lead, first })
    }

    pub fn at_rest(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.points.iter().map(|p| p.at)
    }

    /// Which of the body's joints point `k` rides on, and by what share of each.
    pub fn rides(&self, k: usize) -> Vec<(usize, f32)> {
        self.points[k].joints.iter().zip(&self.points[k].shares).filter(|(_, w)| **w > 0.0).map(|(j, w)| (*j as usize, *w)).collect()
    }

    /// How far the legs push a point at `at` along `out` (nothing where it has no such way), in the body's space as it is now.
    fn pushed(&self, at: Vec3, out: Vec3, legs: &[Option<Mat4>]) -> Vec3 {
        let off = self.off;
        if out == Vec3::ZERO {
            return out;
        }
        let by = self.limbs.iter().zip(legs).filter_map(|(l, m)| {
            // (Asked as the leg was made: the point and the way out are taken back there.)
            let back = (*m)?;
            let way = back.transform_vector3(out);
            let long = way.length().max(1.0e-6);
            Some(l.push(back.transform_point3(at), way / long, off) / long)
        });
        out * by.fold(0.0, f32::max)
    }

    /// How far the left leg is before the right one, -1 to 1.
    fn lead(&self, skins: &[Mat4]) -> f32 {
        let ([left, _, right, _], Some(hips)) = (&self.limbs[..], skins.get(self.hips)) else { return 0.0 };
        let thigh = |l: &Limb| skins.get(l.joint).map_or(Vec3::ZERO, |m| m.transform_vector3(l.ends[1] - l.ends[0]));
        let forward = hips.transform_vector3(Vec3::Z).normalize_or_zero();
        let x = ((thigh(left) - thigh(right)).dot(forward) / (APART * left.ends[0].distance(left.ends[1])).max(0.01)).clamp(-1.0, 1.0);
        x * (1.5 - 0.5 * x * x) * self.share
    }

    /// The way `out` from between the legs as both thighs have turned it, as far as they are raised together: none of it standing or in a stride, all
    /// of it in a seat. Cloth in the crease there goes with the hips, whose way out runs along the thigh, and along it nothing is pushed off it: a
    /// lap came out of a dress by 3 cm (2027-01-01).
    fn raised(&self, out: Vec3, skins: &[Mat4]) -> Vec3 {
        let ([left, _, right, _], Some(hips)) = (&self.limbs[..], skins.get(self.hips)) else { return Vec3::ZERO };
        let by = |m: &Mat4| m.transform_vector3(out).normalize_or_zero();
        let both = [left, right].map(|l| skins.get(l.joint).map_or(Vec3::ZERO, by)).iter().sum::<Vec3>() * 0.5;
        both * (1.0 - both.dot(by(hips))).clamp(0.0, 1.0)
    }

    /// How the body moves each point: its own joints', by their shares. `skins` holds how each joint moved from where it rests. What goes round both
    /// legs takes of the one's share for the other by `lead`: its front for the leg before, its back for the one behind.
    fn by(&self, k: usize, skins: &[Mat4], lead: f32) -> Mat4 {
        let p = &self.points[k];
        let to_left = p.lies * lead;
        let mut m = Mat4::ZERO;
        let mut add = |j: u16, w: f32| {
            if let Some(s) = skins.get(j as usize).filter(|_| w > 0.0) {
                m += *s * w;
            }
        };
        for (&j, &w) in p.joints.iter().zip(&p.shares).filter(|(_, w)| **w > 0.0) {
            let other = match to_left {
                0.0 => None,
                t if t > 0.0 => self.legs.iter().find(|l| l.1 == j).map(|l| l.0),
                _ => self.legs.iter().find(|l| l.0 == j).map(|l| l.1),
            };
            let over = other.map_or(0.0, |o| {
                add(o, w * to_left.abs());
                w * to_left.abs()
            });
            add(j, w - over);
        }
        m
    }
}

/// Somebody's clothes from frame to frame: how far each point is from where the body has it.
#[derive(Debug, Clone, Default)]
pub struct ClothState {
    key: u64,
    at: Vec<Vec3>,
    speed: Vec<Vec3>,
    goal: Vec<Vec3>,
    /// The same in the body's own space, for the joints.
    off: Vec<Vec3>,
    clock: f32,
}

impl ClothState {
    /// What the body stands in took it `by` since the last frame (a tram): the air in there went along, so the cloth does too.
    pub fn carried(&mut self, by: Vec3) {
        self.at.iter_mut().chain(&mut self.goal).for_each(|p| *p += by);
    }

    /// Move the clothes on by a frame. `key` is the mesh's, `world` the body's own space to the world.
    pub fn step(&mut self, rig: &ClothRig, def: &ClothMoves, key: u64, world: &Mat4, skins: &[Mat4], dt: f32) {
        let size = world.transform_vector3(Vec3::Y).length();
        let legs: Vec<Option<Mat4>> = rig.limbs.iter().map(|l| skins.get(l.joint).map(Mat4::inverse)).collect();
        let home = world.inverse();
        let lead = rig.lead(skins);
        // Where the body has each point and the way out there; and the way a leg pushes it, in the body's space.
        let moved: Vec<(Vec3, Vec3, Vec3)> = (0..rig.points.len())
            .map(|k| {
                let by = rig.by(k, skins, lead);
                let m = *world * by;
                let round = rig.points[k].round.map_or(Vec3::ZERO, |r| (by.transform_vector3(r).normalize_or_zero() + rig.raised(r, skins)).normalize_or_zero());
                (m.transform_point3(rig.points[k].at), m.transform_vector3(rig.points[k].out).normalize_or(Vec3::Y), round)
            })
            .collect();
        let push = |k: usize, at: Vec3| world.transform_vector3(rig.pushed(home.transform_point3(at), moved[k].2, &legs));
        let pushed: Vec<Vec3> = (0..moved.len()).map(|k| push(k, moved[k].0)).collect();
        let goals: Vec<Vec3> = moved.iter().zip(&pushed).map(|(m, p)| m.0 + *p).collect();
        let off = |at: &[Vec3]| -> Vec<Vec3> { at.iter().zip(&moved).map(|(a, m)| home.transform_vector3(*a - m.0)).collect() };
        let new = self.key != key || self.at.len() != goals.len() || !self.at.iter().all(|p| p.is_finite());
        if new || goals.iter().zip(&self.goal).any(|(a, b)| a.distance(*b) > JUMP_M) {
            *self = Self { key, at: goals.clone(), speed: vec![Vec3::ZERO; goals.len()], off: off(&goals), goal: goals, clock: self.clock };
            return;
        }
        if dt <= 0.0 {
            return;
        }
        let dt = dt.min(STEP_S * MOST_STEPS as f32);
        let steps = (dt / STEP_S).ceil().max(1.0) as u32;
        let h = dt / steps as f32;
        let drag = 1.0 - (-def.air * h).exp();
        let was = std::mem::replace(&mut self.goal, goals);
        for n in 1..=steps {
            self.clock = (self.clock + h).rem_euclid(3600.0);
            let t = n as f32 / steps as f32;
            let before: Vec<Vec3> = self.at.clone();
            for (k, p) in rig.points.iter().enumerate() {
                let moves = (self.goal[k] - was[k]) / dt;
                let mut v = self.speed[k];
                v += (moves - v) * (1.0 - (-2.0 * def.rub * p.held.sqrt() * h).exp());
                v -= v * drag;
                let turn = self.clock * 1.1 + p.at.dot(Vec3::new(9.0, 4.0, 7.0));
                v += Vec3::new(turn.sin(), 0.3 * (turn * 1.9).cos(), (turn * 0.7).cos()) * (def.stir * h);
                let goal = was[k].lerp(self.goal[k], t);
                v = (v + (goal - self.at[k]) * (p.held * h)) / (1.0 + p.held * h * h);
                self.at[k] += v * h;
            }
            // Neighbours stay as far apart as the body has them, near enough.
            for _ in 0..2 {
                for &(a, b) in &rig.pairs {
                    let (a, b) = (a as usize, b as usize);
                    let far = was[a].lerp(self.goal[a], t).distance(was[b].lerp(self.goal[b], t));
                    let d = self.at[b] - self.at[a];
                    let is = d.length().max(1.0e-6);
                    let should = is.clamp(far * 0.9, far * 1.03);
                    let by = d * ((is - should) / is * 0.35);
                    self.at[a] += by;
                    self.at[b] -= by;
                }
            }
            for (k, p) in rig.points.iter().enumerate() {
                let goal = was[k].lerp(self.goal[k], t);
                let mut d = (self.at[k] - goal).clamp_length_max(p.most * size);
                let into = d.dot(moved[k].1) + (p.room * size - pushed[k].length()).max(0.0);
                if into < 0.0 {
                    d -= moved[k].1 * into;
                }
                self.at[k] = goal + d;
                if p.round.is_some() {
                    let by = push(k, self.at[k]);
                    self.at[k] += by;
                }
                self.speed[k] = (self.at[k] - before[k]) / h;
            }
        }
        self.off = off(&self.at);
    }

    /// The joints as the cloth lies now, in the body's own space, as the palette stores them.
    pub fn rows(&self, rig: &ClothRig, skins: &[Mat4], out: &mut Vec<[f32; 4]>) {
        let lead = rig.lead(skins);
        for k in 0..rig.points.len() {
            let mut m = rig.by(k, skins, lead);
            m.w_axis += self.off.get(k).copied().unwrap_or(Vec3::ZERO).extend(0.0);
            out.extend_from_slice(&crate::pose::affine_rows(&m));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_core::skin_data::SkinnedPrimitiveData;
    use humanity_core::vertex::SkinnedVertex;

    fn def() -> ClothMoves {
        let file = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/characters/cloth.ron"));
        ClothMoves { stir: 0.0, ..ClothMoves::read(file).unwrap() }
    }

    /// A bell of cloth from the waist at 1 m, 12 cm wide, to the hem at 50 cm, 25 cm wide, round a post of 11 cm.
    fn bell() -> (SkinnedModelData, ClothRig) {
        let mut vertices = Vec::new();
        for r in 0..=20 {
            for i in 0..64 {
                let (t, a) = (r as f32 / 20.0, i as f32 / 64.0 * std::f32::consts::TAU);
                let way = Vec3::new(a.sin(), 0.0, a.cos());
                let at = way * (0.12 + 0.13 * t) + Vec3::Y * (1.0 - 0.5 * t);
                vertices.push(SkinnedVertex { position: at.to_array(), normal: way.to_array(), uv: [0.0; 2], joints: [0; 4], weights: [65535, 0, 0, 0] });
            }
        }
        let mut model = SkinnedModelData { primitives: vec![SkinnedPrimitiveData { material: "bell".into(), vertices, indices: Vec::new(), morphs: Vec::new() }], ..Default::default() };
        let over = |p: Vec3| {
            let flat = Vec3::new(p.x, 0.0, p.z);
            Some((flat.length() - 0.11, flat.normalize()))
        };
        let rig = ClothRig::new(&mut model, &def(), 1, &[0], over, &Legs::default()).expect("a bell is loose");
        (model, rig)
    }

    fn drawn(rows: &[[f32; 4]], v: &SkinnedVertex) -> Vec3 {
        let by = |k: usize| {
            let r = v.joints[k] as usize * 3;
            crate::pose::apply_rows(&[rows[r], rows[r + 1], rows[r + 2]], Vec3::from(v.position)) * (f32::from(v.weights[k]) / 65535.0)
        };
        (0..4).map(by).sum()
    }

    fn rows(rig: &ClothRig, s: &ClothState, by: Mat4) -> Vec<[f32; 4]> {
        let mut rows = crate::pose::affine_rows(&by).to_vec();
        s.rows(rig, &[by], &mut rows);
        rows
    }

    /// IN A TRAM A SKIRT HANGS AS IT DOES ON THE SQUARE (2026-12-26), as hair does (`hair_moves`).
    #[test]
    fn cloth_in_a_tram_hangs_as_it_does_standing() {
        let (_, rig) = bell();
        let step = Vec3::X * (12.0 / 60.0);
        let off = |told: bool| {
            let mut s = ClothState::default();
            for i in 0..180 {
                if told {
                    s.carried(step);
                }
                s.step(&rig, &def(), 1, &Mat4::from_translation(step * (i + 1) as f32), &[Mat4::IDENTITY], 1.0 / 60.0);
            }
            s.off.iter().map(|o| o.length()).fold(0.0, f32::max)
        };
        let (told, not) = (off(true), off(false));
        assert!(told < 0.002, "in a tram the cloth hangs {:.1} mm off", told * 1000.0);
        assert!(not > 0.01, "a tram nobody told the cloth of moves it {:.1} mm: this test sees nothing", not * 1000.0);
    }

    /// A HEM TRAILS A WALK (2026-12-31; as hair does, `hair_moves`): a few centimetres behind somebody who walks and further behind one
    /// who runs, as far at 20 frames a second as at 60; and it hangs as it was made again once that one stands.
    #[test]
    fn a_hem_trails_a_walk() {
        let (_, rig) = bell();
        let hem: Vec<usize> = (0..rig.points.len()).filter(|&k| rig.points[k].at.y < 0.6).collect();
        assert!(hem.len() > 8, "{} points at the hem", hem.len());
        let behind = |speed: f32, fps: u32| -> [f32; 2] {
            let (mut s, dt) = (ClothState::default(), 1.0 / fps as f32);
            let at = |i: u32| Mat4::from_translation(Vec3::new(0.0, 0.02 * (i as f32 * dt * 4.0 * std::f32::consts::PI).sin(), speed * i as f32 * dt));
            let mut mean = 0.0;
            for i in 0..4 * fps {
                s.step(&rig, &def(), 1, &at(i), &[Mat4::IDENTITY], dt);
                if i >= 2 * fps {
                    mean -= hem.iter().map(|&k| s.off[k].z).sum::<f32>() / (hem.len() as u32 * 2 * fps) as f32;
                }
            }
            (0..3 * fps).for_each(|_| s.step(&rig, &def(), 1, &at(4 * fps - 1), &[Mat4::IDENTITY], dt));
            [mean, s.off.iter().map(|o| o.length()).fold(0.0, f32::max)]
        };
        for (speed, least, most) in [(1.4, 0.01, 0.08), (5.0, 0.03, 0.17)] {
            let (slow, fast) = (behind(speed, 20), behind(speed, 60));
            eprintln!("at {speed} m/s the hem is {:.1} cm behind at 20 frames a second, {:.1} at 60; {:.1} and {:.1} from rest after it", slow[0] * 100.0, fast[0] * 100.0, slow[1] * 100.0, fast[1] * 100.0);
            for [mean, after] in [slow, fast] {
                assert!((least..most).contains(&mean) && after < 0.01, "at {speed} m/s {mean} m behind, {after} m from rest after it");
            }
            assert!((slow[0] - fast[0]).abs() < 0.3 * fast[0], "{slow:?} {fast:?}");
        }
    }

    /// CLOTH AT REST HANGS AS IT WAS MADE, wherever the body has gone, and its tight end stays on the body's own joint.
    #[test]
    fn cloth_at_rest_hangs_as_it_was_made() {
        let (model, rig) = bell();
        let mut s = ClothState::default();
        let by = Mat4::from_rotation_y(0.7);
        for _ in 0..200 {
            s.step(&rig, &def(), 1, &Mat4::from_translation(Vec3::X * 3.0), &[by], 1.0 / 60.0);
        }
        let rows = rows(&rig, &s, by);
        let (mut tight, mut loose) = (0, 0);
        for v in &model.primitives[0].vertices {
            assert_eq!(v.weights.iter().map(|&w| u32::from(w)).sum::<u32>(), 65535);
            *(if v.joints[0] == 0 { &mut tight } else { &mut loose }) += 1;
            let (is, was) = (drawn(&rows, v), by.transform_point3(Vec3::from(v.position)));
            assert!(is.distance(was) < 1.0e-3, "{is} for {was}");
        }
        assert!(tight >= 64 && loose > 1000, "{tight} points on the body, {loose} that move");
    }

    /// A TURN LEAVES THE HEM BEHIND AND THE WAIST NOT; it comes back, and no point ever goes into the body.
    #[test]
    fn a_turn_swings_the_hem_and_never_into_the_body() {
        let (model, rig) = bell();
        let mut s = ClothState::default();
        let (mut hem, mut waist) = (0.0_f32, 0.0_f32);
        for n in 0..240 {
            let t = n as f32 / 60.0;
            let by = Mat4::from_translation(Vec3::X * (0.3 * (t / 0.3).min(1.0))) * Mat4::from_rotation_y((t / 0.3).min(1.0));
            s.step(&rig, &def(), 1, &Mat4::IDENTITY, &[by], 1.0 / 60.0);
            let rows = rows(&rig, &s, by);
            let mut most = 0.0_f32;
            for (i, v) in model.primitives[0].vertices.iter().enumerate() {
                let is = by.inverse().transform_point3(drawn(&rows, v));
                assert!(Vec3::new(is.x, 0.0, is.z).length() > 0.108, "{t} s: {is} is in the body");
                let off = is.distance(Vec3::from(v.position));
                most = most.max(off);
                if i >= 64 * 19 {
                    hem = hem.max(off);
                } else if i < 64 {
                    waist = waist.max(off);
                }
            }
            assert!(t < 3.5 || most < 0.004, "{t} s: still {most} m off");
        }
        assert!(hem > 0.03 && waist < 0.001, "the hem swung {hem} m, the waist {waist}");
    }

    #[test]
    fn a_jump_and_a_long_frame_do_no_harm() {
        let (_, rig) = bell();
        let mut s = ClothState::default();
        for (at, dt) in [(0.0, 0.016), (0.2, 1.5), (90.0, 0.016), (90.3, 0.0), (90.5, 1.5)] {
            s.step(&rig, &def(), 1, &Mat4::from_translation(Vec3::X * at), &[Mat4::IDENTITY], dt);
            assert!(s.off.iter().all(|o| o.is_finite() && o.length() < 0.2));
        }
    }
}

//! CLOTHES THAT MOVE (docs/design/bodies-from-bones.md, "Clothes that move").
//!
//! Cloth went with the bones under it as if it were painted on. Now a couple of hundred points of what somebody wears, wherever
//! it stands off the skin, move by themselves: each is pulled to where the body would have it, late and a little past it, held
//! by the points round it, never into the body and no further out than the cloth is wide there. The cloth between them goes with
//! the nearest four. (A most distance and a stop behind each point, in place of finding where cloth meets body, is how games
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
}

/// What of somebody's clothes moves, made with their mesh.
#[derive(Debug, Clone)]
pub struct ClothRig {
    points: Vec<Point>,
    /// Neighbours in the cloth.
    pairs: Vec<(u16, u16)>,
    /// The first of its joints.
    pub first: usize,
}

impl ClothRig {
    /// The points of the primitives that `cloth` names, and those primitives' own points hung on them. `over` tells how far off
    /// the skin a place is and which way out is there.
    pub fn new(model: &mut SkinnedModelData, def: &ClothMoves, first: usize, cloth: &[usize], over: impl Fn(Vec3) -> Option<(f32, Vec3)>) -> Option<Self> {
        let (from, apart) = (def.from_mm * 0.001, def.apart_mm * 0.001);
        // Every loose point of the cloth.
        let mut loose: Vec<(usize, usize, Vec3, Vec3, f32)> = Vec::new();
        for &p in cloth {
            for (i, v) in model.primitives[p].vertices.iter().enumerate() {
                let at = Vec3::from(v.position);
                // (What is so far from the skin that none is found near is a wide hem.)
                let (off, out) = over(at).unwrap_or((0.1, Vec3::from(v.normal)));
                if off >= from && v.joints.iter().zip(v.weights).all(|(&j, w)| w == 0 || (j as usize) < first) {
                    loose.push((p, i, at, out.normalize_or(Vec3::from(v.normal)), off));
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
                Point { at, out, joints: v.joints, shares: v.weights.map(|w| f32::from(w) / 65535.0), most: ((off - from * 0.8) * def.swing).min(def.most_mm * 0.001), room: (off - from * 0.8).max(0.0), held: held * held }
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
        Some(Self { points, pairs, first })
    }

    pub fn at_rest(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.points.iter().map(|p| p.at)
    }

    /// Which of the body's joints point `k` rides on, and by what share of each.
    pub fn rides(&self, k: usize) -> Vec<(usize, f32)> {
        self.points[k].joints.iter().zip(&self.points[k].shares).filter(|(_, w)| **w > 0.0).map(|(j, w)| (*j as usize, *w)).collect()
    }

    /// How the body moves each point: its own joints', by their shares. `skins` holds how each joint moved from where it rests.
    fn by(&self, k: usize, skins: &[Mat4]) -> Mat4 {
        let p = &self.points[k];
        let mut m = Mat4::ZERO;
        for (&j, &w) in p.joints.iter().zip(&p.shares) {
            if let Some(s) = skins.get(j as usize).filter(|_| w > 0.0) {
                m += *s * w;
            }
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
        let moved: Vec<(Vec3, Vec3)> = (0..rig.points.len())
            .map(|k| {
                let m = *world * rig.by(k, skins);
                (m.transform_point3(rig.points[k].at), m.transform_vector3(rig.points[k].out).normalize_or(Vec3::Y))
            })
            .collect();
        let goals: Vec<Vec3> = moved.iter().map(|m| m.0).collect();
        let new = self.key != key || self.at.len() != goals.len() || !self.at.iter().all(|p| p.is_finite());
        if new || goals.iter().zip(&self.goal).any(|(a, b)| a.distance(*b) > JUMP_M) {
            *self = Self { key, at: goals.clone(), speed: vec![Vec3::ZERO; goals.len()], off: vec![Vec3::ZERO; goals.len()], goal: goals, clock: self.clock };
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
                let into = d.dot(moved[k].1) + p.room * size;
                if into < 0.0 {
                    d -= moved[k].1 * into;
                }
                self.at[k] = goal + d;
                self.speed[k] = (self.at[k] - before[k]) / h;
            }
        }
        let home = world.inverse();
        self.off = self.at.iter().zip(&self.goal).map(|(a, g)| home.transform_vector3(*a - *g)).collect();
    }

    /// The joints as the cloth lies now, in the body's own space, as the palette stores them.
    pub fn rows(&self, rig: &ClothRig, skins: &[Mat4], out: &mut Vec<[f32; 4]>) {
        for k in 0..rig.points.len() {
            let mut m = rig.by(k, skins);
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
        let rig = ClothRig::new(&mut model, &def(), 1, &[0], over).expect("a bell is loose");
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

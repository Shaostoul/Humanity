//! HAIR THAT MOVES (docs/design/bodies-from-bones.md, "Hair that moves").
//!
//! A head has some seven hundred strips of hair, and each is drawn as dozens of single hairs up close. What moves is a hundred
//! or so GUIDES among them, each a row of points a few centimetres apart: they swing, fall, trail behind a walk and lie on the
//! head and the shoulders. Every strip follows its two nearest guides, and every hair its strip. (Guides with the rest of the
//! hair between them, held to the way they were combed, is how films and games move hair: Han and Harada, "Real-time Hair
//! Simulation with Efficient Hair Style Preservation", 2012.)
//!
//! To the graphics card a guide's points are joints like a finger's, after the body's and the face's own, so shadows,
//! mirrors and the picture's smoothing see hair move with nothing added for it.

use glam::{Mat3, Mat4, Quat, Vec3};
use humanity_core::hair_recipe::HairMoves;

use crate::hair::Hair;

/// Earth's pull, metres a second, each second. (Aboard, the ring's spin is as strong.)
const PULL: f32 = 9.81;
/// A step of time is no longer than this, seconds, and no frame is worth more than so many.
const STEP_S: f32 = 1.0 / 90.0;
const MOST_STEPS: u32 = 9;
/// A root that jumps further than this in a frame was moved, not carried, metres.
const JUMP_M: f32 = 0.6;
/// A hair this near the skin lies on it, metres.
const LIES_M: f32 = 0.018;

const ROUND: usize = 32;
const UP: usize = 16;

/// How far out a body reaches from a point inside it, by the way one goes: what hair stays out of.
#[derive(Debug, Clone)]
struct Shell {
    middle: Vec3,
    reach: Vec<f32>,
}

fn way_at(d: Vec3) -> (f32, f32) {
    let round = d.x.atan2(d.z) / std::f32::consts::TAU + 0.5;
    (round * ROUND as f32, (d.y.clamp(-1.0, 1.0).asin() / std::f32::consts::PI + 0.5) * UP as f32)
}

impl Shell {
    fn new(middle: Vec3, skin: impl Iterator<Item = Vec3>, most: f32) -> Self {
        let mut reach = vec![0.0_f32; ROUND * UP];
        for p in skin {
            let d = p - middle;
            let r = d.length();
            if r < 1.0e-4 || r > most {
                continue;
            }
            let (a, b) = way_at(d / r);
            let k = (a as usize % ROUND) + ROUND * (b as usize).min(UP - 1);
            reach[k] = reach[k].max(r);
        }
        // Where no point of the skin fell, what is round it.
        for _ in 0..UP {
            let was = reach.clone();
            for k in (0..reach.len()).filter(|&k| was[k] == 0.0) {
                let (a, b) = (k % ROUND, k / ROUND);
                let near = [((a + 1) % ROUND, b), ((a + ROUND - 1) % ROUND, b), (a, b.saturating_sub(1)), (a, (b + 1).min(UP - 1))];
                let (sum, n) = near.iter().map(|&(a, b)| was[a + ROUND * b]).filter(|r| *r > 0.0).fold((0.0, 0), |(s, n), r| (s + r, n + 1));
                if n > 0 {
                    reach[k] = sum / n as f32;
                }
            }
        }
        Self { middle, reach }
    }

    /// How far it reaches that way (a direction), smoothly.
    fn at(&self, d: Vec3) -> f32 {
        let (a, b) = way_at(d);
        let (a, b) = (a - 0.5 + ROUND as f32, (b - 0.5).clamp(0.0, (UP - 1) as f32));
        let (i, j) = (a as usize, b as usize);
        let (f, g) = (a.fract(), b.fract());
        let of = |i: usize, j: usize| self.reach[i % ROUND + ROUND * j.min(UP - 1)];
        (of(i, j) * (1.0 - f) + of(i + 1, j) * f) * (1.0 - g) + (of(i, j + 1) * (1.0 - f) + of(i + 1, j + 1) * f) * g
    }

    /// How far out of it a place is, metres; below 0 is inside.
    fn above(&self, p: Vec3) -> f32 {
        let d = p - self.middle;
        let r = d.length();
        r - self.at(d / r.max(1.0e-4))
    }

    /// `p` pushed out of it, but no further than `least` times its reach, which is `lifts` metres more there now.
    fn out_of(&self, p: Vec3, least: f32, lifts: f32) -> Option<Vec3> {
        let d = p - self.middle;
        let r = d.length().max(1.0e-4);
        let reach = self.at(d / r) * least + lifts;
        (r < reach).then(|| self.middle + d * (reach / r))
    }
}

/// One guide at rest, from its root on.
#[derive(Debug, Clone)]
struct Guide {
    first: usize,
    points: usize,
}

/// What a point of hair on the shoulders lies on. Arms that come down take the shoulders' cloth a centimetre down with them, and the
/// chest's bone knows nothing of it: with the chest alone long hair then stood clear of the shirt (measured 2026-12-31: half of it
/// within 24 mm of the cloth, as made within 14).
#[derive(Debug, Clone, Copy)]
pub struct On {
    /// A point of the cloth or the skin there, the body's joints it hangs on and its shares of them.
    pub at: Vec3,
    pub joints: [u16; 4],
    pub shares: [f32; 4],
    /// Which way it faces.
    pub faces: Vec3,
    /// How much the hair goes with it, 0 to 1.
    pub much: f32,
}

/// How far hair goes up or down with what it lies on, metres (an arm held up takes the shoulder's cloth further than hair follows), and
/// how far off it nothing of its weight is carried any more.
const LIFTS_M: f32 = 0.05;

/// A guide's point at rest.
#[derive(Debug, Clone, Copy)]
struct Rest {
    at: Vec3,
    /// Which way the hair runs there, and how long the piece that comes to it is.
    along: Vec3,
    long: f32,
    /// How much it goes with the chest and not the head.
    chest: f32,
    on: Option<On>,
    /// How much of its weight that carries, 0 to 1: all of it where it faces up by 30 degrees or more, none where it is upright.
    carried: f32,
    /// How strongly it is held to where it was combed, 1 over seconds squared.
    held: f32,
    /// How much of the head's and the chest's reach it stays out of (hair that lay a little within it stays there).
    out: [f32; 2],
}

/// What of a person's hair moves, made with their mesh.
#[derive(Debug, Clone)]
pub struct HairRig {
    guides: Vec<Guide>,
    rest: Vec<Rest>,
    shells: [Shell; 2],
    /// The head's and the chest's joints.
    pub joints: [usize; 2],
    /// The first of its own.
    pub first: usize,
}

/// What a point of hair hangs on: joints of the rig, and shares.
pub type Hangs = ([u16; 4], [u16; 4]);

impl HairRig {
    /// The guides of a head of hair, and what each of its points hangs on (none: the head and the chest, as before). `skin` is
    /// what it lies on; `goes` says how much of a place goes with the chest, and what carries it there.
    pub fn new(hair: &Hair, def: &HairMoves, joints: [usize; 2], first: usize, middles: [Vec3; 2], size: f32, skin: &[Vec3], goes: impl Fn(Vec3) -> (f32, Option<On>)) -> Option<(Self, Vec<Option<Hangs>>)> {
        // Each strip's middle line, with how far along it each ring lies.
        let line = |k: usize| -> Vec<(Vec3, f32)> {
            let s = &hair.strips[k];
            (0..=s.pieces as usize).map(|i| (hair.lines[s.first as usize / 2 + i].0, hair.lines[s.first as usize / 2 + i].1)).collect()
        };
        let long = |k: usize| hair.lines[(hair.strips[k].first / 2 + hair.strips[k].pieces) as usize].1;
        let moving: Vec<usize> = (0..hair.strips.len()).filter(|&k| !hair.strips[k].coat && long(k) >= def.from_cm * 0.01 * size).collect();
        if moving.is_empty() || def.guides == 0 {
            return None;
        }
        let along = |line: &[(Vec3, f32)], s: f32| -> Vec3 {
            let i = line.partition_point(|p| p.1 < s).clamp(1, line.len() - 1);
            let (a, b) = (line[i - 1], line[i]);
            a.0.lerp(b.0, ((s - a.1) / (b.1 - a.1).max(1.0e-6)).clamp(0.0, 1.0))
        };
        // Which strips are guides: the longest, then each time the one furthest from all that are.
        let lines: Vec<Vec<(Vec3, f32)>> = moving.iter().map(|&k| line(k)).collect();
        let marks: Vec<[Vec3; 3]> = lines.iter().map(|l| [0.0, 0.5, 1.0].map(|t| along(l, t * l[l.len() - 1].1))).collect();
        let apart = |a: usize, b: usize| marks[a][0].distance_squared(marks[b][0]) + 0.5 * marks[a][1].distance_squared(marks[b][1]) + 0.25 * marks[a][2].distance_squared(marks[b][2]);
        let whole = |k: usize| lines[k][lines[k].len() - 1].1;
        let mut chosen = vec![(0..moving.len()).max_by(|&a, &b| whole(a).total_cmp(&whole(b)))?];
        let mut off: Vec<f32> = (0..moving.len()).map(|k| apart(k, chosen[0])).collect();
        while chosen.len() < (def.guides as usize).min(moving.len()) {
            let next = (0..moving.len()).max_by(|&a, &b| off[a].total_cmp(&off[b]))?;
            if off[next] <= 0.0 {
                break;
            }
            chosen.push(next);
            for (k, o) in off.iter_mut().enumerate() {
                *o = o.min(apart(k, next));
            }
        }
        // (The arms hang lower than they are made: what of them stands out sideways is left out.)
        let shells = [Shell::new(middles[0], skin.iter().copied().filter(|p| p.y > middles[0].y - 0.13 * size), 0.2 * size), Shell::new(middles[1], skin.iter().copied().filter(|p| p.y < middles[0].y - 0.06 * size), 0.24 * size)];
        let (mut guides, mut rest) = (Vec::new(), Vec::new());
        for &c in &chosen {
            let l = &lines[c];
            let pieces = ((whole(c) / (def.piece_mm * 0.001 * size)).round() as usize).clamp(2, def.most.max(2) as usize);
            let first = rest.len();
            let mut free = 0.0;
            let at = |i: usize| along(l, whole(c) * i as f32 / pieces as f32);
            for i in 0..=pieces {
                let p = at(i);
                let step = if i > 0 { p.distance(at(i - 1)) } else { 0.0 };
                let above = shells.each_ref().map(|s| s.above(p));
                // (On the shoulders it slides: only the head holds it.)
                free = if above[0] < LIES_M * size { 0.0 } else { free + step };
                // On the head it is held by the hair round it; hanging free it swings as a pendulum of its length does, and the
                // more it stands by itself the stiffer.
                let stands = hair.strips[moving[c]].stands;
                let swings = PULL / free.max(0.03 * size) * (1.0 + def.stiff * stands);
                let held = if free == 0.0 { (def.held * def.held).max(swings) } else { swings };
                let out = [0, 1].map(|k| (1.0 + above[k].min(0.0) / (p.distance(middles[k]) - above[k]).max(0.01)).clamp(0.5, 1.0));
                let runs = (at((i + 1).min(pieces)) - at(i.saturating_sub(1))).normalize_or(Vec3::NEG_Y);
                let (chest, on) = goes(p);
                let carried = on.map_or(0.0, |o: On| o.much * (o.faces.y / 0.5).clamp(0.0, 1.0));
                rest.push(Rest { at: p, along: runs, long: step, chest, on, carried, held, out });
            }
            guides.push(Guide { first, points: pieces + 1 });
        }
        // Each strip hangs on the two guides most like it, one that is long enough for it before one that is not.
        let mut hangs: Vec<Option<Hangs>> = vec![None; hair.points.len()];
        for (m, &k) in moving.iter().enumerate() {
            let mut near: Vec<(f32, usize)> = chosen.iter().enumerate().map(|(g, &c)| (apart(m, c) + (whole(m) - whole(c)).max(0.0).powi(2) + 1.0e-6, g)).collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            let far = near.get(2).map_or(f32::MAX, |n| n.0);
            // (A guide loses its hold as a third comes as near as it is, so that no strip stands alone between two.)
            let hold = |d: f32| (1.0 / d - 1.0 / far).max(0.0);
            let (a, b) = (near[0], near.get(1).copied().unwrap_or(near[0]));
            let (wa, wb) = if b.1 == a.1 { (1.0, 0.0) } else { (hold(a.0) + 1.0e-9, hold(b.0)) };
            let share = wa / (wa + wb);
            let s = &hair.strips[k];
            for i in 0..=s.pieces as usize {
                let down = lines[m][i].1;
                let (mut j4, mut w4) = ([0u16; 4], [0u16; 4]);
                let mut left = u16::MAX;
                for (n, (g, w)) in [(a.1, share), (b.1, 1.0 - share)].into_iter().enumerate() {
                    let guide = &guides[g];
                    let step = whole(chosen[g]) / (guide.points - 1) as f32;
                    let x = (down / step).min((guide.points - 1) as f32 - 1.0e-3);
                    let at = x as usize;
                    for (h, w) in [(0, w * (1.0 - x.fract())), (1, w * x.fract())] {
                        j4[n * 2 + h] = (first + guide.first + at + h) as u16;
                        let given = ((w * u16::MAX as f32).round() as u16).min(left);
                        w4[n * 2 + h] = given;
                        left -= given;
                    }
                }
                w4[0] += left;
                hangs[s.first as usize + i * 2] = Some((j4, w4));
                hangs[s.first as usize + i * 2 + 1] = Some((j4, w4));
            }
        }
        Some((Self { guides, rest, shells, joints, first }, hangs))
    }

    /// How many joints it has.
    pub fn joints(&self) -> usize {
        self.rest.len()
    }

    /// Where its joints stand at rest.
    pub fn at_rest(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.rest.iter().map(|r| r.at)
    }

    /// Its joints when nothing of it moves by itself: with the head, the chest and what it lies on.
    pub fn still(&self, f: &HairFrame, out: &mut Vec<[f32; 4]>) {
        for r in &self.rest {
            out.extend_from_slice(&crate::pose::affine_rows(&(Mat4::from_translation(r.lifted(f).0) * mixed(f.by, r.chest))));
        }
    }
}

impl Rest {
    /// How what it lies on moved it from where the head and the chest have it, in the body's own space: the way, and how far out.
    fn lifted(&self, f: &HairFrame) -> (Vec3, f32) {
        let Some(on) = self.on.filter(|o| o.joints.iter().zip(o.shares).all(|(&j, w)| w == 0.0 || (j as usize) < f.skins.len())) else { return (Vec3::ZERO, 0.0) };
        let now: Vec3 = on.joints.iter().zip(on.shares).filter(|x| x.1 > 0.0).map(|(&j, w)| f.skins[j as usize].transform_point3(on.at) * w).sum();
        let with = f.by.map(|m| (m.transform_point3(on.at), m.transform_vector3(on.faces)));
        let faces = with[0].1.lerp(with[1].1, self.chest).normalize_or_zero();
        let far = (now - with[0].0.lerp(with[1].0, self.chest)).dot(faces).clamp(-LIFTS_M, LIFTS_M) * on.much;
        (faces * far, far)
    }
}

fn mixed(by: [Mat4; 2], chest: f32) -> Mat4 {
    by[0] * (1.0 - chest) + by[1] * chest
}

/// Somebody's hair from frame to frame.
#[derive(Debug, Clone, Default)]
pub struct HairState {
    /// The mesh it is of.
    key: u64,
    at: Vec<Vec3>,
    speed: Vec<Vec3>,
    /// Where each was combed to, on the last frame.
    goal: Vec<Vec3>,
    clock: f32,
    /// How much of its swing is shown (`HairMoves::swings`): what it is off its place fades, and not where it is, which is in the world.
    shown: f32,
    /// It went with the head until now, so it sets out at the head's own speed.
    afar: bool,
}

/// The frame, for one head of hair.
#[derive(Debug, Clone, Copy)]
pub struct HairFrame<'a> {
    /// Which mesh this is.
    pub key: u64,
    /// The body's own space to the world.
    pub world: Mat4,
    /// How the head and the chest moved from where they rest, in the body's own space.
    pub by: [Mat4; 2],
    /// How each joint of the body moved from where it rests, the same way (none: hair goes with the head and the chest alone).
    pub skins: &'a [Mat4],
    /// The air's speed there, metres a second.
    pub wind: Vec3,
    pub dt: f32,
    /// How far off they look, metres (HairMoves `fades_m`).
    pub off_m: f32,
}

impl HairState {
    /// What the body stands in took it `by` since the last frame (a tram): the air in there went along, so the hair does too.
    pub fn carried(&mut self, by: Vec3) {
        self.at.iter_mut().chain(&mut self.goal).for_each(|p| *p += by);
    }

    /// Move the hair on by a frame.
    pub fn step(&mut self, rig: &HairRig, def: &HairMoves, f: &HairFrame) {
        self.shown = def.swings(f.off_m);
        if self.shown <= 0.0 {
            // It goes with the head (`rows`). Who comes nearer begins at their hair's place, where nothing of a swing shows yet.
            *self = Self { clock: self.clock, afar: true, ..Self::default() };
            return;
        }
        let by = f.by.map(|m| f.world * m);
        let lifted: Vec<(Vec3, f32)> = rig.rest.iter().map(|r| r.lifted(f)).collect();
        let goals: Vec<Vec3> = rig.rest.iter().zip(&lifted).map(|(r, l)| by[0].transform_point3(r.at).lerp(by[1].transform_point3(r.at), r.chest) + f.world.transform_vector3(l.0)).collect();
        let new = self.key != f.key || self.at.len() != rig.rest.len() || !self.at.iter().all(|p| p.is_finite());
        if new || rig.guides.iter().any(|g| goals[g.first].distance(self.goal[g.first]) > JUMP_M) {
            *self = Self { key: f.key, at: goals.clone(), speed: vec![Vec3::ZERO; goals.len()], goal: goals, clock: self.clock, shown: self.shown, afar: self.afar };
            return;
        }
        if f.dt <= 0.0 {
            return;
        }
        let dt = f.dt.min(STEP_S * MOST_STEPS as f32);
        let steps = (dt / STEP_S).ceil().max(1.0) as u32;
        let h = dt / steps as f32;
        // Everything is pulled down. What the hair was combed into it holds by itself, as a wire does, and that turns with the
        // head: all of the pull that does not run along the hair toward its end (where the hair is a rope and holds by its
        // length). So combed hair at rest stays, and hair that swung out comes down again. (Until 2026-12-26 it held the whole
        // pull, and after a turn of the head long hair floated.) What lies on the shoulders is carried by them and held by
        // their cloth, less and less as it leaves them: it pulls on nothing and does not slide. (Until 2026-12-31 it did both. Its
        // weight drew long hair straight across the hollow between neck and shoulder, and as a chest leans a little when somebody
        // stands, it slid 1 to 3 cm down the slope: half of it was within 23 mm of the shirt instead of 13.)
        let down = -f.world.transform_vector3(Vec3::Y).normalize_or(Vec3::Y);
        let hung = by.map(|m| -m.transform_vector3(Vec3::Y).normalize_or(Vec3::Y));
        let back = by.map(|m| m.inverse());
        let size = f.world.transform_vector3(Vec3::Y).length();
        let drag = 1.0 - (-def.air * h).exp();
        let rubs: Vec<f32> = rig.rest.iter().map(|r| 1.0 - (-2.0 * def.rub * r.held.sqrt() * h).exp()).collect();
        let was = std::mem::replace(&mut self.goal, goals);
        // (From a standstill the hair of somebody who walks hung 20 cm behind them for the first steps within reach.)
        if std::mem::take(&mut self.afar) {
            self.speed = self.goal.iter().zip(&was).map(|(to, from)| (*to - *from) / dt).collect();
        }
        for n in 1..=steps {
            self.clock = (self.clock + h).rem_euclid(3600.0);
            let t = n as f32 / steps as f32;
            for (gi, g) in rig.guides.iter().enumerate() {
                // The air is never quite still.
                let turn = self.clock * 1.3 + gi as f32 * 2.4;
                let stir = Vec3::new(turn.sin() + (turn * 2.3).cos(), 0.4 * (turn * 1.7).sin(), (turn * 0.8).cos()) * def.stir;
                let k = g.first;
                self.at[k] = was[k].lerp(self.goal[k], t);
                self.speed[k] = (self.goal[k] - was[k]) / dt;
                for i in k + 1..k + g.points {
                    let r = &rig.rest[i];
                    let goal = was[i].lerp(self.goal[i], t);
                    let moves = (self.goal[i] - was[i]) / dt;
                    let mut v = self.speed[i];
                    // The hair round it takes its speed toward their common one, and the air toward its own.
                    v += (moves - v) * rubs[i];
                    v += (f.wind - v) * drag;
                    let hung = hung[0].lerp(hung[1], r.chest);
                    let runs = by[0].transform_vector3(r.along).lerp(by[1].transform_vector3(r.along), r.chest).normalize_or_zero();
                    let old = self.at[i];
                    let lies = r.carried * (1.0 - old.distance(goal) / (LIFTS_M * size)).max(0.0);
                    v += ((down - hung + runs * runs.dot(hung).max(0.0)) * (PULL * (1.0 - lies)) + stir) * h;
                    let held = r.held + def.grips * def.grips * lies;
                    // Held to where it was combed, worked out so that no stiffness can shake it apart.
                    self.speed[i] = (v + (goal - old) * (held * h)) / (1.0 + held * h * h);
                    self.at[i] = old + self.speed[i] * h;
                }
                // Hair does not stretch, and it goes round the head and the shoulders.
                let before: [Vec3; 32] = std::array::from_fn(|i| if i < g.points { self.at[k + i] } else { Vec3::ZERO });
                for turn in 0..4 {
                    for i in k + 1..k + g.points {
                        let (a, b, long) = (self.at[i - 1], self.at[i], rig.rest[i].long * size);
                        let d = b - a;
                        let far = d.length().max(1.0e-6);
                        let too = d * ((far - long) / far);
                        // The last time each follows the one before it, so none is longer than it is.
                        let share = if i == k + 1 || turn == 3 { 0.0 } else { 0.4 };
                        self.at[i - 1] += too * share;
                        self.at[i] -= too * (1.0 - share);
                    }
                    for i in k + 1..k + g.points {
                        for (s, shell) in rig.shells.iter().enumerate() {
                            if let Some(out) = shell.out_of(back[s].transform_point3(self.at[i]), rig.rest[i].out[s], if s == 1 { lifted[i].1 } else { 0.0 }) {
                                self.at[i] = by[s].transform_point3(out);
                            }
                        }
                    }
                }
                for i in 1..g.points.min(32) {
                    self.speed[k + i] += (self.at[k + i] - before[i]) / h;
                }
            }
        }
    }

    /// Its joints as it lies now, in the body's own space, as the palette stores them.
    pub fn rows(&self, rig: &HairRig, f: &HairFrame, out: &mut Vec<[f32; 4]>) {
        if self.at.len() != rig.rest.len() {
            return rig.still(f, out);
        }
        let home = f.world.inverse();
        let turns = f.by.map(|m| Quat::from_mat3(&Mat3::from_cols(m.x_axis.truncate().normalize_or(Vec3::X), m.y_axis.truncate().normalize_or(Vec3::Y), m.z_axis.truncate().normalize_or(Vec3::Z))).normalize());
        for g in &rig.guides {
            let at = |i: usize| home.transform_point3(self.goal[g.first + i].lerp(self.at[g.first + i], self.shown));
            for i in 0..g.points {
                let r = &rig.rest[g.first + i];
                let turn = turns[0].slerp(turns[1], r.chest);
                let runs = (at((i + 1).min(g.points - 1)) - at(i.saturating_sub(1))).normalize_or(turn * r.along);
                let turn = Quat::from_rotation_arc(turn * r.along, runs) * turn;
                out.extend_from_slice(&crate::pose::affine_rows(&(Mat4::from_rotation_translation(turn, at(i)) * Mat4::from_translation(-r.at))));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hair::{HairPoint, HairStrip};

    const HEAD: Vec3 = Vec3::new(0.0, 1.62, 0.0);
    const CHEST: Vec3 = Vec3::new(0.0, 1.24, 0.0);

    fn def() -> HairMoves {
        let file = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/characters/hair.ron"));
        HairMoves { stir: 0.0, ..humanity_core::hair_recipe::HairRecipe::parse(file).unwrap().moves }
    }

    /// A round head on round shoulders, with strips of hair 40 cm long that lie on it and hang from its widest.
    fn long_hair() -> (Hair, Vec<Vec3>) {
        let mut hair = Hair::default();
        for k in 0..60 {
            let a = std::f32::consts::PI * (0.25 + 1.5 * k as f32 / 59.0);
            let way = Vec3::new(a.sin(), 0.0, a.cos());
            let at = |s: f32| {
                let turn = (s / 0.11 + 0.3).min(std::f32::consts::FRAC_PI_2);
                let over = HEAD + Vec3::Y * (0.105 * turn.cos()) + way * (0.105 * turn.sin());
                over - Vec3::Y * (s - (std::f32::consts::FRAC_PI_2 - 0.3) * 0.11).max(0.0)
            };
            let first = hair.points.len() as u32;
            for i in 0..=16 {
                let s = 0.4 * i as f32 / 16.0;
                hair.lines.push((at(s), s));
                for side in [-0.01, 0.01] {
                    hair.points.push(HairPoint { at: at(s) + Vec3::Y.cross(way) * side, out: way, uv: [0.0; 2] });
                }
            }
            hair.strips.push(HairStrip { full: 1.0, first, pieces: 16, column: 0, coat: false, springs: 0, blunt: false, stands: 0.0 });
        }
        let ball = |c: Vec3, r: f32| (0..2000).map(move |i| {
            let y = 1.0 - (2.0 * i as f32 + 1.0) / 2000.0;
            let (s, k) = (i as f32 * 2.399_963).sin_cos();
            c + Vec3::new(k * (1.0 - y * y).sqrt(), y, s * (1.0 - y * y).sqrt()) * r
        });
        (hair, ball(HEAD, 0.095).chain(ball(CHEST, 0.13)).collect())
    }

    fn rig() -> (HairRig, Vec<Option<Hangs>>, Hair) {
        let (hair, skin) = long_hair();
        let (rig, hangs) = HairRig::new(&hair, &def(), [3, 2], 10, [HEAD, CHEST], 1.0, &skin, |_| (0.0, None)).expect("long hair moves");
        (rig, hangs, hair)
    }

    fn frame(head: Quat, at: Vec3, dt: f32) -> HairFrame<'static> {
        let by = Mat4::from_translation(HEAD) * Mat4::from_quat(head) * Mat4::from_translation(-HEAD);
        HairFrame { key: 1, world: Mat4::from_translation(at), by: [by, Mat4::IDENTITY], skins: &[], wind: Vec3::ZERO, dt, off_m: 0.0 }
    }

    /// Where the rows put each joint of the hair.
    fn shown(rig: &HairRig, s: &HairState, f: &HairFrame) -> Vec<Vec3> {
        let mut rows = Vec::new();
        s.rows(rig, f, &mut rows);
        let to = |m: &[[f32; 4]], p: Vec3| Vec3::from_array(std::array::from_fn(|i| Vec3::from_slice(&m[i][..3]).dot(p) + m[i][3]));
        rig.rest.iter().zip(rows.chunks_exact(3)).map(|(r, m)| to(m, r.at)).collect()
    }

    /// FROM FURTHER OFF IT TAKES LESS WORK, AND NOBODY SEES WHERE THAT BEGINS: somebody walks and turns their head. Between 8 and 10 m the
    /// swing shown gets smaller, at 10 m it is none, and whoever walks out of that and back never has hair that moves much further from one
    /// picture to the next than it does near by. (Fewer steps from 4 m on were tried and left out, 2027-01-01: half of them put an end
    /// 6 cm elsewhere, because how well a hair keeps its length goes by the step.) Seen red on 2027-01-01: hair that came within reach
    /// from a standstill, 99 mm past 9 m where it may be 88.
    #[test]
    fn hair_further_off_swings_less_and_never_jumps() {
        let (rig, _, _) = rig();
        let dt = 1.0 / 20.0;
        let at = |n: usize, off_m: f32| {
            let t = n as f32 * dt;
            HairFrame { off_m, ..frame(Quat::from_rotation_y(0.6 * (t * 3.0).sin()), Vec3::Z * t * 1.3, dt) }
        };
        let most = |a: &[Vec3], b: &[Vec3]| a.iter().zip(b).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
        let still = |f: &HairFrame| shown(&rig, &HairState::default(), f);
        let [mut near, mut away] = [0; 2].map(|_| HairState::default());
        let (mut swings, mut halfway, mut jumps, mut before) = (0.0_f32, 0.0_f32, [0.0_f32; 2], [Vec::new(), Vec::new()]);
        for n in 0..200 {
            near.step(&rig, &def(), &at(n, 0.0));
            let fine = shown(&rig, &near, &at(n, 0.0));
            swings = swings.max(most(&fine, &still(&at(n, 0.0))));
            // Away to 12 m and back to 6, twice.
            let off = 9.0 + 3.0 * (n as f32 * dt * 1.2).sin();
            away.step(&rig, &def(), &at(n, off));
            let now = shown(&rig, &away, &at(n, off));
            if off > 10.0 {
                assert!(away.at.is_empty() && most(&now, &still(&at(n, off))) == 0.0, "{off} m off it still swings by itself");
            } else if off > 9.0 {
                halfway = halfway.max(most(&now, &still(&at(n, off))));
            }
            let both = [fine, now];
            if n > 0 {
                jumps = std::array::from_fn(|k| jumps[k].max(most(&both[k], &before[k])));
            }
            before = both;
        }
        println!("it swings {:.1} mm, past 9 m {:.1}; from one picture to the next {:.1} near by, {:.1} going and coming", swings * 1e3, halfway * 1e3, jumps[0] * 1e3, jumps[1] * 1e3);
        assert!(swings > 0.03, "near by it swings: {swings} m");
        assert!(halfway < swings * 0.6, "past 9 m it swings {halfway} m of {swings}");
        assert!(jumps[1] < jumps[0] + 0.015, "from one picture to the next it goes {} m, near by {}", jumps[1], jumps[0]);
    }

    fn tips(rig: &HairRig, s: &HairState) -> Vec<Vec3> {
        rig.guides.iter().map(|g| s.at[g.first + g.points - 1]).collect()
    }

    /// HAIR GOES WITH THE CLOTH IT LIES ON (2026-12-31): with that 2 cm further out, and the head and the chest where they were, what
    /// lies on it is 2 cm further out too when nothing moves by itself. Moving, hair that hangs beside upright cloth ends between there
    /// and plumb: about half way. What hangs clear of it stays. Not told what it lies on, none of it goes.
    #[test]
    fn hair_goes_with_what_it_lies_on() {
        let (hair, skin) = long_hair();
        let on = |p: Vec3| On { at: p, joints: [1, 0, 0, 0], shares: [1.0, 0.0, 0.0, 0.0], faces: Vec3::X, much: if p.y < 1.5 { 1.0 } else { 0.0 } };
        let goes = |told: bool| {
            let (rig, _) = HairRig::new(&hair, &def(), [3, 2], 10, [HEAD, CHEST], 1.0, &skin, |p| (1.0, told.then(|| on(p)))).expect("long hair moves");
            let skins = [Mat4::IDENTITY, Mat4::from_translation(Vec3::new(0.02, 0.01, 0.0))];
            let f = HairFrame { skins: &skins, ..frame(Quat::IDENTITY, Vec3::ZERO, 1.0 / 60.0) };
            let mut s = HairState::default();
            s.step(&rig, &def(), &frame(Quat::IDENTITY, Vec3::ZERO, 1.0 / 60.0));
            (0..240).for_each(|_| s.step(&rig, &def(), &f));
            let mut still = Vec::new();
            rig.still(&f, &mut still);
            let by = |lies: bool| -> (f32, f32, f32) {
                let of: Vec<usize> = (0..rig.rest.len()).filter(|&k| (on(rig.rest[k].at).much > 0.0) == lies && !rig.guides.iter().any(|g| g.first == k)).collect();
                let mean = |v: &dyn Fn(usize) -> f32| of.iter().map(|&k| v(k)).sum::<f32>() / of.len() as f32;
                (mean(&|k| s.at[k].x - rig.rest[k].at.x), mean(&|k| still[k * 3][3]), of.len() as f32)
            };
            (by(true), by(false))
        };
        let ((lies, hangs), (alone, _)) = (goes(true), goes(false));
        eprintln!("the cloth 2 cm further out: what lies on it {lies:?}, what does not {hangs:?}; untold {alone:?}");
        assert!(lies.2 > 20.0 && (lies.1 - 0.02).abs() < 1.0e-4 && lies.0 > 0.006 && lies.0 < 0.024, "{lies:?}");
        assert!(hangs.1.abs() < 1.0e-5 && alone.0.abs() < 0.002 && alone.1.abs() < 1.0e-5, "{hangs:?} {alone:?}");
    }

    /// IN A TRAM HAIR HANGS AS IT DOES ON THE SQUARE (2026-12-26): the air in the car goes along. Not told of the car, the same
    /// hair streams back as in an open one.
    #[test]
    fn hair_in_a_tram_hangs_as_it_does_standing() {
        let (rig, _, _) = rig();
        let step = Vec3::X * (12.0 / 60.0);
        let ride = |told: bool| {
            let mut s = HairState::default();
            for i in 0..180 {
                if told {
                    s.carried(step);
                }
                s.step(&rig, &def(), &frame(Quat::IDENTITY, step * (i + 1) as f32, 1.0 / 60.0));
            }
            tips(&rig, &s).iter().map(|t| *t - step * 180.0).collect::<Vec<_>>()
        };
        let mut still = HairState::default();
        (0..180).for_each(|_| still.step(&rig, &def(), &frame(Quat::IDENTITY, Vec3::ZERO, 1.0 / 60.0)));
        let off = |got: Vec<Vec3>| got.iter().zip(tips(&rig, &still)).map(|(a, b)| a.distance(b)).fold(0.0, f32::max);
        let (told, not) = (off(ride(true)), off(ride(false)));
        assert!(told < 0.003, "in a tram the tips hang {:.1} cm from where they do on the square", told * 100.0);
        assert!(not > 0.05, "a tram nobody told the hair of moves its tips {:.1} cm: this test sees nothing", not * 100.0);
    }

    /// HAIR TRAILS A WALK (2026-12-31; the operator on 28 Dec: "The hair doesn't respond to moving."): the ends of hair 40 cm long stay
    /// centimetres behind somebody who walks and much further behind one who runs, as far at 20 frames a second as at 60; and they hang
    /// down again once that one stands.
    #[test]
    fn hair_trails_a_walk() {
        let behind = |speed: f32, fps: u32| -> [f32; 2] {
            let (rig, _, _) = rig();
            let (mut s, mut still) = (HairState::default(), HairState::default());
            let dt = 1.0 / fps as f32;
            // (A walk bobs, twice a second.)
            let at = |i: u32| Vec3::new(0.0, 0.02 * (i as f32 * dt * 4.0 * std::f32::consts::PI).sin(), speed * i as f32 * dt);
            let mut mean = 0.0;
            for i in 0..4 * fps {
                s.step(&rig, &def(), &frame(Quat::IDENTITY, at(i), dt));
                still.step(&rig, &def(), &frame(Quat::IDENTITY, Vec3::ZERO, dt));
                if i >= 2 * fps {
                    let off: f32 = tips(&rig, &s).iter().zip(tips(&rig, &still)).map(|(a, b)| b.z - (a.z - at(i).z)).sum();
                    mean += off / (rig.guides.len() as u32 * 2 * fps) as f32;
                }
            }
            let stop = at(4 * fps - 1);
            (0..3 * fps).for_each(|_| s.step(&rig, &def(), &frame(Quat::IDENTITY, stop, dt)));
            let after = tips(&rig, &s).iter().zip(tips(&rig, &still)).map(|(a, b)| (*a - stop).distance(b)).fold(0.0, f32::max);
            [mean, after]
        };
        for (speed, least, most) in [(1.4, 0.02, 0.14), (5.0, 0.08, 0.35)] {
            let (slow, fast) = (behind(speed, 20), behind(speed, 60));
            eprintln!("at {speed} m/s the ends are {:.1} cm behind at 20 frames a second, {:.1} at 60; {:.1} and {:.1} from rest after it", slow[0] * 100.0, fast[0] * 100.0, slow[1] * 100.0, fast[1] * 100.0);
            for [mean, after] in [slow, fast] {
                assert!((least..most).contains(&mean) && after < 0.01, "at {speed} m/s {mean} m behind, {after} m from rest after it");
            }
            assert!((slow[0] - fast[0]).abs() < 0.3 * fast[0], "{slow:?} {fast:?}");
        }
    }

    /// HAIR AT REST LIES AS IT WAS COMBED: each point of it, moved by its joints, is where it was made, however long one waits.
    #[test]
    fn hair_at_rest_stays_as_it_was_combed() {
        let (rig, hangs, hair) = rig();
        let mut s = HairState::default();
        for _ in 0..240 {
            s.step(&rig, &def(), &frame(Quat::IDENTITY, Vec3::ZERO, 1.0 / 60.0));
        }
        let mut rows = Vec::new();
        s.rows(&rig, &frame(Quat::IDENTITY, Vec3::ZERO, 0.0), &mut rows);
        assert_eq!(rows.len(), rig.joints() * 3);
        for (p, h) in hair.points.iter().zip(&hangs) {
            let (joints, weights) = h.expect("a strip this long moves");
            assert_eq!(weights.iter().map(|&w| u32::from(w)).sum::<u32>(), 65535);
            let at: Vec3 = (0..4)
                .map(|k| {
                    let r = (joints[k] as usize - rig.first) * 3;
                    crate::pose::apply_rows(&[rows[r], rows[r + 1], rows[r + 2]], p.at) * (f32::from(weights[k]) / 65535.0)
                })
                .sum();
            assert!(at.distance(p.at) < 0.004, "{} mm off", at.distance(p.at) * 1000.0);
        }
    }

    /// A HEAD THAT TURNS LEAVES THE ENDS OF ITS HAIR BEHIND, and they come after it and to rest; none goes into the head or
    /// the shoulders, and none stretches.
    #[test]
    fn hair_follows_a_turning_head_late_and_goes_round_it() {
        let (rig, _, _) = rig();
        let mut s = HairState::default();
        let turn = |t: f32| Quat::from_rotation_y(1.0 * (t / 0.25).clamp(0.0, 1.0));
        let mut late = 0.0_f32;
        for n in 0..240 {
            let t = n as f32 / 60.0;
            let f = frame(turn(t), Vec3::ZERO, 1.0 / 60.0);
            s.step(&rig, &def(), &f);
            let off = |k: usize| f.by[0].transform_point3(rig.rest[k].at).distance(s.at[k]);
            for g in &rig.guides {
                if (0.2..0.3).contains(&t) {
                    late = late.max(off(g.first + g.points - 1));
                }
                for k in g.first + 1..g.first + g.points {
                    let long = s.at[k].distance(s.at[k - 1]);
                    assert!((long / rig.rest[k].long - 1.0).abs() < 0.12, "{t} s: a piece of {} is {long}", rig.rest[k].long);
                    assert!(s.at[k].distance(HEAD) > 0.090 && s.at[k].distance(CHEST) > 0.118, "{t} s: it goes into the body");
                }
            }
            if t > 3.8 {
                let most = (0..s.at.len()).map(off).fold(0.0, f32::max);
                assert!(most < 0.03, "{t} s: {most} m from where it was combed");
            }
        }
        assert!(late > 0.03, "the ends were only {late} m behind");
    }

    /// AFTER A TURN IT HANGS AGAIN WITHIN A SECOND, with the head upright all the while: a quick look to the side and back, and
    /// one second after it no end is more than 25 mm above where it hangs, nor 50 mm from there.
    #[test]
    fn hair_hangs_again_a_second_after_a_turn() {
        let (rig, _, _) = rig();
        let mut s = HairState::default();
        let turn = |t: f32| Quat::from_rotation_y(1.2 * (std::f32::consts::PI * (t / 0.7).clamp(0.0, 1.0)).sin());
        let mut swung = 0.0_f32;
        for n in 0..=102 {
            let t = n as f32 / 60.0;
            let f = frame(turn(t), Vec3::ZERO, 1.0 / 60.0);
            s.step(&rig, &def(), &f);
            for g in &rig.guides {
                let k = g.first + g.points - 1;
                let rest = f.by[0].transform_point3(rig.rest[k].at);
                swung = swung.max(rest.distance(s.at[k]));
                assert!(n < 102 || (s.at[k].y - rest.y < 0.025 && rest.distance(s.at[k]) < 0.05), "{t} s: an end is {:?} from where it hangs", s.at[k] - rest);
            }
        }
        assert!(swung > 0.05, "the turn moved the ends only {swung} m");
    }

    /// HAIR THAT SWUNG OUT FALLS: half a second after a wind that threw the ends out they hang again, as a rope this long
    /// does (a quarter of its swing is 0.3 s). Without its weight it floated there for seconds.
    #[test]
    fn hair_thrown_out_falls_again() {
        let (rig, _, _) = rig();
        let mut s = HairState::default();
        let f = frame(Quat::IDENTITY, Vec3::ZERO, 1.0 / 60.0);
        s.step(&rig, &def(), &f);
        // Every strand is lifted straight out from its head by the wind, and then the wind stops.
        for _ in 0..60 {
            s.step(&rig, &def(), &HairFrame { wind: Vec3::Z * 40.0, ..frame(Quat::IDENTITY, Vec3::ZERO, 1.0 / 60.0) });
        }
        let height = |s: &HairState| tips(&rig, s).iter().map(|p| p.y).sum::<f32>() / rig.guides.len() as f32;
        let rest = rig.guides.iter().map(|g| rig.rest[g.first + g.points - 1].at.y).sum::<f32>() / rig.guides.len() as f32;
        let thrown = height(&s) - rest;
        assert!(thrown > 0.05, "the wind lifted it only {thrown} m");
        for _ in 0..30 {
            s.step(&rig, &def(), &f);
        }
        let left = height(&s) - rest;
        assert!(left < 0.35 * thrown, "half a second later {left} m of {thrown} m are left");
    }

    /// HAIR HANGS DOWN AND NOT ALONG THE HEAD: of a head bowed forward the ends swing out from its back.
    #[test]
    fn hair_of_a_bowed_head_hangs_down() {
        let (rig, _, _) = rig();
        let mut s = HairState::default();
        let bow = |t: f32| Quat::from_rotation_x(1.2 * t.min(1.0));
        for n in 0..300 {
            s.step(&rig, &def(), &frame(bow(n as f32 / 60.0), Vec3::ZERO, 1.0 / 60.0));
        }
        let f = frame(bow(9.0), Vec3::ZERO, 0.0);
        let stiff: f32 = rig.guides.iter().map(|g| f.by[0].transform_point3(rig.rest[g.first + g.points - 1].at).y).sum::<f32>() / rig.guides.len() as f32;
        let hangs = tips(&rig, &s).iter().map(|p| p.y).sum::<f32>() / rig.guides.len() as f32;
        assert!(hangs < stiff - 0.04, "the ends hang at {hangs}, a stiff wig's stand at {stiff}");
    }

    /// WHO IS PUT SOMEWHERE ELSE HAS THEIR HAIR WITH THEM, and a frame of a second and a half does it no harm.
    #[test]
    fn a_jump_and_a_long_frame_do_no_harm() {
        let (rig, _, _) = rig();
        let mut s = HairState::default();
        for (n, at) in [(0.0, 0.0), (1.0, 0.1), (2.0, 50.0), (3.0, 50.1)] {
            for dt in [1.0 / 60.0, 1.5] {
                let f = frame(Quat::from_rotation_y(n), Vec3::X * at, dt);
                s.step(&rig, &def(), &f);
                assert!(s.at.iter().zip(&rig.rest).all(|(p, r)| p.is_finite() && p.distance(Vec3::X * at + r.at) < 0.6), "{n}, {dt} s");
            }
        }
    }
}

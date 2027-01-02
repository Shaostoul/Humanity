//! ANIMALS THAT STAND, WALK, PECK AND GRAZE (2027-01-01; docs/design/ship-animals.md, rung 4): a body is a plain model
//! and a row of data/livestock/bodies.ron with its bones. No clip and no rigged file: each corner of the model is bound
//! to the bones it is near (`Body::bind`), and the pose is worked out from what the animal does (`Body::pose`).
//!
//! A FOOT ON THE GROUND STAYS WHERE IT IS: the stride goes by the way walked, so while a foot is down it moves back under
//! the trunk exactly as fast as the trunk goes on, and the leg is bent to reach it.
//!
//! Who does what, where: src/engine/animals.rs.

use glam::{Mat4, Quat, Vec3};
use serde::Deserialize;

pub const FILE: &str = "livestock/bodies.ron";
type P = (f32, f32, f32);

/// data/livestock/bodies.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bodies {
    pub bodies: Vec<Body>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Body {
    /// Its row of data/creatures.csv.
    pub creature: String,
    pub model: String,
    pub far_model: Option<String>,
    pub bones: Vec<Bone>,
    pub legs: Vec<Leg>,
    pub stride_m: f32,
    pub ground_share: f32,
    pub lift_m: f32,
    pub bob_m: f32,
    pub sway_deg: f32,
    pub holds_head: f32,
    pub low: Low,
    pub look: Vec<(String, f32)>,
    #[serde(default)]
    pub scratch: Option<Scratch>,
    #[serde(default)]
    pub rests: Option<Rests>,
    #[serde(default)]
    pub voice: Option<Voice>,
}

/// What one hears of it, now and then.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Voice {
    /// Rows of data/sounds.toml, one or another.
    pub calls: Vec<String>,
    /// The seconds from one call of an animal to its next, at least and at most.
    pub every_s: (f32, f32),
}

impl Voice {
    /// Which of its calls animal `key` gives in the `dt` seconds up to `now`, if any: by its number and the clock, no two in step.
    pub fn call(&self, key: u64, now: f64, dt: f32) -> Option<&str> {
        let share = |salt: u64| f64::from(((key ^ salt).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40) as u32) / f64::from(1u32 << 24);
        let every = f64::from(self.every_s.0) + f64::from(self.every_s.1 - self.every_s.0) * share(1);
        let nth = |at: f64| (at / every + share(2)).floor() as i64;
        let n = nth(now);
        let calls = self.calls.len() as u64;
        (n != nth(now - f64::from(dt)) && calls > 0).then(|| self.calls[((key.wrapping_add(n as u64)).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32) as usize % calls as usize].as_str())
    }
}

/// How it scratches the ground with one foot before it pecks there.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scratch {
    /// How far before and behind it the foot goes, and how high it comes back, metres.
    pub reach_m: f32,
    pub lift_m: f32,
    /// How many strokes, at least and at most, and the seconds of one.
    pub strokes: (u32, u32),
    pub stroke_s: f32,
    /// How far its head is down meanwhile, 0 to 1.
    pub low: f32,
}

/// How it settles for the night.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rests {
    pub sinks_m: f32,
    pub bones: Vec<(String, f32)>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bone {
    pub id: String,
    pub of: Option<String>,
    pub from: P,
    pub to: P,
    pub reach: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Leg {
    pub hip: P,
    pub knee: P,
    pub ankle: P,
    pub toe: P,
    pub reach: P,
    pub beat: f32,
    pub bends: f32,
}

/// How its mouth comes to the ground.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Low {
    pub bones: Vec<(String, f32)>,
    pub sinks_m: f32,
    pub down_s: (f32, f32),
    pub up_s: (f32, f32),
}

/// What an animal does now.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Doing {
    /// The way it has walked, metres: its stride goes by it.
    pub walked_m: f32,
    /// How much it walks, 0 standing to 1.
    pub walks: f32,
    /// How far its head is down, 0 to 1.
    pub low: f32,
    /// How far it looks round, -1 (to its right) to 1.
    pub turned: f32,
    /// The leg it scratches with, how many strokes of it are done, and of how many.
    pub scrapes: Option<(usize, f32, f32)>,
    /// How far it has settled for the night, 0 to 1.
    pub rests: f32,
}

/// The corners of a model bound to at most four bones each: which, and how much (they sum to 65535).
pub type Bound = ([u16; 4], [u16; 4]);

impl Bodies {
    pub fn parse(text: &str) -> Result<Self, String> {
        let all: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        for b in &all.bodies {
            b.wrong().map_or(Ok(()), |why| Err(format!("{}: {why}", b.creature)))?;
        }
        Ok(all)
    }

    pub fn of(&self, creature: &str) -> Option<&Body> {
        self.bodies.iter().find(|b| b.creature == creature)
    }
}

impl Body {
    fn wrong(&self) -> Option<String> {
        if self.bones.is_empty() || self.bones[0].of.is_some() {
            return Some("its first bone is its trunk, which hangs on none".into());
        }
        for (i, b) in self.bones.iter().enumerate().skip(1) {
            let on = b.of.as_ref().and_then(|of| self.bones[..i].iter().position(|o| o.id == *of));
            if on.is_none() {
                return Some(format!("its bone {} has to hang on one that stands before it", b.id));
            }
        }
        for (id, _) in self.low.bones.iter().chain(&self.look).chain(self.rests.iter().flat_map(|r| &r.bones)) {
            if self.bone(id).is_none() {
                return Some(format!("it has no bone {id}"));
            }
        }
        let reach = self.bones.iter().map(|b| b.reach).chain(self.legs.iter().flat_map(|l| [l.reach.0, l.reach.1, l.reach.2]));
        if reach.fold(f32::MAX, f32::min) <= 0.0 {
            return Some("every reach is more than 0".into());
        }
        if !(0.01..=10.0).contains(&self.stride_m) || !(0.3..=0.95).contains(&self.ground_share) {
            return Some("a stride is 0.01 to 10 m, and a foot is down for 0.3 to 0.95 of it".into());
        }
        if self.scratch.as_ref().is_some_and(|s| s.stroke_s <= 0.0 || s.strokes.0 == 0 || s.strokes.1 < s.strokes.0) {
            return Some("it scratches in one stroke or more, each of some time".into());
        }
        if self.voice.as_ref().is_some_and(|v| v.calls.is_empty() || v.every_s.0 < 1.0 || v.every_s.1 < v.every_s.0) {
            return Some("its voice is one call or more, a second apart at least".into());
        }
        None
    }

    fn bone(&self, id: &str) -> Option<usize> {
        self.bones.iter().position(|b| b.id == id)
    }

    /// How many bones it has with those of its legs, three each, which come after the others.
    pub fn joints(&self) -> usize {
        self.bones.len() + 3 * self.legs.len()
    }

    /// Where each of its bones turns, as it stands.
    pub fn joint_at(&self, joint: usize) -> Vec3 {
        match joint.checked_sub(self.bones.len()) {
            None => self.bones[joint].from.into(),
            Some(k) => [self.legs[k / 3].hip, self.legs[k / 3].knee, self.legs[k / 3].ankle][k % 3].into(),
        }
    }

    /// The bone each joint hangs on.
    pub fn joint_of(&self, joint: usize) -> Option<usize> {
        match joint.checked_sub(self.bones.len()) {
            None => self.bones[joint].of.as_ref().and_then(|of| self.bone(of)),
            Some(k) if k % 3 == 0 => Some(0),
            Some(_) => Some(joint - 1),
        }
    }

    /// Every bone as a line with its reach.
    fn lines(&self) -> impl Iterator<Item = (Vec3, Vec3, f32)> + '_ {
        let own = self.bones.iter().map(|b| (Vec3::from(b.from), Vec3::from(b.to), b.reach));
        own.chain(self.legs.iter().flat_map(|l| [(l.hip.into(), l.knee.into(), l.reach.0), (l.knee.into(), l.ankle.into(), l.reach.1), (l.ankle.into(), l.toe.into(), l.reach.2)]))
    }

    /// The bones a corner of the model at `at` follows: the nearer a bone is, measured by its own reach, the more.
    pub fn bind(&self, at: Vec3) -> Bound {
        let mut near: Vec<(f32, usize)> = self
            .lines()
            .enumerate()
            .map(|(i, (a, b, reach))| {
                let along = ((at - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0);
                let far = at.distance(a + (b - a) * along) / reach;
                (1.0 / far.max(0.08).powi(6), i)
            })
            .collect();
        near.sort_by(|a, b| b.0.total_cmp(&a.0));
        near.truncate(4);
        let most = near[0].0;
        near.retain(|n| n.0 > most * 0.03);
        let all: f32 = near.iter().map(|n| n.0).sum();
        let (mut joints, mut weights) = ([0u16; 4], [0u16; 4]);
        for (k, (w, i)) in near.iter().enumerate() {
            (joints[k], weights[k]) = (*i as u16, (w / all * 65535.0) as u16);
        }
        weights[0] += 65535 - weights.iter().map(|w| *w as u32).sum::<u32>() as u16;
        (joints, weights)
    }

    /// Where each of its bones is now: what moves a corner of the standing model to where that bone has it, in joint order.
    pub fn pose(&self, now: Doing) -> Vec<Mat4> {
        let stride = now.walked_m / self.stride_m;
        let walks = now.walks.clamp(0.0, 1.0);
        let round = std::f32::consts::TAU;
        // A bird's head: it stays while the trunk goes on, then is thrust ahead, once a step.
        let step = (stride * 2.0).rem_euclid(1.0);
        let way = self.stride_m * 0.5;
        let ahead = if step < HELD { way * HELD * (0.5 - step / HELD) } else { way * HELD * (ease((step - HELD) / (1.0 - HELD)) - 0.5) };
        let ahead = ahead * self.holds_head * walks;

        // The trunk turns about its middle over the legs, and sinks as far as the leg asks that has farthest to reach: in its
        // longest step, and with the trunk bent down, which lifts the hind legs. Standing as its model does, no leg asks.
        let low = ease(now.low.clamp(0.0, 1.0));
        let over = self.legs.iter().map(|l| Vec3::from(l.hip)).sum::<Vec3>() / self.legs.len().max(1) as f32;
        let reach = self.stride_m * self.ground_share * 0.5 * walks;
        let trunk = self.bones.iter().find(|b| b.of.is_none()).map(|b| b.id.as_str());
        let bent = self.low.bones.iter().filter(|(id, _)| trunk == Some(id.as_str())).map(|(_, deg)| deg.to_radians()).sum::<f32>();
        let tilted = about(over, Quat::from_rotation_x(bent * low), Vec3::ZERO);
        let sinks = self.legs.iter().map(|l| {
            let (stands, knee, ankle) = (Vec3::from(l.hip), Vec3::from(l.knee), Vec3::from(l.ankle));
            let long = ((stands.distance(knee) + knee.distance(ankle)) * STRAIGHT).max(stands.distance(ankle));
            let hip = tilted.transform_point3(stands);
            let side = reach + (hip.z - ankle.z).abs();
            (hip.y - ankle.y) - (long * long - side * side - (hip.x - ankle.x).powi(2)).max(0.0).sqrt()
        });
        let sink = sinks.fold(0.0, f32::max);
        let (rests, settles) = (ease(now.rests), self.rests.as_ref());
        let bob = self.bob_m * walks * ((stride * 2.0 * round).cos() - 1.0) - sink - self.low.sinks_m * low - rests * settles.map_or(0.0, |r| r.sinks_m);
        let sway = (self.sway_deg * walks * (stride * round).sin()).to_radians();

        let mut out: Vec<Mat4> = Vec::with_capacity(self.joints());
        for (i, b) in self.bones.iter().enumerate() {
            let bend = |of: &[(String, f32)]| of.iter().filter(|(id, _)| *id == b.id).map(|(_, deg)| deg.to_radians()).sum::<f32>();
            let mut pitch = bend(&self.low.bones) * low + settles.map_or(0.0, |r| bend(&r.bones)) * rests;
            let yaw = bend(&self.look) * now.turned.clamp(-1.0, 1.0);
            if ahead != 0.0 && b.id == "neck" {
                pitch += (ahead / (b.to.1 - b.from.1).hypot(b.to.2 - b.from.2)).clamp(-0.6, 0.6);
            }
            if ahead != 0.0 && b.id == "head" {
                let neck = &self.bones[self.bone("neck").unwrap_or(0)];
                pitch -= (ahead / (neck.to.1 - neck.from.1).hypot(neck.to.2 - neck.from.2)).clamp(-0.6, 0.6);
            }
            let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch);
            let own = match self.joint_of(i) {
                None => about(over, Quat::from_rotation_z(sway) * turn, Vec3::Y * bob),
                Some(on) => out[on] * about(b.from.into(), turn, Vec3::ZERO),
            };
            out.push(own);
        }
        for (n, l) in self.legs.iter().enumerate() {
            let (hip, knee, ankle): (Vec3, Vec3, Vec3) = (l.hip.into(), l.knee.into(), l.ankle.into());
            let p = (stride - l.beat).rem_euclid(1.0);
            let half = self.stride_m * self.ground_share * 0.5;
            let (z, up) = if p < self.ground_share {
                (half * (1.0 - 2.0 * p / self.ground_share), 0.0)
            } else {
                let t = (p - self.ground_share) / (1.0 - self.ground_share);
                (half * (2.0 * ease(t) - 1.0), (t * std::f32::consts::PI).sin())
            };
            let mut foot = ankle + Vec3::new(0.0, up * self.lift_m, z) * walks;
            let mut up = up * walks;
            // Scratching: back along the ground with its toes, and forward again over it.
            if let (Some(s), Some((_, done, of))) = (&self.scratch, now.scrapes.filter(|s| s.0 == n)) {
                let p = done.rem_euclid(1.0);
                let much = ease(done.min(of - done) * 2.0) * (1.0 - walks);
                let t = (p - SCRAPES) / (1.0 - SCRAPES);
                let (z, over) = if p < SCRAPES { (1.0 - 2.0 * ease(p / SCRAPES), 0.0) } else { (2.0 * ease(t) - 1.0, (t * std::f32::consts::PI).sin()) };
                foot += Vec3::new(0.0, over * s.lift_m, z * s.reach_m) * much;
                up += over * much;
            }
            let hip_now = out[0].transform_point3(hip);
            let (upper, lower) = (hip.distance(knee), knee.distance(ankle));
            let to = foot - hip_now;
            let far = to.length().clamp((upper - lower).abs() * 1.001, upper + lower);
            let dir = to.normalize_or(Vec3::NEG_Y);
            // The knee, to the side it bends.
            let side = (Vec3::Z * l.bends - dir * dir.z * l.bends).normalize_or(Vec3::Z);
            let along = ((upper * upper + far * far - lower * lower) / (2.0 * far)).clamp(-upper, upper);
            let knee_now = hip_now + dir * along + side * (upper * upper - along * along).max(0.0).sqrt();
            let ankle_now = hip_now + dir * far;
            let thigh = Quat::from_rotation_arc((knee - hip).normalize(), (knee_now - hip_now).normalize());
            let shank = Quat::from_rotation_arc((ankle - knee).normalize(), (ankle_now - knee_now).normalize());
            // The foot lies flat while it is down and hangs by its toe as it is lifted.
            let hangs = Quat::from_rotation_x(up * 0.45);
            out.push(placed(hip, thigh, hip_now));
            out.push(placed(knee, shank, knee_now));
            out.push(placed(ankle, hangs, ankle_now));
        }
        out
    }
}

/// How much of a step a bird's head stays where it is.
const HELD: f32 = 0.6;
/// A leg is never quite straight.
const STRAIGHT: f32 = 0.995;
/// How much of a stroke of its scratching the foot is on the ground.
const SCRAPES: f32 = 0.4;

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Turned about `at`, then moved by `by`.
fn about(at: Vec3, turn: Quat, by: Vec3) -> Mat4 {
    placed(at, turn, at + by)
}

/// What stood at `from` is at `to`, turned about it.
fn placed(from: Vec3, turn: Quat, to: Vec3) -> Mat4 {
    Mat4::from_rotation_translation(turn, to) * Mat4::from_translation(-from)
}

#[cfg(test)]
#[path = "animals_tests.rs"]
mod tests;

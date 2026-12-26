//! YOUR GHOST: THE BODY YOU HAVE OUTSIDE YOUR BODY (2026-12-26, docs/design/bodies-from-bones.md; astral projection and
//! the film of the arrival). What it looks like and how it holds itself is data/characters/ghost.ron, which says what each number
//! means. This file reads it and works out where its hands are; src/engine/ghost.rs keeps its sparks and its mist, and
//! src/renderer/ghost_pass.rs draws it.
//!
//! EVERYTHING IS COUNTED FROM ITS EYES. Far from the ship the ship's own metres come in steps of millimetres, and hands
//! kept in them would tremble. The hands are put where the row says by moving the whole arm there, not by reaching:
//! nothing past the elbow is ever seen, so a short arm and a long one hold their hands alike.
//!
//! The hands follow MARKS, the names of a flight's moments (`enter`, `touch`, `sink`), each with the second it comes at;
//! the same marks and the same second always give the same hands, so a film can be wound back.

use std::collections::BTreeMap;

use glam::{Mat4, Quat, Vec3};
use serde::Deserialize;

use crate::feet::set_model_rotation;
use crate::interact::{apply_grip, frame_turn, GripDef, FINGERS};
use crate::pose::{model_matrices, Pose};
use crate::poses::{pos, rot, Figure, PoseDef, Side, Three};
use crate::{ClipSet, Grips, HandRig, HumanoidDef};

/// Its file under the data folder.
pub const FILE: &str = "characters/ghost.ron";

/// How a hand is held. For either hand: `aside` is away from the middle.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    /// The wrist from the middle between the eyes, metres: aside, up, ahead.
    pub wrist: Three,
    /// The elbow from the wrist, metres (only its direction counts): aside, up, ahead.
    pub elbow: Three,
    /// Which way the fingers point, degrees: up from straight ahead, and in toward the other hand.
    pub fingers_up: f32,
    pub fingers_in: f32,
    /// How far the palm is turned toward the other hand, degrees; 0 has it flat, facing down.
    pub roll: f32,
    /// How far each finger's first joint is bent, degrees; the next two follow it.
    pub bend: f32,
    /// 0 spreads the fingers, 1 lays them side by side.
    pub together: f32,
    /// How much of the hand is there, 0 to 1.
    pub there: f32,
    /// How much of it has gone into sparks, from the fingertips (0) to the elbow (1).
    pub gone: f32,
}

impl Place {
    /// `by` of the way from this to `to`, every number for itself.
    fn toward(self, to: &Place, by: f32) -> Place {
        if by >= 1.0 {
            return *to;
        }
        let one = |a: f32, b: f32| a + (b - a) * by;
        let three = |a: Three, b: Three| (one(a.0, b.0), one(a.1, b.1), one(a.2, b.2));
        Place {
            wrist: three(self.wrist, to.wrist),
            elbow: three(self.elbow, to.elbow),
            fingers_up: one(self.fingers_up, to.fingers_up),
            fingers_in: one(self.fingers_in, to.fingers_in),
            roll: one(self.roll, to.roll),
            bend: one(self.bend, to.bend),
            together: one(self.together, to.together),
            there: one(self.there, to.there),
            gone: one(self.gone, to.gone),
        }
    }
}

/// One hand on its way to one of the `places`, so many seconds after its mark and for so long.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Move {
    pub hand: Side,
    pub to: String,
    pub after_s: f32,
    pub over_s: f32,
}

/// How a hand is never quite still: how far it sways (metres) and how often (seconds each time), and how far the
/// fingers open and close (degrees) and how often.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sway {
    pub m: f32,
    pub every_s: f32,
    pub fingers_deg: f32,
    pub fingers_every_s: f32,
}

/// The see-through skin. Its brightness is what the screen shows, 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Skin {
    /// Its colour where nobody has chosen one of their own.
    pub color: Three,
    /// How much of what is behind it it hides, seen straight on, and how much more at its rim.
    pub hides: f32,
    pub rim_hides: f32,
    /// How bright it is straight on, and how much brighter at its rim, and on what faces up.
    pub glows: f32,
    pub rim_glows: f32,
    pub top_glows: f32,
    /// How narrow the rim is: larger is narrower.
    pub rim: f32,
    /// Veils that drift inside it: how strong, how large (metres) and how fast (metres a second).
    pub veils: f32,
    pub veil_m: f32,
    pub veil_mps: f32,
    /// The light that reaches out past the skin: how far (metres) and how bright.
    pub halo_m: f32,
    pub halo: f32,
}

/// Sparks that come off the skin and are left behind.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sparks {
    /// How many each second, from each hand and from the whole body.
    pub from_a_hand: f32,
    pub from_the_body: f32,
    pub lives_s: f32,
    /// How wide, metres: the smallest and the largest.
    pub wide_m: (f32, f32),
    /// The other colour some of them have, and how many of a hundred do.
    pub other: Three,
    pub other_of_100: f32,
    /// How fast they leave, metres a second: up, out from the middle, and back when the ghost flies its fastest.
    pub up: f32,
    pub out: f32,
    pub back: f32,
}

/// The thin mist round it.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mist {
    pub color: Three,
    /// How many wisps at once, how wide each is (metres), how bright, and how long it lasts.
    pub wisps: u32,
    pub wide_m: (f32, f32),
    pub glows: f32,
    pub lives_s: f32,
    /// How far from the skin they start, metres, and how fast they fall behind when the ghost flies its fastest.
    pub off_the_skin_m: f32,
    pub back: f32,
}

/// The whole of it, seen from outside.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Outside {
    /// How it holds itself, written as in poses.ron, as if it stood upright; it lies along its flight, head first.
    pub pose: PoseDef,
    /// Which way its chest faces: 0 straight down, 1 the way it looks.
    pub chest_turned: f32,
    /// The nearest the camera may come before the skin starts to fade, metres, and where the last of it has gone, so
    /// the camera can glide into the back of its head.
    pub fades_m: (f32, f32),
}

/// `data/characters/ghost.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GhostDef {
    pub skin: Skin,
    pub sparks: Sparks,
    pub mist: Mist,
    pub outside: Outside,
    pub sway: Sway,
    /// How much of the forearm is seen, metres from the wrist: where it starts to fade, and where it has gone.
    pub forearm_m: (f32, f32),
    pub places: BTreeMap<String, Place>,
    /// Where both hands are before any mark: one of `places`.
    pub starts: String,
    /// What the hands do at each mark.
    pub marks: BTreeMap<String, Vec<Move>>,
}

/// One arm as it stands, metres from the ghost's eyes in the body's own axes (its left, up, ahead).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ArmSeen {
    pub wrist: Vec3,
    pub elbow: Vec3,
    pub fingertip: Vec3,
    pub there: f32,
    pub gone: f32,
}

/// From the wrist to the end of the longest finger, metres, on a body as made.
const HAND_M: f32 = 0.19;

/// Slow, fast, slow: from 0 to 1 while `x` goes from 0 to 1, and still at both ends.
fn eased(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * x * (x * (x * 6.0 - 15.0) + 10.0)
}

impl GhostDef {
    pub fn parse(text: &str) -> Result<Self, String> {
        let def: Self = crate::parse_ron(text, "data/characters/ghost.ron")?;
        let there = |to: &String, at: &str| if def.places.contains_key(to) { Ok(()) } else { Err(format!("data/characters/ghost.ron: {at} names place {to}, which is not in `places`")) };
        there(&def.starts, "starts")?;
        for (mark, moves) in &def.marks {
            for m in moves {
                there(&m.to, &format!("mark {mark}"))?;
                if !(m.after_s >= 0.0 && m.over_s > 0.0 && m.after_s.is_finite() && m.over_s.is_finite()) {
                    return Err(format!("data/characters/ghost.ron: mark {mark}: after_s from 0, over_s more than 0"));
                }
            }
        }
        for (id, p) in &def.places {
            let (w, e) = (Vec3::from(p.wrist), Vec3::from(p.elbow));
            if !(w.is_finite() && w.length() <= 2.0 && e.is_finite() && e.length() > 0.01) {
                return Err(format!("data/characters/ghost.ron: place {id}: the wrist within 2 metres of the eyes, the elbow away from the wrist"));
            }
        }
        if !(def.sparks.lives_s > 0.0 && def.mist.lives_s > 0.0 && def.sway.every_s > 0.0 && def.sway.fingers_every_s > 0.0 && def.skin.rim > 0.0 && def.skin.veil_m > 0.0) {
            return Err("data/characters/ghost.ron: lives_s, every_s, fingers_every_s, rim and veil_m are more than 0".into());
        }
        Ok(def)
    }

    /// Every part of a body its pose names is one there is.
    pub fn check(&self, humanoid: &HumanoidDef, clips: &ClipSet, grips: &Grips) -> Result<(), String> {
        self.outside.pose.check(&crate::Poses::default(), humanoid, clips, grips).map_err(|e| format!("data/characters/ghost.ron: outside: {e}"))
    }

    /// How a hand is held `t` seconds in, with each mark at its second. Each move starts from wherever the hand is by
    /// then, so one that comes before the last has ended takes over without a jump. A mark that moves a hand ends what an
    /// earlier one still had in mind for it: sinking soon after it came in, the ghost's hands came back from the sleeper.
    pub fn place(&self, side: Side, marks: &[(String, f32)], t: f32) -> Place {
        let of = move |mark: &String| self.marks.get(mark).into_iter().flatten().filter(move |m| m.hand == side);
        let mut moves: Vec<(f32, &Move)> = marks
            .iter()
            .flat_map(|(mark, at)| {
                let ended = marks.iter().filter(|(m, a)| a > at && of(m).next().is_some()).map(|(_, a)| *a).fold(f32::MAX, f32::min);
                of(mark).map(move |m| (at + m.after_s, m)).filter(move |(begins, _)| *begins < ended)
            })
            .filter(|(at, _)| *at < t)
            .collect();
        moves.sort_by(|a, b| a.0.total_cmp(&b.0));
        moves.iter().fold(self.places[&self.starts], |now, (at, m)| now.toward(&self.places[&m.to], eased((t - at) / m.over_s)))
    }

    /// Both hands held as `places` say (left, right), on a body standing upright with its eyes looking ahead. `glass_m`
    /// is how far ahead something flat stands that a hand must not go through. `pose` and `model` become the body's; what
    /// comes back is where the arms are, and where the eyes are in the mesh's own space.
    pub fn hold(&self, who: &Figure, places: [Place; 2], t: f32, glass_m: Option<f32>, pose: &mut Pose, model: &mut Vec<Mat4>) -> ([ArmSeen; 2], Vec3) {
        let (skel, scale) = (who.skel, who.scale.max(1e-3));
        *pose = skel.rest_pose();
        model_matrices(skel, pose, model);
        let eyes = eyes(who.hands, model);
        let (mut held, mut goals) = (places, [Vec3::ZERO; 2]);
        for (k, (arm, place)) in who.hands.arms.iter().zip(&mut held).enumerate() {
            // The body's own left is +X, so aside is that way for the left hand.
            let aside = if k == 0 { 1.0 } else { -1.0 };
            let turn = |every: f32, off: f32| (std::f32::consts::TAU * t / every + off * aside).sin();
            let own = |v: Three| Vec3::new(v.0 * aside, v.1, v.2);
            place.bend += self.sway.fingers_deg * turn(self.sway.fingers_every_s, 1.0);

            // Which way the hand points and faces: fingers ahead and palm down, rolled, then raised, then turned in.
            let turned = Quat::from_rotation_y((-aside * place.fingers_in).to_radians()) * Quat::from_rotation_x((-place.fingers_up).to_radians()) * Quat::from_rotation_z((-aside * place.roll).to_radians());
            let (fingers, palm) = (turned * Vec3::Z, turned * Vec3::NEG_Y);
            let hand = frame_turn(arm.along_rest, arm.palm_rest, fingers, palm);

            let mut wrist = own(place.wrist) + Vec3::new(aside * 0.6 * self.sway.m * turn(self.sway.every_s, 1.0), self.sway.m * turn(self.sway.every_s, 1.0), 0.0);
            if let Some(glass) = glass_m {
                // The palm's own skin, or the fingertips where they are ahead of it, a centimetre short of it.
                let skin = (hand * arm.palm_offset + palm * arm.palm_depth).z.max(fingers.z * HAND_M) * scale;
                wrist.z = wrist.z.min(glass - 0.01 - skin.max(0.0));
            }

            // The forearm from the elbow to the wrist, and the upper arm from the shoulder toward that elbow.
            let forearm = -own(place.elbow).normalize_or(Vec3::NEG_Z);
            let goal = eyes + wrist / scale;
            goals[k] = goal;
            let long = (pos(model, arm.hand) - pos(model, arm.lower)).length();
            for (joint, end, way) in [(arm.upper, arm.lower, goal - forearm * long - pos(model, arm.upper)), (arm.lower, arm.hand, forearm)] {
                let now = (pos(model, end) - pos(model, joint)).normalize_or_zero();
                let want = (Quat::from_rotation_arc(now, way.normalize_or(now)) * rot(model, joint)).normalize();
                set_model_rotation(skel, pose, model, joint, want);
            }
            set_model_rotation(skel, pose, model, arm.hand, (hand * skel.rest_world_rotation(arm.hand)).normalize());

            let each = |a: f32| [0.6 * a, 0.9 * a, 0.6 * a];
            let closed = FINGERS.iter().enumerate().map(|(i, f)| ((*f).to_string(), if i == 0 { each(0.7 * place.bend) } else { each(place.bend * (0.88 + 0.12 * i as f32)) }));
            let grip = GripDef { id: String::new(), fingers: closed.collect(), together: place.together.clamp(0.0, 1.0), thumb_in_deg: 26.0 * place.together, second_hand_m: None };
            apply_grip(arm, skel, pose, &grip, 1.0);
        }
        crate::retarget::apply_twists(skel, who.humanoid, pose);
        model_matrices(skel, pose, model);

        // The whole arm moved until the wrist is where it belongs.
        for (arm, goal) in who.hands.arms.iter().zip(goals) {
            let off = goal - pos(model, arm.hand);
            let parent = skel.parents[arm.upper].map_or(skel.outer[arm.upper], |p| model[p]);
            if let Some(j) = pose.joints.get_mut(arm.upper) {
                j.t += parent.inverse().transform_vector3(off);
            }
        }
        model_matrices(skel, pose, model);

        let mut seen = [ArmSeen::default(); 2];
        for ((arm, place), s) in who.hands.arms.iter().zip(&held).zip(&mut seen) {
            let from_eyes = |j: usize| (pos(model, j) - eyes) * scale;
            // The last joint of the longest finger, and the finger's end as far again past it.
            let tip = arm.fingers[2].map_or_else(|| from_eyes(arm.hand), |f| from_eyes(f[2].0) + (from_eyes(f[2].0) - from_eyes(f[1].0)));
            *s = ArmSeen { wrist: from_eyes(arm.hand), elbow: from_eyes(arm.lower), fingertip: tip, there: place.there.clamp(0.0, 1.0), gone: place.gone.clamp(0.0, 1.0) };
        }
        (seen, eyes)
    }

    /// The whole ghost as one sees it from outside, upright in its own space; and where its eyes are there.
    pub fn whole(&self, who: &Figure, pose: &mut Pose, model: &mut Vec<Mat4>) -> Vec3 {
        self.outside.pose.strike(who, &mut |_, _| None, pose, model);
        eyes(who.hands, model)
    }

    /// How the whole ghost is turned while it flies `way` and looks `ahead`: its own (left, up, ahead) in the world. It
    /// lies along its flight, head first; standing still it is upright.
    pub fn lies(&self, way: Vec3, pace: f32, ahead: Vec3) -> Quat {
        let head = Vec3::Y.lerp(way.normalize_or(Vec3::Y), eased(pace * 2.0)).normalize_or(Vec3::Y);
        let square = |d: Vec3| (d - head * d.dot(head)).normalize_or_zero();
        let chest = square(Vec3::NEG_Y).lerp(square(ahead), self.outside.chest_turned);
        let front = chest.try_normalize().unwrap_or_else(|| head.any_orthonormal_vector());
        frame_turn(Vec3::Y, Vec3::Z, head, front)
    }
}

/// The middle between the eyes, in the mesh's own space.
fn eyes(hands: &HandRig, model: &[Mat4]) -> Vec3 {
    match hands.eyes {
        [Some(l), Some(r)] => (pos(model, l) + pos(model, r)) * 0.5,
        _ => hands.head.map_or(Vec3::new(0.0, 1.6, 0.1), |j| pos(model, j) + Vec3::new(0.0, 0.08, 0.1)),
    }
}

#[cfg(test)]
#[path = "ghost_tests.rs"]
mod tests;

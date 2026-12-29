//! POSES FOR PHOTOGRAPHS (2026-12-24, docs/design/camera-blur.md section 4): a person standing still in a way
//! somebody wrote down, such as waving or doing a handstand. A pose is a row of data/characters/poses.ron, which says
//! what each number means; nothing here names one.
//!
//! HOW A ROW BECOMES A BODY (`PoseDef::strike`), in this order: a clip held at one moment, or no clip; the back and the head bent;
//! the arms and legs pointed the way the row says, elbows and knees bending the way they can; the whole body leant;
//! then put down, so that what it rests on (its lowest point, or its seat) is at the height the row says, the feet
//! that stand on the ground on it, and the hands that touch something at it. Directions and places are the person's
//! own (their left, up, ahead), so one row fits every body, tall and short.

use std::collections::BTreeMap;

use glam::{Mat4, Quat, Vec3};
use serde::Deserialize;

use crate::feet::{set_model_rotation, two_bone};
use crate::interact::{apply_grip, apply_limbs, frame_turn, HandTarget, Limbs};
use crate::pose::{model_matrices, Pose};
use crate::{ClipSet, FootRig, Grips, HandRig, HumanoidDef, Skeleton};

/// Its file under the data folder.
pub const FILE: &str = "characters/poses.ron";

/// Three numbers: to the person's left, up and ahead; or for a bend, forward, to their left and turned to their left.
pub(crate) type Three = (f32, f32, f32);

/// data/characters/poses.ron; its own words say what each field is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PoseDef {
    pub id: String,
    /// None is the body as it was made: straight, its arms out.
    #[serde(default)]
    pub from: Option<Still>,
    #[serde(default)]
    pub bends: BTreeMap<String, Three>,
    #[serde(default)]
    pub points: BTreeMap<String, Three>,
    #[serde(default)]
    pub left_hand: HandDef,
    #[serde(default)]
    pub right_hand: HandDef,
    #[serde(default)]
    pub lean: Three,
    pub rests: Rests,
    #[serde(default)]
    pub stands_on: Vec<Side>,
    #[serde(default)]
    pub looks_at_you: bool,
    #[serde(default)]
    pub holds: Option<Held>,
    #[serde(default)]
    pub with: Option<Partner>,
}

/// A clip of clips.ron, held at one moment.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Still {
    pub clip: String,
    #[serde(default)]
    pub at_s: f32,
}

/// One hand: which way its palm and its fingers point, how it is closed, and where it is put.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct HandDef {
    pub palm: Option<Three>,
    pub fingers: Option<Three>,
    pub grip: Option<String>,
    pub at: Option<Three>,
    /// The part of the body `at` is counted from, and all three turn with, such as their hips; without it, the spot
    /// they stand on.
    pub on: Option<String>,
}

/// How a person holds their back, their arms and their hands: what a row of poses.ron and one of standing.ron have in
/// common.
pub(crate) struct Shape<'a> {
    pub bends: &'a BTreeMap<String, Three>,
    pub points: &'a BTreeMap<String, Three>,
    /// Left, then right.
    pub hands: [&'a HandDef; 2],
}

/// What is at which height over the ground, metres.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub enum Rests {
    /// The lowest of the whole body.
    Lowest(f32),
    /// What they sit on.
    Seat(f32),
}

impl Rests {
    pub fn height_m(self) -> f32 {
        match self {
            Rests::Lowest(h) | Rests::Seat(h) => h,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Side {
    Left,
    Right,
}

/// A thing they hold: a row of data/machines/catalog.ron, this wide, its middle this far from the middle between
/// their two palms, so it is in the hands of anybody, tall or short.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Held {
    pub thing: String,
    pub wide_m: f32,
    pub at: Three,
}

/// A second person, who comes with the first.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Partner {
    pub pose: String,
    /// Where they stand from the first: to the first one's left, and ahead, metres; and how far they are turned from
    /// the way the first one faces, degrees.
    pub at: (f32, f32),
    pub turned_deg: f32,
}

/// Everybody's poses, in the file's order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Poses {
    pub poses: Vec<PoseDef>,
}

/// The body a pose is struck with: a person's own skeleton, with what was measured on their mesh.
pub struct Figure<'a> {
    pub skel: &'a Skeleton,
    pub humanoid: &'a HumanoidDef,
    pub hands: &'a HandRig,
    pub feet: Option<&'a FootRig>,
    pub clips: &'a ClipSet,
    pub grips: &'a Grips,
    /// How much larger they are drawn than their mesh, and how far their shoes' soles stand under it, mesh metres.
    pub scale: f32,
    pub lift: f32,
}

impl Figure<'_> {
    /// A height over the ground, metres, in the mesh's own space.
    pub fn height(&self, m: f32) -> f32 {
        m / self.scale - self.lift
    }
}

/// An elbow or a knee: the bone over it and the one under it, and the side of the first towards which the second
/// folds, at rest (a forearm comes forward, a shin goes back).
const HINGES: [(&str, &str, Vec3); 4] = [
    ("leftUpperArm", "leftLowerArm", Vec3::Z),
    ("rightUpperArm", "rightLowerArm", Vec3::Z),
    ("leftUpperLeg", "leftLowerLeg", Vec3::NEG_Z),
    ("rightUpperLeg", "rightLowerLeg", Vec3::NEG_Z),
];

/// A joint bent less than the first says nothing about which way it is turned; bent more than the second it says all.
const FOLD_DEG: (f32, f32) = (8.0, 35.0);

impl Poses {
    pub fn parse(text: &str) -> Result<Self, String> {
        let poses: Vec<PoseDef> = crate::parse_ron(text, "data/characters/poses.ron")?;
        for (i, p) in poses.iter().enumerate() {
            if poses[..i].iter().any(|o| o.id == p.id) {
                return Err(format!("data/characters/poses.ron: pose {} is listed twice", p.id));
            }
        }
        Ok(Poses { poses })
    }

    pub fn get(&self, id: &str) -> Option<&PoseDef> {
        self.poses.iter().find(|p| p.id == id)
    }

    /// Every name in it is one there is, and every number one a body can take.
    pub fn check(&self, humanoid: &HumanoidDef, clips: &ClipSet, grips: &Grips) -> Result<(), String> {
        for p in &self.poses {
            p.check(self, humanoid, clips, grips).map_err(|e| format!("data/characters/poses.ron: pose {}: {e}", p.id))?;
        }
        Ok(())
    }
}

/// The middle of each palm (left, right), with the joints at `model`, in the mesh's own space.
pub fn palms(hands: &HandRig, skel: &Skeleton, model: &[Mat4]) -> [Vec3; 2] {
    [0, 1].map(|side: usize| {
        let arm = &hands.arms[side];
        pos(model, arm.hand) + rot(model, arm.hand) * skel.rest_world_rotation(arm.hand).inverse() * arm.palm_offset
    })
}

fn v(t: Three) -> Vec3 {
    Vec3::new(t.0, t.1, t.2)
}

/// A bend, degrees: forward, to their left, turned to their left.
pub(crate) fn bent(t: Three) -> Quat {
    Quat::from_rotation_y(t.2.to_radians()) * Quat::from_rotation_x(t.0.to_radians()) * Quat::from_rotation_z(-t.1.to_radians())
}

pub(crate) fn pos(model: &[Mat4], j: usize) -> Vec3 {
    model[j].w_axis.truncate()
}

pub(crate) fn rot(model: &[Mat4], j: usize) -> Quat {
    model[j].to_scale_rotation_translation().1.normalize()
}

/// What of `d` stands square to `axis` (unit), as a direction; zero when nothing does.
fn square_to(d: Vec3, axis: Vec3) -> Vec3 {
    (d - axis * d.dot(axis)).normalize_or_zero()
}

impl PoseDef {
    pub(crate) fn check(&self, all: &Poses, humanoid: &HumanoidDef, clips: &ClipSet, grips: &Grips) -> Result<(), String> {
        if let Some(from) = &self.from {
            let clip = clips.index(&from.clip).ok_or_else(|| format!("clip {} is not in data/characters/clips.ron", from.clip))?;
            if !(0.0..=clips.get(clip).duration + 0.01).contains(&from.at_s) {
                return Err(format!("clip {} is {:.2} s long, so at_s must be within it", from.clip, clips.get(clip).duration));
            }
        }
        self.shape().check(humanoid, grips)?;
        if !turns(self.lean) {
            return Err("lean bends by more than a whole turn".into());
        }
        if !(-1.0..=5.0).contains(&self.rests.height_m()) {
            return Err("rests: from -1 to 5 metres over the ground".into());
        }
        if let Some(h) = &self.holds {
            if !((0.01..=5.0).contains(&h.wide_m) && v(h.at).is_finite() && v(h.at).length() <= 10.0) {
                return Err("holds: from 0.01 to 5 metres wide, within reach".into());
            }
        }
        if let Some(w) = &self.with {
            if all.get(&w.pose).is_none() {
                return Err(format!("with names pose {}, which is not in this file", w.pose));
            }
            if !(w.at.0.abs() <= 10.0 && w.at.1.abs() <= 10.0 && w.turned_deg.is_finite()) {
                return Err("with: within 10 metres".into());
            }
        }
        Ok(())
    }

    fn shape(&self) -> Shape<'_> {
        Shape { bends: &self.bends, points: &self.points, hands: [&self.left_hand, &self.right_hand] }
    }

    /// Put `pose` and `model` (every joint in the mesh's own space) into this pose. `low` says how low the body, or
    /// what it sits on, reaches with its joints at the matrices given, in that space; None where it cannot be measured.
    pub fn strike(&self, f: &Figure, low: &mut dyn FnMut(&[Mat4], Rests) -> Option<f32>, pose: &mut Pose, model: &mut Vec<Mat4>) {
        let (skel, humanoid) = (f.skel, f.humanoid);
        *pose = skel.rest_pose();
        if let Some((from, c)) = self.from.as_ref().and_then(|s| Some((s, f.clips.index(&s.clip)?))) {
            f.clips.get(c).sample(skel, from.at_s, pose);
        }
        model_matrices(skel, pose, model);

        let shape = self.shape();
        shape.bend(skel, humanoid, pose, model);
        shape.point(skel, humanoid, pose, model);
        shape.turn_hands(skel, f.hands, f.grips, pose, model);
        crate::retarget::apply_twists(skel, humanoid, pose);
        model_matrices(skel, pose, model);

        let hips = f.hands.hips;
        if self.lean != (0.0, 0.0, 0.0) {
            let leant = (bent(self.lean) * rot(model, hips)).normalize();
            set_model_rotation(skel, pose, model, hips, leant);
        }

        // Down onto what it rests on, over the spot they stand at.
        let now = pos(model, hips);
        let down = low(model, self.rests).map_or(0.0, |l| f.height(self.rests.height_m()) - l);
        let parent = skel.parents[hips].map_or(skel.outer[hips], |p| model[p]);
        pose.joints[hips].t = parent.inverse().transform_point3(now + Vec3::Y * down);
        model_matrices(skel, pose, model);

        if let Some(rig) = f.feet {
            for side in &self.stands_on {
                let side = if *side == Side::Left { 0 } else { 1 };
                let leg = rig.legs[side];
                let sole = rig.sole_points(side, model).iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
                let ankle = pos(model, leg.foot) + Vec3::Y * (f.height(0.0) - sole);
                let flat = rot(model, leg.foot);
                let (a, b, c) = (pos(model, leg.upper), pos(model, leg.lower), pos(model, leg.foot));
                let toes = pos(model, leg.toes) - c;
                let ahead = Vec3::new(toes.x, 0.0, toes.z).try_normalize().unwrap_or(Vec3::Z);
                let (ra, rb) = two_bone(a, b, c, ankle, rot(model, leg.upper), rot(model, leg.lower), ahead);
                set_model_rotation(skel, pose, model, leg.upper, ra);
                set_model_rotation(skel, pose, model, leg.lower, rb);
                set_model_rotation(skel, pose, model, leg.foot, flat);
            }
        }
        shape.place_hands(skel, humanoid, f.hands, f.grips, f.scale, f.lift, pose, model);
    }
}

/// A bend is a turn, no more than once round.
fn turns(b: Three) -> bool {
    v(b).is_finite() && v(b).abs().max_element() <= 360.0
}

impl Shape<'_> {
    /// Every name in it is one there is, and every number one a body can take.
    pub fn check(&self, humanoid: &HumanoidDef, grips: &Grips) -> Result<(), String> {
        for (joint, b) in self.bends {
            if humanoid.role_index(joint).is_none() {
                return Err(format!("bends names {joint}, which is not a joint of data/characters/skeletons/humanoid.ron"));
            }
            if !turns(*b) {
                return Err(format!("{joint} bends by more than a whole turn"));
            }
        }
        for (joint, d) in self.points {
            let aims = humanoid.role_index(joint).is_some_and(|r| humanoid.roles[r].aim.is_some());
            if !aims || joint.ends_with("Hand") {
                return Err(format!("points names {joint}, which is not an arm, a leg or a foot"));
            }
            if !(v(*d).is_finite() && v(*d).length() > 1.0e-3) {
                return Err(format!("{joint} must point somewhere"));
            }
        }
        for hand in self.hands {
            if let Some(g) = hand.grip.as_deref().filter(|g| grips.index(g).is_none()) {
                return Err(format!("grip {g} is not in data/characters/grips.ron"));
            }
            for d in [hand.palm, hand.fingers, hand.at].into_iter().flatten() {
                if !(v(d).is_finite() && v(d).length() <= 10.0) {
                    return Err("a hand is out of reach".into());
                }
            }
            if hand.at.is_some() && (hand.palm.is_none() || hand.fingers.is_none()) {
                return Err("a hand with `at` needs `palm` and `fingers` too".into());
            }
            if let Some(on) = &hand.on {
                // Not an arm: the two hands are put in their places one after the other.
                let limb = on.starts_with("left") || on.starts_with("right");
                if humanoid.role_index(on).is_none() || (limb && !on.ends_with("Leg")) {
                    return Err(format!("a hand lies on {on}, which is not a part of the back, the head or the legs"));
                }
                if hand.at.is_none() {
                    return Err("a hand with `on` needs `at` too".into());
                }
            }
        }
        Ok(())
    }

    /// The back, the neck and the head bent, from the body outwards.
    pub fn bend(&self, skel: &Skeleton, humanoid: &HumanoidDef, pose: &mut Pose, model: &mut Vec<Mat4>) {
        for &j in &skel.order {
            let Some(b) = skel.roles[j].and_then(|r| self.bends.get(&humanoid.roles[r].role)) else { continue };
            let turned = (bent(*b) * rot(model, j)).normalize();
            set_model_rotation(skel, pose, model, j, turned);
        }
    }

    /// The hands that are put nowhere turned the way they face, and both closed the way they are held. `model` is not
    /// refreshed for the fingers.
    pub fn turn_hands(&self, skel: &Skeleton, hands: &HandRig, grips: &Grips, pose: &mut Pose, model: &mut Vec<Mat4>) {
        for (arm, hand) in hands.arms.iter().zip(self.hands) {
            if hand.at.is_none() && (hand.palm.is_some() || hand.fingers.is_some()) {
                let now = (rot(model, arm.hand) * skel.rest_world_rotation(arm.hand).inverse()).normalize();
                let fingers = hand.fingers.map_or(now * arm.along_rest, v);
                let turn = frame_turn(arm.along_rest, arm.palm_rest, fingers, hand.palm.map_or(now * arm.palm_rest, v));
                set_model_rotation(skel, pose, model, arm.hand, (turn * skel.rest_world_rotation(arm.hand)).normalize());
            }
            if let Some(g) = hand.grip.as_deref().and_then(|g| grips.index(g)) {
                apply_grip(arm, skel, pose, &grips.grips[g], 1.0);
            }
        }
    }

    /// The hands that are put somewhere put there, on somebody drawn `scale` times as large as their mesh whose soles
    /// are `lift` under it; and the twists in the arms and legs worked out again.
    #[allow(clippy::too_many_arguments)]
    pub fn place_hands(&self, skel: &Skeleton, humanoid: &HumanoidDef, hands: &HandRig, grips: &Grips, scale: f32, lift: f32, pose: &mut Pose, model: &mut Vec<Mat4>) {
        let mut limbs = Limbs { weight: 1.0, ..Default::default() };
        for (target, h) in limbs.hands.iter_mut().zip(self.hands) {
            let (Some(at), Some(palm), Some(fingers)) = (h.at, h.palm, h.fingers) else { continue };
            let part = h.on.as_deref().and_then(|on| skel.joint_by_role(humanoid, on));
            let (from, turn) = match part {
                Some(j) => (pos(model, j), (rot(model, j) * skel.rest_world_rotation(j).inverse()).normalize()),
                None => (Vec3::Y * -lift, Quat::IDENTITY),
            };
            *target = Some(HandTarget { at: from + turn * (v(at) / scale), palm: turn * v(palm), fingers: turn * v(fingers), grip: h.grip.as_deref().and_then(|g| grips.index(g)) });
        }
        apply_limbs(hands, None, skel, humanoid, grips, pose, model, &limbs);
    }

    /// The arms, the legs and the feet pointed the way the row says, from the body outwards.
    pub fn point(&self, skel: &Skeleton, humanoid: &HumanoidDef, pose: &mut Pose, model: &mut Vec<Mat4>) {
        // A foot nobody points stays as level as the clip has it, wherever its leg goes.
        let feet = [("leftUpperLeg", "leftLowerLeg", "leftFoot"), ("rightUpperLeg", "rightLowerLeg", "rightFoot")];
        let level: Vec<(usize, Quat)> = feet
            .iter()
            .filter(|(u, l, foot)| (self.points.contains_key(*u) || self.points.contains_key(*l)) && !self.points.contains_key(*foot))
            .filter_map(|(_, _, foot)| skel.joint_by_role(humanoid, foot))
            .map(|j| (j, rot(model, j)))
            .collect();
        for &j in &skel.order {
            let Some(def) = skel.roles[j].map(|r| &humanoid.roles[r]) else { continue };
            let (Some(d), Some(end)) = (self.points.get(&def.role), def.aim.as_deref().and_then(|a| skel.joint_by_role(humanoid, a))) else { continue };
            let want = v(*d).normalize();
            let now = (pos(model, end) - pos(model, j)).normalize_or_zero();
            let mut turned = (Quat::from_rotation_arc(now, want) * rot(model, j)).normalize();
            // Turned about itself until the elbow or the knee can fold the way the next bone points.
            if let Some((_, next, folds)) = HINGES.iter().find(|h| h.0 == def.role).and_then(|h| Some((h.0, self.points.get(h.1)?, h.2))) {
                let next = v(*next).normalize();
                let fold = want.dot(next).clamp(-1.0, 1.0).acos().to_degrees();
                let sure = ((fold - FOLD_DEG.0) / (FOLD_DEG.1 - FOLD_DEG.0)).clamp(0.0, 1.0);
                let inside = square_to(turned * skel.rest_world_rotation(j).inverse() * folds, want);
                let to = square_to(next, want);
                if inside != Vec3::ZERO && to != Vec3::ZERO {
                    let by = inside.cross(to).dot(want).atan2(inside.dot(to));
                    turned = (Quat::from_axis_angle(want, by * sure) * turned).normalize();
                }
            }
            set_model_rotation(skel, pose, model, j, turned);
        }
        for (j, r) in level {
            set_model_rotation(skel, pose, model, j, r);
        }
    }
}

#[cfg(test)]
#[path = "poses_tests.rs"]
mod tests;

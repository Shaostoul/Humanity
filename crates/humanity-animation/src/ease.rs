//! A CLIP MADE EASIER, at load (2026-12-24, docs/design/character-animation.md section 9): the CC0 library
//! our clips come from is made for a fighter, who stands with the feet half a metre apart, one of them turned
//! out, and walks with closed fists. A row of `data/characters/clips.ron` can ask for its feet nearer each
//! other (`feet`) and its fingers opened toward another clip's (`hands`); everything else in the clip, the
//! breathing and the sway with it, plays on.

use glam::{Mat4, Quat, Vec3};
use serde::Deserialize;

use crate::feet::{set_model_rotation, solve_leg, FootRig};
use crate::pose::{model_matrices, nlerp, Pose};
use crate::{Clip, HumanoidDef, Skeleton};

/// How a body stands in a clip, on the average over it.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct StandDef {
    /// The ankles this far apart, side to side, metres.
    pub apart_m: f32,
    /// The left one this far ahead of the right one, metres.
    pub ahead_m: f32,
    /// Each foot turned out this far, degrees.
    pub out_deg: f32,
    /// The knees bent this far, degrees.
    pub knees_deg: f32,
}

/// Whose fingers a clip's are opened toward, and how far (0 as they are, 1 all the way).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct HandsDef {
    pub like: String,
    pub by: f32,
}

/// One frame of a clip as a pose.
fn frame(clip: &Clip, skel: &Skeleton, f: usize, out: &mut Pose) {
    out.joints.clear();
    out.joints.extend_from_slice(&skel.rest);
    for (j, o) in out.joints.iter_mut().enumerate() {
        if let Some(r) = clip.rotations.get(j).and_then(|r| r.as_ref()) {
            o.r = r[f];
        }
        if let Some(t) = clip.translations.get(j).and_then(|t| t.as_ref()) {
            o.t += t[f];
        }
    }
}

/// Where a foot stands, its leg's hip, and which way it points along the ground (radians, 0 ahead, more to the
/// body's left).
struct Foot {
    ankle: Vec3,
    hip: Vec3,
    points: f32,
}

fn foot(rig: &FootRig, model: &[Mat4], i: usize) -> Foot {
    let at = |k: usize| model[k].w_axis.truncate();
    let leg = rig.legs[i];
    let along = at(leg.toes) - at(leg.foot);
    Foot { ankle: at(leg.foot), hip: at(leg.upper), points: along.x.atan2(along.z) }
}

/// Stand a clip's feet as `want` says: every frame's feet are moved and turned by the same amount, so what
/// moves in the clip still does, and the hips rise or sink by the same amount to give the knees their bend.
pub fn ease_feet(clip: &mut Clip, skel: &Skeleton, rig: &FootRig, want: &StandDef) {
    if clip.frames == 0 {
        return;
    }
    let (mut pose, mut model) = (Pose::default(), Vec::new());
    let feet: Vec<[Foot; 2]> = (0..clip.frames)
        .map(|f| {
            frame(clip, skel, f, &mut pose);
            model_matrices(skel, &pose, &mut model);
            [0, 1].map(|i| foot(rig, &model, i))
        })
        .collect();
    let n = feet.len() as f32;
    let mean = [0, 1].map(|i| feet.iter().map(|f| f[i].ankle).sum::<Vec3>() / n);
    let points = [0, 1].map(|i| feet.iter().map(|f| f[i].points.sin()).sum::<f32>().atan2(feet.iter().map(|f| f[i].points.cos()).sum::<f32>()));
    let middle = (mean[0] + mean[1]) * 0.5;
    let half = Vec3::new(want.apart_m, 0.0, want.ahead_m) * 0.5;
    let shift = [middle + half - mean[0], middle - half - mean[1]].map(|d| Vec3::new(d.x, 0.0, d.z));
    let turn = [want.out_deg.to_radians() - points[0], -want.out_deg.to_radians() - points[1]].map(Quat::from_rotation_y);

    // The hips' height: from hip to ankle, a leg of these bones spans this far with its knee bent so.
    let bones = |i: usize| {
        let (a, b, c) = (rig.legs[i].upper, rig.legs[i].lower, rig.legs[i].foot);
        ((skel.rest_position(b) - skel.rest_position(a)).length(), (skel.rest_position(c) - skel.rest_position(b)).length())
    };
    let span = |i: usize| {
        let (u, l) = bones(i);
        (u * u + l * l + 2.0 * u * l * want.knees_deg.to_radians().cos()).sqrt()
    };
    let spans = [span(0), span(1)];
    let over = |rise: f32| feet.iter().map(|f| (0..2).map(|i| (f[i].hip + Vec3::Y * rise - f[i].ankle - shift[i]).length() - spans[i]).sum::<f32>()).sum::<f32>();
    let (mut low, mut high) = (-0.3, 0.3);
    for _ in 0..24 {
        let mid = (low + high) * 0.5;
        if over(mid) < 0.0 {
            low = mid;
        } else {
            high = mid;
        }
    }
    let rise = (low + high) * 0.5;

    for f in 0..clip.frames {
        frame(clip, skel, f, &mut pose);
        model_matrices(skel, &pose, &mut model);
        let above = match skel.parents[rig.hips] {
            Some(p) => model[p],
            None => skel.outer[rig.hips],
        };
        let up = above.inverse().transform_vector3(Vec3::Y * rise);
        let was = [0, 1].map(|i| (model[rig.legs[i].foot].w_axis.truncate(), model[rig.legs[i].foot].to_scale_rotation_translation().1.normalize()));
        pose.joints[rig.hips].t += up;
        if let Some(Some(t)) = clip.translations.get_mut(rig.hips) {
            t[f] += up;
        }
        model_matrices(skel, &pose, &mut model);
        for i in 0..2 {
            let leg = rig.legs[i];
            // The whole leg turned with its foot, so the knee stays over the toes; then the ankle to its place.
            let thigh = model[leg.upper].to_scale_rotation_translation().1.normalize();
            set_model_rotation(skel, &mut pose, &mut model, leg.upper, turn[i] * thigh);
            solve_leg(skel, &mut pose, &mut model, leg, was[i].0 + shift[i], turn[i] * was[i].1);
            for k in [leg.upper, leg.lower, leg.foot] {
                if let Some(Some(r)) = clip.rotations.get_mut(k) {
                    r[f] = pose.joints[k].r;
                }
            }
        }
    }
}

/// Open a clip's fingers toward those of `like`, as they are when it starts.
pub fn ease_hands(clip: &mut Clip, like: &Clip, skel: &Skeleton, humanoid: &HumanoidDef, by: f32) {
    for side in 0..2 {
        let hand = skel.joint_by_role(humanoid, ["leftHand", "rightHand"][side]);
        for k in crate::library::hand_joints(skel, humanoid, side) {
            if Some(k) == hand {
                continue;
            }
            let to = like.rotations.get(k).and_then(|r| r.as_ref()).and_then(|r| r.first().copied()).unwrap_or(skel.rest[k].r);
            if let Some(Some(r)) = clip.rotations.get_mut(k) {
                for q in r.iter_mut() {
                    *q = nlerp(*q, to, by.clamp(0.0, 1.0));
                }
            }
        }
    }
}

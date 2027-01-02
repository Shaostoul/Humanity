//! GESTURES (how a hit feels, 2026-12-23; docs/design/alien-invasions.md section 14): a short clip laid
//! over whatever the body is doing, such as a punch thrown while walking. The locomotion graph goes on
//! moving the legs and the hips; the gesture has the joints from the spine up ([`Part::Upper`]), or only
//! the arms ([`Part::Arms`], the first-person body, whose head carries the view).
//!
//! HOW IT IS LAID OVER. Joint by joint in each joint's own frame, except where the part begins: a punch
//! turns the hips as well, and a spine that copied only its own share would send the fist off to the side.
//! So the first joint of the part takes the way it FACES in the clip, whatever the hips under it do.
//!
//! The gestures, their clips and when each blow lands are data: `data/characters/gestures.ron`.

use glam::Quat;
use serde::Deserialize;

use crate::pose::{nlerp, Pose};
use crate::{ClipSet, HumanoidDef, Skeleton};

/// data/characters/gestures.ron; its own words say what each number is.
#[derive(Debug, Clone, Deserialize)]
pub struct Gestures {
    pub fade_in_s: f32,
    pub fade_out_s: f32,
    pub gestures: Vec<GestureDef>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GestureDef {
    pub id: String,
    pub clips: Vec<GestureClip>,
    #[serde(default = "one")]
    pub rate: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GestureClip {
    pub clip: String,
    pub lands_s: f32,
    pub until_s: f32,
}

fn one() -> f32 {
    1.0
}

/// Which joints a gesture has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// From the spine up.
    Upper,
    /// The two arms and nothing else.
    Arms,
}

/// Where a gesture is: its clip, the second in it, and how much of it shows, 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Playing<'a> {
    pub clip: &'a str,
    pub at_s: f32,
    pub weight: f32,
}

impl Gestures {
    pub fn parse(text: &str) -> Result<Self, String> {
        crate::parse_ron(text, "data/characters/gestures.ron")
    }

    /// Every clip is one of the body's, and every number can be played.
    pub fn check(&self, clips: &ClipSet) -> Result<(), String> {
        let bad = |g: &GestureDef, what: &str| Err(format!("data/characters/gestures.ron: gesture {}: {what}", g.id));
        if !(self.fade_in_s > 0.0 && self.fade_out_s > 0.0) {
            return Err("data/characters/gestures.ron: the two fades must be longer than no time".into());
        }
        for g in &self.gestures {
            if g.clips.is_empty() {
                return bad(g, "it has no clip");
            }
            if !(0.1..=5.0).contains(&g.rate) {
                return bad(g, "its rate must be from 0.1 to 5");
            }
            for c in &g.clips {
                let Some(i) = clips.index(&c.clip) else { return bad(g, &format!("clip {} is not in data/characters/clips.ron", c.clip)) };
                if !(c.lands_s >= 0.0 && c.lands_s < c.until_s && c.until_s <= clips.get(i).duration + 0.01) {
                    return bad(g, &format!("clip {} must land before it ends, and end within its {:.2} s", c.clip, clips.get(i).duration));
                }
            }
        }
        Ok(())
    }

    /// Where gesture `id` is `t` seconds after it was asked for, when its blow lands `lands_in_s` seconds
    /// after that; `nth` picks the clip, in turn. None before it starts, when it is over, and for an id
    /// there is no gesture for.
    pub fn at(&self, id: &str, nth: u32, t: f32, lands_in_s: f32) -> Option<Playing<'_>> {
        let g = self.gestures.iter().find(|g| g.id == id)?;
        let c = &g.clips[nth as usize % g.clips.len()];
        let start = (c.lands_s - lands_in_s * g.rate).max(0.0);
        let at_s = start + t * g.rate;
        if t < 0.0 || at_s >= c.until_s {
            return None;
        }
        let weight = (t / self.fade_in_s).min((c.until_s - at_s) / g.rate / self.fade_out_s).clamp(0.0, 1.0);
        Some(Playing { clip: &c.clip, at_s, weight: weight * weight * (3.0 - 2.0 * weight) })
    }
}

/// The way joint `j` faces in `pose`, in the frame of the skeleton's root.
pub(crate) fn facing(skel: &Skeleton, pose: &Pose, j: usize) -> Quat {
    let mut at = Some(j);
    let mut q = Quat::IDENTITY;
    while let Some(i) = at {
        q = pose.joints.get(i).map_or(skel.rest[i].r, |t| t.r) * q;
        at = skel.parents[i];
    }
    q
}

/// Lay `over` on `pose` by `weight`, on the joints of `part` alone. Only turns are taken: every bone
/// keeps its length and the hips their place.
pub fn lay_over(part: Part, skel: &Skeleton, humanoid: &HumanoidDef, over: &Pose, weight: f32, pose: &mut Pose) {
    let n = pose.joints.len().min(over.joints.len());
    if weight <= 0.0 || n < skel.joint_count() {
        return;
    }
    let first: &[&[&str]] = match part {
        Part::Upper => &[&["spine"]],
        // The shoulder where the body has one, else the upper arm.
        Part::Arms => &[&["leftShoulder", "leftUpperArm"], &["rightShoulder", "rightUpperArm"]],
    };
    let first: Vec<usize> = first.iter().filter_map(|names| names.iter().find_map(|r| skel.joint_by_role(humanoid, r))).collect();
    let mut within = vec![false; n];
    for &j in &skel.order {
        let parent = skel.parents[j];
        if first.contains(&j) {
            within[j] = true;
            let (under_now, under_over) = parent.map_or((Quat::IDENTITY, Quat::IDENTITY), |p| (facing(skel, pose, p), facing(skel, over, p)));
            let want = (under_now.inverse() * under_over * over.joints[j].r).normalize();
            pose.joints[j].r = nlerp(pose.joints[j].r, want, weight);
        } else if parent.is_some_and(|p| within[p]) {
            within[j] = true;
            pose.joints[j].r = nlerp(pose.joints[j].r, over.joints[j].r, weight);
        }
    }
    crate::retarget::apply_twists(skel, humanoid, pose);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{body_rig, humanoid};
    use crate::pose::model_matrices;
    use glam::Vec3;

    fn two() -> Gestures {
        Gestures::parse(
            r#"(fade_in_s: 0.1, fade_out_s: 0.2, gestures: [
                (id: "strike", clips: [(clip: "a", lands_s: 0.3, until_s: 0.8), (clip: "b", lands_s: 0.2, until_s: 0.6)]),
                (id: "swing", clips: [(clip: "a", lands_s: 0.4, until_s: 0.8)], rate: 2.0)])"#,
        )
        .unwrap()
    }

    /// THE BLOW IS SEEN WHEN IT IS HEARD: `lands_in_s` seconds after a gesture was asked for, the clip is
    /// at the moment its blow lands, whatever speed it plays at; it comes and goes gently; and the clips
    /// take turns.
    /// RED 2026-12-23 with every clip played from its start: "strike 0" was at 0.15 s, not 0.3.
    #[test]
    fn a_gesture_lands_when_the_blow_does() {
        let g = two();
        let at = |id, nth, t| g.at(id, nth, t, 0.15);
        for (id, nth, clip, lands) in [("strike", 0, "a", 0.3), ("strike", 1, "b", 0.2), ("strike", 2, "a", 0.3), ("swing", 0, "a", 0.4)] {
            let p = at(id, nth, 0.15).unwrap();
            assert!(p.clip == clip && (p.at_s - lands).abs() < 1e-5 && p.weight > 0.99, "{id} {nth}: {p:?}");
        }
        assert_eq!(at("strike", 0, 0.0).unwrap().weight, 0.0, "it starts from what the body was doing");
        assert!(at("strike", 0, 0.6).unwrap().weight < 0.3, "and goes back to it");
        assert!(at("strike", 0, 0.66).is_none() && at("dance", 0, 0.1).is_none());
    }

    /// A PUNCH GOES WHERE THE BODY FACES, AND THE LEGS ARE LEFT ALONE. The clip turns the hips and the
    /// spine; laid over a standing body, the chest faces as it does in the clip and neither the hips nor a
    /// foot has moved. In first person only the arms go: the head, which carries the view, is where it was.
    /// RED 2026-12-23 with the arms' part begun at the spine: "spine moved".
    #[test]
    fn a_gesture_leaves_the_legs_and_in_first_person_the_head() {
        let h = humanoid();
        let (joints, map) = body_rig();
        let skel = Skeleton::from_skin(&joints, &map, &h).unwrap();
        let j = |r: &str| skel.joint_by_role(&h, r).unwrap();
        let stand = Pose { joints: skel.rest.clone() };
        let mut punch = stand.clone();
        for (role, q) in [("hips", Quat::from_rotation_y(0.7)), ("spine", Quat::from_rotation_y(0.4)), ("head", Quat::from_rotation_x(0.3)), ("rightUpperArm", Quat::from_rotation_y(1.2)), ("leftUpperLeg", Quat::from_rotation_x(0.5))] {
            punch.joints[j(role)].r = punch.joints[j(role)].r * q;
        }
        let places = |p: &Pose| {
            let mut m = Vec::new();
            model_matrices(&skel, p, &mut m);
            m
        };
        let (was, clip) = (places(&stand), places(&punch));
        let turned = |m: &[glam::Mat4], j: usize| m[j].transform_vector3(Vec3::Z).normalize();

        let mut up = stand.clone();
        lay_over(Part::Upper, &skel, &h, &punch, 1.0, &mut up);
        let now = places(&up);
        for r in ["hips", "leftFoot", "rightFoot"] {
            assert!(now[j(r)].abs_diff_eq(was[j(r)], 1e-5), "{r} moved");
        }
        for r in ["spine", "head", "rightUpperArm"] {
            assert!(turned(&now, j(r)).distance(turned(&clip, j(r))) < 1e-3, "{r} faces {:?}, in the clip {:?}", turned(&now, j(r)), turned(&clip, j(r)));
        }

        let mut arms = stand.clone();
        lay_over(Part::Arms, &skel, &h, &punch, 1.0, &mut arms);
        let now = places(&arms);
        for r in ["hips", "spine", "head", "leftFoot"] {
            assert!(now[j(r)].abs_diff_eq(was[j(r)], 1e-5), "{r} moved");
        }
        assert!(turned(&now, j("rightUpperArm")).distance(turned(&clip, j("rightUpperArm"))) < 1e-3, "the arm goes the clip's way");

        let mut none = stand.clone();
        lay_over(Part::Upper, &skel, &h, &punch, 0.0, &mut none);
        assert_eq!(none, stand);
    }
}

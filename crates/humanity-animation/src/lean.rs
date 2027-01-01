//! A BODY LEANS INTO IT (operator, 2026-12-28: "movement looks unnatural/sudden. No like windup or anything."): who gathers speed leans
//! the way they gather it, who stops leans back against it, and who walks a curve leans into that, because a body is only carried
//! faster by leaning on its feet. The clips know no starts or stops, so the trunk does this over any of them: a turn shared out over
//! the spine, with the neck turning back to keep the eyes level. The feet stay the walk's own. How much is data (`lean` in
//! data/characters/locomotion.ron).

use glam::{Quat, Vec2, Vec3};
use serde::Deserialize;

use crate::{HumanoidDef, LocomotionInput, Pose, Skeleton};

/// `lean` in data/characters/locomotion.ron.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
pub struct LeanDef {
    /// Degrees for every metre a second gained in a second, and the most of them.
    pub per_mps2: f32,
    pub most: f32,
    /// How softly it comes and goes, seconds.
    pub follows_s: f32,
    /// Each joint's share, by role: together 1 over the spine, below 0 where it turns back.
    pub shares: Vec<(String, f32)>,
}

/// How one body leans now.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Lean {
    was: Option<Vec2>,
    /// To its left and forward, radians.
    pub turn: Vec2,
}

impl Lean {
    /// One frame on: what it does now against what it did then.
    pub fn step(&mut self, def: &LeanDef, now: &LocomotionInput, dt: f32) {
        if !(dt > 0.0) {
            return;
        }
        let v = Vec2::new(now.side, now.speed);
        // Going round a curve is gathering speed to the side of it. (None is gathered by somebody in the air.)
        let gained = self.was.map_or(Vec2::ZERO, |was| (v - was) / dt) + Vec2::new(now.speed * now.turn_rate, 0.0);
        let want = if now.airborne > 0.0 { Vec2::ZERO } else { (gained * def.per_mps2.to_radians()).clamp_length_max(def.most.to_radians()) };
        self.turn += (want - self.turn) * (1.0 - (-dt / def.follows_s.max(1e-3)).exp());
        self.was = Some(v);
    }

    /// Lay it on a pose, `weight` of it.
    pub fn lay(&self, def: &LeanDef, skel: &Skeleton, humanoid: &HumanoidDef, weight: f32, pose: &mut Pose) {
        let angle = self.turn.length() * weight;
        if angle < 1e-4 || pose.joints.len() < skel.joint_count() {
            return;
        }
        // The body faces +Z with its left at +X: the axis lies across the way it leans.
        let axis = Vec3::Y.cross(Vec3::new(self.turn.x, 0.0, self.turn.y)).normalize_or_zero();
        for (role, share) in &def.shares {
            let Some(j) = skel.joint_by_role(humanoid, role) else { continue };
            let under = skel.parents[j].map_or(Quat::IDENTITY, |p| crate::gesture::facing(skel, pose, p));
            let r = pose.joints[j].r;
            pose.joints[j].r = (under.inverse() * Quat::from_axis_angle(axis, angle * share) * under * r).normalize();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{body_rig, humanoid};
    use crate::pose::model_matrices;

    fn def() -> LeanDef {
        let text = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/characters/locomotion.ron")).unwrap();
        crate::Graph::parse(&text).unwrap().lean
    }

    /// The most a body leans forward and back (degrees) through a start to `top` m/s in 0.45 s, a walk, and a stop in 0.25 s, at `fps`.
    fn walk(top: f32, fps: f32) -> [f32; 3] {
        let (def, dt) = (def(), 1.0 / fps);
        let (mut lean, mut forward, mut back, mut steady) = (Lean::default(), 0.0f32, 0.0f32, 0.0f32);
        for i in 0..(4.0 * fps) as u32 {
            let t = i as f32 * dt;
            let speed = top * if t < 2.0 { (t / 0.45).min(1.0) } else { (1.0 - (t - 2.0) / 0.25).max(0.0) };
            lean.step(&def, &LocomotionInput { speed, ..Default::default() }, dt);
            forward = forward.max(lean.turn.y);
            back = back.min(lean.turn.y);
            if (1.8..2.0).contains(&t) {
                steady = steady.max(lean.turn.length());
            }
        }
        assert!(lean.turn.length() < 0.004, "they stand straight again");
        [forward, back, steady].map(f32::to_degrees)
    }

    /// A START LEANS FORWARD, A STOP BACK, a steady walk neither; as much at 20 frames a second as at 60, and never more than the most.
    #[test]
    fn a_body_leans_into_its_start_and_against_its_stop() {
        for top in [1.4, 5.0] {
            let (slow, fast) = (walk(top, 20.0), walk(top, 60.0));
            eprintln!("to {top} m/s: {fast:?} degrees at 60 frames a second, {slow:?} at 20");
            for [forward, back, steady] in [slow, fast] {
                assert!(forward > 2.0 && back < -2.0 && steady < 0.3, "{forward} {back} {steady}");
                assert!(forward.max(-back) <= def().most + 1e-3);
            }
            assert!((slow[0] - fast[0]).abs() < 1.5 && (slow[1] - fast[1]).abs() < 1.5, "{slow:?} {fast:?}");
        }
    }

    /// The head goes the way they gather speed and stays level, the hips stay; round a curve to the left they lean to the left.
    #[test]
    fn the_trunk_leans_and_the_eyes_stay_level() {
        let (humanoid, def, (joints, map)) = (humanoid(), def(), body_rig());
        let skel = Skeleton::from_skin(&joints, &map, &humanoid).unwrap();
        assert!((def.shares.iter().map(|s| s.1).filter(|s| *s > 0.0).sum::<f32>() - 1.0).abs() < 1e-4);
        let rest = Pose { joints: skel.rest.clone() };
        let at = |pose: &Pose, role: &str| {
            let mut m = Vec::new();
            model_matrices(&skel, pose, &mut m);
            let m = m[skel.joint_by_role(&humanoid, role).unwrap()];
            (m.w_axis.truncate(), Quat::from_mat4(&m))
        };
        let mut curve = Lean::default();
        (0..60).for_each(|_| curve.step(&def, &LocomotionInput { speed: 3.0, turn_rate: 1.0, ..Default::default() }, 1.0 / 60.0));
        assert!(curve.turn.x > 0.02 && curve.turn.y.abs() < 0.02, "{curve:?}");
        for (turn, way) in [(Vec2::new(0.0, 0.14), Vec3::Z), (Vec2::new(0.14, 0.0), Vec3::X)] {
            let mut pose = rest.clone();
            Lean { was: None, turn }.lay(&def, &skel, &humanoid, 1.0, &mut pose);
            let ((was, level), (now, turned)) = (at(&rest, "head"), at(&pose, "head"));
            assert!((now - was).dot(way) > 0.02, "the head went {:?}", now - was);
            assert!(level.angle_between(turned) < 0.14 * 0.5, "the head turned {} rad", level.angle_between(turned));
            assert!((at(&pose, "hips").0 - at(&rest, "hips").0).length() < 1e-5);
        }
    }
}

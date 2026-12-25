//! A CLIP MADE EASIER, at load (2026-12-24, docs/design/character-animation.md section 9): the CC0 library
//! our clips come from is made for a fighter, who walks with closed fists. A row of `data/characters/clips.ron`
//! can ask for its fingers opened toward another clip's (`hands`); everything else in the clip plays on.

use serde::Deserialize;

use crate::pose::nlerp;
use crate::{Clip, HumanoidDef, Skeleton};

/// Whose fingers a clip's are opened toward, and how far (0 as they are, 1 all the way).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct HandsDef {
    pub like: String,
    pub by: f32,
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

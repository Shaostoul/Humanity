//! STRAIGHT BACKS (2027-01-01). The library's people stoop: in its walk the upper back leans 18 degrees ahead of the hips and the head
//! looks 15 degrees down at the ground, and who sits leans 23. Carried over turn by turn (`retarget`), ours stooped as much. A clip says
//! how much of that stays (`ClipDef::stoop`): the lean of each bone of the back and of the head over the hips', on the mean of the whole
//! clip, is made that much smaller, by the same turn in every frame, so the back goes on moving as it was recorded and a loop stays
//! a loop. Hips, arms, hands and legs keep the turns they have in the world; the collarbones go with the chest.

use glam::{Quat, Vec3};

use crate::clip::Clip;
use crate::{HumanoidDef, Skeleton};

/// What is straightened, and the bone whose turn each takes.
const BACK: [(&str, &str); 7] =
    [("spine", "spine"), ("chest", "chest"), ("upperChest", "upperChest"), ("neck", "neck"), ("head", "head"), ("leftShoulder", "upperChest"), ("rightShoulder", "upperChest")];

/// Every joint's turn in the body's own space in frame `f`.
pub fn turns(clip: &Clip, skel: &Skeleton, f: usize) -> Vec<Quat> {
    let mut world = vec![Quat::IDENTITY; skel.joint_count()];
    for &k in &skel.order {
        world[k] = (above(skel, &world, k) * clip.rotations[k].as_ref().map_or(skel.rest[k].r, |r| r[f])).normalize();
    }
    world
}

/// The turn a joint hangs from.
fn above(skel: &Skeleton, world: &[Quat], k: usize) -> Quat {
    skel.parents[k].map_or_else(|| skel.outer[k].to_scale_rotation_translation().1.normalize(), |p| world[p])
}

/// How far joint `k` leans ahead of its rest on the mean of the clip, radians (the body looks along +Z).
pub fn lean(clip: &Clip, skel: &Skeleton, k: usize) -> f32 {
    let back = skel.rest_world_rotation(k).inverse();
    let up: Vec3 = (0..clip.frames).map(|f| turns(clip, skel, f)[k] * back * Vec3::Y).sum();
    up.z.atan2(up.y)
}

/// Leaves `stays` (0 none, 1 all) of the stoop of `clip` on the body `skel`.
pub fn straighten(clip: &mut Clip, skel: &Skeleton, humanoid: &HumanoidDef, stays: f32) {
    let joint = |role: &str| humanoid.role_index(role).and_then(|r| skel.joint(r));
    let Some(hips) = joint("hips") else { return };
    let under = lean(clip, skel, hips);
    let mut off = vec![Quat::IDENTITY; skel.joint_count()];
    for (role, like) in BACK {
        if let (Some(k), Some(like)) = (joint(role), joint(like)) {
            off[k] = Quat::from_rotation_x((under - lean(clip, skel, like)) * (1.0 - stays.clamp(0.0, 1.0)));
        }
    }
    for f in 0..clip.frames {
        let mut world = turns(clip, skel, f);
        for &k in &skel.order {
            let from = above(skel, &world, k);
            match &mut clip.rotations[k] {
                Some(r) => {
                    world[k] = (off[k] * world[k]).normalize();
                    r[f] = (from.inverse() * world[k]).normalize();
                }
                // (What the clip says nothing of goes with the bone it hangs from.)
                None => world[k] = (from * skel.rest[k].r).normalize(),
            }
        }
    }
}

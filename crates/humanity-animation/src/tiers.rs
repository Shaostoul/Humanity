//! Which bodies are skinned how (plan section 8.4): the nearest, up to a budgeted count, are skinned
//! once a frame by a compute pass (their skinned vertices then serve the depth, shadow and colour
//! passes alike); the rest out to the middle distance skin in the vertex shader, which costs no
//! memory. Rung 4 adds the far tier's baked animation; until then a body past the middle distance
//! is drawn as a middle one.

use serde::Deserialize;

/// The tier limits: `data/characters/characters.ron`'s `tiers`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Tiers {
    /// Within this many metres a body may be near (compute-skinned).
    pub near_m: f32,
    /// Out to this many metres a body is middle (vertex-shader skinned); rung 4's far tier begins
    /// here (`CREW_NAME_DIST`'s 40 m, where the nameplate retires too).
    pub middle_m: f32,
    /// At most this many near bodies (plan 8.3: about 1 MB of skinned vertices each at full
    /// detail, so the near tier is capped).
    pub near_cap: usize,
    /// Who moves less often (2027-01-01): under this share of the picture's height, from there on this long between two movements,
    /// seconds. The smaller, the longer.
    pub seldom: [(f32, f32); 2],
    /// And this long for somebody near who is out of the picture: only their shadow may be in it.
    pub unseen_wait_s: f32,
    /// SIMPLER FIGURES (2027-01-01, `crate::thin`): how far the surface of each simpler figure may lie from the whole one's, metres, and
    /// which share of the picture's height nobody sees: a figure is drawn from where its own distance is less than that.
    pub simpler_m: [f32; 2],
    pub nobody_sees: f32,
}

impl Tiers {
    /// How long somebody may go on in the same movement, seconds: `tall`, the share of the picture's height they take; `seen`, whether any of
    /// them is in it. 0: moved in every frame.
    pub fn waits(&self, tall: f32, seen: bool) -> f32 {
        let far = self.seldom.iter().filter(|(under, _)| tall < *under).map(|(_, s)| *s).fold(0.0, f32::max);
        if seen {
            far
        } else {
            far.max(self.unseen_wait_s)
        }
    }

    /// Which figure to draw: 0 the whole one, then the simpler ones. `share_of_a_metre`: the share of the picture's height that a metre there takes.
    pub fn simpler(&self, share_of_a_metre: f32) -> usize {
        self.simpler_m.iter().take_while(|m| **m * share_of_a_metre < self.nobody_sees).count()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawTier {
    Near,
    Middle,
}

/// The tier of each body, by its distance from the camera: the nearest first take the near
/// places while they last and are within `near_m`; every other body is middle.
pub fn assign(distances: &[f32], tiers: &Tiers) -> Vec<DrawTier> {
    let mut order: Vec<usize> = (0..distances.len()).collect();
    order.sort_by(|&a, &b| distances[a].total_cmp(&distances[b]));
    let mut out = vec![DrawTier::Middle; distances.len()];
    for (taken, &i) in order.iter().enumerate() {
        if taken >= tiers.near_cap || !(distances[i] <= tiers.near_m) {
            break;
        }
        out[i] = DrawTier::Near;
    }
    out
}

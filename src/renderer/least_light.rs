//! HOW LITTLE OF A LAMP'S LIGHT STILL HAS A SHARP SHADOW, by how far the eye is open (2027-01-01,
//! docs/design/local-light-shadows.md section 4).
//!
//! A lamp's shadows are drawn to where its light has dropped to so many lux (`local_shadows::shadow_reach`): the level's
//! `least_lux`, 2 at Full, which a lamp-lit street shows plainly. By day an eye closed for the Sun sees nothing of 2 lux, and yet every
//! lamp aboard had its shadows drawn that far at noon. So they stop where what the lamp still gives would be seen as less
//! than `least_seen` of white, if that is more light than the level's own: about 30 lux at noon, and the level's 2 from a dull
//! day's brightness down, in a room, in a hall and by night.
//!
//! IN STEPS, WITH SLACK: the eye's opening moves a little every picture, and a reach that moved with it would be another
//! reach for every lamp every picture, so nothing drawn could be kept. It goes in steps of half a doubling: down at once
//! (the eye opens, and more is seen), up only when well past the next one.

use super::exposure::curve::{Look, LUX_PER_UNIT};

/// Steps to a doubling of the light.
const PER_DOUBLING: f32 = 2.0;
/// How far past a step the light must go to get there from below, in steps.
const SLACK: f32 = 0.5;

/// The lux on white paint that an eye open as far as `exposure` sees as `share` of white, where the picture lifts what is dark as
/// much as it ever does.
pub fn lux_seen_as(share: f32, exposure: f32, look: &Look) -> f32 {
    let lift = look.own.dark.most.max(look.own.dark.at_night.most).max(1.0);
    share.max(0.0) * std::f32::consts::PI * LUX_PER_UNIT / (exposure * lift).max(f32::MIN_POSITIVE)
}

/// The least light the lamps' sharp shadows are drawn in.
#[derive(Debug, Default)]
pub struct LeastLight {
    /// Steps over the level's own. Reuse: last picture's, only for the slack; none with reuse off.
    step: f32,
    /// Showcase pin `lamp_least` "0": the level's own light whatever the eye sees, as before 2027-01-01.
    pub off: bool,
}

impl LeastLight {
    /// This picture's: `level` is the level's own (`least_lux`), `seen` the light the eye still sees (`lux_seen_as`), and with
    /// `keep` false nothing of the last picture's counts.
    pub fn now(&mut self, level: f32, seen: f32, keep: bool) -> f32 {
        let level = level.max(0.01);
        let want = if self.off || !seen.is_finite() { 0.0 } else { ((seen / level).max(1.0).log2() * PER_DOUBLING).min(40.0) };
        let from_below = (want - SLACK).floor().max(0.0);
        self.step = if keep { self.step.clamp(from_below, want.floor()) } else { from_below };
        level * (self.step / PER_DOUBLING).exp2()
    }
}

#[cfg(test)]
#[path = "least_light_tests.rs"]
mod tests;

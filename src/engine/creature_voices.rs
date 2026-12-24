//! THE CALLS OF CREATURES MADE FROM PARTS (alien invasions rung 6d, 2026-12-23; docs/design/alien-invasions.md, section 10). Each says
//! what it is about to do, so that somebody who knows them can hear it: that it has found somebody, that it draws back to strike,
//! that it is hurt, that it goes home, that it dies. Which sounds a kind has and how deep they are is in its sheet
//! (`species::Voice`), and the sounds are the `voice.` rows of data/sounds.toml.
//!
//! WHAT ALWAYS HOLDS
//!   - What it says is so: it goes by what the creature is doing (`ai::AboutTo`, which a server sends too).
//!   - Whoever cannot hear it sees it: it leans back as it draws back (`drawn_back`, read by engine/hit_feel.rs `body`).
//!   - Every one that draws back near a person is heard, before any that only finds somebody or is hurt: many at once are no wall
//!     of noise.
//!
//! Its cost with no such creature in the world: one empty query a frame.

use std::collections::HashMap;

use glam::Vec3;
use hecs::Entity;
use humanity_core::ecs::components::{Dead, Health, Transform};
use humanity_systems::ai::{AboutTo, Raider};
use humanity_systems::hit_feel::Heard;
use humanity_systems::species::MadeOf;

use crate::engine::state::EngineState;

/// How far off one is heard, metres.
const HEARD_M: f32 = 45.0;
/// How many calls begin in one frame at the most, and for how long after one no other begins that can wait, seconds.
const AT_ONCE: usize = 3;
const QUIET_S: f32 = 0.25;
/// How long one rests before it says the same again, seconds: that it has found somebody, that it is hurt.
const FINDS_REST_S: f32 = 6.0;
const HURT_REST_S: f32 = 1.0;
/// How long it takes to lean back and to come forward again, seconds.
const BACK_S: f32 = 0.2;
const FORWARD_S: f32 = 0.1;

/// What one says. The later in this list, the less it can wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Says {
    Finds,
    Hurt,
    Leaves,
    Dies,
    Strikes,
}

impl Says {
    fn word(self) -> &'static str {
        match self {
            Says::Finds => "finds",
            Says::Hurt => "hurt",
            Says::Leaves => "leaves",
            Says::Dies => "dies",
            Says::Strikes => "strikes",
        }
    }
}

/// One of them, as it is now.
struct Now {
    who: Entity,
    at: Vec3,
    about: AboutTo,
    health: f32,
    dead: bool,
    sound: String,
    rate: f32,
}

/// One of them, as it was in the frame before.
#[derive(Debug, Clone, Copy)]
struct Was {
    about: AboutTo,
    health: f32,
    dead: bool,
    finds_in_s: f32,
    hurt_in_s: f32,
    back: f32,
}

/// What this game keeps of them from frame to frame.
#[derive(Debug, Default)]
pub(crate) struct Voices {
    of: HashMap<Entity, Was>,
    quiet_s: f32,
}

impl Voices {
    /// How far `who` has drawn back to strike, 0 to 1.
    pub(crate) fn drawn_back(&self, who: Entity) -> f32 {
        self.of.get(&who).map_or(0.0, |w| w.back)
    }

    /// All of them as they are now, `dt` seconds later: what is heard at `feet`.
    fn step(&mut self, all: &[Now], dt: f32, feet: Vec3) -> Vec<Heard> {
        self.quiet_s = (self.quiet_s - dt).max(0.0);
        let before = std::mem::take(&mut self.of);
        let mut said: Vec<(Says, f32, &Now)> = Vec::new();
        for n in all {
            // One that has just come says nothing yet, but that it has somebody.
            let new = Was { about: AboutTo::Nothing, health: n.health, dead: n.dead, finds_in_s: 0.0, hurt_in_s: 0.0, back: 0.0 };
            let mut w = before.get(&n.who).copied().unwrap_or(new);
            (w.finds_in_s, w.hurt_in_s) = ((w.finds_in_s - dt).max(0.0), (w.hurt_in_s - dt).max(0.0));
            let says = if n.dead {
                (!w.dead).then_some(Says::Dies)
            } else if n.about == AboutTo::Strike && w.about != AboutTo::Strike {
                Some(Says::Strikes)
            } else if n.about == AboutTo::Leave && w.about != AboutTo::Leave {
                Some(Says::Leaves)
            } else if n.health < w.health && w.hurt_in_s == 0.0 {
                w.hurt_in_s = HURT_REST_S;
                Some(Says::Hurt)
            } else if n.about == AboutTo::Hunt && matches!(w.about, AboutTo::Nothing | AboutTo::Leave) && w.finds_in_s == 0.0 {
                w.finds_in_s = FINDS_REST_S;
                Some(Says::Finds)
            } else {
                None
            };
            said.extend(says.map(|s| (s, n.at.distance(feet), n)).filter(|(_, off, _)| *off < HEARD_M));
            let toward = if n.about == AboutTo::Strike && !n.dead { dt / BACK_S } else { -dt / FORWARD_S };
            self.of.insert(n.who, Was { about: n.about, health: n.health, dead: n.dead, back: (w.back + toward).clamp(0.0, 1.0), ..w });
        }
        said.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.total_cmp(&b.1)));
        let mut heard = Vec::new();
        for (s, off, n) in said.into_iter().take(AT_ONCE) {
            if s <= Says::Hurt && self.quiet_s > 0.0 {
                continue;
            }
            self.quiet_s = QUIET_S;
            // No two of a pack have quite the same voice.
            let own = 1.0 + ((n.who.id() % 7) as f32 - 3.0) / 60.0;
            heard.push(Heard { id: format!("voice.{}_{}", n.sound, s.word()), near: 1.0 - off / HEARD_M, rate: n.rate * own });
        }
        heard
    }
}

/// Once a frame, after the systems.
pub(crate) fn frame(state: &mut EngineState) {
    let mut all: Vec<Now> = Vec::new();
    for (who, made, tf, health, about, dead, raider) in state.game_world.world.query::<(Entity, &MadeOf, &Transform, &Health, Option<&AboutTo>, Option<&Dead>, Option<&Raider>)>().iter() {
        // One of the crew who plays them in a drill has a person's voice.
        let Some(v) = made.0.voice.as_ref().filter(|_| raider.is_none()) else { continue };
        let (about, dead) = (about.copied().unwrap_or_default(), dead.is_some() || health.current <= 0.0);
        all.push(Now { who, at: tf.position, about, health: health.current, dead, sound: v.sound.clone(), rate: v.rate });
    }
    if all.is_empty() && state.creature_voices.of.is_empty() {
        return;
    }
    let feet = crate::engine::creature_ground::player_feet(state);
    let heard = state.creature_voices.step(&all, state.clock.dt, feet);
    state.pending_hit_sfx.extend(heard);
}

#[cfg(test)]
#[path = "creature_voices_tests.rs"]
mod tests;

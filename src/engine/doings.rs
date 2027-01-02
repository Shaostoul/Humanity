//! WHAT A PERSON DOES THAT ONLY THE GAME CAN SEE (2027-01-02), for the first tasks' steps (`quests::ACTS`): they looked all round
//! them, and they sat down and looked up. Each is told to the quests as often as it is done (`GuiState.player.quest_acts`, which
//! engine/quest_hooks.rs `report` hands on), and a step counts from when its quest was taken, as every other does.
//!
//! How much of a turn and how long a look: data/world/doings.ron, in any text editor.

use crate::engine::state::EngineState;
use humanity_systems::quests::{ACT_LOOK, ACT_SKY};
use serde::{Deserialize, Serialize};

/// The file, under data/.
pub(crate) const DOINGS_FILE: &str = "world/doings.ron";

/// What counts (`DOINGS_FILE`, which says what each line is).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Rule {
    pub sides: u32,
    pub sky_up_deg: f32,
    pub sky_for_s: f32,
}

impl Rule {
    pub(crate) fn parse(text: &str) -> Result<Rule, String> {
        let r: Rule = ron::from_str(text).map_err(|e| format!("{DOINGS_FILE}: {e}"))?;
        if !(2..=32).contains(&r.sides) {
            return Err(format!("{DOINGS_FILE}: sides is 2 to 32, not {}", r.sides));
        }
        if !(0.0..=80.0).contains(&r.sky_up_deg) || !(0.0..=600.0).contains(&r.sky_for_s) {
            return Err(format!("{DOINGS_FILE}: sky_up_deg is 0 to 80 and sky_for_s 0 to 600"));
        }
        Ok(r)
    }
}

/// What a person's eyes did so far (`EngineState::doings`).
#[derive(Debug, Default)]
pub(crate) struct Doings {
    /// The rule, read when it is first needed; None again after a file that could not be read, which was logged.
    rule: Option<Option<Rule>>,
    /// The sides they have looked to since they last looked all round, a bit for each.
    seen: u32,
    /// How long they have sat looking up without a break, seconds; None once it was told, until they look away.
    up_s: Option<f32>,
}

/// How somebody looks about them, one frame.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Looks {
    /// Which way they look across the floor, and how far up, radians.
    pub yaw: f32,
    pub up: f32,
    /// On a seat, sat down.
    pub sits: bool,
}

impl Doings {
    /// One frame further: what they have done with it. `looks` is None while the eyes are not theirs to turn (a page over the
    /// world, the picker, the build editor, at a wheel), which ends a look begun.
    pub(crate) fn step(&mut self, rule: &Rule, looks: Option<Looks>, dt: f32) -> Vec<&'static str> {
        let mut done = Vec::new();
        let Some(l) = looks else {
            (self.seen, self.up_s) = (0, Some(0.0));
            return done;
        };
        // Side 0 is ahead at yaw 0, each as wide as the next.
        let turn = (l.yaw / std::f32::consts::TAU).rem_euclid(1.0) * rule.sides as f32;
        self.seen |= 1 << (turn.round() as u32 % rule.sides);
        if self.seen.count_ones() == rule.sides {
            self.seen = 0;
            done.push(ACT_LOOK);
        }
        if !(l.sits && l.up >= rule.sky_up_deg.to_radians()) {
            self.up_s = Some(0.0);
        } else if let Some(s) = self.up_s.as_mut() {
            *s += dt;
            if *s >= rule.sky_for_s {
                self.up_s = None;
                done.push(ACT_SKY);
            }
        }
        done
    }
}

/// Once a step of the world (engine/frame_step.rs), after the eyes were turned.
pub(crate) fn frame(state: &mut EngineState) {
    let data = &state.data_dir;
    let rule = *state.doings.rule.get_or_insert_with(|| {
        humanity_core::embedded_data::load_text_or_embedded(data, DOINGS_FILE, Rule::parse)
            .map_err(|e| log::error!("looking round and watching the sky go unnoticed: {e}"))
            .ok()
    });
    let Some(rule) = rule else { return };
    let gui = &state.gui_state;
    let theirs = gui.in_a_world(state.world_loaded)
        && state.arriving.waits_for().is_none()
        && !gui.build.showroom_active
        && !state.construction_cam_active
        && state.driving_vehicle.is_none();
    let looks = theirs.then(|| Looks { yaw: state.camera.yaw, up: state.camera.pitch, sits: crate::engine::interact::sits(state) });
    for act in state.doings.step(&rule, looks, state.clock.dt) {
        state.gui_state.player.quest_acts.push(act);
    }
}

#[cfg(test)]
#[path = "doings_tests.rs"]
mod tests;

//! What bad air does to a person (2026-12-22; docs/design/ship-life-support.md 12.6 and part e3 of
//! 12.11): too much carbon dioxide brings a headache and then tiredness, too little oxygen a short
//! breath and then poor thinking, long before the danger lines past which the air cannot be breathed
//! at all (`atmosphere`, and food.rs's oxygen meter).
//!
//! The air round a person is the `EnvironmentContext`'s: the ring's in the shared places and the open
//! garden, the home's own in the house (`engine::survival_env`). A body does not follow it at once
//! (`BadAirData::co2_follow_h`, `o2_follow_h`), so an effect comes on slowly and goes slowly in good
//! air, and walking through a stuffy room does nothing.
//!
//! WHAT IS DATA: the lines, which effect each brings and how fast a body follows
//! (data/medical/bad_air.ron, read again when it is saved in a running game), and what an effect does to the body (data/status_effects.csv).
//!
//! TWO MODES, the Ship life support setting's (`life_support::is_realistic`): Realistic puts the
//! effects on the body; Station-supplied, the default, only says so, once each time a line is passed.

use std::collections::BTreeSet;
use std::path::Path;

use serde::Deserialize;

use humanity_core::ecs::components::{Controllable, Dead, EnvironmentContext, StatusEffects};
use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;

/// The numbers' path under the data folder.
pub const BAD_AIR_FILE: &str = "medical/bad_air.ron";

/// DataStore key of the shipped numbers (`BadAirData`), loaded with the registries
/// (`engine::registries`). Absent, bad air does nothing to anyone.
pub const DATA_KEY: &str = "bad_air_data";

/// How long an effect outlasts the tick that last found it, real seconds, as food.rs's conditions do.
const LINGER_S: f64 = 3.0;

/// One line, and the effect that passing it brings.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub effect: String,
    pub co2_above_ppm: Option<f64>,
    pub o2_below_pct: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BadAirData {
    pub co2_follow_h: f64,
    pub o2_follow_h: f64,
    pub lines: Vec<Line>,
}

impl BadAirData {
    pub fn parse(text: &str) -> Result<Self, String> {
        let d: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if !(d.co2_follow_h > 0.0 && d.o2_follow_h > 0.0) {
            return Err("co2_follow_h and o2_follow_h must be above 0".to_string());
        }
        Ok(d)
    }

    /// The data folder's copy, else the one built into the exe, said in the log.
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        humanity_core::embedded_data::load_text_or_embedded(data_dir, BAD_AIR_FILE, Self::parse)
    }
}

/// The air a body has followed so far.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Followed {
    pub co2_ppm: f64,
    pub o2_pct: f64,
}

impl Followed {
    /// After `hours` more in air holding `co2_ppm` and `o2_pct`. Exact, so many frames and one night
    /// asleep agree.
    pub fn after(self, d: &BadAirData, co2_ppm: f64, o2_pct: f64, hours: f64) -> Self {
        let toward = |was: f64, now: f64, follow_h: f64| now + (was - now) * crate::det_math::exp(-hours.max(0.0) / follow_h);
        Followed { co2_ppm: toward(self.co2_ppm, co2_ppm, d.co2_follow_h), o2_pct: toward(self.o2_pct, o2_pct, d.o2_follow_h) }
    }

    /// Is this body past that line?
    pub fn past(&self, line: &Line) -> bool {
        line.co2_above_ppm.is_some_and(|v| self.co2_ppm > v) || line.o2_below_pct.is_some_and(|v| self.o2_pct < v)
    }
}

/// Puts bad air's effects on the player's body, and says when one comes and goes. It runs before the
/// food system, which spends the body's energy by them.
#[derive(Default)]
pub struct BadAirSystem {
    /// The air the body has followed, and the game clock's second it stands at. None until the first
    /// tick and after a death: a body starts used to the air it is in.
    followed: Option<(Followed, f64)>,
    /// The effects told of and not over yet.
    told: BTreeSet<String>,
}

impl System for BadAirSystem {
    fn name(&self) -> &str {
        "BadAirSystem"
    }

    fn tick(&mut self, world: &mut hecs::World, dt: f32, data: &DataStore) {
        let Some(d) = data.get::<BadAirData>(DATA_KEY) else { return };
        let env = data.get::<EnvironmentContext>("environment_context").cloned().unwrap_or_default();
        let (co2, o2, now) = (f64::from(env.co2_ppm), f64::from(env.o2_pct), crate::time::elapsed_now(data));
        let realistic = crate::life_support::is_realistic(data);
        for (effects, _, dead) in world.query_mut::<(&mut StatusEffects, &Controllable, Option<&Dead>)>() {
            if dead.is_some() {
                self.followed = None;
                self.told.clear();
                continue;
            }
            // A clock set back moves nobody.
            let (was, since) = self.followed.unwrap_or((Followed { co2_ppm: co2, o2_pct: o2 }, now));
            let body = was.after(d, co2, o2, (now - since) / 3600.0);
            self.followed = Some((body, now));
            for line in &d.lines {
                let (is, told) = (body.past(line), self.told.contains(&line.effect));
                if is != told {
                    let what = if told { "off" } else if realistic { "on" } else { "warn" };
                    crate::sleep::notice(data, crate::illness::word(&format!("bad_air.{}.{what}", line.effect)));
                    if is {
                        self.told.insert(line.effect.clone());
                    } else {
                        self.told.remove(&line.effect);
                    }
                }
                if is && realistic {
                    // The food system counts it down by `dt` this same step, however long that is.
                    effects.apply(&line.effect, LINGER_S + f64::from(dt));
                } else {
                    effects.remove(&line.effect);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "bad_air_tests.rs"]
mod tests;

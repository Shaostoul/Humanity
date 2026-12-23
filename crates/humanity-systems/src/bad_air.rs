//! What bad air does to a person (2026-12-22; docs/design/ship-life-support.md 12.6 and part e3 of
//! 12.11): too much carbon dioxide brings a headache and then tiredness, too little oxygen a short
//! breath and then poor thinking, long before the danger lines past which the air cannot be breathed
//! at all (`atmosphere`, and food.rs's oxygen meter).
//!
//! The air round a person is the `EnvironmentContext`'s: the ring's in the shared places and the open
//! garden, the home's own in the house (`engine::survival_env`). Oxygen counts by its own pressure
//! (`EnvironmentContext::o2_kpa`), never by its share, which stays at 21% while a holed room empties
//! (13.8 of the same design). A body does not follow the air at once
//! (`BadAirData::co2_follow_h`, `o2_follow_h`), so an effect comes on slowly and goes slowly in good
//! air, and walking through a stuffy room does nothing.
//!
//! WHAT IS DATA: the lines, which effect each brings and how fast a body follows
//! (data/medical/bad_air.ron, read again when it is saved in a running game), and what an effect does to the body (data/status_effects.csv).
//!
//! TWO MODES, the Ship life support setting's (`life_support::is_realistic`): Realistic puts the
//! effects on the body; Station-supplied, the default, only says so, once each time a line is passed.
//!
//! With too little oxygen to go on (`NoOxygen`), the person's Oxygen meter runs down, faster the thinner
//! the air: food.rs spends it, in both modes.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::OnceLock;

use serde::Deserialize;

use humanity_core::ecs::components::{Controllable, Dead, EnvironmentContext, StatusEffects, SEA_LEVEL_KPA};
use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;

/// The numbers' path under the data folder.
pub const BAD_AIR_FILE: &str = "medical/bad_air.ron";

/// DataStore key of the shipped numbers (`BadAirData`), loaded with the registries
/// (`engine::registries`). Absent, the copy built into the exe (`numbers`).
pub const DATA_KEY: &str = "bad_air_data";

/// How long an effect outlasts the tick that last found it, real seconds, as food.rs's conditions do.
const LINGER_S: f64 = 3.0;

/// One line, and the effect that passing it brings.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub effect: String,
    pub co2_above_ppm: Option<f64>,
    pub o2_below_kpa: Option<f64>,
}

/// Too little oxygen to go on: what the Oxygen meter does below `enough_kpa`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoOxygen {
    pub enough_kpa: f64,
    pub lives_kpa: f64,
    pub settles_at: f64,
    pub recover_per_s: f64,
    pub simplified_times: f64,
    /// (oxygen in kPa, real seconds of clear thinking), from the thickest air to none.
    pub clear_s: Vec<(f64, f64)>,
}

/// The Oxygen meter's level where clear thinking ends: the `hypoxia` effect below it.
pub const CLEAR_ABOVE: f64 = 50.0;

impl NoOxygen {
    /// Real seconds of clear thinking starting from good air, with this much oxygen. None where there
    /// is enough to go on for good.
    pub fn clear_s(&self, o2_kpa: f64, realistic: bool) -> Option<f64> {
        if o2_kpa >= self.enough_kpa {
            return None;
        }
        // The meter's speed is what is drawn straight between the rows: none at `enough_kpa`.
        let (mut above, mut speed) = (self.enough_kpa, 0.0);
        for &(kpa, s) in &self.clear_s {
            if o2_kpa >= kpa {
                let share = (above - o2_kpa) / (above - kpa);
                speed += (1.0 / s - speed) * share;
                break;
            }
            (above, speed) = (kpa, 1.0 / s);
        }
        Some(if realistic { 1.0 } else { self.simplified_times } / speed)
    }

    /// What `dt` real seconds in this air do to an Oxygen meter standing at `meter` of `max`: the change,
    /// and the least and the most it may leave the meter at (`food::change_exactly`).
    pub fn change(&self, o2_kpa: f64, realistic: bool, meter: f64, max: f64, dt: f64) -> (f64, f64, f64) {
        let (back, any) = (self.recover_per_s * dt, f64::NEG_INFINITY);
        let Some(clear) = self.clear_s(o2_kpa, realistic) else { return (back, any, max) };
        let floor = if o2_kpa >= self.lives_kpa { self.settles_at } else { 0.0 };
        if meter < floor { (back, any, floor) } else { (-(max - CLEAR_ABOVE) / clear * dt, floor, f64::INFINITY) }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BadAirData {
    pub co2_follow_h: f64,
    pub o2_follow_h: f64,
    pub lines: Vec<Line>,
    pub no_oxygen: NoOxygen,
}

impl BadAirData {
    pub fn parse(text: &str) -> Result<Self, String> {
        let d: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if !(d.co2_follow_h > 0.0 && d.o2_follow_h > 0.0) {
            return Err("co2_follow_h and o2_follow_h must be above 0".to_string());
        }
        let n = &d.no_oxygen;
        let thinner = n.clear_s.windows(2).all(|w| w[0].0 > w[1].0);
        if !(thinner && n.clear_s.first().is_some_and(|r| r.0 < n.enough_kpa) && n.clear_s.last().is_some_and(|r| r.0 == 0.0)) {
            return Err("no_oxygen.clear_s must go from just under enough_kpa down to 0 kPa, each row thinner than the last".to_string());
        }
        if !(n.clear_s.iter().all(|r| r.1 > 0.0) && n.recover_per_s > 0.0 && n.simplified_times > 0.0) {
            return Err("no_oxygen: every time and speed must be above 0".to_string());
        }
        Ok(d)
    }

    /// The data folder's copy, else the one built into the exe, said in the log.
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        humanity_core::embedded_data::load_text_or_embedded(data_dir, BAD_AIR_FILE, Self::parse)
    }
}

/// The numbers in force: the game's (`DATA_KEY`), else, in a store without the registries, the file's own.
pub fn numbers(data: &DataStore) -> &BadAirData {
    static READ: OnceLock<BadAirData> = OnceLock::new();
    data.get::<BadAirData>(DATA_KEY).unwrap_or_else(|| READ.get_or_init(|| BadAirData::load(&humanity_core::storage::data_dir()).expect(BAD_AIR_FILE)))
}

/// Is there oxygen enough in this air to go on breathing it for good?
pub fn breathable(data: &DataStore, o2_kpa: f32) -> bool {
    f64::from(o2_kpa) >= numbers(data).no_oxygen.enough_kpa
}

/// The air a body has followed so far.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Followed {
    pub co2_ppm: f64,
    pub o2_kpa: f64,
}

impl Followed {
    /// After `hours` more in air holding `co2_ppm` and `o2_kpa`. Exact, so many frames and one night
    /// asleep agree.
    pub fn after(self, d: &BadAirData, co2_ppm: f64, o2_kpa: f64, hours: f64) -> Self {
        let toward = |was: f64, now: f64, follow_h: f64| now + (was - now) * crate::det_math::exp(-hours.max(0.0) / follow_h);
        Followed { co2_ppm: toward(self.co2_ppm, co2_ppm, d.co2_follow_h), o2_kpa: toward(self.o2_kpa, o2_kpa, d.o2_follow_h) }
    }

    /// Is this body past that line?
    pub fn past(&self, line: &Line) -> bool {
        line.co2_above_ppm.is_some_and(|v| self.co2_ppm > v) || line.o2_below_kpa.is_some_and(|v| self.o2_kpa < v)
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
        let d = numbers(data);
        let env = data.get::<EnvironmentContext>("environment_context").cloned().unwrap_or_default();
        // Carbon dioxide too is counted by its own pressure: as the parts in a million that would be it at sea level.
        let co2 = f64::from(env.co2_ppm) * f64::from(env.pressure_kpa / SEA_LEVEL_KPA);
        let (o2, now) = (f64::from(env.o2_kpa()), crate::time::elapsed_now(data));
        let realistic = crate::life_support::is_realistic(data);
        for (effects, _, dead) in world.query_mut::<(&mut StatusEffects, &Controllable, Option<&Dead>)>() {
            if dead.is_some() {
                self.followed = None;
                self.told.clear();
                continue;
            }
            // A clock set back moves nobody.
            let (was, since) = self.followed.unwrap_or((Followed { co2_ppm: co2, o2_kpa: o2 }, now));
            let body = was.after(d, co2, o2, (now - since) / 3600.0);
            self.followed = Some((body, now));
            for line in &d.lines {
                let (is, told) = (body.past(line), self.told.contains(&line.effect));
                if is != told {
                    let what = if told { "off" } else if realistic { "on" } else { "warn" };
                    crate::sleep::notice(data, crate::words::t_dyn(&format!("bad_air.{}.{what}", line.effect)));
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

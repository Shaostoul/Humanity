//! SNOW CAPS (2026-12-26, docs/design/snow.md): hands the planet's lasting snow to the shader and to the ground under your feet. Where it
//! lies is worked out once, on a thread of its own, from the measured air of the Earth and data/weather/lasting_snow.ron
//! (crates/humanity-systems/src/lasting_snow.rs); after that each day of the game's year needs only a new table of two heights for each
//! 2.5 degrees. For the picture only: nothing is sent or saved.

use crate::engine::frame_prelude::*;
use humanity_systems::lasting_snow as rule;
use std::sync::mpsc::{Receiver, TryRecvError};

/// The world whose air the table has.
const WORLD: &str = "earth";
/// A new table once the year has gone on by so much of itself: a day.
const DAY: f64 = 1.0 / 365.25;

#[derive(Default)]
pub(crate) struct Caps {
    working: Option<Receiver<Option<rule::LastingSnow>>>,
    snow: Option<rule::LastingSnow>,
    /// Every cell's two heights as the shader has them, and the time of the year they are for.
    now: Vec<rule::Lines>,
    since: f64,
}

/// The file with the rule and the table of the air, read and worked out: nothing where one of them cannot be read (the log says why).
fn work_out() -> Option<rule::LastingSnow> {
    let folder = humanity_core::storage::data_dir();
    let from = humanity_core::embedded_data::load_data_or_embedded(&folder, rule::RULE_FILE, |b| {
        rule::Rule::from_ron(std::str::from_utf8(b).map_err(|e| e.to_string())?)
    });
    let air = std::fs::read_to_string(folder.join(rule::EARTH_FILE)).map_err(|e| format!("{}: {e}", rule::EARTH_FILE)).and_then(|t| rule::Air::from_csv(&t));
    match (from, air) {
        (Ok(from), Ok(air)) => Some(rule::LastingSnow::new(from, &air)),
        (from, air) => {
            log::warn!("No lasting snow on mountains: {}", from.err().map(|e| e.to_string()).or(air.err()).unwrap_or_default());
            None
        }
    }
}

/// The table for the shader: the world's radius and what turns heights into snow, then two heights in a number for each cell. LOCKSTEP
/// with 84-lasting-snow.wgsl.
pub(crate) fn rows(rule: &rule::Rule, now: &[rule::Lines], radius_m: f32) -> Vec<[u32; 4]> {
    let f = |v: [f64; 4]| v.map(|v| (v as f32).to_bits());
    let mut out = vec![
        [radius_m.to_bits(), 1, 0, 0],
        f([(rule.covers_mm - rule.shows_mm) / rule.settled_kg_m3, rule.deepest_m, rule.ragged_m, rule.shady_m]),
        f([rule.wood_keeps, 0.0, 0.0, 0.0]),
    ];
    out.extend(now.chunks(4).map(|c| std::array::from_fn(|k| c.get(k).map_or(0, |l| rule::packed(*l)))));
    out
}

impl Caps {
    /// Work it out again (a save to one of its files, engine/hot_reload_gates.rs). What is seen stays until the new one is there.
    pub(crate) fn reread(&mut self) {
        if self.snow.is_some() || self.working.is_some() {
            self.start();
        }
    }

    fn start(&mut self) {
        let (tx, rx) = std::sync::mpsc::channel();
        match std::thread::Builder::new().name("lasting-snow".into()).spawn(move || _ = tx.send(work_out())) {
            Ok(_) => self.working = Some(rx),
            Err(e) => log::warn!("No lasting snow on mountains: {e}"),
        }
    }

    /// Whether the table is there for the world `body`.
    pub(crate) fn has(&self, body: &str) -> bool {
        body == WORLD && !self.now.is_empty()
    }

    /// How deep it lies at a place, metres. `up`: straight up there in the planet's own frame; `high_m`: over the sea.
    pub(crate) fn depth_m(&self, body: &str, up: glam::DVec3, high_m: f64) -> f32 {
        let Some(snow) = self.snow.as_ref().filter(|_| self.has(body)) else { return 0.0 };
        let (lat, lon) = humanity_terrain::planet_heightmap::dir_to_latlon_deg_f64(up);
        let lines = rule::lines_at(&self.now, lat, lon);
        snow.rule.depth_m(high_m - f64::from(lines.shows_m), lines) as f32
    }
}

/// Once a frame, before the ground's own (engine/frame_ground_cover.rs).
pub(crate) fn run(state: &mut EngineState) {
    let Some(radius_m) = state.planet_defs.get(WORLD).map(|d| d.radius as f32) else { return };
    if !state.gpu.as_ref().is_some_and(|g| g.renderer.world_built()) {
        return;
    }
    let caps = &mut state.ground_now.caps;
    if caps.snow.is_none() && caps.working.is_none() {
        caps.start();
    }
    let mut anew = false;
    match caps.working.as_ref().map(Receiver::try_recv) {
        Some(Ok(done)) => {
            // (Where nothing could be read the channel stays, closed: it is not tried again every frame.)
            anew = done.is_some();
            if anew {
                (caps.snow, caps.working) = (done, None);
            }
        }
        Some(Err(TryRecvError::Empty | TryRecvError::Disconnected)) | None => {}
    }
    let Some(snow) = &caps.snow else { return };
    let year = state.data_store.get::<std::sync::Mutex<humanity_systems::time::GameTime>>("game_time").and_then(|m| m.lock().ok().map(|t| t.year_fraction())).unwrap_or_default();
    let solstice = state.data_store.get::<humanity_systems::env_layer1::ClimateTable>(humanity_systems::env_layer1::STORE_KEY).and_then(|t| t.row(WORLD).map(|r| r.north_winter_solstice_year_fraction)).unwrap_or(0.75);
    let since = (year - solstice).rem_euclid(1.0);
    let gone = (since - caps.since).rem_euclid(1.0);
    if anew || caps.now.is_empty() || gone.min(1.0 - gone) > DAY {
        caps.now = snow.now(since);
        caps.since = since;
        let rows = rows(&snow.rule, &caps.now, radius_m);
        if let Some(g) = state.gpu.as_mut() {
            g.renderer.set_lasting_snow(&rows);
        }
    }
}

#[cfg(test)]
#[path = "lasting_snow_tests.rs"]
mod tests;

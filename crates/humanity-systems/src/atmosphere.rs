//! The home's own air: what it holds, and whether it can be breathed, is poisonous or could burn.
//!
//! Ship life support works the gases out (`systems::life_support`); this system judges them and
//! publishes the reading. Air moving through a hole is `systems::sealing`; the ring's air is
//! `systems::ship_air`; the weather's is `systems::weather`.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;

// ── Data types ─────────────────────────────────────────────

/// The air in an enclosed space.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Atmosphere {
    /// Gas composition: gas name -> percentage (0-100).
    pub composition: HashMap<String, f32>,
    /// Total atmospheric pressure in atmospheres.
    pub pressure_atm: f32,
    /// Temperature in Kelvin.
    pub temperature_k: f32,
    /// Relative humidity (0.0-1.0).
    pub humidity: f32,
    /// Wind speed in m/s (0 in enclosed spaces).
    pub wind_speed: f32,
    /// Normalized wind direction vector [x, y, z].
    pub wind_direction: [f32; 3],
    /// Whether it holds oxygen enough to go on breathing it (`bad_air::breathable`).
    pub breathable: bool,
    /// Whether toxic gases are present above safe thresholds.
    pub toxic: bool,
    /// Whether any flammable gas is within its explosive concentration range.
    pub flammable: bool,
}

impl Default for Atmosphere {
    /// Earth-like atmosphere.
    fn default() -> Self {
        let mut composition = HashMap::new();
        composition.insert("N2".to_string(), 78.0);
        composition.insert("O2".to_string(), 21.0);
        composition.insert("Ar".to_string(), 0.93);
        composition.insert("CO2".to_string(), 0.04);

        Self {
            composition,
            pressure_atm: 1.0,
            temperature_k: 293.0,
            humidity: 0.4,
            wind_speed: 0.0,
            wind_direction: [1.0, 0.0, 0.0],
            breathable: true,
            toxic: false,
            flammable: false,
        }
    }
}

impl Atmosphere {
    /// Get the percentage of a specific gas, defaulting to 0.
    pub fn gas_percent(&self, gas: &str) -> f32 {
        self.composition.get(gas).copied().unwrap_or(0.0)
    }
}

/// An enclosed space with its own atmosphere (ship room, building, habitat).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnclosedSpace {
    /// Interior volume in cubic meters.
    pub volume_m3: f32,
    /// Current atmosphere inside the space.
    pub atmosphere: Atmosphere,
}

impl EnclosedSpace {
    /// Create a sealed room with Earth-like atmosphere.
    pub fn new_sealed(volume_m3: f32) -> Self {
        Self {
            volume_m3,
            atmosphere: Atmosphere::default(),
        }
    }
}

/// Marks THE home's enclosed space (v0.617): the one whose atmosphere the live "Air" readout reflects.
/// Spawned with the home (alongside the HomeMachine marker so re-entering the world re-spawns it once).
///
/// Its air is run by ship life support (2026-09-26, `systems::life_support`, stepped in the farming
/// tick with the grow rooms): the household breathes in oxygen and out carbon dioxide and water in
/// proportion to `metabolic_kcal_per_day`, the food energy it eats (the home's Food loop demand),
/// the crops and the air handlers and scrubbers answer, and the result is written back into this
/// space's atmosphere, which this system then judges (breathable, toxic) and publishes. It replaced
/// a v0.618 stand-in that drained 0.012 percentage points of oxygen a second for three people and
/// made it back with a 25 W "recycler": a household really uses about 2 kg of oxygen a day out of the
/// several tonnes a sealed home holds, so a power cut costs days, not minutes.
///
/// Heaters (2026-10-05, BUG-155, `farming::heat`): the space's temperature is its own plus what the
/// heaters standing in the home's own air, and the heat the grow rooms pass it, have warmed it by
/// (`HomeAirState::warmed_k`, saved with the rest of the home's air). `own_temp_k` is that own
/// temperature, K: the farming tick records it the first time it sees the space (0 until then, and
/// in a space made fresh by a load or by re-entering the world, which starts at its own
/// temperature), and from then on writes the space's temperature as this plus the warmth, so the
/// two never drift apart.
#[derive(Debug, Clone, Copy, Default)]
pub struct HomeAir {
    pub metabolic_kcal_per_day: f32,
    pub own_temp_k: f32,
}

/// Live air readout, published to the DataStore each tick (key `air_status`) so the GUI can show the
/// home's running life-support state -- mirrors PowerStatus / WaterStatus. (v0.617)
#[derive(Debug, Clone, Copy, Default)]
pub struct AirStatus {
    /// Oxygen, percent of the mix (Earth ~21).
    pub o2_pct: f32,
    /// Carbon dioxide, percent (Earth ~0.04; rises with occupancy if scrubbing stops).
    pub co2_pct: f32,
    /// Total pressure, atmospheres.
    pub pressure_atm: f32,
    /// Temperature, Celsius (converted from the model's Kelvin for display).
    pub temp_c: f32,
    /// Whether the mix is breathable right now.
    pub breathable: bool,
}

// ── Flammable gas data ─────────────────────────────────────

/// Lower explosive limit (percentage in air) for common flammable gases.
fn explosive_lower_limit(gas: &str) -> Option<f32> {
    match gas {
        "H2" => Some(4.0),
        "CH4" => Some(5.0),
        "C3H8" => Some(2.1),   // propane
        "C2H6" => Some(3.0),   // ethane
        "C2H4" => Some(2.7),   // ethylene
        "CO" => Some(12.5),
        "C2H2" => Some(2.5),   // acetylene
        "NH3" => Some(15.0),
        _ => None,
    }
}

/// Upper explosive limit (percentage in air) for common flammable gases.
fn explosive_upper_limit(gas: &str) -> Option<f32> {
    match gas {
        "H2" => Some(75.0),
        "CH4" => Some(15.0),
        "C3H8" => Some(9.5),
        "C2H6" => Some(12.4),
        "C2H4" => Some(36.0),
        "CO" => Some(74.0),
        "C2H2" => Some(81.0),
        "NH3" => Some(28.0),
        _ => None,
    }
}

/// Toxic threshold (percentage) for harmful gases.
fn toxic_threshold(gas: &str) -> Option<f32> {
    match gas {
        "CO" => Some(0.005),      // 50 ppm
        "CO2" => Some(5.0),       // 5% is dangerous
        "H2S" => Some(0.005),     // 50 ppm
        "SO2" => Some(0.0005),    // 5 ppm
        "Cl2" => Some(0.0001),    // 1 ppm
        "NH3" => Some(0.005),     // 50 ppm
        "NO2" => Some(0.0003),    // 3 ppm
        "HCN" => Some(0.001),     // 10 ppm
        _ => None,
    }
}

// ── System ─────────────────────────────────────────────────

/// Judges the air of the home's enclosed space, and publishes it.
pub struct AtmosphereSystem {
    /// How often to run a full simulation step (seconds).
    tick_interval: f32,
    /// Accumulated time since last step.
    elapsed: f32,
}

impl AtmosphereSystem {
    pub fn new() -> Self {
        Self {
            tick_interval: 1.0,
            elapsed: 0.0,
        }
    }

    /// Evaluate flammability, breathability, and toxicity for an atmosphere.
    fn evaluate_atmosphere(atmo: &mut Atmosphere, data: &DataStore) {
        // Check breathability, by the oxygen's own pressure.
        let kpa = atmo.pressure_atm * humanity_core::ecs::components::SEA_LEVEL_KPA;
        atmo.breathable = crate::bad_air::breathable(data, humanity_core::ecs::components::lung_o2_kpa(atmo.gas_percent("O2"), kpa));

        // Check flammability: any gas between its explosive limits.
        atmo.flammable = false;
        for (gas, &pct) in &atmo.composition {
            if let (Some(low), Some(high)) = (explosive_lower_limit(gas), explosive_upper_limit(gas)) {
                if pct >= low && pct <= high {
                    atmo.flammable = true;
                    break;
                }
            }
        }

        // Check toxicity: any gas above its toxic threshold.
        atmo.toxic = false;
        for (gas, &pct) in &atmo.composition {
            if let Some(threshold) = toxic_threshold(gas) {
                if pct > threshold {
                    atmo.toxic = true;
                    break;
                }
            }
        }
    }
}

impl System for AtmosphereSystem {
    fn name(&self) -> &str {
        "AtmosphereSystem"
    }

    fn tick(&mut self, world: &mut hecs::World, dt: f32, data: &DataStore) {
        self.elapsed += dt;
        if self.elapsed < self.tick_interval {
            // A held world (the app open, the world not entered: dt 0, engine/world_hold.rs) never
            // steps, so its readout is the home's air as it stands, published here (BUG-551: it stayed
            // at the all-zero default, "not breathable", beside live power and water). A running
            // world publishes at its next step, within the tick interval.
            if dt <= 0.0 {
                publish_air_status(world, data);
            }
            return;
        }
        self.elapsed = 0.0;

        // The home's air is run by ship life support in the farming tick (`systems::life_support`), which
        // writes it into the HomeAir space.
        // Its walls hold no pressure of their own (docs/design/ship-life-support.md 13.4): the house stands inside its
        // ring and is at the ring's, whatever a hole has made of that. With no ship it stays as it is.
        if let Some(ring) = crate::ship_air::ring_air(data, crate::ship_air::HOME_RING) {
            for (_, space) in world.query_mut::<(&HomeAir, &mut EnclosedSpace)>() {
                space.atmosphere.pressure_atm = ring.pressure_kpa / humanity_core::ecs::components::SEA_LEVEL_KPA;
            }
        }
        for space in world.query_mut::<&mut EnclosedSpace>() {
            Self::evaluate_atmosphere(&mut space.atmosphere, data);
        }

        // Publish the HOME space's air to the GUI (v0.617), mirroring PowerStatus / WaterStatus.
        publish_air_status(world, data);
    }
}

/// The HOME space's air into the "air_status" slot (the GUI's Air readout, and whether the
/// survival context inside the home is breathable): by every atmosphere step, and by the world
/// entry the moment the home's air space exists (engine/world_sim.rs). BUG-317 (2026-11-15): the
/// slot started as `AirStatus::default()`, all zeros and unbreathable, until the first atmosphere
/// step, so the first step after world entry breathed vacuum. A frame of it in the windowed game
/// (0.04 of blood oxygen); one 600 s soak step of it, the person suffocated. Nothing published
/// with no home air space.
pub fn publish_air_status(world: &hecs::World, data: &DataStore) {
    // Clone the atmosphere first so the immutable query borrow releases before we lock + write.
    if let Some(status) = data.get::<std::sync::Mutex<AirStatus>>("air_status") {
        let home_atmo = world
            .query::<(&HomeAir, &EnclosedSpace)>()
            .iter()
            .next()
            .map(|(_, sp)| sp.atmosphere.clone());
        if let (Ok(mut s), Some(atmo)) = (status.lock(), home_atmo) {
            s.o2_pct = atmo.gas_percent("O2");
            s.co2_pct = atmo.gas_percent("CO2");
            s.pressure_atm = atmo.pressure_atm;
            s.temp_c = atmo.temperature_k - 273.15;
            s.breathable = atmo.breathable;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn judged(change: impl FnOnce(&mut Atmosphere)) -> Atmosphere {
        let mut atmo = Atmosphere::default();
        change(&mut atmo);
        AtmosphereSystem::evaluate_atmosphere(&mut atmo, &DataStore::new());
        atmo
    }

    #[test]
    fn test_default_atmosphere_is_breathable() {
        let atmo = judged(|_| {});
        assert!(atmo.breathable && !atmo.toxic && !atmo.flammable, "{atmo:?}");
    }

    /// OXYGEN BY ITS OWN PRESSURE (2026-12-22): a room that has lost its air is not breathable though its
    /// oxygen still reads 21%, and neither is one at full pressure with too little. Seen red that day with the old
    /// rule, 16% at over 0.3 atm: "a third of the air left".
    #[test]
    fn air_is_breathable_by_the_pressure_of_its_oxygen() {
        assert!(!judged(|a| a.pressure_atm = 0.0).breathable, "nothing left");
        assert!(!judged(|a| a.pressure_atm = 0.35).breathable, "a third of the air left");
        assert!(judged(|a| a.pressure_atm = 0.7).breathable, "as on a mountain of 3,000 m");
        assert!(!judged(|a| _ = a.composition.insert("O2".to_string(), 8.0)).breathable, "8% at sea level");
    }

    #[test]
    fn test_flammable_hydrogen() {
        // between 4-75%
        assert!(judged(|a| _ = a.composition.insert("H2".to_string(), 10.0)).flammable);
    }

    #[test]
    fn test_toxic_co() {
        // above 0.005% threshold
        assert!(judged(|a| _ = a.composition.insert("CO".to_string(), 0.01)).toxic);
    }

    /// v0.617: the registered AtmosphereSystem publishes the HOME space's air to `air_status` for the
    /// Live air card. An Earth-like sealed home reads ~21% O2 and breathable.
    #[test]
    fn publishes_home_air_status() {
        use humanity_core::ecs::systems::System;
        use humanity_core::hot_reload::data_store::DataStore;
        let mut data = DataStore::new();
        data.insert("air_status", std::sync::Mutex::new(AirStatus::default()));
        let mut world = hecs::World::new();
        world.spawn((HomeAir::default(), EnclosedSpace::new_sealed(14_000.0)));
        let mut sys = AtmosphereSystem::new();
        sys.tick(&mut world, 1.0, &data); // dt >= tick_interval so the step runs
        let s = *data.get::<std::sync::Mutex<AirStatus>>("air_status").unwrap().lock().unwrap();
        assert!((s.o2_pct - 21.0).abs() < 1.0, "home O2 ~21%, got {}", s.o2_pct);
        assert!((s.pressure_atm - 1.0).abs() < 0.01, "1 atm, got {}", s.pressure_atm);
        assert!(s.breathable, "Earth-like home air is breathable");
    }

    /// THE HOUSE IS AT ITS RING'S PRESSURE (2026-12-22, docs/design/ship-life-support.md 13.4): with two fifths of the
    /// ring's air gone through a hole its own is thin as on a high mountain, and with three quarters gone nobody can go on
    /// breathing it, though it still reads 21% oxygen. Seen red 2026-12-23 with the house at a pressure of its own:
    /// "AirStatus { o2_pct: 21.0, co2_pct: 0.04, pressure_atm: 1.0, temp_c: 19.850006, breathable: true }".
    #[test]
    fn the_home_is_at_its_rings_pressure() {
        use crate::ship_air::{self, ShipAir, ShipAirModel};
        let mut data = DataStore::new();
        ship_air::register(&mut data);
        data.insert("air_status", std::sync::Mutex::new(AirStatus::default()));
        data.insert(ship_air::MODEL_KEY, ShipAirModel::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the ship's air"));
        data.insert("game_time", std::sync::Mutex::new(crate::time::GameTime::default()));
        let mut world = hecs::World::new();
        world.spawn((HomeAir::default(), EnclosedSpace::new_sealed(14_000.0)));
        ship_air::ShipAirSystem.tick(&mut world, 0.02, &data);
        for (missing_kpa, breathable) in [(75.0, false), (40.0, true)] {
            data.get::<std::sync::Mutex<ShipAir>>(ship_air::STATE_KEY).unwrap().lock().unwrap().rings[ship_air::HOME_RING].missing_kpa = missing_kpa;
            AtmosphereSystem::new().tick(&mut world, 1.0, &data);
            let s = *data.get::<std::sync::Mutex<AirStatus>>("air_status").unwrap().lock().unwrap();
            let left = (101.325 - missing_kpa as f32) / 101.325;
            assert!((s.pressure_atm - left).abs() < 0.001 && s.o2_pct > 20.0 && s.breathable == breathable, "{s:?}");
        }
    }

    /// A HELD world still shows the home's air (BUG-551, 2026-12-18): with the app open and the world
    /// not entered, the systems tick with dt 0 (engine/world_hold.rs), so the air step never runs; the
    /// readout stayed at its all-zero default and Ship status said "0.0% oxygen, not breathable"
    /// beside live power and water, which publish every tick.
    #[test]
    fn a_held_world_still_shows_the_home_air() {
        use humanity_core::ecs::systems::System;
        use humanity_core::hot_reload::data_store::DataStore;
        let mut data = DataStore::new();
        data.insert("air_status", std::sync::Mutex::new(AirStatus::default()));
        let mut world = hecs::World::new();
        world.spawn((HomeAir::default(), EnclosedSpace::new_sealed(14_000.0)));
        let mut sys = AtmosphereSystem::new();
        sys.tick(&mut world, 0.0, &data);
        let s = *data.get::<std::sync::Mutex<AirStatus>>("air_status").unwrap().lock().unwrap();
        assert!((s.o2_pct - 21.0).abs() < 1.0 && s.breathable, "a held world shows the home's air: {s:?}");
    }

    // (The v0.618 test that a 25 W scrubber held three people's oxygen, and that cutting its power
    // drained it in seconds, went with that stand-in. The home's air is ship life support's now, and
    // its tests are in crates/humanity-systems/src/farming/life_support_tests.rs.)

    #[test]
    fn test_system_ticks_without_panic() {
        let mut system = AtmosphereSystem::new();
        let mut world = hecs::World::new();
        let data = DataStore::new();

        for _ in 0..100 {
            system.tick(&mut world, 0.05, &data);
        }
    }
}

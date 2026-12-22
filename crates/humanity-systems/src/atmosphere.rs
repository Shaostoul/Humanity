//! Atmospheric system -- gas composition, pressure, and breathability simulation.
//!
//! Simulates planetary atmospheres and enclosed spaces (ship rooms, buildings).
//! Tracks gas composition, checks for explosive mixtures, monitors oxygen levels
//! for suffocation, detects toxic gases, and handles sealed/unsealed room equalization.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use humanity_core::ecs::components::Health;
use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;

// ── Data types ─────────────────────────────────────────────

/// Atmospheric state for a planet region or enclosed space.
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
    /// Whether this atmosphere contains enough O2 to breathe.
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
    /// Create a vacuum (space).
    pub fn vacuum() -> Self {
        Self {
            composition: HashMap::new(),
            pressure_atm: 0.0,
            temperature_k: 2.7, // cosmic microwave background
            humidity: 0.0,
            wind_speed: 0.0,
            wind_direction: [0.0, 0.0, 0.0],
            breathable: false,
            toxic: false,
            flammable: false,
        }
    }

    /// Create a thin, unbreathable CO2-dominated atmosphere (Mars-like).
    /// Used for bodies that declare an atmosphere but are not flagged
    /// breathable; per-body gas composition becomes data in a later
    /// increment (see docs/design/artificial-planet.md gap list).
    pub fn thin_unbreathable() -> Self {
        let mut composition = HashMap::new();
        composition.insert("CO2".to_string(), 95.0);
        composition.insert("N2".to_string(), 2.7);
        composition.insert("Ar".to_string(), 1.6);
        Self {
            composition,
            pressure_atm: 0.01,
            temperature_k: 210.0,
            humidity: 0.0,
            wind_speed: 0.0,
            wind_direction: [1.0, 0.0, 0.0],
            breathable: false,
            toxic: true,
            flammable: false,
        }
    }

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
    /// Whether the space is fully sealed (airtight).
    pub sealed: bool,
    /// Gas exchange rate with outside atmosphere (m3/s). 0 if perfectly sealed.
    pub leak_rate: f32,
}

impl EnclosedSpace {
    /// Create a sealed room with Earth-like atmosphere.
    pub fn new_sealed(volume_m3: f32) -> Self {
        Self {
            volume_m3,
            atmosphere: Atmosphere::default(),
            sealed: true,
            leak_rate: 0.0,
        }
    }

    /// Create an unsealed room that exchanges gas with the outside.
    pub fn new_unsealed(volume_m3: f32) -> Self {
        Self {
            volume_m3,
            atmosphere: Atmosphere::default(),
            sealed: false,
            leak_rate: 0.1,
        }
    }
}

/// ECS component marking an entity as being in an enclosed space.
#[derive(Debug, Clone)]
pub struct InEnclosedSpace {
    /// Entity ID of the EnclosedSpace this entity is inside.
    pub space_entity: hecs::Entity,
}

/// ECS component marking an entity as an ignition source (sparks, fire, weapons).
#[derive(Debug, Clone)]
pub struct IgnitionSource;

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

// ── Constants ──────────────────────────────────────────────

/// O2 percentage below which entities start taking suffocation damage.
const O2_DAMAGE_THRESHOLD: f32 = 10.0;

/// O2 percentage that triggers a warning (but no damage yet).
pub(crate) const O2_WARNING_THRESHOLD: f32 = 16.0;

/// Health damage per second from suffocation (at 0% O2).
const SUFFOCATION_DAMAGE_MAX: f32 = 25.0;

/// Health damage per second from toxic gas exposure (at 10x threshold).
const TOXIC_DAMAGE_MAX: f32 = 15.0;

/// Decompression damage per second in vacuum.
const DECOMPRESSION_DAMAGE: f32 = 50.0;

/// Rate at which unsealed rooms equalize with outside (fraction per second).
const EQUALIZATION_RATE: f32 = 0.05;

// ── System ─────────────────────────────────────────────────

/// Simulates atmospheric conditions for planets and enclosed spaces.
pub struct AtmosphereSystem {
    /// How often to run a full simulation step (seconds).
    tick_interval: f32,
    /// Accumulated time since last step.
    elapsed: f32,
    /// The planet's outside atmosphere (default: Earth-like).
    pub outside_atmosphere: Atmosphere,
}

impl AtmosphereSystem {
    pub fn new() -> Self {
        Self {
            tick_interval: 1.0,
            elapsed: 0.0,
            outside_atmosphere: Atmosphere::default(),
        }
    }

    /// Set the planetary atmosphere (for alien worlds, vacuum, etc.).
    pub fn set_outside_atmosphere(&mut self, atmo: Atmosphere) {
        self.outside_atmosphere = atmo;
    }

    /// Evaluate flammability, breathability, and toxicity for an atmosphere.
    fn evaluate_atmosphere(atmo: &mut Atmosphere) {
        // Check breathability.
        let o2 = atmo.gas_percent("O2");
        atmo.breathable = o2 >= O2_WARNING_THRESHOLD && atmo.pressure_atm > 0.3;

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

    /// Equalize an enclosed space's atmosphere toward the outside atmosphere.
    fn equalize(space: &mut EnclosedSpace, outside: &Atmosphere, dt: f32) {
        if space.sealed && space.leak_rate <= 0.0 {
            return;
        }

        let rate = if space.sealed {
            space.leak_rate * 0.1 * dt // slow leak
        } else {
            EQUALIZATION_RATE * dt // fast equalization
        };

        let rate = rate.clamp(0.0, 1.0);

        // Lerp pressure and temperature toward outside.
        space.atmosphere.pressure_atm +=
            (outside.pressure_atm - space.atmosphere.pressure_atm) * rate;
        space.atmosphere.temperature_k +=
            (outside.temperature_k - space.atmosphere.temperature_k) * rate;
        space.atmosphere.humidity +=
            (outside.humidity - space.atmosphere.humidity) * rate;

        // Lerp gas composition toward outside.
        // Collect all gas names from both atmospheres.
        let mut all_gases: Vec<String> = space.atmosphere.composition.keys().cloned().collect();
        for gas in outside.composition.keys() {
            if !all_gases.contains(gas) {
                all_gases.push(gas.clone());
            }
        }

        for gas in all_gases {
            let inside_pct = space.atmosphere.gas_percent(&gas);
            let outside_pct = outside.gas_percent(&gas);
            let new_pct = inside_pct + (outside_pct - inside_pct) * rate;
            if new_pct > 0.001 {
                space.atmosphere.composition.insert(gas, new_pct);
            } else {
                space.atmosphere.composition.remove(&gas);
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
        let step_dt = self.elapsed;
        self.elapsed = 0.0;

        // Per-body outside air (artificial-planet increment 4): the
        // frame-locked body decides what is outside the hull. This is the
        // production caller the alien-world hook below waited for: Earth
        // stays breathable, Mars gets thin toxic CO2, airless bodies and
        // open space are vacuum. An absent snapshot (unit tests, headless
        // relay) keeps whatever was set, preserving the Earth-like default.
        if let Some(env) = data
            .get::<crate::body_environment::BodyEnvironment>("body_environment")
        {
            self.set_outside_atmosphere(
                crate::body_environment::outside_atmosphere_for(env),
            );
        }

        // Evaluate the outside atmosphere.
        Self::evaluate_atmosphere(&mut self.outside_atmosphere);

        // Check if any ignition sources exist in the world.
        let ignition_exists = world.query_mut::<&IgnitionSource>().into_iter().next().is_some();

        // Phase 1: Update enclosed spaces.
        // Collect spaces to process (to avoid borrow conflicts).
        let space_entities: Vec<hecs::Entity> = world
            .query_mut::<(hecs::Entity, &EnclosedSpace)>()
            .into_iter()
            .map(|(e, _)| e)
            .collect();

        for space_entity in &space_entities {
            // Get the space, equalize, evaluate.
            if let Ok(mut space) = world.get::<&mut EnclosedSpace>(*space_entity) {
                Self::equalize(&mut space, &self.outside_atmosphere, step_dt);
                Self::evaluate_atmosphere(&mut space.atmosphere);
            }
        }

        // (Phase 1b, the v0.618 home occupancy stand-in, is gone: ship life support runs the home's air
        // in the farming tick, `systems::life_support`, and writes it into the HomeAir space, judged
        // in Phase 1 above and published below.)

        // Phase 2: Apply atmospheric effects to entities.
        // Collect entities with health that are in enclosed spaces.
        let entities_in_spaces: Vec<(hecs::Entity, hecs::Entity)> = world
            .query_mut::<(hecs::Entity, &InEnclosedSpace)>()
            .into_iter()
            .map(|(e, ies)| (e, ies.space_entity))
            .collect();

        for (entity, space_entity) in &entities_in_spaces {
            // Read the atmosphere from the enclosed space.
            let atmo = match world.get::<&EnclosedSpace>(*space_entity) {
                Ok(space) => space.atmosphere.clone(),
                Err(_) => continue,
            };

            // Apply damage based on atmospheric conditions.
            let mut damage = 0.0_f32;

            // Vacuum / decompression.
            if atmo.pressure_atm < 0.1 {
                damage += DECOMPRESSION_DAMAGE * step_dt;
            }

            // Suffocation: O2 below damage threshold.
            let o2 = atmo.gas_percent("O2");
            if o2 < O2_DAMAGE_THRESHOLD {
                let severity = 1.0 - (o2 / O2_DAMAGE_THRESHOLD);
                damage += SUFFOCATION_DAMAGE_MAX * severity * step_dt;
            }

            // Toxic gas damage.
            if atmo.toxic {
                for (gas, &pct) in &atmo.composition {
                    if let Some(threshold) = toxic_threshold(gas) {
                        if pct > threshold {
                            let ratio = (pct / threshold).min(10.0);
                            damage += TOXIC_DAMAGE_MAX * (ratio / 10.0) * step_dt;
                        }
                    }
                }
            }

            // Explosion check: flammable atmosphere + ignition source.
            if atmo.flammable && ignition_exists {
                // Massive instantaneous damage from explosion.
                damage += 200.0;
                log::warn!("EXPLOSION in enclosed space {:?}!", space_entity);
            }

            // Apply damage.
            if damage > 0.0 {
                if let Ok(mut health) = world.get::<&mut Health>(*entity) {
                    health.current = (health.current - damage).max(0.0);
                }
            }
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

    #[test]
    fn test_default_atmosphere_is_breathable() {
        let mut atmo = Atmosphere::default();
        AtmosphereSystem::evaluate_atmosphere(&mut atmo);
        assert!(atmo.breathable);
        assert!(!atmo.toxic);
        assert!(!atmo.flammable);
    }

    #[test]
    fn test_vacuum_not_breathable() {
        let mut atmo = Atmosphere::vacuum();
        AtmosphereSystem::evaluate_atmosphere(&mut atmo);
        assert!(!atmo.breathable);
    }

    #[test]
    fn test_flammable_hydrogen() {
        let mut atmo = Atmosphere::default();
        atmo.composition.insert("H2".to_string(), 10.0); // between 4-75%
        AtmosphereSystem::evaluate_atmosphere(&mut atmo);
        assert!(atmo.flammable);
    }

    #[test]
    fn test_toxic_co() {
        let mut atmo = Atmosphere::default();
        atmo.composition.insert("CO".to_string(), 0.01); // above 0.005% threshold
        AtmosphereSystem::evaluate_atmosphere(&mut atmo);
        assert!(atmo.toxic);
    }

    #[test]
    fn test_low_oxygen_not_breathable() {
        let mut atmo = Atmosphere::default();
        atmo.composition.insert("O2".to_string(), 12.0);
        AtmosphereSystem::evaluate_atmosphere(&mut atmo);
        assert!(!atmo.breathable);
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
    fn test_equalization() {
        let mut space = EnclosedSpace::new_unsealed(100.0);
        space.atmosphere.pressure_atm = 2.0;
        let outside = Atmosphere::default();

        AtmosphereSystem::equalize(&mut space, &outside, 10.0);

        // Pressure should move toward 1.0.
        assert!(space.atmosphere.pressure_atm < 2.0);
        assert!(space.atmosphere.pressure_atm > 1.0);
    }

    #[test]
    fn test_sealed_room_no_leak() {
        let mut space = EnclosedSpace::new_sealed(100.0);
        space.atmosphere.pressure_atm = 2.0;
        let outside = Atmosphere::default();

        AtmosphereSystem::equalize(&mut space, &outside, 10.0);

        // Perfectly sealed: pressure should not change.
        assert!((space.atmosphere.pressure_atm - 2.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_system_ticks_without_panic() {
        let mut system = AtmosphereSystem::new();
        let mut world = hecs::World::new();
        let data = DataStore::new();

        for _ in 0..100 {
            system.tick(&mut world, 0.05, &data);
        }
    }

    /// Increment 4: the published body environment drives the outside
    /// atmosphere. On the Moon the outside is vacuum; on Mars it is thin
    /// unbreathable CO2; standing on Earth restores full breathable air.
    #[test]
    fn body_environment_sets_outside_atmosphere() {
        use humanity_core::ecs::systems::System;
        use crate::body_environment::BodyEnvironment;
        let mut sys = AtmosphereSystem::new();
        let mut world = hecs::World::new();
        let mut data = DataStore::new();

        // Frame-locked on the Moon: outside becomes vacuum.
        data.insert("body_environment", BodyEnvironment::airless("moon", 220.0));
        sys.tick(&mut world, 1.0, &data);
        assert!(sys.outside_atmosphere.pressure_atm < 0.01, "Moon outside is vacuum");
        assert!(!sys.outside_atmosphere.breathable);

        // Mars: air exists but is thin and oxygen-free.
        data.insert("body_environment", BodyEnvironment::dry_atmosphere("mars", 210.0));
        sys.tick(&mut world, 1.0, &data);
        assert!(sys.outside_atmosphere.pressure_atm > 0.0, "Mars has SOME air");
        assert!(!sys.outside_atmosphere.breathable, "Mars air is not breathable");
        assert!(sys.outside_atmosphere.toxic, "95% CO2 is toxic");

        // Standing on Earth (locked + breathable): full air again.
        let earth = BodyEnvironment {
            locked: true,
            ..Default::default()
        };
        data.insert("body_environment", earth);
        sys.tick(&mut world, 1.0, &data);
        assert!(sys.outside_atmosphere.breathable, "Earth outside is breathable");
    }
}

//! The ship's reactors as the homes' baseline supply, and the ledger of what
//! each home draws from the ship (2026-09-27, the operator's decision in
//! docs/PRIORITIES.md Blocked 3b: "base power budget on nuclear reactors and
//! then players can build solar and other means of producing electricity ...
//! essentially provide unlimited (at least to start)").
//!
//! THE FEED. Each power island of the player's home carries a feed TAP, a
//! `ShipFeed` entity on that island (`spawn_feed_taps`, from
//! `engine::home_spawn`). In the default Ship life support mode
//! (Station-supplied) a tapped island is tied to the ship's bus: the
//! electrical sim uses the island's own generation first, then its
//! batteries, and the reactor of its section (one for every 500 homes,
//! data/ship_power.ron) supplies whatever is left, up to that reactor's
//! whole output, which no home comes near, so a tapped
//! island never sheds a load. What the island makes past its loads and past
//! what its batteries can take goes back to the ship. In the Realistic mode
//! the tie is off (`feed_watts` is None) and the island runs on what it makes
//! and stores, exactly as before. A planet build site never has a tap: the
//! ship is in orbit.
//!
//! THE LEDGER. Every watt-hour a home draws from the ship, and every one it
//! returns, is added to `ShipSupplyLedger` in the DataStore (f64 watt-hours:
//! an f32 total loses the per-frame increment once it passes about 100 kWh,
//! the tank-level bug of `docs/design/ship-life-support.md` section 1). It is
//! keyed by home, then by utility (`Utility::id`: "power"; "oxygen", kg, for
//! what a stove fed from outside burns of the ship's air, since 2026-10-20,
//! `OXYGEN`; water and air when the ship supplies them), so a fleet ledger is the same map summed
//! over homes (`fleet_total`). It is saved with the home
//! (`WorldSave::ship_supply`).

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

use humanity_core::hot_reload::data_store::DataStore;

/// The shipped data file, so a fresh install has the reactor.
pub const SHIP_POWER_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship_power.ron"));
/// DataStore key of the reactor data (`ShipPowerData`).
pub const DATA_KEY: &str = "ship_power";
/// DataStore key of the ledger, `Mutex<ShipSupplyLedger>`.
pub const LEDGER_KEY: &str = "ship_supply";
/// The player's home in the ledger. One home per player today; in a fleet
/// each home's taps carry their own id.
pub const PLAYER_HOME: &str = "home";
/// The SHIP'S OWN machines in the ledger (2026-11-21, `humanity_ship::machines::owner`): the
/// ship's rows a household file merges in (the Commons' tent humidifier, CO2 fan and fish tank
/// pump, General Services' pods) are the ship's, not the household's. Their islands carry a tap
/// for this "home" instead of `PLAYER_HOME` (`engine::home_spawn::spawn_home_feed_taps`), the
/// ship's bus feeds them in either Ship life support mode (`ship_machines_feed_watts`), what
/// they draw is metered here, and the household's live power readout leaves them out
/// (`electrical::PowerStatus`). Before this a cabin's or the one-person home's unwired Commons
/// loads were tapped and metered as the player's home, and the family home's battery powered
/// three of them.
pub const SHIP_MACHINES: &str = "ship";
/// The ledger's line for electricity (`Utility::Electricity.id()`), in Wh.
pub const POWER: &str = "power";

/// Marks the live entity of one of the SHIP'S OWN machines (see `SHIP_MACHINES`), so the
/// household's live readouts (the water status, `plumbing`) leave it out while the simulation
/// still runs it. Inserted by `engine::home_spawn::spawn_home_feed_taps` beside every home spawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShipMachine;
/// The ledger's line for oxygen the home's fires burned out of the ship's air,
/// in kg (2026-10-20): a stove fed from outside through its outside air kit
/// (`ecs::components::CombustionAir::Outside`, `farming::heat`) takes the
/// oxygen it burns from the ship's air beyond the home, which the ship's life
/// support keeps and the game does not model, so this is the home's account
/// of what the ship would have to make up. Kept in both Ship life support
/// modes: the modes decide who powers the home, and the ship's air is the
/// ship's in either. Not `Utility::Air`, because it counts kilograms of
/// oxygen, not of air (the nitrogen and the excess air a fire pulls through
/// are not counted, and where the flue's exhaust goes aboard is not modelled).
pub const OXYGEN: &str = "oxygen";

/// The ship's reactors (data/ship_power.ron): what one is, and how many homes hang on each.
#[derive(Debug, Clone, Deserialize)]
pub struct ShipPowerData {
    /// Which kind it is, for the cards.
    pub reactor: String,
    /// One reactor's electrical output, watts: the most a home's own section can give it.
    pub electric_watts: f64,
    /// How many homes share one, so a ship carries as many as its homes need (`ShipPlant`).
    pub homes_a_reactor: f64,
}

/// All the reactors of the ship the home is on, for the Colony page.
#[derive(Debug, Clone, PartialEq)]
pub struct ShipPlant {
    pub reactor: String,
    pub homes_a_reactor: f64,
    /// One reactor's watts, how many the ship has, and the homes they feed.
    pub watts_each: f64,
    pub reactors: u64,
    pub homes: f64,
}

impl ShipPlant {
    /// The reactors of a ship of `rings` rings with `homes_a_ring` homes on each. A ring has its own,
    /// a part of a section counting as a whole one, so it keeps its power when the disc leaves it.
    pub fn new(data: &ShipPowerData, homes_a_ring: f64, rings: usize) -> Self {
        let rings = rings as u64;
        Self {
            reactor: data.reactor.clone(),
            homes_a_reactor: data.homes_a_reactor,
            watts_each: data.electric_watts,
            reactors: rings * (homes_a_ring / data.homes_a_reactor).ceil() as u64,
            homes: rings as f64 * homes_a_ring,
        }
    }

    pub fn watts(&self) -> f64 {
        self.watts_each * self.reactors as f64
    }
}

/// The reactors of the ship the world shows, counted from the homes its generator gave it. None until
/// both are loaded.
pub fn plant(data: &DataStore) -> Option<ShipPlant> {
    let ship = data.get::<crate::ship_air::ShipAirModel>(crate::ship_air::MODEL_KEY)?;
    Some(ShipPlant::new(data.get::<ShipPowerData>(DATA_KEY)?, ship.size.homes, ship.rings))
}

impl ShipPowerData {
    pub fn parse(text: &str) -> Result<Self, String> {
        let d: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if !(d.homes_a_reactor.is_finite() && d.homes_a_reactor >= 1.0) {
            return Err("homes_a_reactor must be 1 or more".to_string());
        }
        Ok(d)
    }

    /// The data directory's copy, or the shipped one.
    pub fn load() -> Self {
        let path = humanity_core::storage::data_dir().join("ship_power.ron");
        // Disk first; the shipped copy only when the file is missing or does not
        // parse, and then the log says so (embedded_data::note_builtin_copy: a rig
        // refuses a run that served a built-in copy, BUG-133).
        let why = match std::fs::read_to_string(&path) {
            Ok(text) => match Self::parse(&text) {
                Ok(d) => return d,
                Err(e) => format!("{} does not parse ({e})", path.display()),
            },
            Err(e) => format!("{} could not be read ({e})", path.display()),
        };
        humanity_core::embedded_data::note_unreadable("ship_power.ron", why);
        Self::parse(SHIP_POWER_RON).expect("the shipped data/ship_power.ron parses")
    }
}

/// A home power island's tie to the ship's bus: one per island, carrying the
/// home it belongs to (the ledger's key).
#[derive(Debug, Clone, PartialEq)]
pub struct ShipFeed {
    pub home: String,
}

/// What a home drew from one ship supply and returned to it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct SupplyTally {
    #[serde(default)]
    pub drawn: f64,
    #[serde(default)]
    pub returned: f64,
}

/// Every home's supply from the ship: home id, then utility id.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ShipSupplyLedger {
    #[serde(default)]
    pub homes: BTreeMap<String, BTreeMap<String, SupplyTally>>,
}

impl ShipSupplyLedger {
    /// Add what `home` drew from and returned to the ship's `utility`.
    pub fn record(&mut self, home: &str, utility: &str, drawn: f64, returned: f64) {
        let t = self.homes.entry(home.to_string()).or_default().entry(utility.to_string()).or_default();
        t.drawn += drawn.max(0.0);
        t.returned += returned.max(0.0);
    }

    /// One home's tally of one utility.
    pub fn tally(&self, home: &str, utility: &str) -> SupplyTally {
        self.homes.get(home).and_then(|h| h.get(utility)).copied().unwrap_or_default()
    }

    /// The whole ship's (or fleet's) tally per utility: every home summed.
    pub fn fleet_total(&self) -> BTreeMap<String, SupplyTally> {
        let mut out: BTreeMap<String, SupplyTally> = BTreeMap::new();
        for lines in self.homes.values() {
            for (u, t) in lines {
                let s = out.entry(u.clone()).or_default();
                s.drawn += t.drawn;
                s.returned += t.returned;
            }
        }
        out
    }
}

/// Register the reactor and an empty ledger (from `life_support::register`,
/// at startup).
pub fn register(data_store: &mut DataStore) {
    data_store.insert(DATA_KEY, ShipPowerData::load());
    data_store.insert(LEDGER_KEY, std::sync::Mutex::new(ShipSupplyLedger::default()));
}

/// The watts a tapped island may take from the ship's bus now: the reactor's
/// output in the Station-supplied mode, None in the Realistic mode (the home
/// runs on its own) or with no reactor registered (headless tests).
pub fn feed_watts(data: &DataStore) -> Option<f64> {
    let d = data.get::<ShipPowerData>(DATA_KEY)?;
    (!crate::life_support::is_realistic(data)).then_some(d.electric_watts.max(0.0))
}

/// The watts an island of the SHIP'S OWN machines (`SHIP_MACHINES`) may take from the ship's bus:
/// the reactor's output in EITHER Ship life support mode, because the Realistic mode asks a
/// household to run on what it makes, and the ship's machines were never the household's. None
/// with no reactor registered (headless tests).
pub fn ship_machines_feed_watts(data: &DataStore) -> Option<f64> {
    data.get::<ShipPowerData>(DATA_KEY).map(|d| d.electric_watts.max(0.0))
}

/// Add to the ledger (a no-op with none registered).
pub fn record(data: &DataStore, home: &str, utility: &str, drawn: f64, returned: f64) {
    if let Some(Ok(mut l)) = data.get::<std::sync::Mutex<ShipSupplyLedger>>(LEDGER_KEY).map(|m| m.lock()) {
        l.record(home, utility, drawn, returned);
    }
}

/// One home's tally of one utility as it stands (zero with no ledger).
pub fn tally(data: &DataStore, home: &str, utility: &str) -> SupplyTally {
    data.get::<std::sync::Mutex<ShipSupplyLedger>>(LEDGER_KEY)
        .and_then(|m| m.lock().ok().map(|l| l.tally(home, utility)))
        .unwrap_or_default()
}

/// The ledger as it stands, for the save.
pub fn ledger(data: &DataStore) -> ShipSupplyLedger {
    data.get::<std::sync::Mutex<ShipSupplyLedger>>(LEDGER_KEY)
        .and_then(|m| m.lock().ok().map(|l| l.clone()))
        .unwrap_or_default()
}

/// Put a saved ledger back (the save is authoritative).
pub fn restore(data: &DataStore, saved: &ShipSupplyLedger) {
    if let Some(Ok(mut l)) = data.get::<std::sync::Mutex<ShipSupplyLedger>>(LEDGER_KEY).map(|m| m.lock()) {
        *l = saved.clone();
    }
}

/// Spawn one feed tap per island in `islands` for `home`, tagged as a home
/// machine so a world entry's despawn clears them with the rest.
pub fn spawn_feed_taps(world: &mut hecs::World, home: &str, islands: impl IntoIterator<Item = u32>) {
    let mut seen: Vec<u32> = islands.into_iter().collect();
    seen.sort_unstable();
    seen.dedup();
    for island in seen {
        world.spawn((
            humanity_core::ecs::components::HomeMachine,
            ShipFeed { home: home.to_string() },
            humanity_core::ecs::components::PowerCircuit { island },
        ));
    }
}

/// The feed taps in the world, by island (None = entities with no circuit).
pub fn taps(world: &hecs::World) -> HashMap<Option<u32>, String> {
    world
        .query::<(&ShipFeed, Option<&humanity_core::ecs::components::PowerCircuit>)>()
        .iter()
        .map(|(f, pc)| (pc.map(|p| p.island), f.home.clone()))
        .collect()
}

/// A planet build site's power island: a number no home island uses (home
/// islands count up from 0), the same for every piece of the site and across
/// a restart, so the site's generators and its stations meet on it and never
/// on the home's (which the ship's reactor feeds).
pub fn site_island(site: &crate::construction::PlanetSite) -> u32 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |bytes: &[u8]| {
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    };
    eat(site.body.as_bytes());
    for v in [site.origin.x, site.origin.y, site.origin.z] {
        eat(&v.to_bits().to_le_bytes());
    }
    0x8000_0000 | (h as u32 & 0x7fff_ffff)
}

#[cfg(test)]
#[path = "ship_power_tests.rs"]
mod tests;

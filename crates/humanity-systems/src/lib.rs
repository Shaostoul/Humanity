//! humanity-systems: the simulation, what happens in the world and why (the crate split,
//! docs/design/crate-split.md; its card is docs/crates/humanity-systems.md). Farming, building,
//! crafting, food, the body, weather and the environment, creatures and the quests, each
//! the `System`s the engine runs every tick; the save's shape (`persistence`), the same for the
//! desktop app and a server that holds a shared world; and walking and moving on a planet
//! (`surface_walk`, `surface_move`). Every system is data-driven: its configuration is loaded from
//! CSV, RON or TOML files. It draws nothing, and the server compiles it too.
//!
//! It uses humanity-core, humanity-ship and humanity-terrain. Cut out of the one crate in rung 2
//! (2026-11-02): what was the `systems` module is the crate root (`humanity_systems::farming`), and
//! `persistence`, `surface_walk` and `surface_move` kept their names under it
//! (`humanity_systems::persistence::WorldSave`). Feature flags: `native` (the desktop app's parts;
//! the root's `native` turns it on) and `test-support` (the fixtures other crates' tests use, turned
//! on only by their [dev-dependencies]).

/// The deterministic maths (humanity_core::det_math, BUG-426, 2026-11-28): exp, ln, powf, sin, cos and
/// the rest as the same bits on every platform. Re-exported so this crate calls `crate::det_math::exp(x)`
/// as the core does; tests/det_math_lint.rs refuses the std methods in this crate's non-test code.
pub(crate) use humanity_core::det_math;
/// Planetary-surface FPS math (task #76 increment 1): tangent-frame camera
/// basis (up = local radial) + stand/walk ground clamp. Pure glam, so its unit
/// tests run under every feature set.
pub mod surface_walk;
/// The player's surface MOVEMENT MODEL (v0.1109): walk vs dev flight, the
/// tangential/radial wish split, and the per-mode vertical integration. Split
/// out of the frame-lock block in the engine's lib.rs so it is testable headless.
pub mod surface_move;
// The save format and where saves live compile into the relay too
// (2026-09-28): a server that holds a shared world needs the same save
// shape the desktop app writes. save_load (applying a save to the local
// world) stays native, in the engine.
pub mod persistence;

pub mod time;
/// The simulation's seed: a run that must repeat (the soak, the step ladder) starts the systems'
/// own random streams from it; the windowed game sets none (headless sim runner, 2026-11-15).
pub mod sim_seed;
/// The two channels a system speaks to the person on: the world's own lines (held until the person
/// enters a world) and replies to a page action (shown at once). BUG-258, 2026-11-06.
pub mod notices;
/// What a person can do about an attack without fighting (alien invasions rung 3a, 2026-12-22).
pub mod attack_guns;
pub mod attack_jobs;
/// What happened in one, for whoever it is for, and a server's word of it (rung 5a, 2026-12-23).
pub mod attack_news;
pub mod attack_seen;
pub mod attack_strikes;
pub mod attack_told;
/// What a blow does to the picture, the bodies and the ear (2026-12-23).
pub mod hit_feel;
// Peaceful or Combat (2026-12-23): what a blow does.
pub mod harm;
/// One person strikes another: what a server lets through, and what it says of it.
pub mod people_blows;
/// An attack on the ship, from its warning to its end (alien invasions rung 2, 2026-12-22).
pub mod attacks;
pub mod farming;
pub mod construction;
pub mod door_anim;
pub mod door_leaf;
pub mod inventory;
/// Carrying weight: the limit where the player stands (it follows gravity)
/// and what an overload does in each mode (BUG-136, 2026-10-04).
pub mod encumbrance;
/// What the home's machines hold (battery charge, tank litres, vessel
/// contents), kept across a restart and across world entry (2026-09-27).
pub mod machine_levels;
/// What each home machine drew over its last game day, the record every daily-energy figure
/// reads (2026-10-22).
// The machines' day record is `machines::day_energy` (the crate split's rung 0); its tests, which
// run the ElectricalSystem, stay here.
#[cfg(test)]
mod day_energy_tests;
// Tests of the ship and terrain that reach the simulation, moved up from beside their code (the crate
// split, 2026-10-31): crossing_tests/mod.rs.
#[cfg(test)]
mod crossing_tests;
#[cfg(test)]
mod unread_file_tests;
pub mod combat;
pub mod quests;
pub mod crafting;
/// Pulleys: the block and tackle as real gear, and the configurator that designs one for any
/// load and any puller (docs/design/pulleys.md, rung 1, 2026-11-13).
pub mod pulley;
pub mod vehicles;
pub mod livestock;
/// Farm animals need care: feed from home storage, water from the tanks, and what going
/// without does in each mode (2026-10-12, first-hour audit S6).
pub mod animal_care;
/// The home's view: the whole home read only, for the Home page and, from rung 6, the
/// server's panel (docs/design/companion-play.md, rung 1, 2026-11-28). No gate: the relay builds it.
pub mod home_view;
/// The home's actions and the one judge every sender goes through: the walk-up card, the Mining
/// panel and the Home page (docs/design/companion-play.md, rung 2, 2026-11-29). No gate.
pub mod home_actions;
/// A copy of a home, to show to others: the house and what is in it, nothing of who lives there
/// (docs/design/home-showcase.md).
pub mod home_copy;
pub mod abilities;
pub mod ai;
pub mod skills;
pub mod ecology;
pub mod player;
pub mod interaction;
pub mod weather;
/// How often each kind of weather comes, by season (data/weather/seasons.ron).
pub mod weather_seasons;
pub mod weather_events;
pub mod hydrology;
pub mod atmosphere;
pub mod body_environment;
/// Environment Layer 1: each world's analytic climate (temperature, pressure,
/// prevailing wind), the base field under the weather.
/// docs/design/environment-fields.md.
pub mod env_layer1;
pub mod equipment;
/// What falls, and whether as rain or snow: the air where it falls decides
/// (2026-09-27, Jennings et al. 2018). Every precipitation reader goes here.
pub mod ground_cover;
/// Where snow lies for weeks: mountains and winter plains (docs/design/snow.md).
pub mod lasting_snow;
pub mod precipitation;
pub mod disasters;
pub mod electrical;
pub mod plumbing;
pub mod solar;
pub mod fire;
pub mod status_effects;
pub mod stores;
pub mod flight;
pub mod food;
/// Cooking as a procedure: heat, time, doneness and what cooking changes (2026-11-21, rung 1).
pub mod cooking;
/// Preserving as a procedure: drying and canning against spoilage, botulism (2026-11-21, rung 1).
pub mod preserving;
/// The intake ledger: what the body took in over the last game day (2026-11-20, P3).
pub mod intake;
/// Body heat: the Gagge two-node heat balance behind the core temperature (2026-09-27).
pub mod body_heat;
/// Illness: what a stomach illness from food does to the body's water, over game hours,
/// and what helps (BUG-162, 2026-10-05).
pub mod illness;
/// Medical items: what the Inventory's Use button does with each, from
/// data/medical/treatments.ron (BUG-162, 2026-10-05).
pub mod treatment;
/// The medbay's treatment (2026-11-21, the operator's call on botulism): what a medbay ends,
/// asked for there and refused anywhere else.
pub mod medbay;
/// Wounds and healing: what a bite or a burn leaves, how it passes, and how a body heals by
/// itself, from data/medical/wounds.ron (first-hour audit S8, 2026-10-12). Applied by the
/// food system, which owns the body; it replaced the never-run MedicalSystem.
pub mod wounds;
/// Falls: the speed a landing meets the floor at, and the injury it makes, from
/// data/medical/falls.ron (2026-10-20). Given to the body as a wound (`wounds::Injury::Fall`).
pub mod falls;
/// Sleeping in a bed: the night runs fast and the body wakes rested (2026-09-27).
pub mod sleep;
/// What dying costs: Simplified loses nothing, Realistic leaves the backpack's contents in a
/// pack where the player fell, to go back for (2026-10-04, the operator's decision).
pub mod death_pack;
/// Putting a thing down so that somebody else can have it, and picking one up (2026-12-23).
pub mod giving;
/// What somebody wears and holds, kept under a name and put on again with one press (2026-12-31).
pub mod saved_sets;
/// Fluids are litres: tap water for recipes, vessels filled at a tank.
pub mod fluids;
/// The words a person reads, by key, in the app's build and the server's (2026-12-22).
pub mod words;
pub mod mining;
/// A home's share of the ship's hauler (2026-12-22, ore-to-parts.md rung 6).
pub mod hauler;
/// What the ship's stores and a home send each other by cart (2027-01-01, ship-network.md step 1d).
pub mod parcels;
/// The yard that builds the ship's next ring, and what a home gives it (2026-12-22, ore-to-parts.md rung 7).
pub mod yard;
/// What rock is made of, and what the refinery makes of it (2026-12-22, ore-to-parts.md rung 2).
pub mod printing;
/// Things a person puts together from printed parts (2026-12-22, ore-to-parts.md section 6).
pub mod kits;
pub mod feedstock;
pub mod recycling;
pub mod refining;
pub mod governance;
pub mod docking;
pub mod aging;
pub mod creative_arts;
pub mod geology;
pub mod oceanography;
pub mod astronomy;
pub mod manufacturing;
pub mod waste;
pub mod genetics;
pub mod offline;
pub mod self_sufficiency;
pub mod grow_machines;
/// Ship life support: the home's air and the garden's water as closed loops (2026-09-26).
pub mod life_support;
/// The whole ship's air: each ring's plants, soil, people and machines in one balance (2026-12-21).
pub mod ship_air;
/// What bad air does to a person: headache, tiredness, short breath (2026-12-22).
pub mod bad_air;
/// Holes in a hull, the parts they are in, and the air that goes through them (2026-12-22).
pub mod sealing;
/// Which farm animals may share a house or a field (2026-12-22).
pub mod animal_sharing;
/// The ring's herds as counts: their grass, their walk, what they give (2026-12-22).
pub mod ship_flock;
pub mod ship_herds;
/// How each kind of life is kept in the gene vault, and what it needs to live again (2026-12-22).
pub mod gene_vault;
pub mod ship_power;
/// Every figure a spec sheet can say of a generated ship, by name (docs/design/spec-sheets.md, 2026-12-24).
pub mod ship_sheet;
/// The mess hall's counter away from a server: a free crew meal one a meal time, and drinking
/// water, counted on the save (ship homes increment 6; the shared world's are the server's).
pub mod ship_meals;

/// DataStore key of the game events the simulation raises for the person's notices
/// ([`push_game_event`]; notifications rung 3).
pub const GAME_EVENTS_KEY: &str = "game_events";

/// Raise a game event for the person's notices (notifications rung 3, docs/design/notifications.md
/// section 11): `id` a row of `data/notifications/notifications.json`'s `game_events`, `place`
/// where it happened (a grow area's name, or empty). Raised at a TRANSITION (a crop's stage
/// reaching ripe, the tanks crossing a tenth), never every tick; the engine folds them, so a farm
/// of 2,000 crops ripening at once is one notice (`notifications::game`). The `sfx_events` contract:
/// the native client registers the list and drains it each frame (`engine/notify.rs`); on a
/// headless relay or in a lib test nothing registers it and this does nothing. Nothing is networked.
pub fn push_game_event(data: &humanity_core::hot_reload::data_store::DataStore, id: &str, place: &str) {
    if let Some(lock) = data.get::<std::sync::Mutex<Vec<(String, String)>>>(GAME_EVENTS_KEY) {
        if let Ok(mut events) = lock.lock() {
            // A bound, in case nothing drains it (a run with no frame): far past any one frame's.
            if events.len() < 10_000 {
                events.push((id.to_string(), place.to_string()));
            }
        }
    }
}

/// DataStore key of what happened that is seen and heard ([`push_effect_event`]).
pub const EFFECT_EVENTS_KEY: &str = "effect_events";

/// Something happened that may have an effect to be seen (`data/effects_when.ron`'s `once`).
#[derive(Clone, Debug, PartialEq)]
pub struct EffectEvent {
    /// Its names, the most particular first: an ability's own id, then the kind of harm it does. The
    /// first that has a line in the file is played.
    pub what: Vec<String>,
    /// The entity it happened to, as bits; None is the player.
    pub on: Option<u64>,
    /// How long it goes on, seconds: a shield is up that long. 0 is over at once.
    pub for_s: f32,
}

/// Say that something happened, for the eye and the ear. The `sfx_events` contract: the native client
/// registers the list and empties it each frame (`engine/effects.rs`); on a headless relay or in a lib
/// test nothing registers it and this does nothing. Nothing is networked: each computer draws what it
/// knows happened.
pub fn push_effect_event(data: &humanity_core::hot_reload::data_store::DataStore, what: Vec<String>, on: Option<u64>, for_s: f32) {
    if let Some(mut events) = data.get::<std::sync::Mutex<Vec<EffectEvent>>>(EFFECT_EVENTS_KEY).and_then(|l| l.lock().ok()) {
        // A bound, in case nothing empties it (a run with no frame).
        if events.len() < 256 {
            events.push(EffectEvent { what, on, for_s });
        }
    }
}

/// Everything said to have happened since the last call.
pub fn take_effect_events(data: &humanity_core::hot_reload::data_store::DataStore) -> Vec<EffectEvent> {
    data.get::<std::sync::Mutex<Vec<EffectEvent>>>(EFFECT_EVENTS_KEY).and_then(|l| l.lock().ok()).map(|mut e| std::mem::take(&mut *e)).unwrap_or_default()
}

/// Push a one-shot SFX request onto the shared `"sfx_events"` DataStore
/// channel (v0.985): ECS systems (construction, crafting) have no engine
/// state, so they emit (catalog id, fallback path) pairs here; the native
/// client's audio frame-sync drains the channel alongside
/// `EngineState::pending_sfx`. Lives HERE (not in the native-gated audio
/// module) so relay builds compile: on a headless relay the channel is
/// simply never registered and this no-ops - the same degradation contract
/// as `quests::push_quest_event`.
pub fn push_sfx_event(
    data: &humanity_core::hot_reload::data_store::DataStore,
    id: &str,
    fallback: &str,
) {
    if let Some(lock) = data.get::<std::sync::Mutex<Vec<(String, String)>>>("sfx_events") {
        if let Ok(mut events) = lock.lock() {
            events.push((id.to_string(), fallback.to_string()));
        }
    }
}

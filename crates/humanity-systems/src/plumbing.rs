//! Plumbing system -- water production, storage, and demand, PER PLUMBING ISLAND (v0.608).
//!
//! The water mirror of `ElectricalSystem`, and the first real POWER -> WATER consequence chain: a
//! `WaterProducer`/`WaterConsumer` flagged `needs_power` only flows while the SAME ECS entity's
//! `PowerConsumer` is enabled. Cut the power (or shed it in a deficit) and the pump stops, the cistern
//! stops filling, and `days_autonomy` starts ticking down -- exactly like a real off-grid home.
//!
//! Each tick, per `PlumbingCircuit.island`:
//!   1. Sum production from powered `WaterProducer`s (L/min).
//!   2. Sum demand from powered `WaterConsumer`s (L/min); before that, the irrigation's consumers
//!      take the garden's draw and a household's fixtures their shares of its use (`HouseholdUse`).
//!   3. Integrate the net flow into the island's `WaterTank`s (clamped 0..capacity), sequential bite.
//!   4. Aggregate across islands into a live `WaterStatus` for the GUI.
//!
//! Entities WITHOUT a `PlumbingCircuit` share the `None` bucket (one global island), so a test or a
//! legacy spawn behaves as a single connected system.
//!
//! (Replaced the v0.x distance-based `WaterFixture`/`WaterTank` scaffold, which was never registered.)

use humanity_core::ecs::components::{PlumbingCircuit, PowerConsumer, WaterConsumer, WaterProducer, WaterTank};
use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;

/// Live water readout, published to the DataStore each tick (key `water_status`) so the GUI can show the
/// home's running water balance. Litres + litres/min.
#[derive(Debug, Clone, Copy, Default)]
pub struct WaterStatus {
    /// Total production from powered producers (L/min).
    pub production_lpm: f32,
    /// Total demand from powered consumers (L/min).
    pub demand_lpm: f32,
    /// production - demand (L/min). Positive fills storage, negative drains it.
    pub balance_lpm: f32,
    /// Total water currently stored across all cisterns/tanks (litres).
    pub stored_l: f32,
    /// Total storage capacity (litres). 0 = no tanks.
    pub capacity_l: f32,
    /// Days the stored water would meet the current demand with zero production.
    pub days_autonomy: f32,
}

/// Tracks the home's water production / storage / demand.
pub struct PlumbingSystem {
    pub status: WaterStatus,
    /// Throttle log spam (seconds since last log).
    log_cooldown: f32,
    /// Litres each island's tanks were owed but could not show (2026-09-26,
    /// ship life support): a tank's level is an f32, whose step at 8,000 L is
    /// about 0.0005 L, and a frame's net flow is often smaller than half of
    /// that (0.17 L/min at 60 frames a second is 0.00005 L), so it rounded
    /// away and the water was lost or made. What rounding keeps out of the
    /// tanks is carried to the next tick instead, so over time every litre
    /// that crosses lands. What they cannot hold or give (full or dry) is
    /// still spilled or unmet, as before.
    carry: std::collections::HashMap<Option<u32>, f64>,
    /// The tanks were under [`WATER_LOW_SHARE`] of their capacity at the last tick, so the game
    /// event `water_low` is raised once per crossing (notifications rung 3), not every tick.
    was_low: bool,
}

/// The share of the tanks' capacity under which the person is told their water is running low
/// (notifications rung 3, the `water_low` game event). A game choice: five times the 2% at which an
/// empty cistern cuts the irrigation off (farming::outlook `WaterSupply`), so there is time to act.
pub const WATER_LOW_SHARE: f32 = 0.10;

impl PlumbingSystem {
    pub fn new() -> Self {
        Self { status: WaterStatus::default(), log_cooldown: 0.0, carry: std::collections::HashMap::new(), was_low: false }
    }
}

impl Default for PlumbingSystem {
    fn default() -> Self {
        Self::new()
    }
}

/// Does this consumer draw while its power is as it is: it needs none, or the same entity's
/// `PowerConsumer` is on. Step 2 counts only these, and the shared draws are split among them.
fn consumer_powered(c: &WaterConsumer, power: Option<&PowerConsumer>) -> bool {
    !c.needs_power || power.map(|p| p.enabled).unwrap_or(false)
}

/// One consumer's part of a draw `total` that several share (2026-10-21): an equal part of it
/// among the `drawing` consumers that can draw this tick, and none for one that cannot. While none
/// of the `all` can draw, each keeps an equal part among all of them: the draw is still wanted (the
/// readout shows what a tankless run asks for), and none of it is drawn.
fn shared_lpm(total: f32, draws: bool, drawing: usize, all: usize) -> f32 {
    if drawing > 0 {
        if draws {
            total / drawing as f32
        } else {
            0.0
        }
    } else {
        total / all.max(1) as f32
    }
}

impl System for PlumbingSystem {
    fn name(&self) -> &str {
        "PlumbingSystem"
    }

    fn tick(&mut self, world: &mut hecs::World, dt: f32, data: &DataStore) {
        use std::collections::HashMap;

        // Which consumers can draw this tick (2026-10-21): powered (or needing
        // no power, step 2's own test) and on a pipe run with a tank to draw
        // from. A shared draw (the garden's, a household's) is split among
        // these only, so a shed fixture passes its share to the ones still
        // working instead of taking it with it: two washers with one shed
        // still do the household's whole laundry at the other.
        let islands_with_tanks: std::collections::HashSet<Option<u32>> =
            world.query::<(&WaterTank, Option<&PlumbingCircuit>)>().iter().map(|(_, pc)| pc.map(|c| c.island)).collect();
        let draws = |c: &WaterConsumer, pc: Option<&PlumbingCircuit>, power: Option<&PowerConsumer>| -> bool {
            consumer_powered(c, power) && islands_with_tanks.contains(&pc.map(|c| c.island))
        };
        // 0. Garden irrigation draws what the crops actually need (2026-09-25):
        //    FarmingSystem publishes the litres per minute of the crops it
        //    watered, and each irrigation machine's consumer is set to its
        //    share, so a bigger garden drains the cistern faster. The crops are
        //    watered while any irrigation runs, so the pumps that draw carry
        //    all of it (2026-10-21: a shed pump's share was water the crops got
        //    and the tanks never paid).
        if let Some(demand) = data
            .get::<std::sync::Mutex<f32>>("irrigation_demand_lpm")
            .and_then(|m| m.lock().ok().map(|v| *v))
        {
            let pumps: Vec<(hecs::Entity, bool)> = world
                .query::<(hecs::Entity, (&humanity_core::ecs::components::Irrigator, &WaterConsumer, Option<&PlumbingCircuit>, Option<&PowerConsumer>))>()
                .iter()
                .map(|(e, (_i, c, pc, power))| (e, draws(c, pc, power)))
                .collect();
            let drawing = pumps.iter().filter(|p| p.1).count();
            for (e, d) in &pumps {
                if let Ok(mut c) = world.get::<&mut WaterConsumer>(*e) {
                    c.lpm = shared_lpm(demand.max(0.0), *d, drawing, pumps.len());
                }
            }
        }
        // 0b. A household's fixtures share its water (2026-10-20, ship homes
        //     increment 7, decision 7): each of the n fixtures of one kind in
        //     one household that can draw takes 1/n of the household's use of
        //     that kind (`HouseholdUse`), so a second shower room adds taps,
        //     not a second day of showers, and a shed one adds nothing.
        let fixtures: Vec<(hecs::Entity, String, f32, bool)> = world
            .query::<(hecs::Entity, (&humanity_core::ecs::components::HouseholdUse, &WaterConsumer, Option<&PlumbingCircuit>, Option<&PowerConsumer>))>()
            .iter()
            .map(|(e, (h, c, pc, power))| (e, h.kind.clone(), h.household_lpm, draws(c, pc, power)))
            .collect();
        // Each kind's fixtures: (all of them, the ones that can draw).
        let mut kinds: HashMap<&str, (usize, usize)> = HashMap::new();
        for (_, kind, _, d) in &fixtures {
            let k = kinds.entry(kind.as_str()).or_default();
            k.0 += 1;
            k.1 += usize::from(*d);
        }
        for (e, kind, household_lpm, d) in &fixtures {
            let (all, drawing) = kinds.get(kind.as_str()).copied().unwrap_or((1, 0));
            if let Ok(mut c) = world.get::<&mut WaterConsumer>(*e) {
                c.lpm = shared_lpm(*household_lpm, *d, drawing, all);
            }
        }
        // Hand watering draws from the tanks too: litres FarmingSystem
        // queued, taken from the fullest tank.
        let hand_l = data
            .get::<std::sync::Mutex<f32>>("hand_water_draw_l")
            .and_then(|m| m.lock().ok().map(|mut v| std::mem::replace(&mut *v, 0.0)))
            .unwrap_or(0.0);
        if hand_l > 0.0 {
            let fullest = world
                .query::<(hecs::Entity, &WaterTank)>()
                .iter()
                .max_by(|a, b| a.1.liters.total_cmp(&b.1.liters))
                .map(|(e, _)| e);
            if let Some(e) = fullest {
                if let Ok(mut t) = world.get::<&mut WaterTank>(e) {
                    t.liters = (t.liters - hand_l).max(0.0);
                }
            }
        }

        // 1. Per-island production from powered producers. A producer that needs power only counts when
        //    the SAME entity's PowerConsumer is enabled (the power -> water consequence chain).
        // The ship's own machines (`ship_power::ShipMachine`, 2026-11-21) run like the rest but are
        // the ship's: the household's readout (`prod_all` and the rest) leaves them out.
        use crate::ship_power::ShipMachine;
        let (mut prod_all, mut dem_all, mut stored_all, mut cap_all) = (0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32);
        let mut prod_by: HashMap<Option<u32>, f32> = HashMap::new();
        for (p, pc, power, ship) in
            world.query::<(&WaterProducer, Option<&PlumbingCircuit>, Option<&PowerConsumer>, Option<&ShipMachine>)>().iter()
        {
            let powered = !p.needs_power || power.map(|c| c.enabled).unwrap_or(false);
            if powered {
                *prod_by.entry(pc.map(|c| c.island)).or_default() += p.lpm;
                if ship.is_none() {
                    prod_all += p.lpm;
                }
            }
        }
        // 2. Per-island demand from powered consumers.
        let mut dem_by: HashMap<Option<u32>, f32> = HashMap::new();
        for (c, pc, power, ship) in
            world.query::<(&WaterConsumer, Option<&PlumbingCircuit>, Option<&PowerConsumer>, Option<&ShipMachine>)>().iter()
        {
            if consumer_powered(c, power) {
                *dem_by.entry(pc.map(|c| c.island)).or_default() += c.lpm;
                if ship.is_none() {
                    dem_all += c.lpm;
                }
            }
        }
        // Tanks grouped by island (Entity is Copy; the query borrow releases after collect).
        let mut tanks_by: HashMap<Option<u32>, Vec<hecs::Entity>> = HashMap::new();
        for (e, (_t, pc)) in world.query::<(hecs::Entity, (&WaterTank, Option<&PlumbingCircuit>))>().iter() {
            tanks_by.entry(pc.map(|c| c.island)).or_default().push(e);
        }

        let mut keys: std::collections::BTreeSet<Option<u32>> = std::collections::BTreeSet::new();
        keys.extend(prod_by.keys().copied());
        keys.extend(dem_by.keys().copied());
        keys.extend(tanks_by.keys().copied());

        // Game minutes (the one clock, 2026-09-27): the tanks fill and drain
        // at the time speed, with the crops that drink from them.
        let dt_min = crate::time::scaled_dt(dt, data) / 60.0;

        // 3. Integrate the net flow into each island's tanks (sequential bite, no double counting).
        for key in keys {
            let prod = prod_by.get(&key).copied().unwrap_or(0.0);
            let dem = dem_by.get(&key).copied().unwrap_or(0.0);
            // +fills, -drains; in f64, with what rounding held back last tick.
            let want = f64::from(prod - dem) * f64::from(dt_min) + self.carry.get(&key).copied().unwrap_or(0.0);
            let mut delta_l = want;
            let mut applied = 0.0f64;
            if let Some(tanks) = tanks_by.get(&key) {
                for e in tanks {
                    if let Ok(mut t) = world.get::<&mut WaterTank>(*e) {
                        let before = f64::from(t.liters);
                        if delta_l >= 0.0 {
                            let add = delta_l.min((f64::from(t.capacity_l) - before).max(0.0));
                            t.liters = (before + add) as f32;
                            delta_l -= add;
                        } else {
                            let take = (-delta_l).min(before.max(0.0));
                            t.liters = (before - take) as f32;
                            delta_l += take;
                        }
                        applied += f64::from(t.liters) - before;
                        let (liters, capacity) = (t.liters, t.capacity_l);
                        drop(t);
                        if world.get::<&ShipMachine>(*e).is_err() {
                            stored_all += liters;
                            cap_all += capacity;
                        }
                    }
                }
                // The tanks took `want - delta_l`; what rounding kept out of them waits.
                self.carry.insert(key, (want - delta_l) - applied);
            }
        }

        let days_autonomy = if dem_all > 0.001 { stored_all / (dem_all * 1440.0) } else { 0.0 };
        self.status = WaterStatus {
            production_lpm: prod_all,
            demand_lpm: dem_all,
            balance_lpm: prod_all - dem_all,
            stored_l: stored_all,
            capacity_l: cap_all,
            days_autonomy,
        };

        if let Some(status) = data.get::<std::sync::Mutex<WaterStatus>>("water_status") {
            if let Ok(mut s) = status.lock() {
                *s = self.status;
            }
        }

        // Crossing under a tenth of the tanks: a game event for the person's notices, once per
        // crossing (rising back above re-arms it). No tanks, no event.
        let low = cap_all > 0.0 && stored_all < cap_all * WATER_LOW_SHARE;
        if low && !self.was_low {
            crate::push_game_event(data, "water_low", "");
        }
        self.was_low = low;

        self.log_cooldown -= dt;
        if self.log_cooldown <= 0.0 {
            self.log_cooldown = 5.0;
            if dem_all > prod_all && cap_all > 0.0 {
                log::debug!(
                    "Water deficit: draining {:.1} L/min (demand {:.1}, production {:.1}); {:.1} days left",
                    dem_all - prod_all, dem_all, prod_all, days_autonomy
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_core::ecs::components::{PlumbingCircuit, PowerConsumer, WaterConsumer, WaterProducer, WaterTank};
    use humanity_core::ecs::systems::System;

    fn status(data: &DataStore) -> WaterStatus {
        *data.get::<std::sync::Mutex<WaterStatus>>("water_status").unwrap().lock().unwrap()
    }

    /// The tanks falling under a tenth is a game event for the person's notices (notifications rung
    /// 3) once per crossing: not every tick they stay low, and again only after they rose back.
    /// Seen red 2026-11-01 with `was_low` never set: every tick under a tenth raised another.
    #[test]
    fn water_running_low_is_one_game_event_per_crossing() {
        let mut data = DataStore::new();
        data.insert("water_status", std::sync::Mutex::new(WaterStatus::default()));
        data.insert(crate::GAME_EVENTS_KEY, std::sync::Mutex::new(Vec::<(String, String)>::new()));
        let mut world = hecs::World::new();
        let tank = world.spawn((WaterTank { liters: 50.0, capacity_l: 1000.0 }, PlumbingCircuit { island: 0 }));
        let mut sys = PlumbingSystem::new();
        let count = |data: &DataStore| data.get::<std::sync::Mutex<Vec<(String, String)>>>(crate::GAME_EVENTS_KEY).unwrap().lock().unwrap().iter().filter(|(id, _)| id == "water_low").count();
        sys.tick(&mut world, 1.0, &data);
        sys.tick(&mut world, 1.0, &data);
        assert_eq!(count(&data), 1, "under a tenth: once, not every tick");
        world.get::<&mut WaterTank>(tank).unwrap().liters = 500.0;
        sys.tick(&mut world, 1.0, &data);
        world.get::<&mut WaterTank>(tank).unwrap().liters = 50.0;
        sys.tick(&mut world, 1.0, &data);
        assert_eq!(count(&data), 2, "again after the tanks rose back above it");
    }

    /// A powered producer fills the tank; cutting its power stops production so the tank drains -- the
    /// power -> water consequence chain.
    #[test]
    fn power_loss_stops_water_production() {
        let mut data = DataStore::new();
        data.insert("water_status", std::sync::Mutex::new(WaterStatus::default()));
        let mut world = hecs::World::new();
        // A purifier: produces 10 L/min but NEEDS power; its PowerConsumer starts enabled.
        let purifier = world.spawn((
            WaterProducer { lpm: 10.0, needs_power: true },
            PowerConsumer { draw_watts: 50.0, priority: 2, enabled: true },
            PlumbingCircuit { island: 0 },
        ));
        // A household draw of 2 L/min (passive).
        world.spawn((WaterConsumer { lpm: 2.0, needs_power: false }, PlumbingCircuit { island: 0 }));
        // A 1000 L cistern starting at 500 L.
        let cistern = world.spawn((WaterTank { liters: 500.0, capacity_l: 1000.0 }, PlumbingCircuit { island: 0 }));

        let mut sys = PlumbingSystem::new();
        // 60 s powered: net +8 L/min -> +8 L into the tank.
        sys.tick(&mut world, 60.0, &data);
        let s = status(&data);
        assert!((s.production_lpm - 10.0).abs() < 0.01, "powered production {}", s.production_lpm);
        assert!(world.get::<&WaterTank>(cistern).unwrap().liters > 500.0, "tank filled while powered");

        // Cut the purifier's power: production stops, only the 2 L/min draw remains -> tank drains.
        world.get::<&mut PowerConsumer>(purifier).unwrap().enabled = false;
        let before = world.get::<&WaterTank>(cistern).unwrap().liters;
        sys.tick(&mut world, 60.0, &data);
        let s = status(&data);
        assert!(s.production_lpm.abs() < 0.01, "no production once unpowered: {}", s.production_lpm);
        assert!(world.get::<&WaterTank>(cistern).unwrap().liters < before, "tank drains with power cut");
    }

    /// Water flows PER ISLAND: a producer on island 0 does not fill island 1's tank.
    #[test]
    fn water_does_not_cross_islands() {
        let mut data = DataStore::new();
        data.insert("water_status", std::sync::Mutex::new(WaterStatus::default()));
        let mut world = hecs::World::new();
        // Island 0: passive producer 5 L/min + a tank.
        world.spawn((WaterProducer { lpm: 5.0, needs_power: false }, PlumbingCircuit { island: 0 }));
        let t0 = world.spawn((WaterTank { liters: 100.0, capacity_l: 1000.0 }, PlumbingCircuit { island: 0 }));
        // Island 1: a tank with NO producer -- it must not fill from island 0.
        let t1 = world.spawn((WaterTank { liters: 100.0, capacity_l: 1000.0 }, PlumbingCircuit { island: 1 }));

        let mut sys = PlumbingSystem::new();
        sys.tick(&mut world, 60.0, &data);
        assert!(world.get::<&WaterTank>(t0).unwrap().liters > 100.0, "island 0 tank fills");
        assert!((world.get::<&WaterTank>(t1).unwrap().liters - 100.0).abs() < 0.01, "island 1 tank unchanged");
    }

    /// End-to-end with the SEED home's exact island numbers (v0.610): cistern (8000 L) + passive rain
    /// 0.1 L/min + a POWERED well pump 2.0 + POWERED irrigation 0.5 + a NON-powered household tap 0.17.
    /// Powered -> the cistern fills; cut the power (pump + irrigation shed) -> rain 0.1 < tap 0.17 -> it
    /// drains. Proves the seed actually demonstrates the power -> water consequence the card advertises.
    #[test]
    fn seed_island_fills_when_powered_and_drains_when_cut() {
        let mut data = DataStore::new();
        data.insert("water_status", std::sync::Mutex::new(WaterStatus::default()));
        let mut world = hecs::World::new();
        // Cistern: tank + passive rain producer (no power).
        let cistern = world.spawn((
            WaterTank { liters: 4000.0, capacity_l: 8000.0 },
            WaterProducer { lpm: 0.1, needs_power: false },
            PlumbingCircuit { island: 0 },
        ));
        // Well pump: powered producer.
        let pump = world.spawn((
            WaterProducer { lpm: 2.0, needs_power: true },
            PowerConsumer { draw_watts: 10.0, priority: 2, enabled: true },
            PlumbingCircuit { island: 0 },
        ));
        // Irrigation: powered consumer.
        let irrigation = world.spawn((
            WaterConsumer { lpm: 0.5, needs_power: true },
            PowerConsumer { draw_watts: 7.0, priority: 3, enabled: true },
            PlumbingCircuit { island: 0 },
        ));
        // Household tap: NON-powered consumer.
        world.spawn((WaterConsumer { lpm: 0.17, needs_power: false }, PlumbingCircuit { island: 0 }));

        let mut sys = PlumbingSystem::new();
        // Powered: net +1.43 L/min -> the cistern fills.
        let before = world.get::<&WaterTank>(cistern).unwrap().liters;
        sys.tick(&mut world, 60.0, &data);
        let after_powered = world.get::<&WaterTank>(cistern).unwrap().liters;
        assert!(after_powered > before, "powered cistern fills ({before} -> {after_powered})");
        assert!(status(&data).balance_lpm > 0.0, "powered balance is positive");

        // Cut the grid: a power deficit sheds the pump + irrigation.
        world.get::<&mut PowerConsumer>(pump).unwrap().enabled = false;
        world.get::<&mut PowerConsumer>(irrigation).unwrap().enabled = false;
        sys.tick(&mut world, 60.0, &data);
        let after_cut = world.get::<&WaterTank>(cistern).unwrap().liters;
        assert!(after_cut < after_powered, "power cut -> cistern drains ({after_powered} -> {after_cut})");
        let s = status(&data);
        assert!(s.balance_lpm < 0.0, "power-cut balance is negative (draining): {}", s.balance_lpm);
        assert!(s.days_autonomy > 0.0 && s.days_autonomy.is_finite(), "finite days of water left: {}", s.days_autonomy);
    }

    /// A trickle reaches a big tank at frame rate (2026-09-26, ship life support). A household
    /// tap's 0.17 L/min at 60 frames a second is 0.00005 L a frame, under half the f32 step of a
    /// tank holding 7,000 L (about 0.0005 L), so every frame rounded it away and an hour of it
    /// never left the cistern. The rounding residue is now carried, so an hour takes its 10.2 L,
    /// and a producer's trickle comes in the same way. Seen red by dropping the carry (the
    /// hour's 10.2 L then never left the tank).
    #[test]
    fn a_trickle_reaches_a_big_tank_at_frame_rate() {
        let mut data = DataStore::new();
        data.insert("water_status", std::sync::Mutex::new(WaterStatus::default()));
        let mut world = hecs::World::new();
        world.spawn((WaterConsumer { lpm: 0.17, needs_power: false }, PlumbingCircuit { island: 0 }));
        let tank = world.spawn((WaterTank { liters: 7000.0, capacity_l: 8000.0 }, PlumbingCircuit { island: 0 }));
        let mut sys = PlumbingSystem::new();
        for _ in 0..3600 * 60 {
            sys.tick(&mut world, 1.0 / 60.0, &data);
        }
        let left = world.get::<&WaterTank>(tank).unwrap().liters;
        assert!((7000.0 - left - 10.2).abs() < 0.01, "an hour at 0.17 L/min takes 10.2 L: {left}");
    }

    /// A HOUSEHOLD'S FIXTURES SHARE ITS WATER (2026-10-20, ship homes increment 7, decision 7 of
    /// docs/design/ship-homes-increment-7-plan.md; `machines::MachineDef::household_use`). Two
    /// showers of one household each draw half of the household's showering, so the second shower
    /// room adds taps and no second day of water; a toilet, another kind, keeps the household's
    /// flushing whole; a third shower makes it three ways; and a shower of another zone's (another
    /// household) is not part of this one's share. Seen red 2026-10-20 with the share step left out
    /// of the tick: "the household draws 0.17501001 L/min, not its showering and flushing once
    /// (0.10209)".
    #[test]
    fn a_households_fixtures_share_its_water() {
        use humanity_core::ecs::components::HouseholdUse;
        let mut data = DataStore::new();
        data.insert("water_status", std::sync::Mutex::new(WaterStatus::default()));
        let mut world = hecs::World::new();
        let fixture = |world: &mut hecs::World, lpm: f32, kind: &str| {
            world.spawn((WaterConsumer { lpm, needs_power: false }, HouseholdUse { household_lpm: lpm, kind: kind.into() }, PlumbingCircuit { island: 0 }))
        };
        let (showering, flushing) = (0.07292_f32, 0.02917_f32); // the family's 105 L and 42 L a day
        let showers = [fixture(&mut world, showering, "home/shower"), fixture(&mut world, showering, "home/shower")];
        let toilet = fixture(&mut world, flushing, "home/toilet");
        let mut sys = PlumbingSystem::new();
        sys.tick(&mut world, 60.0, &data);
        let demand = status(&data).demand_lpm;
        assert!((demand - (showering + flushing)).abs() < 1e-5, "the household draws {demand} L/min, not its showering and flushing once ({})", showering + flushing);
        for e in showers {
            let lpm = world.get::<&WaterConsumer>(e).unwrap().lpm;
            assert!((lpm - showering / 2.0).abs() < 1e-6, "each of two showers draws {lpm}, not half the household's {showering}");
        }
        assert!((world.get::<&WaterConsumer>(toilet).unwrap().lpm - flushing).abs() < 1e-6, "the one toilet draws the household's flushing");
        let third = fixture(&mut world, showering, "home/shower");
        let elsewhere = fixture(&mut world, showering, "commons/shower");
        sys.tick(&mut world, 60.0, &data);
        assert!((world.get::<&WaterConsumer>(third).unwrap().lpm - showering / 3.0).abs() < 1e-6, "three showers share it three ways");
        assert!((world.get::<&WaterConsumer>(elsewhere).unwrap().lpm - showering).abs() < 1e-6, "another household's shower is not in this one's share");
        let demand = status(&data).demand_lpm;
        assert!((demand - (2.0 * showering + flushing)).abs() < 1e-5, "two households' showering and one's flushing, {demand}");
    }

    /// A FIXTURE THAT CANNOT DRAW PASSES ITS SHARE TO THE ONES THAT CAN (2026-10-21, the review of
    /// ship homes increment 7). The household does its laundry at the washer that works: with two
    /// washers and one shed (its power cut), the one still running draws the household's whole
    /// laundry, not half of it, and the shed one draws nothing. Power back, they halve it again. A
    /// washer on a pipe run with no tank cannot draw either, so it passes its share on the same
    /// way. And with every washer shed the household's laundry is unmet, none drawn. The garden's
    /// irrigation is shared the same way: two irrigation pumps, one shed, and the other draws all
    /// the crops' water (the crops are watered while any pump runs, so a shed pump's share was
    /// water the crops got and the tanks never paid).
    ///
    /// Seen red first (2026-10-21) with each household fixture sharing among every fixture of its
    /// kind, drawing or not: "the household's laundry draws 0.01146 L/min with one washer shed,
    /// not its 0.02292".
    #[test]
    fn a_fixture_that_cannot_draw_passes_its_share_to_the_ones_that_can() {
        use humanity_core::ecs::components::{HouseholdUse, Irrigator};
        let mut data = DataStore::new();
        data.insert("water_status", std::sync::Mutex::new(WaterStatus::default()));
        let mut world = hecs::World::new();
        let laundry = 0.02292_f32; // the family's 33 L a day
        let washer = |world: &mut hecs::World, enabled: bool, island: u32| {
            world.spawn((
                WaterConsumer { lpm: laundry, needs_power: true },
                PowerConsumer { draw_watts: 8.8, priority: 3, enabled },
                HouseholdUse { household_lpm: laundry, kind: "home/washer".into() },
                PlumbingCircuit { island },
            ))
        };
        let lpm = |world: &hecs::World, e: hecs::Entity| world.get::<&WaterConsumer>(e).unwrap().lpm;
        let running = washer(&mut world, true, 0);
        let shed = washer(&mut world, false, 0);
        world.spawn((WaterTank { liters: 1000.0, capacity_l: 8000.0 }, PlumbingCircuit { island: 0 }));
        let mut sys = PlumbingSystem::new();
        sys.tick(&mut world, 60.0, &data);
        let demand = status(&data).demand_lpm;
        assert!((demand - laundry).abs() < 1e-6, "the household's laundry draws {demand} L/min with one washer shed, not its {laundry}");
        assert!((lpm(&world, running) - laundry).abs() < 1e-6, "the running washer draws {}, the household's whole {laundry}", lpm(&world, running));
        assert_eq!(lpm(&world, shed), 0.0, "the shed washer draws nothing");

        world.get::<&mut PowerConsumer>(shed).unwrap().enabled = true;
        sys.tick(&mut world, 60.0, &data);
        for e in [running, shed] {
            assert!((lpm(&world, e) - laundry / 2.0).abs() < 1e-6, "power back, each washer draws half: {}", lpm(&world, e));
        }

        // A washer on a pipe run with no tank draws nothing, and the two that can share it.
        let tankless = washer(&mut world, true, 7);
        sys.tick(&mut world, 60.0, &data);
        assert_eq!(lpm(&world, tankless), 0.0, "a washer with no tank on its run draws nothing");
        for e in [running, shed] {
            assert!((lpm(&world, e) - laundry / 2.0).abs() < 1e-6, "the two with a tank still halve it: {}", lpm(&world, e));
        }
        let demand = status(&data).demand_lpm;
        assert!((demand - laundry).abs() < 1e-6, "the household's laundry is drawn once, {demand}");

        // Every washer that has a tank shed: the household's laundry is unmet, none drawn.
        for e in [running, shed] {
            world.get::<&mut PowerConsumer>(e).unwrap().enabled = false;
        }
        let before: f32 = world.query::<&WaterTank>().iter().map(|t| t.liters).sum();
        sys.tick(&mut world, 60.0, &data);
        let after: f32 = world.query::<&WaterTank>().iter().map(|t| t.liters).sum();
        assert_eq!(before, after, "no washer that can draw, no laundry water drawn");

        // The irrigation: two pumps, one shed; the running one draws all the crops' water.
        let mut data = DataStore::new();
        data.insert("water_status", std::sync::Mutex::new(WaterStatus::default()));
        data.insert("irrigation_demand_lpm", std::sync::Mutex::new(0.5_f32));
        let mut world = hecs::World::new();
        let pump = |world: &mut hecs::World, enabled: bool| {
            world.spawn((Irrigator, WaterConsumer { lpm: 0.0, needs_power: true }, PowerConsumer { draw_watts: 7.0, priority: 3, enabled }, PlumbingCircuit { island: 0 }))
        };
        let (on, off) = (pump(&mut world, true), pump(&mut world, false));
        world.spawn((WaterTank { liters: 1000.0, capacity_l: 8000.0 }, PlumbingCircuit { island: 0 }));
        sys.tick(&mut world, 60.0, &data);
        assert!((lpm(&world, on) - 0.5).abs() < 1e-6, "the running irrigation pump draws {}, all of the crops' 0.5", lpm(&world, on));
        assert_eq!(lpm(&world, off), 0.0, "the shed pump draws nothing");
    }

    /// A tank never overfills or drains below zero.
    #[test]
    fn tank_clamps_to_capacity_and_empty() {
        let mut data = DataStore::new();
        data.insert("water_status", std::sync::Mutex::new(WaterStatus::default()));
        let mut sys = PlumbingSystem::new();

        let mut world = hecs::World::new();
        world.spawn((WaterProducer { lpm: 1000.0, needs_power: false }, PlumbingCircuit { island: 0 }));
        let full = world.spawn((WaterTank { liters: 990.0, capacity_l: 1000.0 }, PlumbingCircuit { island: 0 }));
        sys.tick(&mut world, 600.0, &data); // way more than enough to overfill
        assert!((world.get::<&WaterTank>(full).unwrap().liters - 1000.0).abs() < 0.01, "clamped to capacity");

        // A heavy draw on an island with no production drains to exactly 0, not negative.
        let mut world2 = hecs::World::new();
        world2.spawn((WaterConsumer { lpm: 1000.0, needs_power: false }, PlumbingCircuit { island: 0 }));
        let empty = world2.spawn((WaterTank { liters: 10.0, capacity_l: 1000.0 }, PlumbingCircuit { island: 0 }));
        sys.tick(&mut world2, 600.0, &data);
        assert!(world2.get::<&WaterTank>(empty).unwrap().liters.abs() < 0.01, "drained to zero, not negative");
    }

    /// The garden's water is real (2026-09-25): the irrigation machine draws
    /// what FarmingSystem says the crops need, not its fixed port rating, and
    /// only while it is powered; hand watering takes its litres from the
    /// fullest tank.
    #[test]
    fn irrigation_draws_what_the_crops_need_and_hand_watering_draws_too() {
        use humanity_core::ecs::components::Irrigator;
        let mut data = DataStore::new();
        data.insert("water_status", std::sync::Mutex::new(WaterStatus::default()));
        data.insert("irrigation_demand_lpm", std::sync::Mutex::new(3.0_f32));
        data.insert("hand_water_draw_l", std::sync::Mutex::new(0.0_f32));
        let mut world = hecs::World::new();
        let pump = world.spawn((
            Irrigator,
            WaterConsumer { lpm: 0.5, needs_power: true },
            PowerConsumer { draw_watts: 7.0, priority: 3, enabled: true },
            PlumbingCircuit { island: 0 },
        ));
        let cistern = world.spawn((WaterTank { liters: 500.0, capacity_l: 1000.0 }, PlumbingCircuit { island: 0 }));
        let mut sys = PlumbingSystem::new();
        sys.tick(&mut world, 60.0, &data);
        let after = world.get::<&WaterTank>(cistern).unwrap().liters;
        assert!((after - 497.0).abs() < 0.01, "one minute at the crops' 3 L/min, not the 0.5 port rating: {after}");

        // Unpowered irrigation draws nothing.
        world.get::<&mut PowerConsumer>(pump).unwrap().enabled = false;
        sys.tick(&mut world, 60.0, &data);
        assert!((world.get::<&WaterTank>(cistern).unwrap().liters - 497.0).abs() < 0.01, "no power, no draw");

        // Hand watering: litres queued by FarmingSystem come out of the tank once.
        *data.get::<std::sync::Mutex<f32>>("hand_water_draw_l").unwrap().lock().unwrap() = 4.0;
        sys.tick(&mut world, 0.016, &data);
        sys.tick(&mut world, 0.016, &data);
        assert!((world.get::<&WaterTank>(cistern).unwrap().liters - 493.0).abs() < 0.01, "4 L drawn exactly once");
    }
}

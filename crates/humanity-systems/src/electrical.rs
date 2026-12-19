//! Electrical system — power generation, distribution, and consumption.
//!
//! Each tick:
//!   1. Sum all `PowerGenerator.output_watts` where `active`.
//!   2. Sum all `PowerConsumer.draw_watts` where `enabled`.
//!   3. If supply >= demand: every consumer stays enabled.
//!   4. If supply < demand: feed the loads in `priority` order, 1 (critical)
//!      first and 5 (optional) last, and shed each one the supply left cannot
//!      carry, so the optional loads go off first and the critical ones last.
//!      A load drawing nothing is never shed: it takes nothing from the island
//!      (an idle fan, an idle scrubber, or an air machine the station's own
//!      plant powers), and shedding it would keep it off until the island has
//!      a surplus again (2026-09-27).
//!   5. THE SHIP'S REACTOR (2026-09-27, `systems::ship_power`): an island
//!      with a feed tap, in the Station-supplied mode, counts the reactor's
//!      output as supply, so it sheds nothing; after its own generation and
//!      its batteries, the reactor covers the rest and the island's surplus
//!      past full batteries goes back to the ship, both metered into the
//!      ship supply ledger. The Realistic mode and a planet site have no feed.
//!      On a fed island whose own generation covers its loads, the feed also
//!      charges the batteries, metered as drawn (2026-12-19).
//!   6. Throttle log spam to once per 5 seconds.
//!
//!   7. THE DAY RECORD (2026-10-22, `machines::day_energy`): once the island
//!      has decided who is shed, every placed machine's draw this tick (its
//!      request, for one shed) goes into the rolling record of its last game
//!      day, which the power meters, the machine cards and the time away read.
//!
//! Fueled BACKSTOP gensets (v0.733): a generator with `fuel_per_second > 0`
//! runs ONLY when its island needs it — free-source supply short of demand
//! AND island batteries low — and burns from the machine's own fuel drum
//! (its `Container` component), and only a fuel its data names (its
//! `BurnsFuels`, BUG-154: any flammable-class item used to run it, Paint
//! included). An empty drum, or one holding anything else, means no watts:
//! the deep-tail backstop is a real consequence, not a stat line.

use std::path::Path;

use serde::Deserialize;

use humanity_core::ecs::components::{PowerConsumer, PowerGenerator, SwitchedOff};
use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;

/// Live power readout, published to the DataStore each tick (key `power_status`) so the
/// GUI can show the home's running electrical balance. Watts.
#[derive(Debug, Clone, Copy, Default)]
pub struct PowerStatus {
    pub generation: f32,
    pub consumption: f32,
    pub balance: f32,
    /// Total live battery charge across all banks (watt-hours). (v0.473)
    pub battery_wh: f32,
    /// Total battery capacity (watt-hours). 0 = no batteries on the grid.
    pub battery_capacity_wh: f32,
    /// Hours the stored charge would run the current load with zero generation.
    pub autonomy_hours: f32,
    /// The ship's reactor feed this tick (2026-09-27, `systems::ship_power`).
    /// `generation` above stays what the home makes on its own.
    pub ship: ShipFeedReading,
}

/// What the home takes from the ship's reactor, for the Home card and the HUD.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ShipFeedReading {
    /// Some island of the home is tied to the ship's bus and the feed is on
    /// (the Station-supplied mode).
    pub fed: bool,
    /// Watts the reactor supplies now, and watts the home gives back to it.
    pub drawn_w: f32,
    pub returned_w: f32,
    /// The player's home's metered totals, watt-hours (the ledger's power
    /// line, `ship_power::PLAYER_HOME`), saved with the home.
    pub drawn_wh: f64,
    pub returned_wh: f64,
}

/// Integrate one tick of grid balance into a single battery. `balance_w` = generation - demand
/// (positive charges, negative discharges). Returns `(new_charge_wh, applied_w)` where `applied_w`
/// > 0 means the battery DREW that many watts from the surplus (charging) and < 0 means it SUPPLIED
/// that many to the deficit (discharging). Clamped by capacity, available charge, and the
/// charge/discharge power limits. Pure + deterministic, so it is unit-tested directly. (v0.473)
pub fn integrate_battery(
    charge_wh: f32,
    capacity_wh: f32,
    max_charge_w: f32,
    max_discharge_w: f32,
    balance_w: f32,
    dt: f32,
) -> (f32, f32) {
    let dt_h = dt / 3600.0;
    if dt_h <= 0.0 {
        return (charge_wh, 0.0);
    }
    if balance_w >= 0.0 {
        let rate = balance_w.min(max_charge_w.max(0.0));
        let headroom = (capacity_wh - charge_wh).max(0.0);
        let add = (rate * dt_h).min(headroom);
        ((charge_wh + add).min(capacity_wh), add / dt_h)
    } else {
        let rate = (-balance_w).min(max_discharge_w.max(0.0));
        let avail = charge_wh.max(0.0);
        let remove = (rate * dt_h).min(avail);
        ((charge_wh - remove).max(0.0), -(remove / dt_h))
    }
}

/// Top-level RON schema for `data/electrical.ron`.
#[derive(Debug, Deserialize)]
pub struct ElectricalData {
    #[serde(default)] pub wires: Vec<ron::Value>,
    #[serde(default)] pub generators: Vec<ron::Value>,
    #[serde(default)] pub distribution: Vec<ron::Value>,
    #[serde(default)] pub consumers: Vec<ron::Value>,
}

/// Tracks power generation, distribution, and consumption.
pub struct ElectricalSystem {
    pub data: ElectricalData,
    /// Net power balance from the last tick (watts). Positive = surplus, negative = deficit.
    pub power_balance: f32,
    /// Total generation capacity from last tick (watts).
    pub total_generation: f32,
    /// Total consumption from last tick (watts).
    pub total_consumption: f32,
    /// Accumulator to throttle log spam (seconds since last log).
    log_cooldown: f32,
    /// Fractional litres burned per fueled genset, carried between ticks so a
    /// slow burn (1.5 L/h at 60 fps) still consumes whole fuel UNITS from the
    /// drum once enough has accumulated. Keyed by the genset entity. (v0.733)
    /// In f64 (2026-10-20): one tick at 240 frames a second is about 3
    /// millionths of a litre, and an f32 carry rounded each of those to its own
    /// last bit, so a fast machine burned 0.4% less than the rate said
    /// (`a_generator_burns_the_same_fuel_at_30_and_240_frames_a_second`).
    fuel_accum: std::collections::HashMap<hecs::Entity, f64>,
}

impl ElectricalSystem {
    pub fn new(data_dir: &Path) -> Self {
        let path = data_dir.join("electrical.ron");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
            log::warn!("Failed to read {}: {e}", path.display());
            "(wires:[],generators:[],distribution:[],consumers:[])".to_string()
        });
        let data: ElectricalData = ron::from_str(&text).unwrap_or_else(|e| {
            log::warn!("Failed to parse electrical.ron: {e}");
            ElectricalData { wires: vec![], generators: vec![], distribution: vec![], consumers: vec![] }
        });
        log::info!("Loaded electrical data: {} wires, {} generators", data.wires.len(), data.generators.len());
        Self {
            data,
            power_balance: 0.0,
            total_generation: 0.0,
            total_consumption: 0.0,
            log_cooldown: 0.0,
            fuel_accum: std::collections::HashMap::new(),
        }
    }
}

impl System for ElectricalSystem {
    fn name(&self) -> &str { "ElectricalSystem" }

    fn tick(&mut self, world: &mut hecs::World, dt: f32, data: &DataStore) {
        use humanity_core::ecs::components::{Battery, PowerCircuit};
        use std::collections::HashMap;

        // Energy moves on the GAME clock (2026-09-27, the review of the sleep
        // and offline batch): fuel burned and battery charge follow
        // `scaled_dt`, the way crafting, mining and manufacturing already did
        // (time.rs, v0.663). On raw dt a night slept at 120x cost the batteries
        // and the genset 1/120 of the night while the crafts it powered ran the
        // whole night, so sleeping erased the night's power deficit. At normal
        // speed (time_scale 1) nothing changes. The log cooldown stays on raw dt.
        let raw_dt = dt;
        let dt = crate::time::scaled_dt(dt, data);

        // The ship's reactor (2026-09-27, systems::ship_power): in the
        // Station-supplied mode every island with a feed tap may take up to
        // the reactor's output from the ship's bus, after its own generation
        // and batteries; in the Realistic mode (None) no island may.
        // An island of the SHIP'S OWN machines (its tap is `ship_power::SHIP_MACHINES`, 2026-11-21)
        // is fed in both modes, metered as the ship's, and left out of the household's readout
        // below: the ship's machines are the ship's, not the household's.
        let (feed_w, ship_feed_w) = (
            crate::ship_power::feed_watts(data).map(|w| w as f32),
            crate::ship_power::ship_machines_feed_watts(data).map(|w| w as f32),
        );
        let taps = crate::ship_power::taps(world);
        let fed = |island: &Option<u32>| {
            taps.get(island).and_then(|home| {
                let w = if home == crate::ship_power::SHIP_MACHINES { ship_feed_w } else { feed_w };
                w.map(|w| (w, home.clone()))
            })
        };
        let ships = |island: &Option<u32>| taps.get(island).is_some_and(|home| home == crate::ship_power::SHIP_MACHINES);

        // Power flows PER ISLAND (v0.607): generation, loads, and batteries are grouped by their
        // PowerCircuit.island, so a generator only feeds loads on its own wired circuit -- no magic
        // transmission across unconnected wiring. Entities WITHOUT a PowerCircuit (legacy/test spawns)
        // all share the `None` bucket, which reproduces the old whole-world summing exactly.
        // The published PowerStatus aggregates across islands so the Home card still shows the home.

        // 0. Backstop gensets (v0.733): decide per fueled generator whether it
        // RUNS this tick — its island's free sources short of raw demand AND
        // the island batteries low — and burn drum fuel while it does. This
        // runs before the aggregation so an active genset counts as supply.
        {
            // Free (unfueled) supply, raw demand, and battery fraction per island.
            let mut free_gen: HashMap<Option<u32>, f32> = HashMap::new();
            for (g, pc) in world.query::<(&PowerGenerator, Option<&PowerCircuit>)>().iter() {
                if g.active && g.fuel_per_second <= 0.0 {
                    *free_gen.entry(pc.map(|p| p.island)).or_default() += g.output_watts;
                }
            }
            // A fed island is never short, so its backstop never burns fuel.
            for island in taps.keys() {
                if let Some((w, _)) = fed(island) {
                    *free_gen.entry(*island).or_default() += w;
                }
            }
            let mut raw_demand: HashMap<Option<u32>, f32> = HashMap::new();
            // A load its owner switched off asks for nothing (companion play rung 2).
            for (_, (c, pc)) in world.query::<(hecs::Entity, (&PowerConsumer, Option<&PowerCircuit>))>().without::<&SwitchedOff>().iter() {
                *raw_demand.entry(pc.map(|p| p.island)).or_default() += c.draw_watts;
            }
            let mut batt: HashMap<Option<u32>, (f32, f32)> = HashMap::new();
            for (b, pc) in world.query::<(&Battery, Option<&PowerCircuit>)>().iter() {
                let e = batt.entry(pc.map(|p| p.island)).or_default();
                e.0 += b.charge_wh;
                e.1 += b.capacity_wh;
            }
            let item_reg =
                data.get::<crate::inventory::ItemRegistry>("item_registry");
            let mut updates: Vec<(hecs::Entity, bool)> = Vec::new();
            for (e, (g, cont, pc, burns, off)) in world
                .query::<(hecs::Entity, (
                    &PowerGenerator,
                    Option<&crate::inventory::containers::Container>,
                    Option<&PowerCircuit>,
                    Option<&humanity_core::ecs::components::BurnsFuels>,
                    Option<&SwitchedOff>,
                ))>()
                .iter()
            {
                if g.fuel_per_second <= 0.0 {
                    continue;
                }
                let island = pc.map(|p| p.island);
                let shortfall = free_gen.get(&island).copied().unwrap_or(0.0)
                    < raw_demand.get(&island).copied().unwrap_or(0.0);
                let (wh, cap) = batt.get(&island).copied().unwrap_or((0.0, 0.0));
                let batteries_low = cap <= 0.0 || wh / cap < 0.25;
                // Only a fuel its engine is built for runs it (BUG-154,
                // 2026-10-05): one its data names (`BurnsFuels`). The rule
                // was any "flammable" class item, and Paint, Glue and Crude
                // Oil are all that class, so they ran the house. A genset
                // whose data names no fuel burns nothing (see `BurnsFuels`).
                let fuel_ok = match (cont, burns) {
                    (Some(c), Some(b)) => {
                        c.current_qty > 0 && c.current_content_item.as_deref().map_or(false, |i| b.burns(i))
                    }
                    _ => false,
                };
                // A genset its owner switched off (companion play rung 2) never starts.
                updates.push((e, off.is_none() && shortfall && batteries_low && fuel_ok));
            }
            for (e, run) in updates {
                if let Ok(mut g) = world.get::<&mut PowerGenerator>(e) {
                    g.active = run;
                }
                if run {
                    // Burn: accumulate fractional litres; consume whole fuel
                    // units from the drum as the accumulator crosses each
                    // unit's volume.
                    let rate = world
                        .get::<&PowerGenerator>(e)
                        .map(|g| g.fuel_per_second)
                        .unwrap_or(0.0);
                    let accum = self.fuel_accum.entry(e).or_insert(0.0);
                    *accum += rate as f64 * dt as f64;
                    if let Ok(mut c) = world
                        .get::<&mut crate::inventory::containers::Container>(e)
                    {
                        if let Some(item) = c.current_content_item.clone() {
                            let unit_vol = item_reg
                                .map(|r| r.volume_for(&item))
                                .unwrap_or(0.0)
                                .max(0.01);
                            while *accum >= unit_vol as f64 && c.current_qty > 0 {
                                c.current_qty -= 1;
                                c.used_liters = (c.used_liters - unit_vol).max(0.0);
                                *accum -= unit_vol as f64;
                            }
                            if c.current_qty == 0 {
                                c.current_content_item = None;
                                c.used_liters = 0.0;
                                log::info!("Backstop genset ran its drum dry");
                            }
                        }
                    }
                }
            }
        }

        // 1. Gather per-island aggregates (Entity is Copy, so the query borrows release after collect).
        let mut gen_by: HashMap<Option<u32>, f32> = HashMap::new();
        for (g, pc) in world.query::<(&PowerGenerator, Option<&PowerCircuit>)>().iter() {
            if g.active {
                *gen_by.entry(pc.map(|p| p.island)).or_default() += g.output_watts;
            }
        }
        let mut cons_by: HashMap<Option<u32>, Vec<(hecs::Entity, f32, u8)>> = HashMap::new();
        // A load its owner switched off (companion play rung 2, `SwitchedOff`) is no load: it is
        // kept unpowered below and none of its draw is demand, so it neither sheds another load
        // nor is switched back on by a supply that could feed it.
        let mut switched_off: Vec<hecs::Entity> = Vec::new();
        for (e, (c, pc, off)) in world.query::<(hecs::Entity, (&PowerConsumer, Option<&PowerCircuit>, Option<&SwitchedOff>))>().iter() {
            if off.is_some() {
                if c.enabled {
                    switched_off.push(e);
                }
                continue;
            }
            cons_by
                .entry(pc.map(|p| p.island))
                .or_default()
                // Counted whether or not it was shed last tick (2026-09-26): a
                // shed load counted as 0 W made demand fit on the next tick, so
                // it switched back on, and an island that cannot carry its load
                // flipped on and off every tick.
                .push((e, c.draw_watts, c.priority));
        }
        let mut batt_by: HashMap<Option<u32>, Vec<hecs::Entity>> = HashMap::new();
        for (e, (_b, pc)) in world.query::<(hecs::Entity, (&Battery, Option<&PowerCircuit>))>().iter() {
            batt_by.entry(pc.map(|p| p.island)).or_default().push(e);
        }

        // Every island that has anything electrical.
        let mut keys: std::collections::BTreeSet<Option<u32>> = std::collections::BTreeSet::new();
        keys.extend(gen_by.keys().copied());
        keys.extend(cons_by.keys().copied());
        keys.extend(batt_by.keys().copied());

        let mut to_disable: Vec<hecs::Entity> = Vec::new();
        let mut to_enable: Vec<hecs::Entity> = Vec::new();
        let (mut total_gen_all, mut consumed_all, mut demand_all) = (0.0_f32, 0.0_f32, 0.0_f32);
        let (mut battery_wh, mut battery_cap) = (0.0_f32, 0.0_f32);
        let mut ship = ShipFeedReading::default();

        // 2. Balance + shed + integrate batteries, ONE ISLAND AT A TIME.
        for key in keys {
            let total_gen = gen_by.get(&key).copied().unwrap_or(0.0);
            let mut consumers = cons_by.remove(&key).unwrap_or_default();
            // Fed in priority order, 1 (critical) FIRST, so the optional loads
            // (5) are the ones the supply runs out on and are shed first
            // (convention: priority 5 = optional, 1 = critical). Until
            // 2026-09-27 this sorted 5 first and fed it first, which shed the
            // critical loads first: the CO2 scrubber, priority 1, was the first
            // thing to go off. A stable sort, so equal priorities keep the
            // query's order.
            consumers.sort_by(|a, b| a.2.cmp(&b.2));
            let total_demand: f32 = consumers.iter().map(|(_, w, _)| *w).sum();
            // The ship's own machines' island runs like any other, but is the ship's: none of it
            // goes into the household's readout (2026-11-21).
            let household = !ships(&key);
            if household {
                demand_all += total_demand;
            }

            // What this island's batteries can give this tick: each bank's
            // discharge limit, and no more than the energy it holds (the
            // integration below takes exactly what the loads used). Until
            // 2026-09-27 discharge only tracked state and never kept a load
            // on, so every solar island shed its loads at sunset however full
            // its batteries were (the "does not yet prevent the shed" defect,
            // docs/design/sim-realism-roadmap.md row 16).
            let batt_supply: f32 = batt_by.get(&key).map_or(0.0, |banks| {
                banks
                    .iter()
                    .filter_map(|e| world.get::<&Battery>(*e).ok())
                    .map(|b| {
                        let held_w = if dt > 0.0 { b.charge_wh.max(0.0) * 3600.0 / dt } else { 0.0 };
                        b.max_discharge_w.max(0.0).min(held_w)
                    })
                    .sum()
            });
            let feed = fed(&key);
            let supply = total_gen + batt_supply + feed.as_ref().map_or(0.0, |(w, _)| *w);
            let mut remaining = supply;
            let mut consumed = 0.0_f32;
            if total_demand <= supply {
                for (e, draw, _) in &consumers {
                    if world.get::<&PowerConsumer>(*e).map(|c| !c.enabled).unwrap_or(false) {
                        to_enable.push(*e);
                    }
                    consumed += *draw;
                }
            } else {
                for (e, draw, _) in &consumers {
                    // A load drawing nothing takes nothing, so it keeps (or
                    // gets back) its power even on a short island (2026-09-27):
                    // shedding it left an idle air handler, or one the
                    // station's plant powers, off all night, and a shed unit
                    // never asked again, because the air step only drives a
                    // powered one.
                    if *draw <= 0.0 || remaining >= *draw {
                        remaining -= *draw;
                        consumed += *draw;
                        if world.get::<&PowerConsumer>(*e).map(|c| !c.enabled).unwrap_or(false) {
                            to_enable.push(*e);
                        }
                    } else {
                        to_disable.push(*e);
                    }
                }
            }
            if household {
                total_gen_all += total_gen;
                consumed_all += consumed;
            }

            // Batteries on THIS island buffer this island's surplus/deficit (sequential bite, no
            // double counting). The balance is what the loads that stayed on USED against what
            // was generated, so a battery charges from real surplus and drains only for loads
            // it actually kept on (it used to drain for shed loads too).
            let mut grid_balance = total_gen - consumed;
            let batts = batt_by.remove(&key).unwrap_or_default();
            // What each bank took from the island's own surplus this tick (below 0: what it gave
            // its loads).
            let mut took: Vec<f32> = Vec::with_capacity(batts.len());
            for e in &batts {
                let mut applied = 0.0;
                if let Ok(mut b) = world.get::<&mut Battery>(*e) {
                    let (new_charge, applied_w) = integrate_battery(
                        b.charge_wh, b.capacity_wh, b.max_charge_w, b.max_discharge_w, grid_balance, dt,
                    );
                    b.charge_wh = new_charge;
                    grid_balance -= applied_w;
                    applied = applied_w;
                }
                took.push(applied);
            }
            // THE SHIP'S LINE KEEPS THE BATTERIES CHARGED (2026-12-19): on a fed island whose own
            // generation covers its loads, the banks take what more they can from the feed, up to
            // their charge limit, metered as drawn. So a home's store for when the ship's power is
            // cut (the cell home's pod battery, on the trunk's island with no load and no generator,
            // home-grid.md section 3) charges while the ship's power is on. Until then the trunk's
            // board was a 69,282 W generator that charged it, and counted the ship's power twice
            // (catalog.ron `trunk_power`). An island that is short still runs its banks down
            // before it draws (own generation, then batteries, then the reactor), and a bank that
            // gave to a load this tick is never charged from the ship in the same tick, so nothing
            // cycles.
            let mut topped = 0.0_f32;
            if let Some((feed_w, _)) = &feed {
                if total_gen >= consumed {
                    let mut room = *feed_w;
                    for (e, took) in batts.iter().zip(&took) {
                        if room <= 0.0 {
                            break;
                        }
                        if let Ok(mut b) = world.get::<&mut Battery>(*e) {
                            let limit = (b.max_charge_w - took.max(0.0)).max(0.0);
                            let (new_charge, applied_w) = integrate_battery(b.charge_wh, b.capacity_wh, limit, 0.0, room, dt);
                            b.charge_wh = new_charge;
                            room -= applied_w;
                            topped += applied_w;
                        }
                    }
                }
            }
            if household {
                for e in &batts {
                    if let Ok(b) = world.get::<&Battery>(*e) {
                        battery_wh += b.charge_wh;
                        battery_cap += b.capacity_wh;
                    }
                }
            }
            // What the batteries could not cover comes from the ship's reactor, with what the
            // feed charged them, and what they could not take goes back to it: both metered to
            // the watt-hour on the game clock, in f64.
            if let Some((_, home)) = feed {
                let (drawn, returned) = if grid_balance < 0.0 { (-grid_balance, 0.0) } else { (topped, grid_balance) };
                if household {
                    ship.fed = true;
                    ship.drawn_w += drawn;
                    ship.returned_w += returned;
                }
                let h = f64::from(dt) / 3600.0;
                crate::ship_power::record(
                    data,
                    &home,
                    crate::ship_power::POWER,
                    f64::from(drawn) * h,
                    f64::from(returned) * h,
                );
            }
        }

        // 3. Apply the enabled/disabled changes (deferred so the borrows above stay short).
        let shed_any = !to_disable.is_empty();
        to_disable.extend(switched_off);
        for entity in to_disable {
            if let Ok(mut c) = world.get::<&mut PowerConsumer>(entity) { c.enabled = false; }
        }
        for entity in to_enable {
            if let Ok(mut c) = world.get::<&mut PowerConsumer>(entity) { c.enabled = true; }
        }
        // 3b. THE DAY RECORD (2026-10-22, machines::day_energy): what each placed machine drew
        // this tick on the game clock, its draw while powered and its request while shed, so
        // every daily-energy figure (the meters, the cards, the time away) reads what the
        // machines really did rather than a figure measured once by hand.
        humanity_ship::machines::day_energy::record_world(world, data, f64::from(dt));

        self.total_generation = total_gen_all;
        self.total_consumption = consumed_all;
        self.power_balance = total_gen_all - consumed_all;
        let autonomy_hours = if demand_all > 1.0 { battery_wh / demand_all } else { 0.0 };

        // 4. Publish the aggregated live readout to the DataStore for the GUI.
        if let Some(status) = data.get::<std::sync::Mutex<PowerStatus>>("power_status") {
            if let Ok(mut s) = status.lock() {
                s.generation = total_gen_all;
                s.consumption = consumed_all;
                s.balance = self.power_balance;
                s.battery_wh = battery_wh;
                s.battery_capacity_wh = battery_cap;
                s.autonomy_hours = autonomy_hours;
                let t = crate::ship_power::tally(
                    data,
                    crate::ship_power::PLAYER_HOME,
                    crate::ship_power::POWER,
                );
                s.ship = ShipFeedReading { drawn_wh: t.drawn, returned_wh: t.returned, ..ship };
            }
        }

        // Throttle log output (whole-home aggregate).
        self.log_cooldown -= raw_dt;
        if self.log_cooldown <= 0.0 {
            self.log_cooldown = 5.0;
            if shed_any {
                log::warn!(
                    "Power deficit: shedding {:.0}W (demand {:.0}W, supply {:.0}W)",
                    demand_all - total_gen_all, demand_all, total_gen_all
                );
            } else if total_gen_all > 0.0 {
                log::debug!(
                    "Power OK: surplus {:.0}W (gen {:.0}W, draw {:.0}W)",
                    self.power_balance, self.total_generation, self.total_consumption
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::integrate_battery;

    const CAP: f32 = 10_000.0; // 10 kWh
    const RATE: f32 = 5_000.0; // 5 kW charge + discharge

    #[test]
    fn charges_on_surplus_and_discharges_on_deficit() {
        // 1 h of +2000 W surplus from half charge -> +2000 Wh, charging at 2000 W.
        let (c, w) = integrate_battery(5000.0, CAP, RATE, RATE, 2000.0, 3600.0);
        assert!((c - 7000.0).abs() < 1.0 && (w - 2000.0).abs() < 1.0, "charge {c} at {w} W");
        // 1 h of -3000 W deficit -> -3000 Wh, discharging at 3000 W (negative applied).
        let (c, w) = integrate_battery(7000.0, CAP, RATE, RATE, -3000.0, 3600.0);
        assert!((c - 4000.0).abs() < 1.0 && (w + 3000.0).abs() < 1.0, "discharge {c} at {w} W");
    }

    #[test]
    fn clamps_to_rate_capacity_and_empty() {
        // Charge rate cap: +10 kW surplus but 5 kW max -> only 5000 Wh in 1 h.
        let (c, _) = integrate_battery(0.0, CAP, RATE, RATE, 10_000.0, 3600.0);
        assert!((c - 5000.0).abs() < 1.0, "rate-capped charge {c}");
        // Capacity cap: never exceed capacity.
        let (c, _) = integrate_battery(9_500.0, CAP, RATE, RATE, 5000.0, 3600.0);
        assert!((c - CAP).abs() < 1.0, "capacity-capped {c}");
        // Empty cap: never discharge below 0.
        let (c, _) = integrate_battery(500.0, CAP, RATE, RATE, -5000.0, 3600.0);
        assert!(c.abs() < 1.0, "empty-capped {c}");
    }

    #[test]
    fn zero_dt_is_a_noop() {
        let (c, w) = integrate_battery(5000.0, CAP, RATE, RATE, 9999.0, 0.0);
        assert!((c - 5000.0).abs() < 1e-6 && w == 0.0);
    }

    /// The full tick computes + publishes a live PowerStatus from the world's power
    /// entities -- the foundation of the MENU-mode home sim (v0.518): with the home's
    /// power entities spawned at startup, generation sums active generators, consumption
    /// sums enabled consumers, balance is their difference. This is what makes the Home
    /// page's "Live power" card non-zero before Enter World.
    #[test]
    fn tick_publishes_power_status_from_entities() {
        use super::{ElectricalSystem, PowerStatus};
        use humanity_core::ecs::components::{PowerConsumer, PowerGenerator};
        use humanity_core::ecs::systems::System;
        use humanity_core::hot_reload::data_store::DataStore;

        let mut data = DataStore::new();
        data.insert("power_status", std::sync::Mutex::new(PowerStatus::default()));
        let mut world = hecs::World::new();
        world.spawn((PowerGenerator { output_watts: 2000.0, fuel_per_second: 0.0, active: true },));
        world.spawn((PowerGenerator { output_watts: 1000.0, fuel_per_second: 0.0, active: true },));
        world.spawn((PowerConsumer { draw_watts: 1800.0, priority: 1, enabled: true },));

        let mut sys = ElectricalSystem::new(&humanity_core::storage::data_dir());
        sys.tick(&mut world, 1.0, &data);

        let ps = data
            .get::<std::sync::Mutex<PowerStatus>>("power_status")
            .unwrap()
            .lock()
            .unwrap();
        assert!((ps.generation - 3000.0).abs() < 1.0, "generation {}", ps.generation);
        assert!((ps.consumption - 1800.0).abs() < 1.0, "consumption {}", ps.consumption);
        assert!((ps.balance - 1200.0).abs() < 1.0, "balance {}", ps.balance);
    }

    /// A LOAD ITS OWNER SWITCHED OFF (companion play rung 2, `SwitchedOff`) stays unpowered with power
    /// to spare and is no demand: it neither sheds the load beside it nor counts in consumption, and on
    /// again it is powered on the next tick, fed first as the critical load it is (the lamp is shed
    /// for it then). Seen red 2026-11-29 with the marker ignored here: "the switched-off pump is
    /// powered".
    #[test]
    fn a_switched_off_load_stays_off_and_asks_for_nothing() {
        use super::{ElectricalSystem, PowerStatus};
        use humanity_core::ecs::components::{PowerConsumer, PowerGenerator, SwitchedOff};
        use humanity_core::ecs::systems::System;
        use humanity_core::hot_reload::data_store::DataStore;

        let mut data = DataStore::new();
        data.insert("power_status", std::sync::Mutex::new(PowerStatus::default()));
        let mut world = hecs::World::new();
        world.spawn((PowerGenerator { output_watts: 2000.0, fuel_per_second: 0.0, active: true },));
        let lamp = world.spawn((PowerConsumer { draw_watts: 800.0, priority: 5, enabled: true },));
        let pump = world.spawn((PowerConsumer { draw_watts: 1400.0, priority: 1, enabled: true }, SwitchedOff));
        let mut sys = ElectricalSystem::new(&humanity_core::storage::data_dir());
        sys.tick(&mut world, 1.0, &data);
        assert!(!world.get::<&PowerConsumer>(pump).unwrap().enabled, "the switched-off pump is powered");
        assert!(world.get::<&PowerConsumer>(lamp).unwrap().enabled, "the lamp beside it was shed for the pump's draw");
        let consumption = data.get::<std::sync::Mutex<PowerStatus>>("power_status").unwrap().lock().unwrap().consumption;
        assert!((consumption - 800.0).abs() < 1.0, "consumption {consumption}");
        world.remove_one::<SwitchedOff>(pump).unwrap();
        sys.tick(&mut world, 1.0, &data);
        assert!(world.get::<&PowerConsumer>(pump).unwrap().enabled, "on again, the critical pump is fed first");
        assert!(!world.get::<&PowerConsumer>(lamp).unwrap().enabled, "and the lamp is shed for it");
    }

    /// Backstop genset (v0.733): with the island short (no free generation, a
    /// live load, no batteries) and flammable fuel in its OWN drum, the genset
    /// runs and BURNS units; a dry drum stops it on the next tick.
    #[test]
    fn backstop_genset_runs_when_needed_and_burns_its_drum_dry() {
        use super::{ElectricalSystem, PowerStatus};
        use humanity_core::ecs::components::{PowerConsumer, PowerGenerator};
        use humanity_core::ecs::systems::System;
        use humanity_core::hot_reload::data_store::DataStore;
        use crate::inventory::containers::Container;

        let mut data = DataStore::new();
        data.insert("power_status", std::sync::Mutex::new(PowerStatus::default()));
        let reg = crate::inventory::ItemRegistry::from_csv(
            b"id,name,weight_kg,stack_size,volume_l,content_class\ngasoline_0,Gasoline,0.745,10,1.0,flammable\n",
        )
        .expect("registry");
        data.insert("item_registry", reg);

        let mut world = hecs::World::new();
        world.spawn((PowerConsumer { draw_watts: 100.0, priority: 1, enabled: true },));
        let mut drum = Container::new("steel_fuel_drum", 200.0);
        drum.current_content_item = Some("gasoline_0".to_string());
        drum.current_qty = 2;
        drum.used_liters = 2.0;
        // 1 L/s burn for test speed (real gensets are fuel_lph / 3600).
        let gen = world.spawn((
            PowerGenerator { output_watts: 2000.0, fuel_per_second: 1.0, active: false },
            drum,
            humanity_core::ecs::components::BurnsFuels(vec!["gasoline_0".to_string()]),
        ));

        let mut sys = ElectricalSystem::new(&humanity_core::storage::data_dir());
        sys.tick(&mut world, 1.5, &data); // burns 1.5 L -> one whole unit
        {
            let g = world.get::<&PowerGenerator>(gen).unwrap();
            assert!(g.active, "island short + no batteries + fuel -> genset runs");
        }
        {
            let c = world.get::<&Container>(gen).unwrap();
            assert_eq!(c.current_qty, 1, "1.5 L at 1 L/unit consumes one unit");
        }
        sys.tick(&mut world, 1.0, &data); // accum reaches 1.5 -> second unit -> dry
        sys.tick(&mut world, 0.1, &data); // dry drum observed -> genset stops
        let g = world.get::<&PowerGenerator>(gen).unwrap();
        let c = world.get::<&Container>(gen).unwrap();
        assert!(c.is_empty(), "drum drained");
        assert!(!g.active, "dry drum -> the backstop is gone");
    }

    /// Backstop genset (v0.733): healthy batteries keep the genset IDLE even
    /// with an instantaneous shortfall — no nightly fuel-burn while the banks
    /// carry the load. No fuel is consumed while idle.
    #[test]
    fn backstop_genset_idles_when_batteries_are_healthy() {
        use super::{ElectricalSystem, PowerStatus};
        use humanity_core::ecs::components::{Battery, PowerConsumer, PowerGenerator};
        use humanity_core::ecs::systems::System;
        use humanity_core::hot_reload::data_store::DataStore;
        use crate::inventory::containers::Container;

        let mut data = DataStore::new();
        data.insert("power_status", std::sync::Mutex::new(PowerStatus::default()));
        let reg = crate::inventory::ItemRegistry::from_csv(
            b"id,name,weight_kg,stack_size,volume_l,content_class\ngasoline_0,Gasoline,0.745,10,1.0,flammable\n",
        )
        .expect("registry");
        data.insert("item_registry", reg);

        let mut world = hecs::World::new();
        world.spawn((PowerConsumer { draw_watts: 100.0, priority: 1, enabled: true },));
        world.spawn((Battery {
            charge_wh: 3600.0,
            capacity_wh: 4000.0,
            max_charge_w: 2000.0,
            max_discharge_w: 2000.0,
        },));
        let mut drum = Container::new("steel_fuel_drum", 200.0);
        drum.current_content_item = Some("gasoline_0".to_string());
        drum.current_qty = 2;
        drum.used_liters = 2.0;
        // Its own fuel, so it idles for the batteries and not for want of fuel.
        let gen = world.spawn((
            PowerGenerator { output_watts: 2000.0, fuel_per_second: 1.0, active: false },
            drum,
            humanity_core::ecs::components::BurnsFuels(vec!["gasoline_0".to_string()]),
        ));

        let mut sys = ElectricalSystem::new(&humanity_core::storage::data_dir());
        sys.tick(&mut world, 5.0, &data);
        let g = world.get::<&PowerGenerator>(gen).unwrap();
        let c = world.get::<&Container>(gen).unwrap();
        assert!(!g.active, "90% batteries -> the backstop idles");
        assert_eq!(c.current_qty, 2, "no fuel burned while idle");
    }

    /// A short island for the BUG-154 tests: a 100 W load, no free source and
    /// no batteries, so a backstop genset there must run if it can. The genset
    /// makes 1,800 W while it runs, burns 1 L a second (test speed; the
    /// shipped one burns 1.125 L an hour) and has `qty` units of `item` in its
    /// 200 L drum. `burns`: the fuels its data names (`BurnsFuels`), or None
    /// for no list at all. Items are the shipped data/items.csv, where Paint,
    /// Glue, Crude Oil, Gasoline and Diesel are all "flammable".
    fn backstop_island(
        item: &str,
        qty: u32,
        burns: Option<Vec<&str>>,
    ) -> (hecs::World, hecs::Entity, humanity_core::hot_reload::data_store::DataStore) {
        use super::PowerStatus;
        use humanity_core::ecs::components::{BurnsFuels, PowerConsumer, PowerGenerator};
        use crate::inventory::containers::Container;
        let mut data = humanity_core::hot_reload::data_store::DataStore::new();
        data.insert("power_status", std::sync::Mutex::new(PowerStatus::default()));
        let csv = std::fs::read(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("items.csv"))
            .expect("data/items.csv");
        let reg = crate::inventory::ItemRegistry::from_csv(&csv).expect("item registry");
        assert_eq!(reg.class_for(item), "flammable", "{item} is in the class the old rule burned");
        let unit_l = reg.volume_for(item);
        data.insert("item_registry", reg);
        let mut world = hecs::World::new();
        world.spawn((PowerConsumer { draw_watts: 100.0, priority: 1, enabled: true },));
        let mut drum = Container::new("steel_fuel_drum", 200.0);
        drum.current_content_item = Some(item.to_string());
        drum.current_qty = qty;
        drum.used_liters = unit_l * qty as f32;
        let gen = world.spawn((PowerGenerator { output_watts: 1800.0, fuel_per_second: 1.0, active: false }, drum));
        if let Some(fuels) = burns {
            world.insert_one(gen, BurnsFuels(fuels.into_iter().map(String::from).collect())).expect("the genset");
        }
        (world, gen, data)
    }

    /// What one tick of 2 s does on a `backstop_island`: (genset running,
    /// units left in its drum, the island's generation in watts).
    fn after_two_seconds(world: &mut hecs::World, gen: hecs::Entity, data: &humanity_core::hot_reload::data_store::DataStore) -> (bool, u32, f32) {
        use super::{ElectricalSystem, PowerStatus};
        use humanity_core::ecs::components::PowerGenerator;
        use humanity_core::ecs::systems::System;
        use crate::inventory::containers::Container;
        let mut sys = ElectricalSystem::new(&humanity_core::storage::data_dir());
        sys.tick(world, 2.0, data); // 2 L at 1 L/s: one whole unit, if it burns at all
        let running = world.get::<&PowerGenerator>(gen).unwrap().active;
        let left = world.get::<&Container>(gen).unwrap().current_qty;
        let generation = data.get::<std::sync::Mutex<PowerStatus>>("power_status").unwrap().lock().unwrap().generation;
        (running, left, generation)
    }

    /// BUG-154: a generator built for Gasoline does not run on Paint.
    /// Paint is "flammable" in data/items.csv, the class the old rule burned,
    /// so the genset ran the house on it and used the cans up. Seen red on
    /// the old rule: the genset ran on the Paint.
    #[test]
    fn paint_in_the_drum_makes_no_power() {
        let (mut world, gen, data) = backstop_island("paint_0", 2, Some(vec!["gasoline_0"]));
        let (running, left, generation) = after_two_seconds(&mut world, gen, &data);
        assert!(!running, "Paint does not run a generator built for Gasoline");
        assert_eq!(left, 2, "and none of the paint is burned");
        assert_eq!(generation, 0.0, "the island gets no power from it");
        // Nor do Glue and Crude Oil, the other two "flammable" items it burned, or Diesel,
        // a fuel for another kind of engine.
        for other in ["glue_0", "oil_crude_0", "diesel_0"] {
            let (mut world, gen, data) = backstop_island(other, 2, Some(vec!["gasoline_0"]));
            assert_eq!(after_two_seconds(&mut world, gen, &data), (false, 2, 0.0), "{other}");
        }
    }

    /// BUG-154, the positive control for the test above: the same genset on
    /// the same short island, with Gasoline, the fuel it names, in its
    /// drum, runs, makes its 1,800 W and burns two 1 L units in the 2 s. So
    /// the Paint test passes because Paint is refused, not because this genset
    /// cannot run. Seen red against a rule that burns nothing.
    #[test]
    fn the_generators_own_fuel_runs_it() {
        let (mut world, gen, data) = backstop_island("gasoline_0", 3, Some(vec!["gasoline_0"]));
        let (running, left, generation) = after_two_seconds(&mut world, gen, &data);
        assert!(running, "its own fuel runs it");
        assert_eq!(left, 1, "2 L at 1 L a second burns two of its three 1 L units");
        assert!((generation - 1800.0).abs() < 1e-3, "and the island gets its 1,800 W: {generation}");
    }

    /// A generator burns the same fuel whatever the frame rate (2026-10-20, the
    /// class fire.rs's burn step was fixed for the same day). At the shipped
    /// gasoline set's 2.6 L an hour, one tick at 240 frames a second is about
    /// 3 millionths of a litre, added to a carry of up to a litre; in f32 every
    /// one of those adds was rounded to the carry's last bit, the same way each
    /// time, so a fast machine burned measurably more or less than a slow one.
    /// Twenty game minutes at 30 and at 240 frames a second must burn the same
    /// 0.8667 L. Seen red on the f32 carry, 2026-10-20: "30 fps burned
    /// 0.8668531775474548 L, 240 fps 0.8632528185844421 L, the rate says
    /// 0.8666666666666668 L".
    #[test]
    fn a_generator_burns_the_same_fuel_at_30_and_240_frames_a_second() {
        use super::ElectricalSystem;
        use humanity_core::ecs::systems::System;
        let rate = 2.6 / 3600.0; // L/s, the shipped gasoline set's 2.6 L an hour
        let game_s = 1200.0_f64;
        let burned = |fps: u32| -> f64 {
            let (mut world, gen, data) = backstop_island("gasoline_0", 50, Some(vec!["gasoline_0"]));
            world.get::<&mut humanity_core::ecs::components::PowerGenerator>(gen).unwrap().fuel_per_second = rate as f32;
            let mut sys = ElectricalSystem::new(&humanity_core::storage::data_dir());
            let dt = 1.0 / fps as f32;
            for _ in 0..(game_s as u32 * fps) {
                sys.tick(&mut world, dt, &data);
            }
            let units_gone = 50 - world.get::<&crate::inventory::containers::Container>(gen).unwrap().current_qty;
            units_gone as f64 + sys.fuel_accum.get(&gen).copied().unwrap_or(0.0)
        };
        let (slow, fast) = (burned(30), burned(240));
        let want = rate * game_s;
        assert!(
            (slow - want).abs() < 1e-5 && (fast - want).abs() < 1e-5,
            "30 fps burned {slow} L, 240 fps {fast} L, the rate says {want} L"
        );
    }

    /// BUG-154: a fuelled generator whose data names no fuel burns nothing,
    /// not even Gasoline: there is no fuel it can safely be assumed to run
    /// on, and guessing from a broad class is what ran the house on paint.
    /// Both ways it can name none: no `BurnsFuels` at all, and an empty list.
    /// Seen red on the old rule (with no list at all it ran on Refined Fuel,
    /// which Gasoline replaced on 2026-10-20).
    #[test]
    fn a_generator_that_names_no_fuel_burns_nothing() {
        for burns in [None, Some(Vec::new())] {
            let (mut world, gen, data) = backstop_island("gasoline_0", 2, burns.clone());
            assert_eq!(after_two_seconds(&mut world, gen, &data), (false, 2, 0.0), "names {burns:?}");
        }
    }

    /// v0.607: power flows PER ISLAND. Island 0 has a generator + a load (the load runs). Island 1 has
    /// a load but NO generator (it is shed -- no magic transmission from island 0). The published
    /// PowerStatus aggregates: generation = island 0's, consumption = only the powered load.
    #[test]
    // (the #[test] above this doc comment belongs to this fn now)
    /// A load an island cannot carry stays shed (2026-09-26): it used to
    /// switch back on every other tick.
    fn a_shed_load_stays_shed() {
        use super::{ElectricalSystem, PowerStatus};
        use humanity_core::ecs::components::{PowerCircuit, PowerConsumer};
        use humanity_core::ecs::systems::System;
        use humanity_core::hot_reload::data_store::DataStore;
        let mut data = DataStore::new();
        data.insert("power_status", std::sync::Mutex::new(PowerStatus::default()));
        let mut world = hecs::World::new();
        let load = world.spawn((PowerConsumer { draw_watts: 200.0, priority: 1, enabled: true }, PowerCircuit { island: 0 }));
        let mut sys = ElectricalSystem::new(&humanity_core::storage::data_dir());
        let mut seen = Vec::new();
        for _ in 0..6 {
            sys.tick(&mut world, 1.0, &data);
            seen.push(world.get::<&PowerConsumer>(load).unwrap().enabled);
        }
        assert_eq!(seen, vec![false; 6]);
    }

    #[test]
    fn tick_gates_power_per_island() {
        use super::{ElectricalSystem, PowerStatus};
        use humanity_core::ecs::components::{PowerCircuit, PowerConsumer, PowerGenerator};
        use humanity_core::ecs::systems::System;
        use humanity_core::hot_reload::data_store::DataStore;

        let mut data = DataStore::new();
        data.insert("power_status", std::sync::Mutex::new(PowerStatus::default()));
        let mut world = hecs::World::new();
        // Island 0: 1000 W generator + a 200 W load -> powered.
        world.spawn((PowerGenerator { output_watts: 1000.0, fuel_per_second: 0.0, active: true }, PowerCircuit { island: 0 }));
        let powered = world.spawn((PowerConsumer { draw_watts: 200.0, priority: 1, enabled: true }, PowerCircuit { island: 0 }));
        // Island 1: a 200 W load with NO generator on its circuit -> must be shed.
        let isolated = world.spawn((PowerConsumer { draw_watts: 200.0, priority: 1, enabled: true }, PowerCircuit { island: 1 }));

        let mut sys = ElectricalSystem::new(&humanity_core::storage::data_dir());
        sys.tick(&mut world, 1.0, &data);

        assert!(world.get::<&PowerConsumer>(powered).unwrap().enabled, "island-0 load stays powered");
        assert!(!world.get::<&PowerConsumer>(isolated).unwrap().enabled, "island-1 load is shed (no generator on its circuit)");
        let ps = data.get::<std::sync::Mutex<PowerStatus>>("power_status").unwrap().lock().unwrap();
        assert!((ps.generation - 1000.0).abs() < 1.0, "generation {}", ps.generation);
        assert!((ps.consumption - 200.0).abs() < 1.0, "only the powered load draws: {}", ps.consumption);
    }

    /// A short island sheds its OPTIONAL loads first (2026-09-27): with 1,000
    /// W for a 860 W priority-1 load (the CO2 scrubber) and a 300 W
    /// priority-5 one, the critical load keeps its power and the optional one
    /// goes off. Seen red with the old sort (priority 5 fed first: the
    /// optional load ran and the scrubber was shed).
    #[test]
    fn a_short_island_sheds_its_optional_loads_first() {
        use super::{ElectricalSystem, PowerStatus};
        use humanity_core::ecs::components::{PowerCircuit, PowerConsumer, PowerGenerator};
        use humanity_core::ecs::systems::System;
        use humanity_core::hot_reload::data_store::DataStore;
        let mut data = DataStore::new();
        data.insert("power_status", std::sync::Mutex::new(PowerStatus::default()));
        let mut world = hecs::World::new();
        world.spawn((PowerGenerator { output_watts: 1000.0, fuel_per_second: 0.0, active: true }, PowerCircuit { island: 0 }));
        let optional = world.spawn((PowerConsumer { draw_watts: 300.0, priority: 5, enabled: true }, PowerCircuit { island: 0 }));
        let critical = world.spawn((PowerConsumer { draw_watts: 860.0, priority: 1, enabled: true }, PowerCircuit { island: 0 }));
        let mut sys = ElectricalSystem::new(&humanity_core::storage::data_dir());
        sys.tick(&mut world, 1.0, &data);
        assert!(world.get::<&PowerConsumer>(critical).unwrap().enabled, "priority 1 keeps its power");
        assert!(!world.get::<&PowerConsumer>(optional).unwrap().enabled, "priority 5 is shed");
    }

    /// A load drawing nothing is never shed, and gets its power back on a
    /// short island (2026-09-27): an idle air handler, or one the station's
    /// plant powers, draws 0 W, and shedding it kept it off until the island
    /// had a surplus, which a solar island does not have at night. Seen red
    /// with the old `*draw > 0.0` guard (both 0 W loads went off and stayed off).
    #[test]
    fn a_load_drawing_nothing_is_never_shed() {
        use super::{ElectricalSystem, PowerStatus};
        use humanity_core::ecs::components::{PowerCircuit, PowerConsumer, PowerGenerator};
        use humanity_core::ecs::systems::System;
        use humanity_core::hot_reload::data_store::DataStore;
        let mut data = DataStore::new();
        data.insert("power_status", std::sync::Mutex::new(PowerStatus::default()));
        let mut world = hecs::World::new();
        world.spawn((PowerGenerator { output_watts: 150.0, fuel_per_second: 0.0, active: true }, PowerCircuit { island: 0 }));
        world.spawn((PowerConsumer { draw_watts: 500.0, priority: 3, enabled: true }, PowerCircuit { island: 0 }));
        let idle = world.spawn((PowerConsumer { draw_watts: 0.0, priority: 2, enabled: true }, PowerCircuit { island: 0 }));
        let was_shed = world.spawn((PowerConsumer { draw_watts: 0.0, priority: 2, enabled: false }, PowerCircuit { island: 0 }));
        let mut sys = ElectricalSystem::new(&humanity_core::storage::data_dir());
        for _ in 0..3 {
            sys.tick(&mut world, 1.0, &data);
        }
        assert!(world.get::<&PowerConsumer>(idle).unwrap().enabled, "an idle load keeps its power on a short island");
        assert!(world.get::<&PowerConsumer>(was_shed).unwrap().enabled, "and one shed earlier gets it back");
    }

    /// Batteries carry the load when the sun is down (2026-09-27): with no
    /// generation, a charged bank keeps a 500 W load on and drains by what the
    /// load used; an empty bank cannot, and the load is shed. Seen red with
    /// the old rule (the shed decided on generation alone): the load was shed
    /// with a full battery.
    #[test]
    fn a_fast_clock_drains_the_bank_by_game_time() {
        // Energy moves on the game clock (2026-09-27): at 120x, as while the
        // player sleeps, ten real seconds of a 500 W load are 1,200 game
        // seconds, about 166.7 Wh. Seen red with the tick back on raw dt: the
        // bank lost 1.4 Wh, so a slept night cost the batteries 1/120 of it.
        use super::{ElectricalSystem, PowerStatus};
        use humanity_core::ecs::components::{Battery, PowerConsumer};
        use humanity_core::ecs::systems::System;
        use humanity_core::hot_reload::data_store::DataStore;
        let mut data = DataStore::new();
        data.insert("power_status", std::sync::Mutex::new(PowerStatus::default()));
        let mut gt = crate::time::GameTime::default();
        gt.time_scale = 120.0;
        data.insert("game_time", std::sync::Mutex::new(gt));
        let mut world = hecs::World::new();
        world.spawn((PowerConsumer { draw_watts: 500.0, priority: 2, enabled: true },));
        let bank = world.spawn((Battery { charge_wh: 10_000.0, capacity_wh: 13_500.0, max_charge_w: 5_000.0, max_discharge_w: 5_000.0 },));
        let mut sys = ElectricalSystem::new(&humanity_core::storage::data_dir());
        for _ in 0..100 {
            sys.tick(&mut world, 0.1, &data);
        }
        let used = 10_000.0 - world.get::<&Battery>(bank).unwrap().charge_wh;
        assert!((used - 500.0 * 1200.0 / 3600.0).abs() < 1.0, "the bank paid for 1,200 game seconds: {used} Wh");
    }

    #[test]
    fn batteries_carry_the_night_load() {
        use super::{ElectricalSystem, PowerStatus};
        use humanity_core::ecs::components::{Battery, PowerConsumer};
        use humanity_core::ecs::systems::System;
        use humanity_core::hot_reload::data_store::DataStore;
        let mut data = DataStore::new();
        data.insert("power_status", std::sync::Mutex::new(PowerStatus::default()));
        let mut world = hecs::World::new();
        let load = world.spawn((PowerConsumer { draw_watts: 500.0, priority: 2, enabled: true },));
        let bank = world.spawn((Battery { charge_wh: 10_000.0, capacity_wh: 13_500.0, max_charge_w: 5_000.0, max_discharge_w: 5_000.0 },));
        let mut sys = ElectricalSystem::new(&humanity_core::storage::data_dir());
        sys.tick(&mut world, 3600.0, &data);
        assert!(world.get::<&PowerConsumer>(load).unwrap().enabled, "a charged bank keeps the load on at night");
        let left = world.get::<&Battery>(bank).unwrap().charge_wh;
        assert!((left - 9_500.0).abs() < 1.0, "it drains by what the load used, 500 Wh in an hour: {left}");

        let mut world = hecs::World::new();
        let load = world.spawn((PowerConsumer { draw_watts: 500.0, priority: 2, enabled: true },));
        world.spawn((Battery { charge_wh: 0.0, capacity_wh: 13_500.0, max_charge_w: 5_000.0, max_discharge_w: 5_000.0 },));
        sys.tick(&mut world, 3600.0, &data);
        assert!(!world.get::<&PowerConsumer>(load).unwrap().enabled, "an empty bank cannot, so the load is shed");
    }

    /// A bank gives no more than its discharge limit, and the loads it cannot
    /// carry are shed by priority, optional first; a shed load no longer
    /// drains the bank. Seen red with the balance on total demand again: the
    /// bank lost the shed load's energy as well.
    #[test]
    fn a_bank_at_its_limit_sheds_the_optional_loads_and_pays_only_for_the_rest() {
        use super::{ElectricalSystem, PowerStatus};
        use humanity_core::ecs::components::{Battery, PowerConsumer};
        use humanity_core::ecs::systems::System;
        use humanity_core::hot_reload::data_store::DataStore;
        let mut data = DataStore::new();
        data.insert("power_status", std::sync::Mutex::new(PowerStatus::default()));
        let mut world = hecs::World::new();
        let critical = world.spawn((PowerConsumer { draw_watts: 800.0, priority: 1, enabled: true },));
        let optional = world.spawn((PowerConsumer { draw_watts: 800.0, priority: 5, enabled: true },));
        let bank = world.spawn((Battery { charge_wh: 10_000.0, capacity_wh: 13_500.0, max_charge_w: 1_000.0, max_discharge_w: 1_000.0 },));
        let mut sys = ElectricalSystem::new(&humanity_core::storage::data_dir());
        sys.tick(&mut world, 3600.0, &data);
        assert!(world.get::<&PowerConsumer>(critical).unwrap().enabled, "the critical load stays on");
        assert!(!world.get::<&PowerConsumer>(optional).unwrap().enabled, "the optional one is shed");
        let left = world.get::<&Battery>(bank).unwrap().charge_wh;
        assert!((left - 9_200.0).abs() < 1.0, "the bank pays for the 800 W it carried, not the shed load: {left}");
    }

}

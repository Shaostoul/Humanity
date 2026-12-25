//! The home's machines as ECS entities: each machine's power and water roles and islands, the
//! feed taps tying the home's power to the ship's bus, and the home's sealed air space.
//! `spawn_home_power_entities` runs in the menu so the Home page reads live power; `load_world`
//! spawns them again with meshes on Enter World.
use glam::{Quat, Vec3};

/// Spawn ONLY the electrical-role ECS entities for the home's machines (no meshes),
/// so SolarSystem + ElectricalSystem tick against the real home + publish a live
/// PowerStatus even in MENU mode (the Home page reads it, instead of authored
/// strings). load_world re-spawns these WITH meshes on Enter World after despawning
/// every HomeMachine, so there is no double-spawn. Silent no-op if home.ron is absent.
pub(crate) fn spawn_home_power_entities(world: &mut hecs::World, data_dir: &std::path::Path) {
    let path = humanity_systems::persistence::live_save::active_home_machines_path(data_dir);
    let Some(home) = humanity_systems::grow_machines::load_home(&path) else {
        return;
    };
    spawn_home_power_entities_for(world, &home, data_dir);
}

/// The menu's machine entities again, from `home` (the character's own layout, applied after the
/// save at startup: engine/own_home.rs `adopt_saved_home`, 2026-10-04): every home machine entity
/// goes (the air space and the feed taps with them), `home`'s are spawned in their place, and
/// what the old ones held (each bank's charge, each tank's litres, the saved levels still held for
/// world entry) is put back on the new ones by instance id, as world entry does.
pub(crate) fn respawn_home_power_entities(world: &mut hecs::World, home: &humanity_ship::machines::MachineHome, data_dir: &std::path::Path) {
    let carried = humanity_systems::machine_levels::take_all(world);
    let old: Vec<hecs::Entity> = world.query::<(hecs::Entity, &humanity_core::ecs::components::HomeMachine)>().iter().map(|(e, _)| e).collect();
    for e in old {
        let _ = world.despawn(e);
    }
    spawn_home_power_entities_for(world, home, data_dir);
    humanity_systems::machine_levels::restore(world, &carried);
}

/// `spawn_home_power_entities` for a layout already in hand.
pub(crate) fn spawn_home_power_entities_for(world: &mut hecs::World, home: &humanity_ship::machines::MachineHome, data_dir: &std::path::Path) {
    let all = home.all_instances();
    // Each machine carries its electrical + plumbing ISLAND so the sims flow per circuit. (v0.607/v0.608)
    let power_islands = home.electrical_islands(&all);
    let water_islands = home.water_islands(&all);
    for inst in &all {
        let Some(def) = home.catalog.get(&inst.machine) else {
            continue;
        };
        spawn_home_machine_entity(world, inst, def, &power_islands, &water_islands, None, None);
    }
    mark_the_bead_pipe(world, home, &all);
    spawn_shared_machines(world, home);
    spawn_home_feed_taps(world, home, &all, &power_islands);
    // Only a home that breathes its own air has a sealed space (a cabin is on the ship's air,
    // ship homes increment 6, data/homes/starts.ron `own_air`).
    if crate::engine::save_slot::live_own_air() {
        spawn_home_air_space(world, home_metabolic_kcal(home), own_home_air_m3(data_dir, None));
    }
}

/// The ship's machines this home may put work on (`MachineDef::shared`): each a machine like the home's, named
/// for its type, but with no place here and no wire to the home's grid.
pub(crate) fn spawn_shared_machines(world: &mut hecs::World, home: &humanity_ship::machines::MachineHome) {
    use humanity_core::ecs::components::{MachineInstanceId, SharedMachine, Transform};
    for (id, def) in home.catalog.iter().filter(|(_, d)| d.shared) {
        let inst = humanity_ship::machines::MachineInstance {
            id: id.clone(),
            machine: id.clone(),
            room: String::new(),
            offset: (0.0, 0.0, 0.0),
            rotation: 0.0,
            zone: String::new(),
            screen_source: None,
            screen_size_m: None,
        };
        spawn_home_machine_entity(world, &inst, def, &Default::default(), &Default::default(), None, None);
        let spawned = world.query::<(hecs::Entity, &MachineInstanceId)>().iter().find(|(_, i)| i.0 == *id).map(|(e, _)| e);
        if let Some(e) = spawned {
            let _ = world.remove_one::<Transform>(e);
            let _ = world.insert_one(e, SharedMachine);
        }
    }
}

/// Say which of the home's machines no bead pipe reaches (`OffTheBeadPipe`), anew from its lines: after
/// its machines are spawned, and after every build edit, which may have joined or cut a pipe.
pub(crate) fn mark_the_bead_pipe(world: &mut hecs::World, home: &humanity_ship::machines::MachineHome, all: &[humanity_ship::machines::MachineInstance]) {
    use humanity_core::ecs::components::{HomeMachine, MachineInstanceId, OffTheBeadPipe};
    let off = home.off_the_bead_pipe(all);
    let marks: Vec<(hecs::Entity, bool, bool)> = world
        .query::<(hecs::Entity, &MachineInstanceId, Option<&OffTheBeadPipe>)>()
        .with::<&HomeMachine>()
        .iter()
        .map(|(e, id, marked)| (e, off.contains(&id.0), marked.is_some()))
        .collect();
    for (e, off, marked) in marks {
        if off && !marked {
            let _ = world.insert_one(e, OffTheBeadPipe);
        } else if marked && !off {
            let _ = world.remove_one::<OffTheBeadPipe>(e);
        }
    }
}

/// The player's own home's air, m3 (ship homes increment 4, crates/humanity-ship/src/ship_space.rs): its own
/// design's box, floor to roof, where one 14,000 m3 space used to stand for every home. From the
/// assembled ship when there is one (the home it holds is the one standing); before the world
/// loads, from the design of the ship's default plot's kind on disk, else the copy built in.
pub(crate) fn own_home_air_m3(data_dir: &std::path::Path, ship: Option<&humanity_ship::ship_structure::ShipStructure>) -> f32 {
    use humanity_ship::ship_structure::{HomeDesign, ShipStructure};
    if let Some(d) = ship.and_then(|s| s.home_design()) {
        return humanity_ship::ship_space::home_air_volume_m3(&d.body);
    }
    let kind = ShipStructure::load_ship_file(data_dir)
        .ok()
        .and_then(|s| s.default_plot_id().and_then(|id| s.plots.iter().find(|p| p.id == id).map(|p| p.kind.clone())))
        .unwrap_or_else(|| "homestead".to_string());
    HomeDesign::load(data_dir, &kind)
        .ok()
        .or_else(|| HomeDesign::built_in(&kind))
        .map_or(0.0, |d| humanity_ship::ship_space::home_air_volume_m3(&d.body))
}

/// Tie every power island of the home to the ship's bus (2026-09-27,
/// `systems::ship_power`): one feed tap per island any of its machines is on,
/// the same island each machine's `PowerCircuit` gets. The reactor feeds a
/// tap only in the Station-supplied mode. Called beside every home spawn.
///
/// The ship's own machines (2026-11-21, `humanity_ship::machines::owner`): an island whose
/// machines are all the ship's (the Commons' tent humidifier, CO2 fan and fish tank pump, merged
/// in from data/machines/ship.ron) is tapped as the ship's (`ship_power::SHIP_MACHINES`), fed in
/// either mode and left out of the household's readouts, and each of the ship's machines' entities
/// is marked `ShipMachine` so the water readout leaves it out too. An island holding any of the
/// household's machines (a household's own wire to a ship machine) stays the household's.
pub(crate) fn spawn_home_feed_taps(
    world: &mut hecs::World,
    home: &humanity_ship::machines::MachineHome,
    all: &[humanity_ship::machines::MachineInstance],
    power_islands: &std::collections::HashMap<String, u32>,
) {
    use humanity_ship::machines::Owner;
    use humanity_systems::ship_power::{spawn_feed_taps, ShipMachine, PLAYER_HOME, SHIP_MACHINES};
    // Each island with something electrical on it: true while every machine on it is the ship's.
    let mut ships_island: std::collections::BTreeMap<u32, bool> = std::collections::BTreeMap::new();
    for i in all.iter().filter(|i| home.catalog.get(&i.machine).map_or(false, |d| d.power.is_some())) {
        let ship = home.owner_of(i) == Owner::Ship;
        *ships_island.entry(power_islands.get(&i.id).copied().unwrap_or(0)).or_insert(true) &= ship;
    }
    spawn_feed_taps(world, PLAYER_HOME, ships_island.iter().filter(|(_, s)| !**s).map(|(i, _)| *i));
    spawn_feed_taps(world, SHIP_MACHINES, ships_island.iter().filter(|(_, s)| **s).map(|(i, _)| *i));
    let ship_ids: std::collections::HashSet<&str> = all.iter().filter(|i| home.owner_of(i) == Owner::Ship).map(|i| i.id.as_str()).collect();
    let marked: Vec<hecs::Entity> = world
        .query::<(hecs::Entity, &humanity_core::ecs::components::MachineInstanceId)>()
        .iter()
        .filter(|(_, id)| ship_ids.contains(id.0.as_str()))
        .map(|(e, _)| e)
        .collect();
    for e in marked {
        let _ = world.insert_one(e, ShipMachine);
    }
}

/// The household's food energy, kcal a day: its Food loop's demand (the home breathes what it eats,
/// systems::life_support). 0 for a home with no Food loop.
pub(crate) fn home_metabolic_kcal(home: &humanity_ship::machines::MachineHome) -> f32 {
    home.loops.iter().find_map(|l| l.food_demand_kcal).unwrap_or(0.0).max(0.0)
}

/// Spawn the home's sealed AIR space (v0.617) if one doesn't already exist: a HomeMachine + HomeAir
/// tagged `EnclosedSpace` with an Earth-like atmosphere. The AtmosphereSystem ticks it + publishes the
/// live AirStatus. Sealed (a habitat/ship hull), so it doesn't equalize with the outside (space). The
/// HomeMachine tag means load_world's despawn-on-reenter clears it, then this re-creates it once.
/// `metabolic_kcal_per_day` is the household's food energy, what it breathes (2026-09-26, ship life
/// support: `home_metabolic_kcal`). `volume_m3` is THIS home's own (`own_home_air_m3`, ship homes
/// increment 4: it was 14,000 m3 whatever the home); never below 1 m3.
pub(crate) fn spawn_home_air_space(world: &mut hecs::World, metabolic_kcal_per_day: f32, volume_m3: f32) {
    use humanity_core::ecs::components::HomeMachine;
    use humanity_systems::atmosphere::{EnclosedSpace, HomeAir};
    if world.query::<&HomeAir>().iter().next().is_some() {
        return; // already present
    }
    world.spawn((HomeMachine, HomeAir { metabolic_kcal_per_day, own_temp_k: 0.0 }, EnclosedSpace::new_sealed(volume_m3.max(1.0))));
}

/// Spawn ONE ECS entity for a placed home machine, attaching its power role + electrical island AND
/// its water role (producer / consumer / tank) + plumbing island (v0.608). One entity per machine so
/// the PlumbingSystem can gate a water producer/consumer on the SAME entity's power state (the
/// power -> water consequence chain). No-op if the machine has neither a power nor a water role.
/// Shared by `spawn_home_power_entities` (MENU mode) + `load_world` (in-world), so both stay in sync.
pub(crate) fn spawn_home_machine_entity(
    world: &mut hecs::World,
    inst: &humanity_ship::machines::MachineInstance,
    def: &humanity_ship::machines::MachineDef,
    power_islands: &std::collections::HashMap<String, u32>,
    water_islands: &std::collections::HashMap<String, u32>,
    // The machine's RESOLVED world position, and its turn there in degrees, where the caller has them
    // (load_world's placement pass); None falls back to the instance's raw
    // offset. That offset is ZONE-LOCAL since increment 1a
    // (docs/design/ship-homes-and-logistics.md), and in the home's zone it is
    // measured from the design's trunk since minimum-home rung 1 (2026-12-12),
    // so it is never quite the machine's ship position. Menu mode has no
    // resolve pass and nothing there reads the position (no room bounds are
    // published before world load); Enter World despawns + respawns every
    // machine with its resolved position.
    stands: Option<(Vec3, f32)>,
    // Typed-container archetypes (v0.728). None in MENU mode (the DataStore
    // isn't threaded there and those entities are despawned + respawned by
    // load_world before the walk-up cards can ever render them).
    containers: Option<&humanity_systems::inventory::containers::ContainerRegistry>,
) {
    use humanity_core::ecs::components::{
        Battery, HomeMachine, PlumbingCircuit, PowerCircuit, PowerConsumer, PowerGenerator, SolarPanel,
        WaterConsumer, WaterProducer, WaterTank,
    };
    use humanity_ship::machines::MachinePower;
    let is_water = def.is_water_machine();
    if def.power.is_none()
        && !is_water
        && def.auto_recipe.is_none()
        && def.container_type.is_none()
        && !def.pollinates_crops
        && def.ventilation_m3_h <= 0.0
        && def.humidifies_l_h <= 0.0
        && def.dehumidifies_m3_h <= 0.0
        && def.scrubs_co2_kg_day <= 0.0
        && def.heats_w <= 0.0
    {
        return;
    }
    let e = world.spawn((HomeMachine,));
    // Instance id on the entity so the walk-up cards can look up THIS
    // machine's live component state per frame. (v0.724)
    let _ = world.insert_one(
        e,
        humanity_core::ecs::components::MachineInstanceId(inst.id.clone()),
    );
    let _ = world.insert_one(e, humanity_core::ecs::components::MachineType(inst.machine.clone()));
    if !def.works_as.is_empty() {
        let _ = world.insert_one(e, humanity_core::ecs::components::WorksAs(def.works_as.clone()));
    }
    // Every machine entity carries its world pose (economy Phase 2 Stage 2,
    // v0.679): CraftingSystem captures it as the FACTORY PAD where a
    // vehicle-class craft output rolls out, and it anchors any future
    // per-machine spatial behavior.
    let _ = world.insert_one(
        e,
        humanity_core::ecs::components::Transform {
            position: stands.map_or_else(|| Vec3::new(inst.offset.0, inst.offset.1, inst.offset.2), |(at, _)| at),
            rotation: Quat::from_rotation_y(stands.map_or(inst.rotation, |(_, yaw)| yaw).to_radians()),
            scale: Vec3::ONE,
        },
    );
    if let Some(power) = &def.power {
        let _ = world.insert_one(e, PowerCircuit { island: power_islands.get(&inst.id).copied().unwrap_or(0) });
        match power {
            MachinePower::Solar { peak_watts, .. } => {
                let _ = world.insert(
                    e,
                    (
                        PowerGenerator { output_watts: *peak_watts, fuel_per_second: 0.0, active: true },
                        SolarPanel { peak_watts: *peak_watts },
                    ),
                );
            }
            MachinePower::Generator { watts, fuel_lph, fuels } => {
                // fuel_per_second > 0 marks a backstop genset: the
                // ElectricalSystem gates it on need + drum fuel (v0.733).
                let _ = world.insert_one(
                    e,
                    PowerGenerator {
                        output_watts: *watts,
                        fuel_per_second: fuel_lph / 3600.0,
                        active: *fuel_lph <= 0.0,
                    },
                );
                // What its engine burns (BUG-154): only these run it, and its
                // drum takes and offers only these. One that names none burns
                // nothing, so say why it will never start.
                if *fuel_lph > 0.0 {
                    if fuels.is_empty() {
                        log::warn!(
                            "machine {} ({}) burns fuel but names none (`fuels` on its Generator), so it will never run",
                            inst.id, inst.machine
                        );
                    }
                    let _ = world.insert_one(e, humanity_core::ecs::components::BurnsFuels(fuels.clone()));
                }
            }
            MachinePower::Consumer { watts, priority, idle_watts, .. } => {
                // A work station starts idle; the crafting system raises it
                // to its working draw while a craft runs (2026-09-26).
                let draw = idle_watts.unwrap_or(*watts);
                let _ = world.insert_one(e, PowerConsumer { draw_watts: draw, priority: *priority, enabled: true });
                if let Some(idle) = idle_watts {
                    let _ = world.insert_one(
                        e,
                        humanity_core::ecs::components::StationLoad { active_watts: *watts, idle_watts: *idle },
                    );
                }
            }
            MachinePower::Battery { capacity_wh, max_charge_w, max_discharge_w } => {
                let _ = world.insert_one(
                    e,
                    Battery {
                        charge_wh: capacity_wh * 0.5,
                        capacity_wh: *capacity_wh,
                        max_charge_w: *max_charge_w,
                        max_discharge_w: *max_discharge_w,
                    },
                );
            }
        }
    }
    if is_water {
        let _ = world.insert_one(e, PlumbingCircuit { island: water_islands.get(&inst.id).copied().unwrap_or(0) });
        // Does this machine need power to move/produce water? Only true when it has a power-CONSUMER
        // role -- that is the only case where a `PowerConsumer` entity exists for the plumbing tick to
        // gate on. A machine that declares an electrical PORT but no Consumer role (e.g. a sun-lit
        // tower) has no PowerConsumer, so gating on it would silently freeze its water forever; treat
        // that water as ungated instead. (v0.608 fix)
        let needs_power = matches!(&def.power, Some(MachinePower::Consumer { .. }));
        let cap = def.water_capacity_l();
        if cap > 0.0 {
            let _ = world.insert_one(e, WaterTank { liters: cap * 0.5, capacity_l: cap });
        }
        let prod = def.water_production_lpm();
        if prod > 0.0 {
            let _ = world.insert_one(e, WaterProducer { lpm: prod, needs_power });
        }
        let dem = def.water_demand_lpm();
        if dem > 0.0 {
            let _ = world.insert_one(e, WaterConsumer { lpm: dem, needs_power });
            // A household fixture draws its share of the household's use of its kind, split
            // among every fixture of that kind each tick (2026-10-20, ship homes increment 7).
            if def.household_use {
                let kind = format!("{}/{}", inst.zone, inst.machine);
                let _ = world.insert_one(e, humanity_core::ecs::components::HouseholdUse { household_lpm: dem, kind });
            }
        }
        if def.irrigates {
            let _ = world.insert_one(e, humanity_core::ecs::components::Irrigator);
        }
    }
    // Grow light (2026-09-26): FarmingSystem counts the indoor grow areas as
    // lit while this entity's PowerConsumer is enabled. Outside the water
    // block above because a light has no water role; it always has a power
    // role (the machines.rs data test insists), so this entity exists.
    if def.lights_crops {
        let watts = match &def.power {
            Some(MachinePower::Consumer { watts, .. }) => *watts,
            _ => 0.0,
        };
        let _ = world.insert_one(e, humanity_core::ecs::components::GrowLight { watts });
    }
    // Bumblebee hive (2026-09-26): FarmingSystem pollinates the indoor grow
    // areas around this entity's Transform (farming::pollination).
    if def.pollinates_crops {
        let _ = world.insert_one(e, humanity_core::ecs::components::PollinatorHive);
    }
    // Exhaust fan (2026-09-26): FarmingSystem runs it to hold the humidity of
    // the grow room around this entity's Transform (farming::humidity), or,
    // with a `co2_setpoint_ppm` (2026-09-27), switches it on its CO2
    // controller. Its full draw is its Consumer watts; the controller scales it.
    if def.ventilation_m3_h > 0.0 {
        let watts = match &def.power {
            Some(MachinePower::Consumer { watts, .. }) => *watts,
            _ => 0.0,
        };
        let _ = world.insert_one(
            e,
            humanity_core::ecs::components::Ventilator {
                airflow_m3_h: def.ventilation_m3_h,
                watts,
                co2_setpoint_ppm: def.co2_setpoint_ppm,
            },
        );
    }
    // Humidifier (2026-09-26): FarmingSystem runs it to hold the humidity of
    // the grow room around this entity's Transform, drawing its litres from
    // the tanks with the irrigation (farming::humidity). Its full-output draw
    // is its Consumer watts; the controller scales it with the output.
    if def.humidifies_l_h > 0.0 {
        let watts = match &def.power {
            Some(MachinePower::Consumer { watts, .. }) => *watts,
            _ => 0.0,
        };
        let _ = world.insert_one(e, humanity_core::ecs::components::Humidifier { output_l_h: def.humidifies_l_h, watts });
    }
    // Air handler (2026-09-26, ship life support): FarmingSystem runs it to hold the humidity of the
    // air around this entity's Transform (a grow room's, or the home's own), condensing the water on a
    // cold coil and sending it back to the tanks through this entity's WaterProducer, whose litres a
    // minute the air step sets (systems::life_support). Its full draw is its Consumer watts.
    if def.dehumidifies_m3_h > 0.0 {
        let watts = match &def.power {
            Some(MachinePower::Consumer { watts, .. }) => *watts,
            _ => 0.0,
        };
        let _ = world.insert_one(e, humanity_core::ecs::components::AirHandler { airflow_m3_h: def.dehumidifies_m3_h, watts });
        // Its condensate line: a producer on its plumbing island (its water
        // port puts it on one), starting dry. Without a water connection it
        // has no island and its water goes nowhere, which the data tests forbid.
        let _ = world.insert_one(e, WaterProducer { lpm: 0.0, needs_power: true });
    }
    // CO2 scrubber (2026-09-26, ship life support): FarmingSystem runs it to hold the carbon dioxide
    // of the air around this entity's Transform under its setpoint, drawing its watts for the share
    // of time it runs (systems::life_support).
    if def.scrubs_co2_kg_day > 0.0 {
        let watts = match &def.power {
            Some(MachinePower::Consumer { watts, .. }) => *watts,
            _ => 0.0,
        };
        let _ = world.insert_one(e, humanity_core::ecs::components::Co2Scrubber { rated_kg_day: def.scrubs_co2_kg_day, watts });
    }
    // Space heater (2026-10-05, BUG-155): FarmingSystem's air step runs it on its thermostat to warm
    // the air around this entity's Transform (a grow room's or a fruiting tent's, else the home's
    // own), drawing its Consumer watts for the share of the time it runs (farming::heat).
    if def.heats_w > 0.0 {
        let watts = match &def.power {
            Some(MachinePower::Consumer { watts, .. }) => *watts,
            _ => 0.0,
        };
        let _ = world.insert_one(
            e,
            humanity_core::ecs::components::SpaceHeater { heat_w: def.heats_w, watts, setpoint_c: def.heat_setpoint_c },
        );
        // A thermostat its owner can set (companion play rung 2, 2026-11-29): its range from the
        // data; the walk-up card and Your home set it through humanity_systems::home_actions.
        if let Some((min_c, max_c)) = def.heat_setpoint_range_c {
            let _ = world.insert_one(e, humanity_core::ecs::components::Thermostat { min_c, max_c });
        }
        // A heat pump (2026-10-20): its heat is its draw times its coefficient of performance at
        // the temperature of the air it draws from, which the air step reads off this table.
        if !def.heat_cop.is_empty() {
            let _ = world.insert_one(e, humanity_core::ecs::components::HeatPump { cop_by_source_c: def.heat_cop.clone() });
        }
        // A stove (2026-10-20): it runs on the fuel in its own box (its Container, below), and the
        // box takes and offers only the fuels it burns (`BurnsFuels`, containers::vessel_takes).
        if let Some(b) = &def.burns_fuel {
            if b.fuels.is_empty() {
                log::warn!("machine {} ({}) is a stove that names no fuel, so it will never burn", inst.id, inst.machine);
            }
            let _ = world.insert_one(
                e,
                humanity_core::ecs::components::FuelStove {
                    kg_per_h: b.kg_per_h,
                    o2_kg_per_kg: b.o2_kg_per_kg,
                    burned_kg: 0.0,
                    combustion_air: b.combustion_air,
                },
            );
            let _ = world.insert_one(e, humanity_core::ecs::components::BurnsFuels(b.fuels.clone()));
        }
    }
    // A load the air step drives starts idle (BUG-314, 2026-11-15): an exhaust fan, a humidifier,
    // an air handler, a CO2 scrubber or a heater has its draw written by its controller every step
    // (farming::humidity, systems::life_support), the way a work station starts idle until a craft
    // raises it. Spawned at its full draw, the first step of a world billed every one at its
    // nameplate for the whole step, because the electrical sim integrates a step before the air
    // step writes its draw: 1/60 s in the windowed game, but a whole step in the soak, 52 Wh at a
    // 60 s step for the homestead's seven air handlers and its recycler (3.1 kW), which the
    // headless sim runner's split-step test caught (src/engine/frame_sim_tests.rs).
    let driven = def.ventilation_m3_h > 0.0
        || def.humidifies_l_h > 0.0
        || def.dehumidifies_m3_h > 0.0
        || def.scrubs_co2_kg_day > 0.0
        || def.heats_w > 0.0;
    if driven {
        if let Ok(mut pc) = world.get::<&mut PowerConsumer>(e) {
            pc.draw_watts = 0.0;
        }
    }
    // Economy automation (v0.663): a machine with an `auto_recipe` continuously
    // runs that recipe against the home inventory (CraftingSystem's AutoRefine
    // arm). The smelter auto-smelts drone-delivered ore; the workbench turns the
    // iron into tools -- the operator's living-ecosystem loop.
    if let Some(recipe_id) = &def.auto_recipe {
        let _ = world.insert_one(
            e,
            humanity_core::ecs::components::AutoRefine { recipe_id: recipe_id.clone(), keep: def.auto_keep },
        );
        // Its own station, from its data, for the one judge (humanity_systems::home_actions): what
        // it may be set to make, whatever it makes now.
        let _ = world.insert_one(e, humanity_core::ecs::components::AutoDefault(recipe_id.clone()));
    }
    // Typed container (v0.728, "containers show contents"): the machine IS
    // a volume-capped, content-class-typed vessel (grain silo, fuel drum).
    // First runtime spawn of the containers.rs system — it was tests-only
    // until now. The walk-up card reads this component's live fill.
    if let Some(ct) = &def.container_type {
        match containers.and_then(|r| r.container_type(ct)) {
            Some(t) => {
                let _ = world.insert_one(
                    e,
                    humanity_systems::inventory::containers::Container::from_type(t),
                );
            }
            None => {
                if containers.is_some() {
                    log::warn!(
                        "machine {} declares unknown container_type '{}' (not in data/containers/types.csv)",
                        inst.id, ct
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ship life support (2026-09-26): from either shipped catalog the air
    /// handler spawns as an AirHandler (1,842 m3/h, 325 W) with a dry condensate
    /// producer on its plumbing island, which the air step fills, and the CO2
    /// scrubber as a Co2Scrubber (4.74 kg a day, 860 W): the pairs the air step
    /// and the plumbing read. Seen red by not inserting the producer (the
    /// handler's water then had nowhere to go).
    #[test]
    fn shipped_air_handler_and_scrubber_spawn_what_the_air_step_reads() {
        use humanity_core::ecs::components::{AirHandler, Co2Scrubber, PlumbingCircuit, PowerConsumer, WaterProducer};
        for file in ["home.ron", "home_solo.ron"] {
            let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines").join(file);
            let home = humanity_systems::grow_machines::load_home(&path).unwrap_or_else(|| panic!("{file} parses"));
            let mut world = hecs::World::new();
            let empty = std::collections::HashMap::new();
            let mut spawned = Vec::new();
            for machine in ["air_handler", "air_recycler"] {
                let inst = humanity_ship::machines::MachineInstance {
                    id: format!("{machine}_t"),
                    machine: machine.to_string(),
                    room: "room-plant".to_string(),
                    offset: (0.0, 0.0, 0.0),
                    rotation: 0.0,
                    zone: "home".to_string(),
                    screen_source: None,
                    screen_size_m: None,
                };
                spawn_home_machine_entity(&mut world, &inst, &home.catalog[machine], &empty, &empty, None, None);
                spawned.push(machine);
            }
            let handlers: Vec<_> = world
                .query::<(&AirHandler, &WaterProducer, &PlumbingCircuit, &PowerConsumer)>()
                .iter()
                .map(|(a, p, _, pc)| (a.airflow_m3_h, a.watts, p.lpm, p.needs_power, pc.draw_watts))
                .collect();
            // Its full draw is 325 W; it starts idle, its draw the air step's to write (BUG-314).
            assert_eq!(handlers, vec![(1842.0, 325.0, 0.0, true, 0.0)], "{file}");
            let scrubbers: Vec<_> = world.query::<(&Co2Scrubber, &PowerConsumer)>().iter().map(|(s, pc)| (s.rated_kg_day, s.watts, pc.priority)).collect();
            assert_eq!(scrubbers, vec![(4.74, 860.0, 1)], "{file}");
            assert_eq!(spawned.len(), 2);
        }
    }

    /// THE BEAD PIPE FOLLOWS THE LINES (2026-12-22): in the shipped homes every printer is on it; cut the
    /// plastic printer's line and it alone of the two is marked off the pipe, join it and the mark goes.
    ///
    /// Seen red 2026-12-22 with `mark_the_bead_pipe` leaving old marks: "joined again".
    #[test]
    fn a_printer_is_marked_off_the_bead_pipe_when_its_line_is_cut() {
        use humanity_core::ecs::components::{MachineInstanceId, OffTheBeadPipe};
        for file in ["home.ron", "home_solo.ron", "home_cell.ron"] {
            let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
            let mut home = humanity_systems::grow_machines::load_home(&data.join("machines").join(file)).unwrap_or_else(|| panic!("{file} parses"));
            let mut world = hecs::World::new();
            spawn_home_power_entities_for(&mut world, &home, &data);
            let off = |world: &hecs::World| -> Vec<String> {
                let mut ids: Vec<String> = world.query::<(&MachineInstanceId, &OffTheBeadPipe)>().iter().map(|(id, _)| id.0.clone()).collect();
                ids.sort();
                ids
            };
            assert_eq!(off(&world), Vec::<String>::new(), "{file}: as shipped, every one is on the pipe");

            let all = home.all_instances();
            let printer = all.iter().find(|i| i.machine == "plastic_printer").expect("a plastic printer").id.clone();
            let lines = home.connections.clone();
            home.connections.retain(|c| c.kind != "beads" || (c.to != printer && c.from != printer));
            mark_the_bead_pipe(&mut world, &home, &all);
            assert!(off(&world).contains(&printer), "{file}: its line cut: {:?}", off(&world));
            home.connections = lines;
            mark_the_bead_pipe(&mut world, &home, &all);
            assert_eq!(off(&world), Vec::<String>::new(), "{file}: joined again");
        }
    }

    /// Gardening depth, rung 2 (2026-09-26): a grow light placed from either
    /// shipped catalog spawns as a GrowLight with a PowerConsumer, which is
    /// exactly the pair FarmingSystem reads to decide whether the indoor
    /// garden is lit. The irrigation machine next to it gets no GrowLight.
    #[test]
    fn shipped_grow_light_spawns_a_powered_grow_light() {
        use humanity_core::ecs::components::{GrowLight, MachineInstanceId, PowerConsumer};
        for file in ["home.ron", "home_solo.ron"] {
            let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT"))
                .join("data")
                .join("machines")
                .join(file);
            let home = humanity_systems::grow_machines::load_home(&path)
                .unwrap_or_else(|| panic!("{file} parses"));
            let mut world = hecs::World::new();
            let empty = std::collections::HashMap::new();
            for (id, machine) in [("gl_test", "grow_light"), ("irr_test", "irrigation_system")] {
                let inst = humanity_ship::machines::MachineInstance {
                    id: id.to_string(),
                    machine: machine.to_string(),
                    room: "room-greenhouse".to_string(),
                    offset: (0.0, 0.0, 0.0),
                    rotation: 0.0,
                    zone: "home".to_string(),
                    screen_source: None,
                    screen_size_m: None,
                };
                let def = home
                    .catalog
                    .get(machine)
                    .unwrap_or_else(|| panic!("{file} catalogs {machine}"));
                spawn_home_machine_entity(&mut world, &inst, def, &empty, &empty, None, None);
            }
            let lit: Vec<String> = world
                .query::<(&GrowLight, &PowerConsumer, &MachineInstanceId)>()
                .iter()
                .map(|(_, _, id)| id.0.clone())
                .collect();
            assert_eq!(lit, vec!["gl_test".to_string()], "{file}: only the grow light lights crops");
        }
    }

    /// Greenhouse humidity (2026-09-26): the exhaust fan in either shipped
    /// catalog spawns as a Ventilator carrying its airflow and full-speed
    /// watts, with a PowerConsumer, at its Transform: the three FarmingSystem
    /// reads to run it (farming::humidity). Seen red by not inserting the
    /// Ventilator (the fan then spawned as a plain 250 W load).
    #[test]
    fn shipped_exhaust_fan_spawns_a_ventilator() {
        use humanity_core::ecs::components::{MachineInstanceId, PowerConsumer, Transform, Ventilator};
        for file in ["home.ron", "home_solo.ron"] {
            let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines").join(file);
            let home = humanity_systems::grow_machines::load_home(&path).unwrap_or_else(|| panic!("{file} parses"));
            let mut world = hecs::World::new();
            let empty = std::collections::HashMap::new();
            let inst = humanity_ship::machines::MachineInstance {
                id: "fan_test".to_string(),
                machine: "exhaust_fan".to_string(),
                room: "room-greenhouse".to_string(),
                offset: (54.5, 2.2, 62.0),
                rotation: 0.0,
                zone: "home".to_string(),
                screen_source: None,
                screen_size_m: None,
            };
            spawn_home_machine_entity(&mut world, &inst, &home.catalog["exhaust_fan"], &empty, &empty, None, None);
            let found: Vec<(String, f32, f32, bool, [f32; 3])> = world
                .query::<(&Ventilator, &PowerConsumer, &MachineInstanceId, &Transform)>()
                .iter()
                .map(|(v, p, id, t)| (id.0.clone(), v.airflow_m3_h, v.watts, p.enabled, t.position.to_array()))
                .collect();
            assert_eq!(found, vec![("fan_test".to_string(), 2725.0, 250.0, true, [54.5, 2.2, 62.0])], "{file}");
        }
    }

    /// The mushroom racks (2026-09-26): both humidifiers in either shipped
    /// catalog (the room T7 and the tent T3) spawn as a Humidifier carrying
    /// their output and full-output watts, with an enabled PowerConsumer, at
    /// their Transform: what FarmingSystem reads to run them
    /// (farming::humidity). Seen red by not inserting the Humidifier (each
    /// then spawned as a plain load).
    #[test]
    fn shipped_humidifier_spawns_a_humidifier() {
        use humanity_core::ecs::components::{Humidifier, MachineInstanceId, PowerConsumer, Transform};
        for file in ["home.ron", "home_solo.ron"] {
            let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines").join(file);
            let home = humanity_systems::grow_machines::load_home(&path).unwrap_or_else(|| panic!("{file} parses"));
            for (machine, l_h, watts) in [("humidifier", 1.3, 100.0), ("tent_humidifier", 0.24, 24.0)] {
                let mut world = hecs::World::new();
                let empty = std::collections::HashMap::new();
                let inst = humanity_ship::machines::MachineInstance {
                    id: "hum_test".to_string(),
                    machine: machine.to_string(),
                    room: "room-mushroom".to_string(),
                    offset: (2.0, 0.0, 53.0),
                    rotation: 0.0,
                    zone: "home".to_string(),
                    screen_source: None,
                    screen_size_m: None,
                };
                spawn_home_machine_entity(&mut world, &inst, &home.catalog[machine], &empty, &empty, None, None);
                let found: Vec<(String, f32, f32, bool, [f32; 3])> = world
                    .query::<(&Humidifier, &PowerConsumer, &MachineInstanceId, &Transform)>()
                    .iter()
                    .map(|(h, p, id, t)| (id.0.clone(), h.output_l_h, h.watts, p.enabled, t.position.to_array()))
                    .collect();
                assert_eq!(found, vec![("hum_test".to_string(), l_h, watts, true, [2.0, 0.0, 53.0])], "{file} {machine}");
            }
        }
    }

    /// Pollination (2026-09-26): the bumblebee hive in either shipped
    /// catalog spawns as a PollinatorHive at its Transform, the pair
    /// FarmingSystem reads to decide which grow areas the bees reach. A hive
    /// has no power, water or air role, so without its own case it would
    /// spawn no entity at all. No other catalog machine is a hive. Seen red
    /// by dropping `pollinates_crops` from the no-entity test above (the
    /// hive then spawned nothing).
    #[test]
    fn shipped_bumblebee_hive_spawns_a_hive() {
        use humanity_core::ecs::components::{MachineInstanceId, PollinatorHive, Transform};
        for file in ["home.ron", "home_solo.ron"] {
            let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines").join(file);
            let home = humanity_systems::grow_machines::load_home(&path).unwrap_or_else(|| panic!("{file} parses"));
            let hives: Vec<&String> = home.catalog.iter().filter(|(_, d)| d.pollinates_crops).map(|(id, _)| id).collect();
            assert_eq!(hives, vec!["bumblebee_hive"], "{file}: the hive and nothing else pollinates");
            assert!(
                !home.instances.iter().any(|i| i.machine == "bumblebee_hive"),
                "{file}: the seed design places no hive (hand pollination until the player chooses bees)"
            );
            let mut world = hecs::World::new();
            let empty = std::collections::HashMap::new();
            let inst = humanity_ship::machines::MachineInstance {
                id: "hive_test".to_string(),
                machine: "bumblebee_hive".to_string(),
                room: "room-greenhouse".to_string(),
                offset: (2.0, 0.0, 3.0),
                rotation: 0.0,
                zone: "home".to_string(),
                screen_source: None,
                screen_size_m: None,
            };
            spawn_home_machine_entity(&mut world, &inst, &home.catalog["bumblebee_hive"], &empty, &empty, None, None);
            let found: Vec<(String, [f32; 3])> = world
                .query::<(&PollinatorHive, &MachineInstanceId, &Transform)>()
                .iter()
                .map(|(_, id, t)| (id.0.clone(), t.position.to_array()))
                .collect();
            assert_eq!(found, vec![("hive_test".to_string(), [2.0, 0.0, 3.0])], "{file}");
        }
    }

    /// BUG-154: the shipped backup generator names the fuel its engine burns,
    /// and the game holds it to that from the data file to the drum. In either
    /// home `generator_portable` names Gasoline, which its model (a Honda
    /// EU2200i class inverter set) runs on (Refined Fuel stood in for it until
    /// 2026-10-20); every fuelled generator in either catalog names
    /// fuels that are items its drum's class takes, and a free source names
    /// none. Spawned the way the game spawns it, it carries that list
    /// (`BurnsFuels`) beside its drum: the drum offers Gasoline and not
    /// Paint or Diesel, and on a short island it runs on Gasoline and not on
    /// Paint or Diesel.
    /// Seen red on the old code twice: before the data named a fuel (the
    /// generator named none), and with the data in (its drum offered Paint);
    /// and red against a rule that burns nothing (the fuel it names did not run it).
    #[test]
    fn the_shipped_generator_burns_its_own_fuel_and_not_paint() {
        use humanity_core::ecs::components::{BurnsFuels, PowerCircuit, PowerConsumer, PowerGenerator};
        use humanity_core::ecs::systems::System;
        use humanity_systems::electrical::{ElectricalSystem, PowerStatus};
        use humanity_systems::inventory::containers::{store_offers, vessel_takes, Container, ContainerRegistry};
        use humanity_systems::inventory::ItemRegistry;
        let data_dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let read = |rel: &str| std::fs::read(data_dir.join(rel)).unwrap_or_else(|_| panic!("data/{rel}"));
        let items = ItemRegistry::from_csv(&read("items.csv")).expect("items.csv");
        let containers = ContainerRegistry::from_bytes(&read("containers/types.csv"), &read("containers/content_classes.ron"))
            .expect("container types")
            .with_contact_rules(
                &read("containers/materials.csv"),
                &read("containers/content_traits.ron"),
                &read("food/item_profiles.ron"),
            )
            .expect("contact rules");
        for file in ["home.ron", "home_solo.ron"] {
            let home = humanity_systems::grow_machines::load_home(&data_dir.join("machines").join(file))
                .unwrap_or_else(|| panic!("{file} parses"));
            for (id, def) in &home.catalog {
                // A backstop genset burns fuel, and since 2026-10-20 so does a
                // stove (`burns_fuel`): both name it, from a box that takes it.
                if def.backstop_watts().1 <= 0.0 && def.burns_fuel.is_none() {
                    assert!(def.fuels().is_empty(), "{file}: {id} burns nothing, so it names no fuel");
                    continue;
                }
                assert!(!def.fuels().is_empty(), "{file}: {id} burns fuel, so it names which");
                let drum = def
                    .container_type
                    .as_deref()
                    .and_then(|t| containers.container_type(t))
                    .unwrap_or_else(|| panic!("{file}: {id} has a fuel drum"));
                for fuel in def.fuels() {
                    assert!(items.items.contains_key(fuel), "{file}: {id} burns {fuel}, which is not in items.csv");
                    assert!(drum.accepts_class(items.class_for(fuel)), "{file}: {id}'s {} cannot take {fuel}", drum.id);
                }
            }
            let def = &home.catalog["generator_portable"];
            assert_eq!(def.fuels(), ["gasoline_0".to_string()], "{file}: the backup generator burns Gasoline");

            // Spawned as the game spawns it, on a short island: a 100 W load and nothing else.
            let mut world = hecs::World::new();
            let empty = std::collections::HashMap::new();
            let inst = humanity_ship::machines::MachineInstance {
                id: "genset_t".to_string(),
                machine: "generator_portable".to_string(),
                room: "room-plant".to_string(),
                offset: (0.0, 0.0, 0.0),
                rotation: 0.0,
                zone: "home".to_string(),
                screen_source: None,
                screen_size_m: None,
            };
            spawn_home_machine_entity(&mut world, &inst, def, &empty, &empty, None, Some(&containers));
            world.spawn((PowerConsumer { draw_watts: 100.0, priority: 1, enabled: true }, PowerCircuit { island: 0 }));
            let gen = world
                .query::<(hecs::Entity, (&BurnsFuels, &Container))>()
                .iter()
                .map(|(e, _)| e)
                .next()
                .unwrap_or_else(|| panic!("{file}: the generator carries its fuels beside its drum"));
            let pack: std::collections::HashMap<String, u32> =
                [("paint_0".to_string(), 3), ("diesel_0".to_string(), 4), ("gasoline_0".to_string(), 5)].into_iter().collect();
            let offered: Vec<String> = {
                let takes = vessel_takes(&world, &humanity_core::hot_reload::data_store::DataStore::new(), gen);
                let drum = world.get::<&Container>(gen).unwrap();
                store_offers(&containers, Some(&items), &*drum, takes.as_ref(), &pack).into_iter().map(|(id, _, _)| id).collect()
            };
            assert_eq!(offered, vec!["gasoline_0".to_string()], "{file}: its drum offers its fuel, not Paint or Diesel");

            let mut data = humanity_core::hot_reload::data_store::DataStore::new();
            data.insert("power_status", std::sync::Mutex::new(PowerStatus::default()));
            data.insert("item_registry", items.clone());
            let mut sys = ElectricalSystem::new(&data_dir);
            for (item, runs) in [("paint_0", false), ("diesel_0", false), ("gasoline_0", true)] {
                {
                    let mut drum = world.get::<&mut Container>(gen).unwrap();
                    drum.spill();
                    drum.current_content_item = Some(item.to_string());
                    drum.current_qty = 3;
                    drum.used_liters = 3.0 * items.volume_for(item);
                }
                sys.tick(&mut world, 1.0, &data);
                assert_eq!(world.get::<&PowerGenerator>(gen).unwrap().active, runs, "{file}: {item} in its drum");
            }
        }
    }

    /// SOMETHING BURNS DIESEL (2026-10-20). Both homes' catalogs carry a
    /// diesel generator (a Kubota GL-7000 class set: 6.5 kW on 2.6 L an hour,
    /// its spec page quoted in home.ron), placed from one `generator_diesel_0`
    /// that a workbench recipe builds. It burns less fuel for each kWh than the
    /// gasoline set (0.40 L against 0.63). Spawned the way the game spawns it,
    /// its drum takes and offers only Diesel (`vessel_takes`), and on a short
    /// island Diesel runs it at 6.5 kW and Gasoline and Paint do not.
    ///
    /// Seen red before the data had it: "home.ron has no diesel generator"
    /// (2026-10-20).
    #[test]
    fn the_diesel_generator_burns_diesel_and_nothing_else() {
        use humanity_core::ecs::components::{PowerCircuit, PowerConsumer, PowerGenerator};
        use humanity_core::ecs::systems::System;
        use humanity_systems::electrical::{ElectricalSystem, PowerStatus};
        use humanity_systems::inventory::containers::{store_offers, vessel_takes, Container, ContainerRegistry, VesselTakes};
        use humanity_systems::inventory::ItemRegistry;
        let data_dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let read = |rel: &str| std::fs::read(data_dir.join(rel)).unwrap_or_else(|_| panic!("data/{rel}"));
        let items = ItemRegistry::from_csv(&read("items.csv")).expect("items.csv");
        let containers = ContainerRegistry::from_bytes(&read("containers/types.csv"), &read("containers/content_classes.ron"))
            .expect("container types")
            .with_contact_rules(
                &read("containers/materials.csv"),
                &read("containers/content_traits.ron"),
                &read("food/item_profiles.ron"),
            )
            .expect("contact rules");
        let recipes = humanity_systems::crafting::RecipeRegistry::from_csv(&read("recipes.csv")).expect("recipes.csv");
        assert!(
            recipes.recipes.values().any(|r| r.outputs.iter().any(|(id, _)| id == "generator_diesel_0")),
            "a recipe builds the diesel generator"
        );
        for file in ["home.ron", "home_solo.ron"] {
            let home = humanity_systems::grow_machines::load_home(&data_dir.join("machines").join(file))
                .unwrap_or_else(|| panic!("{file} parses"));
            let def = home.catalog.get("generator_diesel").unwrap_or_else(|| panic!("{file} has no diesel generator"));
            assert_eq!(def.fuels(), ["diesel_0".to_string()], "{file}: the diesel generator burns Diesel");
            assert!(
                crate::engine::editor::machine_item("generator_diesel", Some(&items)).is_some(),
                "{file}: it is placed from an item"
            );
            let (w, lph) = def.backstop_watts();
            assert_eq!((w, lph), (6500.0, 2.6), "{file}: the GL-7000's prime output and full-load fuel");
            let (gw, glph) = home.catalog["generator_portable"].backstop_watts();
            assert!(lph / w < glph / gw, "{file}: diesel {:.2} L a kWh, gasoline {:.2}", lph / w * 1000.0, glph / gw * 1000.0);

            let mut world = hecs::World::new();
            let empty = std::collections::HashMap::new();
            let inst = humanity_ship::machines::MachineInstance {
                id: "diesel_t".to_string(),
                machine: "generator_diesel".to_string(),
                room: "room-plant".to_string(),
                offset: (0.0, 0.0, 0.0),
                rotation: 0.0,
                zone: "home".to_string(),
                screen_source: None,
                screen_size_m: None,
            };
            spawn_home_machine_entity(&mut world, &inst, def, &empty, &empty, None, Some(&containers));
            world.spawn((PowerConsumer { draw_watts: 100.0, priority: 1, enabled: true }, PowerCircuit { island: 0 }));
            let gen = world
                .query::<(hecs::Entity, (&PowerGenerator, &Container))>()
                .iter()
                .map(|(e, _)| e)
                .next()
                .unwrap_or_else(|| panic!("{file}: the diesel generator has its drum"));
            let takes = vessel_takes(&world, &humanity_core::hot_reload::data_store::DataStore::new(), gen);
            assert_eq!(takes, Some(VesselTakes::Fuels(vec!["diesel_0".to_string()])), "{file}: its drum takes Diesel");
            let pack: std::collections::HashMap<String, u32> =
                [("paint_0".to_string(), 3), ("gasoline_0".to_string(), 5), ("diesel_0".to_string(), 4)].into_iter().collect();
            let offered: Vec<String> = {
                let drum = world.get::<&Container>(gen).unwrap();
                store_offers(&containers, Some(&items), &*drum, takes.as_ref(), &pack).into_iter().map(|(id, _, _)| id).collect()
            };
            assert_eq!(offered, vec!["diesel_0".to_string()], "{file}: its drum offers Diesel, not Gasoline or Paint");

            let mut data = humanity_core::hot_reload::data_store::DataStore::new();
            data.insert("power_status", std::sync::Mutex::new(PowerStatus::default()));
            data.insert("item_registry", items.clone());
            let mut sys = ElectricalSystem::new(&data_dir);
            for (item, runs) in [("paint_0", false), ("gasoline_0", false), ("diesel_0", true)] {
                {
                    let mut drum = world.get::<&mut Container>(gen).unwrap();
                    drum.spill();
                    drum.current_content_item = Some(item.to_string());
                    drum.current_qty = 3;
                    drum.used_liters = 3.0 * items.volume_for(item);
                }
                sys.tick(&mut world, 1.0, &data);
                let g = world.get::<&PowerGenerator>(gen).unwrap();
                assert_eq!(g.active, runs, "{file}: {item} in its drum");
                assert_eq!(g.output_watts, 6500.0, "{file}: it makes 6.5 kW while it runs");
            }
        }
    }

    /// THE HEAT PUMP AND THE WOOD STOVE ARE BUILT AT A WORKBENCH AND PLACED IN
    /// EITHER HOME, AND THE STOVE'S BOX TAKES ONLY WOOD (2026-10-20). For both
    /// homes (home.ron, home_solo.ron): a workbench recipe makes each one's
    /// item, which places it (`editor::machine_item`), in the space heater's
    /// Construction tab ("Life support"); neither home places one by default.
    /// The heat pump carries its sheet's 620 W and a heat of 620 x its rated
    /// COP; the wood stove draws no power and its heat is its 4.07 kg an hour
    /// of air-dried wood at its 72% (16.0 MJ/kg gross). Spawned the way the
    /// game spawns them, the heat pump is a powered heater with its COP table,
    /// and the stove a heater with no power, its fire and a 68 L box that
    /// takes, offers and has room for Wood Logs only: two of them, and not
    /// Wood Planks, Wood Slabs, Sawdust, Coal or Gasoline, its card saying why.
    ///
    /// Seen red (2026-10-20), each mutation alone: home.ron's entry renamed
    /// away: "home.ron has no `heat_pump`"; the Build Heat Pump recipe taken
    /// out: "a workbench recipe builds heat_pump_0"; the stove spawned without
    /// its `BurnsFuels`: "home.ron: a stove"; and `vessel_takes` leaving a
    /// stove's box to its class: "home.ron: its box takes only Wood Logs",
    /// left: None, right: Some(Firewood(["wood_log_0"])).
    #[test]
    fn the_heat_pump_and_wood_stove_are_built_and_placed_and_the_stoves_box_takes_only_wood() {
        use humanity_core::ecs::components::{BurnsFuels, FuelStove, HeatPump, PowerConsumer, SpaceHeater};
        use humanity_systems::inventory::containers::{
            refused_note, store_offers, vessel_takes, Container, ContainerRegistry, StoreOutcome, VesselTakes,
        };
        use humanity_systems::inventory::ItemRegistry;
        let data_dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let read = |rel: &str| std::fs::read(data_dir.join(rel)).unwrap_or_else(|_| panic!("data/{rel}"));
        let items = ItemRegistry::from_csv(&read("items.csv")).expect("items.csv");
        let containers = ContainerRegistry::from_bytes(&read("containers/types.csv"), &read("containers/content_classes.ron"))
            .expect("container types")
            .with_contact_rules(
                &read("containers/materials.csv"),
                &read("containers/content_traits.ron"),
                &read("food/item_profiles.ron"),
            )
            .expect("contact rules");
        let recipes = humanity_systems::crafting::RecipeRegistry::from_csv(&read("recipes.csv")).expect("recipes.csv");
        for item in ["heat_pump_0", "wood_stove_0"] {
            assert!(
                recipes.recipes.values().any(|r| r.required_station.as_deref() == Some("workbench_0")
                    && r.outputs.iter().any(|(id, n)| id == item && *n == 1)),
                "a workbench recipe builds {item}"
            );
        }
        for file in ["home.ron", "home_solo.ron"] {
            let home = humanity_systems::grow_machines::load_home(&data_dir.join("machines").join(file))
                .unwrap_or_else(|| panic!("{file} parses"));
            let tab = home.catalog["heater"].category.clone();
            for machine in ["heat_pump", "wood_stove"] {
                let def = home.catalog.get(machine).unwrap_or_else(|| panic!("{file} has no `{machine}`"));
                assert_eq!(def.category, tab, "{file}: {machine} is placed from the space heater's tab");
                assert!(crate::engine::editor::machine_item(machine, Some(&items)).is_some(), "{file}: {machine} is placed from an item");
                assert!(home.all_instances().iter().all(|i| i.machine != machine), "{file}: no {machine} placed by default");
                assert!(def.heats_w > 0.0 && def.heat_setpoint_c == 24.0, "{file}: {machine} heats on the heater's thermostat");
            }
            // The heat pump's data: its draw and its heat at its rated COP.
            let pump = &home.catalog["heat_pump"];
            let Some(humanity_ship::machines::MachinePower::Consumer { watts, .. }) = pump.power else {
                panic!("{file}: the heat pump is a Consumer")
            };
            assert_eq!(watts, 620.0, "{file}: the sheet's rated power input");
            let rated = humanity_ship::machines::cop_at(&pump.heat_cop, (47.0 - 32.0) / 1.8).expect("a COP table");
            assert_eq!(rated, f64::from(4.54_f32), "{file}: the sheet's COP at 47 F");
            assert!((f64::from(pump.heats_w) - 620.0 * rated).abs() < 0.01, "{file}: heats_w is 620 W x 4.54");
            // The stove's: no power, and a heat its burn rate gives at its efficiency.
            let stove = &home.catalog["wood_stove"];
            let burn = stove.burns_fuel.as_ref().expect("the stove burns fuel");
            assert!(stove.power.is_none(), "{file}: a wood stove draws no power");
            assert_eq!(stove.fuels(), ["wood_log_0".to_string()], "{file}: it burns Wood Logs");
            let from_wood_kw = f64::from(burn.kg_per_h) * 16.003 * 0.72 / 3.6;
            assert!((from_wood_kw * 1000.0 / f64::from(stove.heats_w) - 1.0).abs() < 0.002, "{file}: {from_wood_kw} kW from its wood");

            // Spawned the way the game spawns them.
            let mut world = hecs::World::new();
            let empty = std::collections::HashMap::new();
            let spawn = |world: &mut hecs::World, machine: &str| {
                let inst = humanity_ship::machines::MachineInstance {
                    id: format!("{machine}_t"),
                    machine: machine.to_string(),
                    room: "room-plant".to_string(),
                    offset: (0.0, 0.0, 0.0),
                    rotation: 0.0,
                    zone: "home".to_string(),
                    screen_source: None,
                    screen_size_m: None,
                };
                spawn_home_machine_entity(world, &inst, &home.catalog[machine], &empty, &empty, None, Some(&containers));
                world
                    .query::<(hecs::Entity, &humanity_core::ecs::components::MachineInstanceId)>()
                    .iter()
                    .find(|(_, m)| m.0 == inst.id)
                    .map(|(e, _)| e)
                    .unwrap()
            };
            let p = spawn(&mut world, "heat_pump");
            assert!(world.get::<&HeatPump>(p).is_ok() && world.get::<&SpaceHeater>(p).is_ok(), "{file}: a heat pump");
            // On the home's power at its 620 W rating, starting idle: its thermostat writes its draw
            // on the air step's first run (BUG-314).
            assert_eq!(world.get::<&SpaceHeater>(p).map(|h| h.watts).ok(), Some(620.0), "{file}: the heat pump's rating");
            assert_eq!(world.get::<&PowerConsumer>(p).map(|pc| pc.draw_watts).ok(), Some(0.0), "{file}: on the home's power, idle until its thermostat runs");
            let s = spawn(&mut world, "wood_stove");
            assert!(world.get::<&FuelStove>(s).is_ok() && world.get::<&BurnsFuels>(s).is_ok(), "{file}: a stove");
            assert_eq!(world.get::<&SpaceHeater>(s).map(|h| h.watts).ok(), Some(0.0), "{file}: it draws nothing");
            assert!(world.get::<&PowerConsumer>(s).is_err(), "{file}: and is on no power island");
            let data = humanity_core::hot_reload::data_store::DataStore::new();
            let takes = vessel_takes(&world, &data, s);
            assert_eq!(takes, Some(VesselTakes::Firewood(vec!["wood_log_0".to_string()])), "{file}: its box takes only Wood Logs");
            let pack: std::collections::HashMap<String, u32> = [
                ("wood_log_0", 3),
                ("wood_plank_0", 4),
                ("wood_slab_0", 4),
                ("sawdust_0", 2),
                ("coal_0", 5),
                ("gasoline_0", 2),
            ]
            .into_iter()
            .map(|(id, n)| (id.to_string(), n))
            .collect();
            let mut boxed = world.get::<&mut Container>(s).expect("the stove's box");
            assert_eq!((boxed.container_type_id.as_str(), boxed.capacity_liters), ("stove_firebox", 68.0), "{file}: its 68 L firebox");
            let offered: Vec<String> =
                store_offers(&containers, Some(&items), &*boxed, takes.as_ref(), &pack).into_iter().map(|(id, _, _)| id).collect();
            assert_eq!(offered, vec!["wood_log_0".to_string()], "{file}: its box offers Wood Logs and nothing else");
            // The card names the solids its class would hold (the rest it
            // would never take anyway).
            let why = refused_note(&containers, Some(&items), &*boxed, takes.as_ref(), &pack).unwrap_or_default();
            assert_eq!(why, "Takes only Wood Log, the wood its fire burns: not Wood Plank or Wood Slab.", "{file}");
            let log_l = items.volume_for("wood_log_0");
            assert_eq!(
                containers.try_store(&mut boxed, "wood_log_0", items.class_for("wood_log_0"), log_l, 3),
                StoreOutcome::Stored { quantity: 2 },
                "{file}: two 26.1 L logs fit its 68 L"
            );
        }
    }
}

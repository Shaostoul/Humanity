//! A person's daily routine for the soak (the headless sim runner's increment 3, 2026-11-15;
//! docs/design/headless-sim-runner.md). The routine is data (data/sim/routines/<id>.ron): acts at
//! hours of the home's day (drink, eat, sleep, rest). This file turns each act into the requests a
//! player's clicks make, on the same `GuiState` fields the pages set (the Drink and Eat buttons, the
//! water tank card's Fill, the Garden page's "Harvest N ready", "Take to backpack", the Rest button)
//! and the bed prompt's sleep request, so the frame's bridges (`frame_sim::bridges_slice`, the
//! requests in engine/frame_sim_requests.rs) carry them into the systems exactly as they carry a
//! player's. Nothing here changes a vital, a tank or a backpack itself.
//!
//! What each act did is measured after the step from what the systems hold (the backpack's counts,
//! the vessels filled), never from what was asked: a request the bridges drop counts nothing, and
//! the soak's report says so (`RoutineLog`).
//!
//! An act takes two steps: the first fetches (fills the bottles at the tank, harvests what is ripe,
//! takes a food from storage), the second eats or drinks what the first fetched; a meal with
//! something of the garden's in it takes a third, the garden's first and the filling food after it.
//! A step is the soak's (600 s at the safe step), so a meal is fetched and eaten within half an hour.
//!
//! No GPU, window, painter or `EngineState` in here (tests/sim_gpu_free_lint.rs).

use std::collections::BTreeMap;
use std::path::Path;

use humanity_core::ecs::components::{Controllable, CropInstance, MachineInstanceId, WaterTank};
use humanity_core::hot_reload::data_store::DataStore;
use humanity_systems::inventory::Inventory;
use serde::Deserialize;

use crate::gui::GuiState;

/// The routines' folder, under the data folder.
pub(crate) const ROUTINES_DIR: &str = "sim/routines";

/// What one act asks for (the routine file's `act`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub(crate) enum ActKind {
    /// A drink: the first carried drink, the bottles filled at the home's tank first when none is.
    Drink,
    /// A meal: the ripe crops harvested, and a food taken from home storage when none is carried;
    /// then one of the garden's own if the person carries any, and the first carried food.
    Eat,
    /// The night in the home's bed.
    Sleep,
    /// A ten-minute nap (the Rest button).
    Rest,
    /// The Avatar page's Quests section's Accept on quest `what` (2026-11-20, the survival quests' soak).
    Accept,
    /// A view coming on screen: `what` "vitals" is the Avatar page's Status section (the
    /// page marks it, `GuiState.world.views_on_screen`).
    View,
    /// Opening a guide, as the page notes it: `what` "library:<file stem>" (the Library page)
    /// or "how_to:<id>" (the How-to page's open).
    Read,
    /// The Workshop page's Craft on recipe `what`.
    Craft,
    /// The backpack's Plant on seed `what` (it sows into a grow machine within reach).
    Plant,
    /// The Garden page's "Plant this tower" on tower design `what` (data/towers/
    /// aeroponic_configs.ron): every empty slot whose seed the backpack holds is sown.
    PlantTower,
    /// The Avatar page's Compost button.
    Compost,
    /// The Avatar page's "Stash to" on every stack of item `what` the backpack holds, into the
    /// home-storage container labelled `into` (2026-11-21, preserving rung 1: the empty canning jars
    /// eaten jars hand back go to the Barn, where a craft at home still takes them). With no `what`,
    /// everything the garden gave that is still carried (2026-12-23).
    Store,
}

/// One act at an hour of the home's day.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Act {
    /// The hour of the home's day (the HUD's), 0 to the day's hours.
    pub hour: f64,
    pub act: ActKind,
    /// What the act names, for the acts that name something (the quest, view, guide, recipe or
    /// seed); empty for the rest.
    #[serde(default)]
    pub what: String,
    /// Only on this day of the run (0 = the day it starts on); None every day.
    #[serde(default)]
    pub day: Option<u32>,
    /// Where a Store act puts things: a container's label in the Avatar page's Stash to list
    /// ("Barn"); empty for the other acts.
    #[serde(default)]
    pub into: String,
}

/// data/sim/routines/<id>.ron.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Routine {
    pub id: String,
    pub name: String,
    /// The foods reached for, first first.
    pub foods: Vec<String>,
    /// The drinks reached for, first first.
    pub drinks: Vec<String>,
    /// The day's acts; their order in the file does not matter.
    pub acts: Vec<Act>,
}

impl Routine {
    /// Read routine `id` from the game's data folder.
    pub(crate) fn load(data_dir: &Path, id: &str) -> Result<Self, String> {
        let path = data_dir.join(ROUTINES_DIR).join(format!("{id}.ron"));
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut r: Routine = ron::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        r.acts.sort_by(|a, b| a.hour.total_cmp(&b.hour));
        Ok(r)
    }
}

/// What the routine's acts did over a run, measured from the systems' state.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct RoutineLog {
    /// Drinks the body took (a carried drink's count fell after the Drink request).
    pub drinks: u32,
    /// Meals eaten (a carried food's count fell after the Eat request): a salad and the food after it
    /// are one.
    pub meals: u32,
    /// What was eaten of the garden's own at them, items.
    pub crops_eaten: u32,
    /// What the harvests put in the backpack, items.
    pub produce_harvested: u32,
    /// Foods taken from home storage for a meal.
    pub taken_from_storage: u32,
    /// Litres of water the tank's Fill put in the backpack's bottles.
    pub water_drawn_l: f64,
    /// Nights lain down for, and naps.
    pub sleeps: u32,
    pub rests: u32,
    /// Acts that found nothing to do or whose request did nothing, by what was missing.
    pub missed: BTreeMap<String, u32>,
    /// What was eaten and drunk, by item.
    pub eaten: BTreeMap<String, u32>,
    pub drunk: BTreeMap<String, u32>,
    /// Every attempt at a skill the person's acts made (a harvest trains farming), with what
    /// practice quality made it worth (skills rung 2), oldest first.
    pub practice: Vec<PracticeTry>,
    /// The acts that only ask (accept, view, read, craft, plant, compost), by what they asked:
    /// "craft mix_ors". What came of them is the systems' to show (the quests' tracker).
    pub asked: BTreeMap<String, u32>,
    /// Items the Store acts took out of the backpack into home storage (measured from the backpack).
    pub stored: u32,
    /// The lowest Energy the body read at the end of any step from the first morning after a night
    /// in bed, and the home's local hour then (2026-11-21): a regular sleeper's day must end above
    /// the fatigue line, so a soak holds this at 25 or more. Not before: a run's clock starts at the
    /// home's midnight with the body full, so its first day is 22.5 hours awake, not a regular day
    /// (seen in the first run: 0.7 at 22:30 on day 0, 29 at every bedtime after). None until then.
    pub lowest_energy: Option<(f32, f64)>,
}

/// One attempt at a skill during a soak, as the SkillSystem weighed it
/// (`humanity_systems::skills::quality::PracticeWhy`).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PracticeTry {
    pub skill: String,
    /// The task: one verb on one thing ("harvest.lettuce").
    pub task: String,
    /// Its number at this task in the rest window (1 = the first; 0 with variety off).
    pub attempt: u32,
    /// What variety and help made it worth, as a multiplier (1 = the verb's own XP).
    pub value: f32,
    /// The verb's XP before weighing, and what it gave.
    pub base: u32,
    pub gained: u32,
}

/// The attempts at skills the player made since the first `seen` of the run, and the count to pass
/// next time (read from what the SkillSystem kept, never from what was asked).
pub(crate) fn practice_since(world: &hecs::World, seen: u64) -> (Vec<PracticeTry>, u64) {
    let mut q = world.query::<(hecs::Entity, (&humanity_systems::skills::PlayerSkills, &humanity_core::ecs::components::Controllable))>();
    let Some((_e, (skills, _c))) = q.iter().next() else { return (Vec::new(), seen) };
    let (tries, count) = skills.memory.tries_since(seen);
    let out = tries
        .into_iter()
        .map(|(skill, w)| PracticeTry {
            skill: skill.clone(),
            task: w.task.clone(),
            attempt: w.attempt,
            value: w.variety * w.first_time * w.guide.as_ref().map_or(1.0, |g| g.2) * w.mentor.as_ref().map_or(1.0, |m| m.2),
            base: w.base,
            gained: w.gained,
        })
        .collect();
    (out, count)
}

/// An act in progress (it takes two steps, see the file's header).
#[derive(Debug, Clone)]
enum Pending {
    /// Fetched; eat or drink on the next step. `pack` is the backpack before the fetch; `harvested`
    /// when the fetch was the garden's harvest (what it put in the pack is the garden's), not a take
    /// from home storage (increment 4: with storage seeded, a take was counted as produce).
    /// `taken` is what was asked of home storage beside it.
    Consume { kind: ActKind, pack: BTreeMap<String, u32>, harvested: bool, taken: Option<String> },
    /// The garden's own eaten: the meal's filling food on the next step.
    RestOfMeal,
    /// Asked to eat or drink `item`, carried `before` of it. `rest`: the food after the garden's, of
    /// a meal already counted.
    Check { kind: ActKind, item: String, before: u32, from_garden: bool, rest: bool },
    /// Asked for the tank's Fill: the full vessels carried before.
    Filled { full_before: f64 },
    /// Asked to store every `item` carried, `before` of them.
    Stored { item: String, before: u32 },
}

/// A routine running through a soak.
pub(crate) struct RoutineRun {
    pub routine: Routine,
    /// The home's local time, hours since the clock's start, as the last step began (None before
    /// the first step: acts due at the very start are not run backwards).
    last_h: Option<f64>,
    /// Acts due but not yet started (one act starts per step), by their place in the routine.
    queue: Vec<usize>,
    /// The day of the run's first step, counted from the clock's start (an act's `day` counts from it).
    first_day: Option<f64>,
    pending: Vec<Pending>,
    /// What the garden's harvests put in the backpack and is neither eaten nor stored yet, by item.
    garden: BTreeMap<String, u32>,
    pub log: RoutineLog,
    /// Attempts at skills already copied into the log (`practice_since`).
    tries_seen: u64,
    /// The person has woken from a night in bed (Energy back to full after a Sleep act), so their
    /// days are regular ones from here (`RoutineLog::lowest_energy`).
    woke_rested: bool,
}

impl RoutineRun {
    pub(crate) fn new(routine: Routine) -> Self {
        RoutineRun { routine, last_h: None, queue: Vec::new(), first_day: None, pending: Vec::new(), garden: BTreeMap::new(), log: RoutineLog::default(), tries_seen: 0, woke_rested: false }
    }

    /// Before a step: the acts that came due since the last step queue up, and the next act's
    /// requests (or the eating and drinking of what the last step fetched) go on `gui`.
    pub(crate) fn before_step(&mut self, world: &hecs::World, data: &DataStore, gui: &mut GuiState) {
        // A dead person clicks nothing (the windowed game shows its death screen): the routine
        // stops with them, so nothing is eaten or drunk by a body (the food system would let it).
        if gui.world.player_death_cause.is_some() {
            self.queue.clear();
            self.pending.clear();
            return;
        }
        let (now_h, day_h) = local_hours(data);
        let first_day = *self.first_day.get_or_insert((now_h / day_h).floor());
        if let Some(last) = self.last_h {
            for (at, i) in due_between(&self.routine.acts, day_h, last, now_h) {
                // An act for one day of the run only on that day.
                let day = ((at / day_h).floor() - first_day).max(0.0) as u32;
                if self.routine.acts[i].day.is_none_or(|d| d == day) {
                    self.queue.push(i);
                }
            }
        }
        self.last_h = Some(now_h);
        // What the last step fetched is eaten or drunk now.
        let fetched: Vec<Pending> = std::mem::take(&mut self.pending);
        for p in fetched {
            match p {
                Pending::Consume { kind, pack, harvested, taken } => self.consume(world, gui, kind, &pack, harvested, taken.as_deref()),
                Pending::RestOfMeal => self.rest_of_meal(world, gui),
                other => self.pending.push(other),
            }
        }
        // One new act a step, so two acts due in one coarse step do not ask for the same thing twice.
        if self.pending.iter().all(|p| !matches!(p, Pending::Check { .. })) && !self.queue.is_empty() {
            let i = self.queue.remove(0);
            let act = self.routine.acts[i].clone();
            self.start(world, data, gui, act.act, &act.what, &act.into);
        }
    }

    /// Game seconds from now to the next act's hour. The soak shortens the step that would pass it
    /// to land on it (engine/sim_soak.rs), as it lands on its marks, so an act happens at its hour
    /// whatever the step: at a 600 s step it would otherwise come up to ten minutes late, and the
    /// soak's measured error would be the script's, not the sim's.
    pub(crate) fn seconds_to_next_act(&self, data: &DataStore) -> Option<f64> {
        let (now_h, day_h) = local_hours(data);
        let day = (now_h / day_h).floor();
        let next = [day, day + 1.0]
            .iter()
            .flat_map(|d| self.routine.acts.iter().map(move |a| d * day_h + a.hour))
            .filter(|&at| at > now_h + 1e-9)
            .fold(f64::INFINITY, f64::min);
        next.is_finite().then(|| (next - now_h) * humanity_systems::time::SECONDS_PER_HOUR)
    }

    /// After a step: what the requests did, from the backpack.
    pub(crate) fn after_step(&mut self, world: &hecs::World, data: &DataStore) {
        // The body's Energy as the step left it (the HUD's meter), the lowest kept with its hour,
        // from the first morning after a night in bed (waking puts Energy back to full).
        if let Some((_, (v, _))) = world.query::<(hecs::Entity, (&humanity_core::ecs::components::Vitals, &Controllable))>().iter().next() {
            // Within 5 points of full: the step that wakes the sleeper goes on awake for the rest
            // of it, so it ends a little under (an exact `>= energy_max` never held: the first try
            // read no Energy at all).
            if !self.woke_rested && self.log.sleeps > 0 && v.energy >= v.energy_max - 5.0 {
                self.woke_rested = true;
            }
            if self.woke_rested && self.log.lowest_energy.map_or(true, |(low, _)| v.energy < low) {
                let (hours, day_h) = local_hours(data);
                self.log.lowest_energy = Some((v.energy, hours.rem_euclid(day_h)));
            }
        }
        // What the step's acts practised (skills rung 2), as the skills weighed it.
        let (tries, seen) = practice_since(world, self.tries_seen);
        self.log.practice.extend(tries);
        self.tries_seen = seen;
        let still: Vec<Pending> = std::mem::take(&mut self.pending);
        for p in still {
            match p {
                Pending::Check { kind, item, before, from_garden, rest } => {
                    let now = carried(world, &item);
                    if now < before {
                        match kind {
                            ActKind::Drink => {
                                self.log.drinks += 1;
                                *self.log.drunk.entry(item).or_default() += 1;
                            }
                            _ => {
                                self.log.meals += u32::from(!rest);
                                if from_garden {
                                    self.pending.push(Pending::RestOfMeal);
                                    self.log.crops_eaten += 1;
                                    if let Some(n) = self.garden.get_mut(&item) {
                                        *n = n.saturating_sub(1);
                                    }
                                }
                                *self.log.eaten.entry(item).or_default() += 1;
                            }
                        }
                    } else {
                        self.miss(format!("{} request did nothing ({item})", act_word(kind)));
                    }
                }
                Pending::Filled { full_before } => {
                    let drawn = full_vessel_litres(world, data) - full_before;
                    if drawn > 1e-6 {
                        self.log.water_drawn_l += drawn;
                    } else {
                        self.miss("the tank's Fill did nothing".to_string());
                    }
                }
                Pending::Stored { item, before } => {
                    let now = carried(world, &item);
                    if now < before {
                        self.garden.remove(&item);
                        self.log.stored += before - now;
                    } else {
                        self.miss(format!("store request did nothing ({item})"));
                    }
                }
                other => self.pending.push(other),
            }
        }
    }

    /// Start one act: fetch what it needs (its requests on `gui`), to eat or drink next step.
    fn start(&mut self, world: &hecs::World, data: &DataStore, gui: &mut GuiState, kind: ActKind, what: &str, into: &str) {
        let pack = pack_counts(world);
        match kind {
            ActKind::Drink => {
                if self.routine.drinks.iter().any(|d| pack.get(d).copied().unwrap_or(0) > 0) {
                    self.consume(world, gui, kind, &pack, false, None);
                    return;
                }
                // Carrying no drink: fill the empty bottles carried at the home's water tank (its card's Fill).
                let Some((tank, key)) = fill_at_tank(world, data) else {
                    self.miss("nothing to drink and no water to fill a bottle from".to_string());
                    return;
                };
                gui.build.machine_card_fluid_pending = Some((tank, key));
                self.pending.push(Pending::Filled { full_before: full_vessel_litres(world, data) });
                self.pending.push(Pending::Consume { kind, pack, harvested: false, taken: None });
            }
            ActKind::Eat => {
                // The Garden page's "Harvest N ready": every ripe crop.
                let ripe = ripe_crops(world, data);
                let harvested = !ripe.is_empty();
                if harvested {
                    gui.acting.pending_harvest_many = ripe;
                }
                // No food carried but the garden's: "Take to backpack" on one from home storage. What
                // is ripe does not stand in for it (2026-12-23): a basil plant is no meal, and a person
                // who had only that starved beside a full Barn.
                let mut taken = None;
                if self.filling(&pack).is_none() {
                    taken = take_from_storage(gui, &self.routine.foods);
                    if taken.is_some() {
                        self.log.taken_from_storage += 1;
                    } else if !harvested && !self.routine.foods.iter().any(|f| pack.get(f).copied().unwrap_or(0) > 0) {
                        self.miss("no food carried, ripe or in home storage".to_string());
                        return;
                    }
                }
                self.pending.push(Pending::Consume { kind, pack, harvested, taken });
            }
            ActKind::Sleep => {
                // The bed's prompt (engine/built_uses.rs) asks the same: the night in the home's bed.
                humanity_systems::sleep::request(data, "Bed");
                self.log.sleeps += 1;
            }
            ActKind::Rest => {
                gui.acting.pending_rest = true;
                self.log.rests += 1;
            }
            // The acts that only ask (2026-11-20): each sets the field its page sets, and the
            // frame's bridges carry it (engine/frame_sim_requests.rs, quest_hooks::report).
            ActKind::Accept => gui.acting.pending_accept_quest = Some(what.to_string()),
            ActKind::View => match what {
                "vitals" => gui.world.views_on_screen.push("vitals"),
                other => {
                    self.miss(format!("no page shows a view called {other}"));
                    return;
                }
            },
            ActKind::Read => match what.strip_prefix("how_to:") {
                Some(id) => gui.tools.how_to.open(id),
                None => gui.player.quest_learned.push(what.to_string()),
            },
            ActKind::Craft => gui.acting.pending_craft_recipe = Some(what.to_string()),
            ActKind::Plant => gui.acting.pending_plant_seed = Some(what.to_string()),
            ActKind::PlantTower => {
                let towers = crate::gui::load_tower_configs(&humanity_core::storage::data_dir());
                let Some(tower) = towers.iter().find(|t| t.id == what) else {
                    self.miss(format!("no tower design called {what}"));
                    return;
                };
                let cups: Vec<String> = tower.plantings.iter().flat_map(|p| std::iter::repeat(p.plant.clone()).take(p.slots.max(1) as usize)).collect();
                gui.acting.pending_plant_tower = Some((tower.id.clone(), cups));
            }
            ActKind::Compost => gui.acting.pending_compost = true,
            ActKind::Store if what.is_empty() => {
                // The day's harvest, all of it: a day with none is no miss.
                let items: Vec<String> = self.garden.keys().filter(|i| pack.get(*i).copied().unwrap_or(0) > 0).cloned().collect();
                for item in items {
                    if store_in(world, data, gui, &item, into) {
                        self.pending.push(Pending::Stored { before: pack[&item], item });
                    } else {
                        self.miss(format!("no home storage called {into}"));
                    }
                }
            }
            ActKind::Store => {
                if !store_in(world, data, gui, what, into) {
                    self.miss(format!("nothing to store ({what}) or no home storage called {into}"));
                    return;
                }
                self.pending.push(Pending::Stored { item: what.to_string(), before: pack.get(what).copied().unwrap_or(0) });
            }
        }
        if !matches!(kind, ActKind::Drink | ActKind::Eat | ActKind::Sleep | ActKind::Rest) {
            let asked = if what.is_empty() { act_word(kind).to_string() } else { format!("{} {what}", act_word(kind)) };
            *self.log.asked.entry(asked).or_default() += 1;
        }
    }

    /// The first food of the routine's list that `pack` holds more of than the garden gave.
    fn filling(&self, pack: &BTreeMap<String, u32>) -> Option<String> {
        let own = |f: &String| pack.get(f).copied().unwrap_or(0) > self.garden.get(f).copied().unwrap_or(0);
        self.routine.foods.iter().find(|f| own(f)).cloned()
    }

    /// The filling food after the garden's own. With none the garden's was the meal.
    fn rest_of_meal(&mut self, world: &hecs::World, gui: &mut GuiState) {
        let pack = pack_counts(world);
        let Some(item) = self.filling(&pack) else { return };
        gui.acting.pending_consume_item = Some(item.clone());
        self.pending.push(Pending::Check { kind: ActKind::Eat, before: pack[&item], item, from_garden: false, rest: true });
    }

    /// Eat or drink the first carried item from the routine's list (the harvest's produce first).
    fn consume(&mut self, world: &hecs::World, gui: &mut GuiState, kind: ActKind, before_fetch: &BTreeMap<String, u32>, harvested: bool, taken: Option<&str>) {
        let pack = pack_counts(world);
        let has = |id: &str| pack.get(id).copied().unwrap_or(0) > 0;
        if kind == ActKind::Eat && harvested {
            // What the harvest just put in the pack is the garden's (the one taken from storage is not).
            for (f, n) in &pack {
                let gained = n.saturating_sub(before_fetch.get(f).copied().unwrap_or(0) + u32::from(taken == Some(f.as_str())));
                if gained > 0 {
                    *self.garden.entry(f.clone()).or_default() += gained;
                    self.log.produce_harvested += gained;
                }
            }
        }
        let list = if kind == ActKind::Drink { &self.routine.drinks } else { &self.routine.foods };
        let garden_first = list.iter().find(|f| has(f) && self.garden.get(*f).copied().unwrap_or(0) > 0);
        let Some(item) = garden_first.or_else(|| list.iter().find(|f| has(f))).cloned() else {
            self.miss(format!("nothing to {} after fetching", act_word(kind)));
            return;
        };
        let from_garden = self.garden.get(&item).copied().unwrap_or(0) > 0;
        if kind == ActKind::Drink {
            gui.acting.pending_drink_item = Some(item.clone());
        } else {
            gui.acting.pending_consume_item = Some(item.clone());
        }
        let before = pack.get(&item).copied().unwrap_or(0);
        self.pending.push(Pending::Check { kind, item, before, from_garden, rest: false });
    }

    fn miss(&mut self, why: String) {
        *self.log.missed.entry(why).or_default() += 1;
    }
}

fn act_word(kind: ActKind) -> &'static str {
    match kind {
        ActKind::Drink => "drink",
        ActKind::Eat => "eat",
        ActKind::Sleep => "sleep",
        ActKind::Rest => "rest",
        ActKind::Accept => "accept",
        ActKind::View => "view",
        ActKind::Read => "read",
        ActKind::Craft => "craft",
        ActKind::Plant => "plant",
        ActKind::PlantTower => "plant tower",
        ActKind::Compost => "compost",
        ActKind::Store => "store",
    }
}

/// The home's local time in hours since the clock's start (the HUD's hour, `time::local_hour`,
/// counted on), and the hours in its day.
pub(crate) fn local_hours(data: &DataStore) -> (f64, f64) {
    let (elapsed, hpd) = data
        .get::<std::sync::Mutex<humanity_systems::time::GameTime>>("game_time")
        .and_then(|m| m.lock().ok().map(|g| (g.elapsed_seconds, g.hours_per_day)))
        .unwrap_or((0.0, humanity_systems::time::DEFAULT_HOURS_PER_DAY));
    let day_h = f64::from(hpd.max(1));
    let lon = humanity_systems::time::home_longitude_deg(data);
    (elapsed / humanity_systems::time::SECONDS_PER_HOUR + lon / 360.0 * day_h, day_h)
}

/// The acts due in the local time span (last, now], each with the local hour it fell at and its
/// place in `acts`.
pub(crate) fn due_between(acts: &[Act], day_h: f64, last: f64, now: f64) -> Vec<(f64, usize)> {
    let mut out = Vec::new();
    if !(now > last) {
        return out;
    }
    let mut day = (last / day_h).floor();
    while day * day_h <= now {
        for (i, a) in acts.iter().enumerate() {
            let at = day * day_h + a.hour;
            if at > last && at <= now {
                out.push((at, i));
            }
        }
        day += 1.0;
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

/// The player's backpack, item by item.
pub(crate) fn pack_counts(world: &hecs::World) -> BTreeMap<String, u32> {
    let mut out = BTreeMap::new();
    if let Some((_, (inv, _))) = world.query::<(hecs::Entity, (&Inventory, &Controllable))>().iter().next() {
        for s in inv.slots.iter().flatten() {
            *out.entry(s.item_id.clone()).or_default() += s.quantity;
        }
    }
    out
}

fn carried(world: &hecs::World, item: &str) -> u32 {
    world.query::<(hecs::Entity, (&Inventory, &Controllable))>().iter().next().map_or(0, |(_, (inv, _))| inv.count_item(item))
}

/// Litres of water carried in full vessels and tap-water items (data/containers/fluids.ron).
pub(crate) fn full_vessel_litres(world: &hecs::World, data: &DataStore) -> f64 {
    let Some(t) = data.get::<humanity_systems::fluids::FluidTable>("fluid_table") else { return 0.0 };
    let pack = pack_counts(world);
    let vessels: f64 = t.fillables.iter().filter(|f| f.fluid == "water").map(|f| f64::from(pack.get(&f.full).copied().unwrap_or(0)) * f64::from(f.litres)).sum();
    let tap: f64 = t.tap.keys().map(|id| f64::from(pack.get(id).copied().unwrap_or(0)) * f64::from(t.tap_litres(id).unwrap_or(0.0))).sum();
    vessels + tap
}

/// The water tank card's Fill for the empty bottles carried: the fullest tank holding enough
/// water for one, and the action's key (`fluids::card_actions`). None: no empty vessel carried, or
/// no tank with water.
fn fill_at_tank(world: &hecs::World, data: &DataStore) -> Option<(String, String)> {
    let t = data.get::<humanity_systems::fluids::FluidTable>("fluid_table")?;
    let pack = pack_counts(world);
    let vessel = t.fillables.iter().filter(|f| f.fluid == "water").find(|f| pack.get(&f.empty).copied().unwrap_or(0) > 0)?;
    let tank = world
        .query::<(hecs::Entity, (&WaterTank, &MachineInstanceId))>()
        .iter()
        .filter(|(_, (w, _))| w.liters >= vessel.litres)
        .max_by(|a, b| a.1 .0.liters.total_cmp(&b.1 .0.liters))
        .map(|(_, (_, id))| id.0.clone())?;
    Some((tank, format!("fill:{}", vessel.empty)))
}

/// Every ripe crop the Garden page's "Harvest N ready" would harvest: the last growth stage of its
/// plant, alive, with a share ready to pick (garden_mirror.rs reads them the same way).
pub(crate) fn ripe_crops(world: &hecs::World, data: &DataStore) -> Vec<u64> {
    use humanity_systems::farming;
    let plants = data.get::<farming::PlantRegistry>("plant_registry");
    let crops: Vec<(hecs::Entity, bool)> = world
        .query::<(hecs::Entity, &CropInstance)>()
        .iter()
        .map(|(e, c)| {
            let stages: Vec<&str> = plants
                .and_then(|r| r.get(&c.crop_def_id))
                .map(|d| d.stages())
                .unwrap_or_else(|| humanity_core::ecs::components::DEFAULT_GROWTH_STAGES.iter().copied().collect());
            let dead = c.growth_stage.as_str() == humanity_core::ecs::components::STAGE_DEAD;
            (e, !dead && stages.last().is_some_and(|l| *l == c.growth_stage.as_str()))
        })
        .collect();
    let ents: Vec<hecs::Entity> = crops.iter().map(|c| c.0).collect();
    let picking = farming::picking::GuiView::for_crops(world, data, &ents);
    crops.into_iter().filter(|(e, mature)| picking.ready(*e, *mature)).map(|(e, _)| e.to_bits().into()).collect()
}

/// The Avatar page's "Stash to" on every stack of `item` the backpack holds, into the
/// home-storage container labelled `into`, as the page sends it (inventory.rs: a removal from the
/// backpack worn and graded as the stack is, and the stack into the container at the age it had).
/// False when the backpack holds none or no container has that label.
fn store_in(world: &hecs::World, data: &DataStore, gui: &mut GuiState, item: &str, into: &str) -> bool {
    let containers = crate::gui::collect_containers(&gui.homes.places);
    let Some((target, _)) = containers.into_iter().find(|(_, label)| label == into) else { return false };
    let stacks: Vec<(u32, u32, u8, f64)> = world
        .query::<(&Inventory, &Controllable)>()
        .iter()
        .next()
        .map(|(inv, _)| inv.slots.iter().flatten().filter(|s| s.item_id == item).map(|s| (s.quantity, s.wear, s.quality, s.age_s)).collect())
        .unwrap_or_default();
    if stacks.is_empty() {
        return false;
    }
    let name = data
        .get::<humanity_systems::inventory::ItemRegistry>("item_registry")
        .and_then(|r| r.items.get(item))
        .map_or_else(|| item.to_string(), |d| d.name.clone());
    for (qty, wear, quality, age_s) in stacks {
        gui.acting.pending_inventory_transfers.push(humanity_systems::inventory::TransferOp { item_id: item.to_string(), qty, add: false, wear, quality, age_s });
        gui.build.placed_items.push(humanity_systems::inventory::placed::PlacedItem { key: item.to_string(), name: name.clone(), qty, container: target.clone(), wear, quality, age_s });
    }
    true
}

/// "Take to backpack" on one of the first food in `foods` home storage holds, as the Inventory
/// page sends it (a transfer into the backpack, the stack in storage one smaller, where it came
/// from kept for an overflow's return). The food asked for; None when storage holds none of them.
fn take_from_storage(gui: &mut GuiState, foods: &[String]) -> Option<String> {
    let idx = foods.iter().find_map(|f| gui.build.placed_items.iter().position(|p| &p.key == f && p.qty > 0))?;
    let mut one = gui.build.placed_items[idx].clone();
    one.qty = 1;
    gui.acting.pending_inventory_transfers.push(humanity_systems::inventory::TransferOp {
        item_id: one.key.clone(),
        qty: 1,
        add: true,
        wear: one.wear,
        quality: one.quality,
        age_s: one.age_s,
    });
    let item = one.key.clone();
    gui.acting.pending_take_origins.push(one);
    if gui.build.placed_items[idx].qty <= 1 {
        gui.build.placed_items.remove(idx);
    } else {
        gui.build.placed_items[idx].qty -= 1;
    }
    Some(item)
}

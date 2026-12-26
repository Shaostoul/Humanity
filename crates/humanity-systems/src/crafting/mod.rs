//! Crafting system — recipe validation, crafting queue, and output production.
//!
//! Recipes loaded from `data/recipes.csv`.
//! Inputs/outputs use pipe-separated `item_id:quantity` format.

/// What each automated machine is doing, as facts: the Your home page's lines (companion play
/// rung 1), and the English factory lines made from them.
pub mod auto_lines;
pub mod away;
#[cfg(test)]
mod away_tests;
pub mod home_store;
#[cfg(test)]
mod home_store_tests;
pub mod losses;
#[cfg(test)]
mod machine_inputs_tests;
pub mod quality;
pub mod tools;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;
use crate::inventory::containers;
use crate::inventory::Inventory;
use crate::words;

/// A crafting recipe: a row of recipes.csv, or one worked out from a table: the refinery's
/// (`crate::refining`), a printer's (`crate::printing`), the recycler's (`crate::recycling`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Recipe {
    /// Unique recipe ID.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Required inputs: (item_id, quantity).
    pub inputs: Vec<(String, u32)>,
    /// Produced outputs: (item_id, quantity).
    pub outputs: Vec<(String, u32)>,
    /// Parts of a whole item it also makes, each under 1: the 0.16 g of gold in five lumps of ore. They
    /// are kept until they make a whole one (`refining::goods_of`).
    #[serde(default)]
    pub parts: Vec<(String, f64)>,
    /// What it is for: the first thing its line names, which a machine's keep target counts. Read it
    /// through [`Recipe::product`].
    #[serde(default)]
    pub first: String,
    /// Seconds to complete crafting.
    pub craft_time: f32,
    /// Required workstation type (None = hand-craftable).
    pub required_station: Option<String>,
    /// Skill whose XP this recipe grants on completion (None = no skill trained).
    /// Canonical skill id from data/skills/skills.csv (recipe_skill_lint enforces).
    pub skill_required: Option<String>,
    /// Minimum level of `skill_required` to craft (0 = none). Also scales the XP
    /// reward so harder recipes grant more.
    pub skill_level: u32,
    /// The recipes.csv category ("construction", "cooking", ...).
    #[serde(default)]
    pub category: String,
    /// Hand tools a manual craft needs in the backpack, not consumed but worn
    /// (2026-09-26, data/crafting/tools.ron via `RecipeRegistry::with_tools`).
    #[serde(default)]
    pub tools: Vec<String>,
    /// Of `tools`, those kept at home (a canner): the craft takes one from the
    /// home's storage too, where that storage counts (tools.ron `at_home`).
    #[serde(default)]
    pub tools_at_home: Vec<String>,
    /// What it does, in a line (recipes.csv `description`).
    #[serde(default)]
    pub description: String,
    /// Not a craft of its own but a machine's choice of these: it runs the first whose inputs are on
    /// hand (the refinery takes whichever rock there is). Empty for every ordinary recipe.
    #[serde(default)]
    pub one_of: Vec<String>,
    /// What a machine on `one_of` says it waits for ("Asteroid Rock").
    #[serde(default)]
    pub one_of_words: String,
    /// Only a machine makes it (a print): the Workshop page puts it on the machine's list, and nobody
    /// crafts it by hand.
    #[serde(default)]
    pub by_machine: bool,
}

impl Recipe {
    /// Does a machine on it only work through its list (a printer with nothing to keep in stock)?
    pub fn to_order(&self) -> bool {
        self.by_machine && self.outputs.is_empty()
    }

    /// Is it something taken apart (`crate::recycling`)? It makes nothing anybody goes without, so a list of
    /// what can be made or stocked up on leaves it out.
    pub fn takes_apart(&self) -> bool {
        self.category == crate::recycling::CATEGORY
    }

    /// Does it take a whole thing apart, not scrap? Then no machine is ever set to it, or it would eat every
    /// one there is: it goes on the machine's list, so many at a time.
    pub fn takes_a_whole_thing_apart(&self) -> bool {
        self.takes_apart() && self.inputs.iter().any(|(id, _)| !humanity_core::amount::in_grams(id))
    }

    /// What it is for: gold for Smelt Gold, whose five lumps of ore give 0.16 g of it and 37 kg of slag.
    /// A recipe the game works out names no first thing, and is for the first of its outputs.
    pub fn product(&self) -> Option<&str> {
        if self.first.is_empty() { self.outputs.first().map(|(id, _)| id.as_str()) } else { Some(&self.first) }
    }

    /// The first id a line of ingredients or products names.
    pub fn first_of(line: &str) -> String {
        line.split(['|', ':']).next().unwrap_or("").trim().to_string()
    }

    /// What a recipe makes, from the same pipe-separated list as its ingredients: whole things, and the
    /// part under one of any amount written with decimals ("gold_beads_g:0.16").
    pub fn parse_outputs(s: &str) -> (Vec<(String, u32)>, Vec<(String, f64)>) {
        let (mut whole, mut parts) = (Vec::new(), Vec::new());
        for pair in s.split('|') {
            let (id, qty) = pair.split_once(':').map_or((pair.trim(), "1"), |(i, q)| (i.trim(), q.trim()));
            if id.is_empty() {
                continue;
            }
            let n = qty.parse::<f64>().ok().filter(|n| *n > 0.0 && *n <= f64::from(u32::MAX)).unwrap_or_else(|| {
                log::warn!("recipes: {id}'s amount {qty:?} is not a number above 0, so 1 is used");
                1.0
            });
            if n >= 1.0 {
                whole.push((id.to_string(), n.floor() as u32));
            }
            if n.fract() > 0.0 {
                parts.push((id.to_string(), n.fract()));
            }
        }
        (whole, parts)
    }

    /// Parse pipe-separated ingredient string like "iron_ore:2|coal:1".
    pub fn parse_ingredients(s: &str) -> Vec<(String, u32)> {
        if s.is_empty() {
            return Vec::new();
        }
        s.split('|')
            .filter_map(|pair| {
                let mut parts = pair.splitn(2, ':');
                let id = parts.next()?.trim().to_string();
                let written = parts.next().map(str::trim);
                let qty = written.map_or(1, |q| {
                    q.parse::<u32>().unwrap_or_else(|_| {
                        log::warn!("recipes: {id}'s amount {q:?} is not a whole number, so 1 is used");
                        1
                    })
                });
                if id.is_empty() {
                    None
                } else {
                    Some((id, qty))
                }
            })
            .collect()
    }
}

/// Registry of all recipes, keyed by recipe ID.
#[derive(Debug, Clone, Default)]
pub struct RecipeRegistry {
    pub recipes: HashMap<String, Recipe>,
    /// Recipes a changed setting took away, and the one a batch already under way finishes as
    /// (`refining::RockBook::put_in`).
    pub became: HashMap<String, String>,
    /// The recipes worked out from a table and not listed in recipes.csv, in the order they are shown
    /// (`work_out`).
    pub worked_out: Vec<String>,
    /// What the recipes asked for as they were written, where the pace changed it (`ask_for`).
    pub written: HashMap<String, Vec<(String, u32)>>,
}

impl RecipeRegistry {
    /// Add recipes worked out from a table. One the file already lists under the same id stays the
    /// file's: somebody wrote it there on purpose.
    pub fn work_out(&mut self, recipes: Vec<Recipe>) {
        for r in recipes {
            if !self.recipes.contains_key(&r.id) {
                self.worked_out.push(r.id.clone());
                self.recipes.insert(r.id.clone(), r);
            }
        }
    }

    /// Change what recipes ask for: `asked` gives a recipe's new inputs, or None to leave it
    /// (`feedstock::Forms::asked`).
    pub fn ask_for(&mut self, asked: impl Fn(&Recipe) -> Option<Vec<(String, u32)>>) {
        for r in self.recipes.values_mut() {
            if let Some(inputs) = asked(r) {
                self.written.insert(r.id.clone(), std::mem::replace(&mut r.inputs, inputs));
            }
        }
    }

    /// Take out every worked-out recipe and put back what the others asked for as they were written, to
    /// work them out again.
    pub fn forget_worked_out(&mut self) {
        for (id, inputs) in self.written.drain() {
            if let Some(r) = self.recipes.get_mut(&id) {
                r.inputs = inputs;
            }
        }
        for id in self.worked_out.drain(..) {
            self.recipes.remove(&id);
        }
        self.became.clear();
    }

    /// The recipe a batch under way (or a machine's setting) is on, or the one it became.
    pub fn running(&self, id: &str) -> Option<&Recipe> {
        self.recipes.get(id).or_else(|| self.recipes.get(self.became.get(id)?))
    }

    /// What a machine set to the recipe `id` may start: the recipe, or each of a choice's in order.
    pub fn choices(&self, id: &str) -> Vec<&Recipe> {
        match self.running(id) {
            Some(r) if !r.one_of.is_empty() => r.one_of.iter().filter_map(|o| self.recipes.get(o)).collect(),
            Some(r) => vec![r],
            None => Vec::new(),
        }
    }

    /// Find all recipes that can produce a given item.
    pub fn recipes_producing(&self, item_id: &str) -> Vec<&Recipe> {
        self.recipes
            .values()
            .filter(|r| r.outputs.iter().any(|(id, _)| id == item_id))
            .collect()
    }

    /// Find all recipes usable at a given workstation.
    pub fn recipes_for_station(&self, station: &str) -> Vec<&Recipe> {
        self.recipes
            .values()
            .filter(|r| r.required_station.as_deref() == Some(station))
            .collect()
    }

    /// Find all hand-craftable recipes (no station required).
    pub fn hand_craftable(&self) -> Vec<&Recipe> {
        self.recipes
            .values()
            .filter(|r| r.required_station.is_none())
            .collect()
    }

    /// Build the recipe registry from raw `recipes.csv` bytes.
    ///
    /// Uses the shared CSV loader (skips `#` comments, header-mapped, row-resilient).
    /// Inputs/outputs use the pipe-separated `item_id:qty` format handled by
    /// [`Recipe::parse_ingredients`]; an empty `station_required` becomes
    /// `None` (hand-craftable). This is the constructor the runtime calls to
    /// populate `DataStore["recipe_registry"]` — before v0.323 the CSV was loaded
    /// then discarded, so CraftingSystem found no recipes and could craft nothing.
    pub fn from_csv(data: &[u8]) -> Result<Self, String> {
        let rows: Vec<RecipeRow> = humanity_core::data_parse::parse_csv(data)?;
        let mut recipes = HashMap::new();
        for row in rows {
            let station = row.station_required.trim();
            let (outputs, parts) = Recipe::parse_outputs(&row.outputs);
            recipes.insert(
                row.id.clone(),
                Recipe {
                    id: row.id,
                    name: row.name,
                    inputs: Recipe::parse_ingredients(&row.inputs),
                    outputs,
                    parts,
                    first: Recipe::first_of(&row.outputs),
                    craft_time: row.craft_time_sec,
                    required_station: if station.is_empty() {
                        None
                    } else {
                        Some(station.to_string())
                    },
                    skill_required: {
                        let s = row.skill_required.trim();
                        if s.is_empty() {
                            None
                        } else {
                            Some(s.to_string())
                        }
                    },
                    skill_level: row.skill_level,
                    category: row.category,
                    description: row.description,
                    ..Recipe::default()
                },
            );
        }
        Ok(Self { recipes, ..Self::default() })
    }

    /// Give every recipe the hand tools `rules` say it needs.
    pub fn with_tools(mut self, rules: &tools::ToolRules) -> Self {
        for r in self.recipes.values_mut() {
            let station = r.required_station.clone().unwrap_or_default();
            r.tools = rules.tools_for(&r.id, &station, &r.category, &r.outputs);
            r.tools_at_home = rules.kept_at_home(&r.tools);
        }
        self
    }
}

/// One row of `recipes.csv`.
#[derive(Debug, Deserialize)]
struct RecipeRow {
    id: String,
    name: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    inputs: String,
    #[serde(default)]
    outputs: String,
    #[serde(default)]
    craft_time_sec: f32,
    #[serde(default)]
    station_required: String,
    #[serde(default)]
    skill_required: String,
    #[serde(default)]
    skill_level: u32,
    #[serde(default)]
    description: String,
}

#[cfg(test)]
mod recipe_registry_csv_tests {
    use super::*;

    #[test]
    fn from_csv_parses_recipes_ingredients_and_station() {
        let csv = b"id,name,category,inputs,outputs,craft_time_sec,station_required,skill_required\n\
                    smelt_iron,Smelt Iron,smelting,iron_ore_0:2|coal_0:1,iron_beads_g:5000,10,smelter_0,smithing\n\
                    carve_stick,Carve Stick,hand,,stick_0:1,1,,\n";
        let reg = RecipeRegistry::from_csv(csv).expect("parse");
        assert_eq!(reg.recipes.len(), 2);

        let smelt = reg.recipes.get("smelt_iron").expect("smelt present");
        assert_eq!(
            smelt.inputs,
            vec![("iron_ore_0".to_string(), 2), ("coal_0".to_string(), 1)]
        );
        assert_eq!(smelt.outputs, vec![("iron_beads_g".to_string(), 5000)]);
        assert!((smelt.craft_time - 10.0).abs() < 1e-6);
        assert_eq!(smelt.required_station.as_deref(), Some("smelter_0"));

        let carve = reg.recipes.get("carve_stick").expect("carve present");
        assert!(carve.inputs.is_empty());
        assert_eq!(carve.required_station, None, "empty station -> hand-craftable");
    }
}

#[cfg(test)]
mod crafting_end_to_end_tests {
    use super::*;
    use humanity_core::ecs::systems::System;
    use humanity_core::hot_reload::data_store::DataStore;
    use crate::inventory::{Inventory, ItemRegistry};

    /// A FINISHED CRAFT REPORTS EVERY UNIT IT MADE (2026-10-02), for quest
    /// Make objectives, in ONE event a kind of thing however many there are
    /// (ore-to-parts.md rung 1): a batch of 30 arrows is one event that counts
    /// 30. Red check, run: without the loop over the outputs in `credit_craft`
    /// the event list held only the craft_ key.
    #[test]
    fn a_finished_craft_reports_each_unit_it_made_for_quests() {
        let recipes = RecipeRegistry::from_csv(include_bytes!(concat!(
            env!("HUMANITY_REPO_ROOT"),
            "/data/recipes.csv"
        )))
        .expect("recipes.csv parses");
        let mut data = DataStore::new();
        data.insert("quest_events", crate::quests::QuestEvents::default());
        CraftingSystem::credit_craft(&data, recipes.recipes.get("smelt_iron_graphite").expect("graphite smelt ships"), None);
        let smelt = &recipes.recipes["smelt_iron_graphite"];
        let mut want = vec![("craft_smelt_iron_graphite".to_string(), 1)];
        want.extend(smelt.outputs.iter().map(|(id, n)| (crate::quests::make_event_key(id), *n)));
        assert_eq!(crate::quests::take_events(&data), want, "the recipe, then one event an output, with its count");

        let arrows = recipes.recipes.get("craft_arrows_batch").expect("arrow batch ships");
        let per_batch = arrows.outputs.iter().find(|(id, _)| id == "arrow_0").map(|(_, q)| *q).expect("makes arrows");
        CraftingSystem::credit_craft(&data, arrows, None);
        assert!(per_batch > 1, "the batch makes several");
        let said = crate::quests::take_events(&data);
        assert_eq!(said[..2], [("craft_craft_arrows_batch".to_string(), 1), ("make_arrow_0".to_string(), per_batch)], "the arrows, then their sawdust: {said:?}");
    }

    #[test]
    fn real_recipes_load_and_a_timed_craft_produces_output() {
        // Loads the SHIPPED data files (compile-time embedded -> hermetic + CI-safe)
        // and drives the full crafting loop end to end: request -> consume inputs
        // -> timed completion -> output lands in inventory. This is the exact path
        // that silently no-op'd before the registries were wired into the runtime
        // DataStore (v0.323) — recipe_registry was always None, so nothing crafted.
        let items = ItemRegistry::from_csv(include_bytes!(concat!(
            env!("HUMANITY_REPO_ROOT"),
            "/data/items.csv"
        )))
        .expect("items.csv parses");
        let recipes = RecipeRegistry::from_csv(include_bytes!(concat!(
            env!("HUMANITY_REPO_ROOT"),
            "/data/recipes.csv"
        )))
        .expect("recipes.csv parses");
        assert!(!items.items.is_empty(), "items registry empty");
        assert!(recipes.recipes.len() > 50, "too few recipes parsed from real data");

        // smelt_iron: 8 kg of ore and 1 kg of coal make 5 kg of iron (timed 10s).
        let recipe = recipes.recipes.get("smelt_iron").expect("smelt_iron present");
        assert_eq!(
            recipe.inputs,
            vec![("iron_ore_0".to_string(), 2), ("coal_0".to_string(), 1)]
        );
        assert_eq!(
            recipe.outputs,
            vec![("iron_beads_g".to_string(), 5000), ("slag_g".to_string(), 1400)],
            "5 kg of iron and its slag (2026-09-26, in grams since 2026-12-22)"
        );
        assert!(recipe.craft_time > 0.0, "smelt_iron should be a timed craft");

        let mut data = DataStore::new();
        data.insert("item_registry", items);
        data.insert("recipe_registry", recipes);

        let mut world = hecs::World::new();
        let mut inv = Inventory::new(16);
        inv.add_item("iron_ore_0", 2, 99);
        inv.add_item("coal_0", 1, 99);
        let entity = world.spawn((inv,));

        let mut sys = CraftingSystem::new();
        sys.request_craft("smelt_iron".to_string(), entity);

        // Tick past the 10s craft_time (dt=1s): the first tick consumes inputs and
        // queues the timed craft; later ticks drain the timer to completion.
        for _ in 0..20 {
            sys.tick(&mut world, 1.0, &data);
        }

        let inv = world.get::<&Inventory>(entity).expect("entity has Inventory");
        assert!(
            inv.has_item("iron_beads_g", 5000),
            "timed craft did not produce its iron — crafting loop is broken"
        );
        assert_eq!(inv.count_item("iron_ore_0"), 0, "iron_ore inputs not consumed");
        assert_eq!(inv.count_item("coal_0"), 0, "coal input not consumed");
    }
}

#[cfg(test)]
mod crafting_bridge_tests {
    use super::*;
    use humanity_core::ecs::components::Controllable;
    use humanity_core::ecs::systems::System;
    use humanity_core::hot_reload::data_store::DataStore;
    use crate::inventory::{Inventory, ItemRegistry};

    /// Full GUI->ECS loop: the dev "stock all materials" flag provisions the player
    /// with every recipe input, then a `craft_request` (what the Craft button writes
    /// via the main-loop bridge) drives a real consume/produce on the player's actual
    /// inventory.
    #[test]
    fn dev_stock_then_gui_craft_request_runs_the_full_loop() {
        let items = ItemRegistry::from_csv(include_bytes!(concat!(
            env!("HUMANITY_REPO_ROOT"),
            "/data/items.csv"
        )))
        .expect("items.csv");
        let recipes = RecipeRegistry::from_csv(include_bytes!(concat!(
            env!("HUMANITY_REPO_ROOT"),
            "/data/recipes.csv"
        )))
        .expect("recipes.csv");

        let mut data = DataStore::new();
        data.insert("item_registry", items);
        data.insert("recipe_registry", recipes);
        data.insert("cheat_stock_materials", std::sync::Mutex::new(true));
        data.insert("craft_request", std::sync::Mutex::new(Option::<String>::None));

        // The CraftingSystem looks for a Controllable + Inventory entity (the player).
        let mut world = hecs::World::new();
        let entity = world.spawn((Inventory::new(64), Controllable));
        let mut sys = CraftingSystem::new();

        // Tick 1: the one-shot dev flag stocks the player with raw materials.
        sys.tick(&mut world, 1.0, &data);
        let ore_after_stock = {
            let inv = world.get::<&Inventory>(entity).expect("inv");
            assert!(inv.has_item("iron_ore_0", 2), "dev-stock provisioned iron ore (a raw)");
            // coal_0 is an INTERMEDIATE (it is some recipe's output), so its presence
            // proves dev-stock provisions every input, not just the raws — without it
            // smelt_iron (iron_ore_0 + coal_0) would not be craftable in one click.
            assert!(inv.has_item("coal_0", 1), "dev-stock provisioned coal (an intermediate)");
            inv.count_item("iron_ore_0")
        };
        // Dev flag is one-shot (consumed).
        assert!(
            !*data
                .get::<std::sync::Mutex<bool>>("cheat_stock_materials")
                .unwrap()
                .lock()
                .unwrap(),
            "dev_stock flag should reset after firing"
        );

        // Request a craft via the GUI channel (what the Craft button writes).
        *data
            .get::<std::sync::Mutex<Option<String>>>("craft_request")
            .unwrap()
            .lock()
            .unwrap() = Some("smelt_iron".to_string());

        // Drive past the 10s craft timer.
        for _ in 0..20 {
            sys.tick(&mut world, 1.0, &data);
        }

        let inv = world.get::<&Inventory>(entity).expect("inv");
        assert!(
            inv.has_item("iron_beads_g", 5000),
            "GUI craft request did not produce its iron"
        );
        assert_eq!(
            inv.count_item("iron_ore_0"),
            ore_after_stock - 2,
            "smelt_iron should consume exactly 2 iron_ore from the player inventory"
        );
    }
}

/// A craft batch in flight, in its save form (2026-09-25). Lives here, not in
/// `persistence` (which is native-only), because this system also compiles
/// into the relay. Its inputs were consumed when it
/// STARTED, so dropping it at exit destroyed those materials; it is saved and
/// restored instead. The crafter is stored by what survives a restart: the
/// machine's instance id for an automatic machine batch, nothing for a
/// manual craft (the crafter is the player).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CraftSave {
    pub recipe_id: String,
    /// Game seconds until it completes.
    pub time_remaining: f32,
    /// An AutoRefine machine batch (outputs land in the home inventory).
    pub auto: bool,
    /// `MachineInstanceId` of the machine running it, for auto batches.
    #[serde(default)]
    pub machine_id: Option<String>,
    /// Factory pad pose (position, rotation xyzw) for vehicle outputs.
    #[serde(default)]
    pub pad: Option<([f32; 3], [f32; 4])>,
    /// How a hand-cooked dish will come out (cooking rung 1, 2026-11-21): decided when the craft
    /// started, from the heat and time chosen then, and kept through a save to its end.
    #[serde(default)]
    pub cook: Option<crate::cooking::CookResult>,
    /// How a preserving procedure will come out (preserving rung 1, 2026-11-21): decided when the
    /// craft started, from the method and time chosen then, and kept through a save to its end.
    #[serde(default)]
    pub preserve: Option<crate::preserving::PreserveResult>,
}

/// Put the save channels in the DataStore (lib.rs, at boot): craft batches
/// in flight both ways (2026-09-25; the CraftingSystem publishes its list
/// for the save and takes batches restored from one), and the time away
/// handed to the automated machines (2026-09-27, `away`).
pub fn register(store: &mut DataStore) {
    store.insert("active_crafts_export", std::sync::Mutex::new(Vec::<CraftSave>::new()));
    store.insert("restore_active_crafts", std::sync::Mutex::new(Option::<Vec<CraftSave>>::None));
    store.insert(away::AWAY_WORK, std::sync::Mutex::new(Option::<away::AwayWork>::None));
    // Hand-made goods the backpack cannot take, for home storage (BUG-147).
    home_store::register(store);
}

/// A craft in progress, tracked per-entity.
#[derive(Debug, Clone)]
pub struct ActiveCraft {
    /// Which recipe is being crafted.
    pub recipe_id: String,
    /// Seconds remaining until completion.
    pub time_remaining: f32,
    /// Entity performing the craft.
    pub crafter: hecs::Entity,
    /// True for an AutoRefine MACHINE batch (v0.663): outputs always land in the
    /// HOME (player) inventory, keyed by this flag rather than a lookup on the
    /// crafter entity -- the machine may legitimately be despawned mid-batch
    /// (load_world despawns + respawns every HomeMachine), and the batch's
    /// already-consumed inputs must still come back as outputs.
    pub auto: bool,
    /// The crafter's world pose captured when the batch STARTED (economy Phase 2
    /// Stage 2, v0.679): the factory pad where vehicle-class outputs roll out.
    /// Captured at start for the same reason `auto` exists -- the machine may be
    /// despawned mid-batch, and the vehicle must still appear at its pad. None
    /// when the crafter had no Transform (pre-v0.679 menu-only machines).
    pub pad: Option<(glam::Vec3, glam::Quat)>,
    /// The machine's `MachineInstanceId`, for auto batches (2026-09-25). The
    /// ENTITY goes stale whenever the home's machines are respawned (world
    /// load does that, and so does a restart), so "is this machine busy" and
    /// the save both match on the id, which survives.
    pub machine_id: Option<String>,
    /// A finished craft whose outputs do not fit waits for room instead of
    /// being thrown away (2026-09-25); this marks that the player has been
    /// told once, so the notice does not repeat every tick.
    pub waiting_notified: bool,
    /// The craft's station lost power and the craft is paused (2026-09-26);
    /// marks that the player has been told once.
    pub pause_notified: bool,
    /// How a hand-cooked dish will come out (cooking rung 1, `cooking::start`); None for every
    /// craft that is not a dish.
    pub cook: Option<crate::cooking::CookResult>,
    /// How a preserving procedure will come out (preserving rung 1, `preserving::start`); None for
    /// every craft that is not one.
    pub preserve: Option<crate::preserving::PreserveResult>,
}

impl ActiveCraft {
    /// The save form (see CraftSave).
    pub fn to_save(&self) -> CraftSave {
        CraftSave {
            recipe_id: self.recipe_id.clone(),
            time_remaining: self.time_remaining,
            auto: self.auto,
            machine_id: self.machine_id.clone(),
            pad: self.pad.map(|(p, r)| (p.to_array(), r.to_array())),
            cook: self.cook.clone(),
            preserve: self.preserve.clone(),
        }
    }
}

/// How far in front of the crafter (machine or player) a finished vehicle rolls
/// out, and the spacing between pad lanes.
const PAD_OFFSET_M: f32 = 3.0;
const PAD_SPACING_M: f32 = 3.5;
/// How many pad lanes a factory has before the assembly line PAUSES (review fix,
/// v0.679): without an occupancy model every completion spawned at the identical
/// point, piling coincident permanent vehicles forever. When every lane holds a
/// vehicle, the auto arm refuses to START the next batch (inputs unconsumed) --
/// the same never-grind guarantee outputs_fit gives item recipes.
const MAX_PAD_LANES: u32 = 12;

/// Request to start crafting — queued for the system to validate and begin.
#[derive(Debug, Clone)]
pub struct CraftRequest {
    /// Recipe to craft.
    pub recipe_id: String,
    /// Entity with the inventory to consume from / produce into.
    pub crafter: hecs::Entity,
}

/// Manages recipe validation, input consumption, and output production.
pub struct CraftingSystem {
    /// Pending craft requests to validate next tick.
    pending_requests: Vec<CraftRequest>,
    /// Active crafts being timed.
    active_crafts: Vec<ActiveCraft>,
    /// The random spread in a hand-made item's grade, drawn from the run's seed when it set one
    /// (BUG-333, `sim_seed::Stream`).
    draws: crate::sim_seed::Stream,
}

impl CraftingSystem {
    pub fn new() -> Self {
        Self {
            pending_requests: Vec::new(),
            active_crafts: Vec::new(),
            draws: crate::sim_seed::Stream::new(crate::sim_seed::CRAFTING),
        }
    }

    /// Queue a craft request for validation on the next tick.
    pub fn request_craft(&mut self, recipe_id: String, crafter: hecs::Entity) {
        self.pending_requests.push(CraftRequest { recipe_id, crafter });
    }

    /// Where each input of a hand craft comes from (BUG-147): the backpack
    /// first, then the home's storage where the player can reach it, then,
    /// for a measure of tap water (2026-09-26), the home's tanks. `tap` is
    /// how many units the tanks can supply. Any `short` > 0 refuses the craft.
    fn plan_inputs(
        inventory: &Inventory,
        recipe: &Recipe,
        store: &home_store::HomeStore,
        tap: impl Fn(&str) -> u32,
    ) -> Vec<(String, home_store::Draw)> {
        recipe
            .inputs
            .iter()
            .map(|(id, qty)| (id.clone(), home_store::Draw::of(*qty, inventory.count_item(id), store.count(id), tap(id))))
            .collect()
    }

    /// Spend a hand craft's inputs as planned: from the backpack, then home
    /// storage (the main loop takes that out of the placed containers after
    /// the tick). Returns the litres of tap water owed; the caller draws them
    /// from the tanks.
    fn consume_inputs(
        inventory: &mut Inventory,
        plan: &[(String, home_store::Draw)],
        store: &home_store::HomeStore,
        fluids: Option<&crate::fluids::FluidTable>,
    ) -> f32 {
        let mut owed = 0.0;
        for (id, draw) in plan {
            if draw.pack > 0 {
                inventory.remove_item(id, draw.pack);
            }
            store.take(id, draw.home);
            if let Some(l) = fluids.and_then(|t| t.tap_litres(id)) {
                owed += draw.tap as f32 * l;
            }
        }
        owed
    }

    /// The grade a hand craft of `recipe` by `crafter` comes out at (0 when no
    /// grades are loaded): the crafter's level in the recipe's skill against
    /// that skill's max level, plus manufacturing.ron's random spread, drawn from `rng` (the
    /// system's stream, from the run's seed when it set one: BUG-333).
    fn craft_quality(world: &hecs::World, data: &DataStore, recipe: &Recipe, crafter: hecs::Entity, rng: &mut rand::rngs::StdRng) -> u8 {
        use rand::RngExt;
        let Some(levels) = data.get::<quality::QualityLevels>("quality_levels") else { return 0 };
        if levels.levels.is_empty() {
            return 0;
        }
        let (level, max) = match &recipe.skill_required {
            Some(skill) => (
                world
                    .get::<&crate::skills::PlayerSkills>(crafter)
                    .map(|s| s.level(skill))
                    .unwrap_or(1),
                data.get::<crate::skills::SkillRegistry>("skill_registry")
                    .and_then(|r| r.get(skill))
                    .map(|d| d.mastery_level())
                    .unwrap_or(1),
            ),
            None => (1, 1),
        };
        levels.grade_for(quality::score(quality::skill_factor(level, max), rng.random::<f32>()))
    }

    /// What a sentence calls the machine or station type `kind`: the name of the item it is placed
    /// from ("grain_mill" is `grain_mill_0`), which the registry holds in the person's language,
    /// else its id with spaces.
    pub fn machine_words(kind: &str, items: Option<&crate::inventory::ItemRegistry>) -> String {
        items
            .and_then(|r| r.items.get(&format!("{kind}_0")))
            .map_or_else(|| kind.replace('_', " "), |d| d.name.to_lowercase())
    }

    /// Why the station type `machine_type` cannot work right now, or None when
    /// it can: an electric station (one with a power role) needs at least one
    /// of its machines powered. Stations with no power role always can.
    pub fn station_unpowered(world: &hecs::World, machine_type: &str) -> Option<String> {
        use humanity_core::ecs::components::{MachineType, PowerConsumer, WorksAs};
        let mut electric = false;
        for (mt, also, pc) in world.query::<(&MachineType, Option<&WorksAs>, &PowerConsumer)>().iter() {
            if mt.serves(also, machine_type) {
                if pc.enabled {
                    return None;
                }
                electric = true;
            }
        }
        electric.then(|| words::tf("crafting.station_no_power", &[("name", &machine_type.replace('_', " "))]))
    }

    /// The same question for the stations WHERE THE PLAYER IS (2026-09-27,
    /// the planet-build review): only the machines of `frame` count (None =
    /// the home; a planet build site otherwise), so a powered stove aboard
    /// the home does not power a craft at a stove built on Earth. A station
    /// built on a planet that is on no grid (`construction::wire_built_stations`
    /// gives it its loads but no power consumer) is electric and unpowered,
    /// and the reason says why.
    pub fn station_unpowered_at(
        world: &hecs::World,
        machine_type: &str,
        frame: Option<&crate::construction::PlanetSite>,
        items: Option<&crate::inventory::ItemRegistry>,
    ) -> Option<String> {
        use humanity_core::ecs::components::{MachineType, PowerConsumer, StationLoad, WorksAs};
        use crate::construction::{site::in_frame, PlanetSite};
        let (mut electric, mut off_grid) = (false, false);
        for (mt, also, pc, load, site) in world
            .query::<(&MachineType, Option<&WorksAs>, Option<&PowerConsumer>, Option<&StationLoad>, Option<&PlanetSite>)>()
            .iter()
        {
            if !mt.serves(also, machine_type) || !in_frame(site, frame) {
                continue;
            }
            match pc {
                Some(pc) if pc.enabled => return None,
                Some(_) => electric = true,
                None if load.is_some() => (electric, off_grid) = (true, true),
                None => {}
            }
        }
        let name = Self::machine_words(machine_type, items);
        electric.then(|| match frame {
            Some(_) if off_grid => words::tf("crafting.station_no_power_site", &[("name", &name)]),
            _ => words::tf("crafting.station_no_power", &[("name", &name)]),
        })
    }

    /// Every station of `frame` that would answer `station_unpowered_at`, in one pass over the machines. The game asks this
    /// every frame, and asking for each machine's stations one by one went over all the machines again each time: 1 ms a
    /// frame with 931 of them, 42 with 6,755 (measured 2026-12-25).
    pub fn unpowered_stations(world: &hecs::World, frame: Option<&crate::construction::PlanetSite>) -> std::collections::HashSet<String> {
        use humanity_core::ecs::components::{MachineType, PowerConsumer, StationLoad, WorksAs};
        use crate::construction::{site::in_frame, PlanetSite};
        let mut machines = world.query::<(&MachineType, Option<&WorksAs>, Option<&PowerConsumer>, Option<&StationLoad>, Option<&PlanetSite>)>();
        // Of each station: whether one of its machines has power, and whether one of them needs it.
        let mut stations: HashMap<&str, (bool, bool)> = HashMap::new();
        for (mt, also, pc, load, site) in machines.iter() {
            if !in_frame(site, frame) {
                continue;
            }
            for station in std::iter::once(&mt.0).chain(also.iter().flat_map(|w| &w.0)) {
                let s = stations.entry(station.as_str()).or_default();
                *s = (s.0 || pc.is_some_and(|p| p.enabled), s.1 || pc.is_some() || load.is_some());
            }
        }
        stations.into_iter().filter(|(_, (powered, electric))| *electric && !*powered).map(|(s, _)| s.to_string()).collect()
    }

    /// Litres of a recipe's outputs that would go in a backpack: everything
    /// but the vehicles the game rolls out as world vehicles.
    fn carried_output_volume(
        recipe: &Recipe,
        item_registry: Option<&crate::inventory::ItemRegistry>,
        vehicle_kits: Option<&crate::vehicles::VehicleKitRegistry>,
    ) -> f32 {
        recipe
            .outputs
            .iter()
            .filter(|(id, _)| !vehicle_kits.is_some_and(|k| k.get_vehicle(id).is_some()))
            .map(|(id, qty)| item_registry.map(|r| r.volume_for(id)).unwrap_or(0.0) * *qty as f32)
            .sum()
    }

    /// The recipe's outputs are bigger than the whole backpack, so making
    /// room in it can never help (a boat, a spacecraft pod): only home
    /// storage can take them. Returns the litres when so.
    fn too_big_for_backpack(
        inventory: &Inventory,
        recipe: &Recipe,
        item_registry: Option<&crate::inventory::ItemRegistry>,
        vehicle_kits: Option<&crate::vehicles::VehicleKitRegistry>,
    ) -> Option<f32> {
        let litres = Self::carried_output_volume(recipe, item_registry, vehicle_kits);
        (litres > inventory.volume_capacity_l && inventory.volume_capacity_l > 0.0).then_some(litres)
    }

    /// The one notice a finished hand craft posts while it waits because the
    /// backpack cannot take it and home storage is not where the player is
    /// (they walked off the ship, or became a guest whose home is put away).
    /// It says what will actually deliver it: room in the backpack only when
    /// room could ever be enough, and otherwise home storage, once the player
    /// is back at their home, with why it does not count here.
    fn waiting_notice(name: &str, too_big: Option<(f32, f32)>, not_here: Option<&str>) -> String {
        let whole = |l: f32| format!("{l:.0}");
        match (too_big, not_here) {
            (Some((litres, holds)), None) => {
                words::tf("crafting.waiting_too_big", &[("name", &name), ("litres", &whole(litres)), ("holds", &whole(holds))])
            }
            (Some((litres, holds)), Some(why)) => {
                words::tf("crafting.waiting_too_big_why", &[("name", &name), ("litres", &whole(litres)), ("holds", &whole(holds)), ("why", &why)])
            }
            (None, Some(why)) => words::tf("crafting.waiting_full_why", &[("name", &name), ("why", &why)]),
            (None, None) => words::tf("crafting.waiting_full", &[("name", &name)]),
        }
    }

    /// Would the recipe's outputs land WITHOUT overflow-loss? Conservative slot
    /// math (existing same-item stack headroom first, then free slots). Used by
    /// the AutoRefine arm so automation never grinds inputs into discarded
    /// outputs when the home inventory is full (adversarial review 2026-07-01);
    /// manual crafts use it too since 2026-09-25: a craft whose outputs cannot
    /// fit is refused before its inputs are spent (it used to go ahead and
    /// discard the overflow).
    fn outputs_fit(
        inventory: &Inventory,
        recipe: &Recipe,
        item_registry: Option<&crate::inventory::ItemRegistry>,
        vehicle_kits: Option<&crate::vehicles::VehicleKitRegistry>,
    ) -> bool {
        // Volume headroom (Stage A slice 2, v0.727): a batch only starts when
        // its outputs also fit by VOLUME, else an unattended auto-machine
        // becomes a grinder that consumes inputs and volume-overflows every
        // output. Inputs are consumed at start (freeing volume), but checking
        // outputs against CURRENT volume is the conservative, simple bound.
        let out_volume = Self::carried_output_volume(recipe, item_registry, vehicle_kits);
        if out_volume > 0.0
            && inventory.volume_current_l + out_volume > inventory.volume_capacity_l
        {
            return false;
        }
        let mut free_slots = inventory.slots.iter().filter(|s| s.is_none()).count() as u32;
        for (item_id, qty) in &recipe.outputs {
            // Vehicle-class outputs (economy Phase 2 Stage 2) roll out onto the
            // factory pad as world entities -- they never need an inventory slot,
            // so a full backpack must not stall the assembly line.
            if vehicle_kits.is_some_and(|k| k.get_vehicle(item_id).is_some()) {
                continue;
            }
            // An item with a volume is limited by VOLUME alone (checked above):
            // the backpack grows its slots for any volume-legal add since v0.735,
            // so counting slots here refused crafts that would have fit (found
            // 2026-09-25 when manual crafts started using this check). Slot
            // arithmetic is only for items without a volume, which the plain
            // add_item still places into fixed slots.
            if item_registry.map(|r| r.volume_for(item_id)).unwrap_or(0.0) > 0.0 {
                continue;
            }
            let max_stack = crate::inventory::stack_limit(item_registry, item_id);
            let headroom: u32 = inventory
                .slots
                .iter()
                .flatten()
                .filter(|s| s.item_id == *item_id)
                .map(|s| s.max_stack.min(max_stack).saturating_sub(s.quantity))
                .sum();
            if headroom >= *qty {
                continue;
            }
            let remaining = *qty - headroom;
            let per_slot = max_stack.max(1);
            let slots_needed = remaining.div_ceil(per_slot);
            if slots_needed > free_slots {
                return false;
            }
            free_slots -= slots_needed;
        }
        true
    }

    /// Produce recipe outputs into inventory, returning what did not fit as
    /// (item, quantity, grade) for the caller to send on or report.
    /// `quality` grades the durable outputs (items with a durability); the
    /// rest stay ungraded so materials never split by grade (2026-09-26).
    fn produce_outputs(
        inventory: &mut Inventory,
        recipe: &Recipe,
        item_registry: Option<&crate::inventory::ItemRegistry>,
        quality: u8,
        // A hand-cooked dish's state for its food (cooking::DishState's byte), 0 for none.
        food_state: u8,
    ) -> Vec<(String, u32, u8)> {
        let mut left = Vec::new();
        for (item_id, qty) in &recipe.outputs {
            let grade = if item_registry.map_or(false, |r| r.durability_for(item_id) > 0) {
                quality
            } else if food_state > 0 && crate::food::consume_kinds().contains_key(item_id) {
                food_state
            } else {
                0
            };
            let max_stack = crate::inventory::stack_limit(item_registry, item_id);
            // Volume-gated (Stage A slice 2) — outputs_fit pre-checks volume
            // at batch start, so overflow here means the pack filled mid-batch
            // or (BUG-147) the result is bound for home storage.
            let unit_vol = item_registry.map(|r| r.volume_for(item_id)).unwrap_or(0.0);
            let overflow = inventory.add_item_volume_gated_q(item_id, *qty, max_stack, unit_vol, grade);
            if overflow > 0 {
                left.push((item_id.clone(), overflow, grade));
            }
        }
        left
    }

    /// Award skill XP for a completed craft by pushing onto the shared
    /// "xp_grants" channel (drained by SkillSystem, which ticks last). Recipes
    /// with no `skill_required` train nothing. The reward scales with the
    /// recipe's `skill_level` so harder recipes grant more (a level-5 recipe =
    /// 35 XP, a level-1 = 15). No-ops cleanly if the channel/skill is absent.
    /// Post-craft hooks fired when a craft completes: award skill XP (#8a) and
    /// emit a quest-progress event (#8c) for any Craft objective tracking this
    /// recipe. Both no-op cleanly if their channel/skill is absent.
    fn on_craft_complete(data: &DataStore, recipe: &Recipe, graded: Option<f32>) {
        Self::credit_craft(data, recipe, graded);
        // Craft-complete thunk (v0.985): the workbench hammer lands.
        crate::push_sfx_event(data, "sfx.hammer", "audio/sfx/hammer.ogg");
    }

    /// The skill XP and quest event a completed craft earns, without the
    /// sound: a batch finished while the player was away (crafting::away)
    /// counts the same, but nobody was there to hear it.
    fn credit_craft(data: &DataStore, recipe: &Recipe, graded: Option<f32>) {
        // Skills rung 1: weighed by the recipe's difficulty against the crafter's level and by
        // the grade the hand craft came out at (skills::practice_weight, skills.md section 3).
        if let Some(skill) = &recipe.skill_required {
            // The recipe is the task (rung 2's variety): another recipe is something new.
            crate::skills::award_practice(data, skill, Some(&format!("craft.{}", recipe.id)), 10 + recipe.skill_level * 5, Some(recipe.skill_level), graded);
        }
        crate::quests::push_quest_event(data, format!("craft_{}", recipe.id));
        // How many of each were made, for Make objectives (2026-10-02): a quest
        // asking for 5 kg of iron counts it from either smelting recipe.
        for (item_id, qty) in &recipe.outputs {
            crate::quests::push_quest_events(data, crate::quests::make_event_key(item_id), *qty);
        }
    }

    /// Tech-unlock gate: does the crafter meet the recipe's `skill_level`?
    ///
    /// Recipes at **skill_level 0 or 1 are the free "starter tier"** — always
    /// craftable. Gating only begins at level 2. This is deliberate: a fresh
    /// player is level 0 in every skill and the ONLY way to earn a skill's XP is
    /// crafting that skill's recipes, so if level-1 recipes were gated, every
    /// skill with no level-0 recipe would be un-bootstrappable (a deadlock).
    /// Level-1 recipes bootstrap the skill; level 2+ recipes are the real unlocks.
    ///
    /// An entity WITHOUT a `PlayerSkills` component (e.g. an NPC/bot crafter) is
    /// never blocked — the gate applies to skilled actors (the player). This is
    /// the AUTHORITATIVE gate (enforced system-side, not just greyed in the GUI),
    /// so a bot or non-GUI path can't craft above its level.
    fn meets_skill_requirement(
        world: &hecs::World,
        crafter: hecs::Entity,
        recipe: &Recipe,
    ) -> bool {
        let skill = match &recipe.skill_required {
            Some(s) if recipe.skill_level > 1 => s,
            _ => return true,
        };
        match world.get::<&crate::skills::PlayerSkills>(crafter) {
            Ok(skills) => skills.level(skill) >= recipe.skill_level,
            Err(_) => true,
        }
    }
}

impl System for CraftingSystem {
    fn name(&self) -> &str {
        "CraftingSystem"
    }

    fn tick(&mut self, world: &mut hecs::World, dt: f32, data: &DataStore) {
        let recipe_registry = data.get::<RecipeRegistry>("recipe_registry");
        let item_registry = data.get::<crate::inventory::ItemRegistry>("item_registry");
        // Tap water (2026-09-26): which inputs the home tanks can supply.
        let fluids = data.get::<crate::fluids::FluidTable>("fluid_table");
        // Automated machines deliver into HOME STORAGE (2026-09-26): the main
        // loop files what lands on this channel into the Barn, where it shows
        // as crates. Absent (tests, headless) = the old path, the backpack.
        let to_storage = data.contains("home_stock_outputs");
        // Vehicle-class outputs (economy Phase 2 Stage 2): any output item the kit
        // registry resolves as an ASSEMBLED vehicle rolls out onto the factory pad
        // as a real world entity instead of landing in an inventory slot.
        let vehicle_kits =
            data.get::<crate::vehicles::VehicleKitRegistry>("vehicle_kit_registry");
        // Creative mode (default ON in early dev): crafting skips the input
        // requirement + consumption. Absent flag (tests) = survival = consume.
        let creative = data
            .get::<std::sync::Mutex<bool>>("creative_mode")
            .and_then(|m| m.lock().ok().map(|g| *g))
            .unwrap_or(false);

        // World rewind (review fix, v0.679): applying a save mid-batch rewinds
        // the inventory (materials restored) and despawns every Vehicle -- an
        // in-flight batch completing AFTER that would deliver on top of the
        // restored materials (duplication: the routine character-pick flow made
        // one batch of inputs into inputs + a rover). When the main loop applies
        // a save it raises this flag; dropping in-flight batches makes a rewind
        // behave exactly like an app restart (which never preserved them).
        let rewound = data
            .get::<std::sync::Mutex<bool>>("abort_active_crafts")
            .and_then(|m| m.lock().ok().map(|mut s| std::mem::replace(&mut *s, false)))
            .unwrap_or(false);
        if rewound && !self.active_crafts.is_empty() {
            log::info!(
                "World rewound: dropping {} in-flight craft batch(es) (save is authoritative)",
                self.active_crafts.len()
            );
            self.active_crafts.clear();
        }
        // Batches restored from a save (2026-09-25, save_load::resume_home).
        // AFTER the rewind drop above, so on a character select the saved
        // batches replace the live ones rather than being dropped with them.
        // The crafter entity is resolved further down, once the player is
        // known; until then it is a placeholder nothing compares against.
        let restored: Option<Vec<CraftSave>> = data
            .get::<std::sync::Mutex<Option<Vec<CraftSave>>>>("restore_active_crafts")
            .and_then(|m| m.lock().ok().and_then(|mut r| r.take()));

        // ── GUI / dev command channels (written by the main loop from GuiState). ──
        // Drain the command flags first — these read `data`, never `world`, so they
        // hold no ECS borrow.
        let do_stock = data
            .get::<std::sync::Mutex<bool>>("cheat_stock_materials")
            .and_then(|m| m.lock().ok().map(|mut s| std::mem::replace(&mut *s, false)))
            .unwrap_or(false);
        let requested = data
            .get::<std::sync::Mutex<Option<String>>>("craft_request")
            .and_then(|m| m.lock().ok().and_then(|mut s| s.take()));

        // Dev/creative provisioning: precompute one full stack of EVERY distinct recipe
        // input — raw materials AND intermediates alike — so that every recipe is
        // craftable in a single click, which is the whole point of "develop as if
        // everything is unlocked 100%". Stocking only the raws (inputs that are never
        // any recipe's output) would leave every recipe needing an intermediate
        // uncraftable until you first built that intermediate — e.g. smelt_iron needs
        // coal_0, which is itself a recipe output. Built here (reading
        // `recipe_registry`) BEFORE the &mut World borrow below.
        let inputs: Vec<String> = if do_stock {
            match recipe_registry {
                Some(recipes) => {
                    let mut v: Vec<String> = Vec::new();
                    for r in recipes.recipes.values().filter(|r| !r.takes_apart()) {
                        for (id, _) in &r.inputs {
                            if !v.iter().any(|x| x == id) {
                                v.push(id.clone());
                            }
                        }
                    }
                    v.sort();
                    v
                }
                None => Vec::new(),
            }
        } else {
            Vec::new()
        };

        // Single EXCLUSIVE &mut World pass: locate the player (the controllable entity
        // that owns an inventory) and dev-stock it in place. `query_mut` takes the
        // world mutably, so unlike `world.query(...).iter()` + `world.get::<&mut _>`
        // (whose shared borrow of the Inventory column stayed live, making the &mut get
        // fail) there is no runtime-borrow conflict with the `world.get` calls in the
        // pending-craft loop further down.
        let mut player: Option<hecs::Entity> = None;
        for (entity, (inv, _ctrl)) in
            world.query_mut::<(hecs::Entity, (&mut Inventory, &humanity_core::ecs::components::Controllable))>()
        {
            player = Some(entity);
            if do_stock {
                // Grow the inventory so the full material set fits in one pass (a
                // default 36-slot inventory can't hold all distinct inputs).
                let occupied = inv.slots.iter().filter(|s| s.is_some()).count();
                inv.ensure_slots(occupied + inputs.len());
                for id in &inputs {
                    let max_stack = crate::inventory::stack_limit(item_registry, id);
                    inv.add_item(id, max_stack, max_stack);
                }
                log::info!("Dev: stocked {} material types for the player", inputs.len());
            }
            break; // only the first controllable player
        }

        if let Some(saved) = restored {
            // A manual craft's crafter is the player; an auto batch resolves
            // to its machine by id when that machine exists yet (the home's
            // machines spawn on world entry, after this first tick), else the
            // player stands in: completion keys auto outputs on the `auto`
            // flag and busy-checks on machine_id, so the stand-in is inert.
            let machines: std::collections::HashMap<String, hecs::Entity> = world
                .query::<(hecs::Entity, &humanity_core::ecs::components::MachineInstanceId)>()
                .iter()
                .map(|(e, id)| (id.0.clone(), e))
                .collect();
            if let Some(p) = player {
                for c in saved {
                    let crafter = c
                        .machine_id
                        .as_ref()
                        .and_then(|id| machines.get(id).copied())
                        .unwrap_or(p);
                    self.active_crafts.push(ActiveCraft {
                        recipe_id: c.recipe_id,
                        time_remaining: c.time_remaining,
                        crafter,
                        auto: c.auto,
                        pad: c.pad.map(|(pos, rot)| (glam::Vec3::from_array(pos), glam::Quat::from_array(rot))),
                        machine_id: c.machine_id,
                        waiting_notified: false,
                        pause_notified: false,
                        cook: c.cook,
                        preserve: c.preserve,
                    });
                }
            }
        }

        // The time away (offline progression, 2026-09-27): what the automated
        // machines made while the player was out, run once, as soon as the
        // home's machines exist, BEFORE this tick starts any batch of its own
        // (crafting::away). Needs home storage to file into, as a session does.
        // What it made is filed in home storage only after this tick, so the
        // machines start nothing more this tick: a keep target would not yet
        // see it.
        let mut ran_away = false;
        if to_storage {
            if let (Some(recipes), Some(p)) = (recipe_registry, player) {
                if away::machines_present(world) {
                    if let Some(work) = away::take(data) {
                        self.run_away(world, data, &work, p, recipes, item_registry, vehicle_kits, fluids);
                        ran_away = true;
                    }
                }
            }
        }

        // Craft request from the GUI: queue it for the player entity (the
        // pending-request loop below processes it this same tick).
        if let (Some(recipe_id), Some(entity)) = (requested, player) {
            self.request_craft(recipe_id, entity);
        }

        // ── AutoRefine machines (economy automation Phase 1, v0.663) ──
        // Each home machine carrying an AutoRefine marker (smelter -> smelt_iron,
        // workbench -> craft_hammer; data-driven from home.ron's `auto_recipe`)
        // continuously runs its recipe against HOME STORAGE: when the inputs are
        // in stock there and the machine has no craft already in flight, consume
        // the inputs now and queue a timed craft whose `crafter` is the MACHINE
        // entity (so multiple machines run concurrently); completion files the
        // outputs in home storage (`auto` flag).
        //
        // Never the player's backpack (BUG-150, 2026-10-04): in real life a
        // machine takes what is put into it or what is in the store it is fed
        // from, never what is in your pockets. It drew from the backpack first,
        // so the home's sawmill sawed the 10 logs "Dev: stock all materials" had
        // just put in the backpack before the player could build the raft that
        // needs 6 of them. The drone now unloads into home storage too
        // (`mining::deliver_haul`), so drone ore still feeds the smelter.
        // Deliberately bypasses the skill gate -- owning the machine IS the
        // unlock; the machine does the work, not the player's hands.
        //
        // Adversarial-review hardening (2026-07-01):
        // - Automation ALWAYS requires + consumes REAL inputs, even in creative
        //   mode. Creative's free-craft bypass is a per-click manual convenience;
        //   applied here it turned every auto machine into an unbounded item
        //   printer running from the title screen (flooding the persisted inventory
        //   and auto-firing XP/quest events). Automation exists to demonstrate
        //   material FLOW, so it uses real materials unconditionally.
        // - Each start re-validates against the NOW-current inventory right
        //   before consuming: without this, two machines sharing an input both
        //   passed the same pre-consumption snapshot and duplicated outputs from
        //   one batch of stock (consume_inputs ignores deficits).
        // - A batch only starts when its OUTPUTS also fit (`outputs_fit`):
        //   otherwise a full inventory became an unattended grinder, consuming
        //   inputs forever and overflow-discarding every output.
        // Live production status (v0.681, operator feedback: "assembling" with
        // no percentage or reason is useless): one honest line per auto machine,
        // decided once as facts (`auto_lines::AutoLine`: which machine, what it is doing), from
        // which every page that says it makes its own words.
        let mut statuses: Vec<auto_lines::AutoLine> = Vec::new();
        use auto_lines::{AutoLine, AutoState};
        if let (Some(recipes), Some(player_e), false) = (recipe_registry, player, ran_away) {
            // Home-storage stock (v0.737, operator field report: "there IS
            // iron in my inventory and/or garage"): the home's organize-layer
            // containers (the Barn's crates, garage bags, trunks, duffels).
            // lib.rs mirrors the placed-item counts into this shared map right
            // before the tick and drains whatever we consume from it back out
            // of the GUI containers right after. Since BUG-150 it is the ONLY
            // stock a machine draws on (with the tanks for tap water); absent
            // (headless) there is nothing to draw on and the machines wait.
            let home_stock = data
                .get::<std::sync::Mutex<std::collections::HashMap<String, u32>>>("home_stock");
            let home_count = |id: &str| -> u32 {
                home_stock
                    .as_ref()
                    .and_then(|m| m.lock().ok().map(|s| s.get(id).copied().unwrap_or(0)))
                    .unwrap_or(0)
            };
            // What a person put on each machine's list (home_actions::Act::Order): made before the
            // recipe it stands on.
            let lists = crate::home_actions::orders(data);
            let mut auto_starts: Vec<(hecs::Entity, String, Option<u32>, Option<String>)> = Vec::new();
            let real = crate::refining::at_the_real_speed(data);
            for (machine, (auto, inst, off, no_pipe)) in world
                .query::<(hecs::Entity, (
                    &humanity_core::ecs::components::AutoRefine,
                    Option<&humanity_core::ecs::components::MachineInstanceId>,
                    Option<&humanity_core::ecs::components::SwitchedOff>,
                    Option<&humanity_core::ecs::components::OffTheBeadPipe>,
                ))>()
                .iter()
            {
                let inst_id = inst.map(|i| i.0.as_str());
                if let Some(craft) = self.active_crafts.iter().find(|c| {
                    c.crafter == machine
                        || (inst_id.is_some() && c.machine_id.as_deref() == inst_id)
                }) {
                    // Mid-batch: report real progress.
                    if let Some(r) = recipes.running(&craft.recipe_id) {
                        let pct = if r.craft_time > 0.0 {
                            ((1.0 - craft.time_remaining / r.craft_time) * 100.0).clamp(0.0, 99.0)
                        } else {
                            99.0
                        };
                        let state = AutoState::Working { pct: pct.round() as u8 };
                        statuses.push(AutoLine { machine: inst_id.map(str::to_string), recipe: r.id.clone(), recipe_name: r.name.clone(), state });
                    }
                    continue;
                }
                // Switched off by its owner (companion play rung 2): a batch already under way
                // finishes above (its inputs are spent), and no new one starts.
                // At the real speed neither does one no bead pipe reaches.
                let still = if off.is_some() { Some(AutoState::SwitchedOff) } else { no_pipe.filter(|_| real).map(|_| AutoState::NoPipe) };
                if let Some(state) = still {
                    let recipe_name = recipes.running(&auto.recipe_id).map(|r| r.name.clone()).unwrap_or_default();
                    statuses.push(AutoLine { machine: inst_id.map(str::to_string), recipe: auto.recipe_id.clone(), recipe_name, state });
                    continue;
                }
                if recipes.running(&auto.recipe_id).is_some() {
                    auto_starts.push((machine, auto.recipe_id.clone(), auto.keep, inst_id.map(str::to_string)));
                } else {
                    let state = AutoState::UnknownRecipe;
                    statuses.push(AutoLine { machine: inst_id.map(str::to_string), recipe: auto.recipe_id.clone(), recipe_name: String::new(), state });
                }
            }
            for (machine, recipe_id, keep, inst_id) in auto_starts {
                // A machine with a choice (the refinery, and whichever rock there is) takes the first
                // it has everything for.
                let feed = containers::vessel_takes(world, data, machine);
                let have = |id: &str| {
                    containers::vessel_units(world, machine, id) + home_count(id) + fluids.map_or(0, |t| crate::fluids::tap_units(t, world, id))
                };
                let can = |r: &&Recipe| r.inputs.iter().all(|(id, qty)| have(id) >= *qty);
                let listed: Vec<&Recipe> = inst_id.as_ref().and_then(|id| lists.get(id)).into_iter().flatten().filter_map(|o| recipes.running(&o.recipe)).collect();
                let choices: Vec<&Recipe> = recipes.choices(&recipe_id).into_iter().filter(|r| !r.to_order()).collect();
                // The first thing on its list it has everything for, then what it stands on. With
                // nothing to start, it waits for the first on its list.
                let on_list = listed.iter().copied().find(can);
                let ready = on_list.or_else(|| choices.iter().copied().find(can));
                let Some(recipe) = ready.or(listed.first().copied()).or(choices.first().copied()).cloned() else {
                    // Nothing on its list, and it only works through that.
                    let recipe_name = recipes.running(&recipe_id).map(|r| r.name.clone()).unwrap_or_default();
                    statuses.push(AutoLine { machine: inst_id, recipe: recipe_id, recipe_name, state: AutoState::NothingListed });
                    continue;
                };
                let listed = on_list.is_some() || (ready.is_none() && !listed.is_empty());
                // Waiting, a choice speaks for all of it: "Refine Rock", waiting for "Asteroid Rock".
                let choice = recipes.recipes.get(&recipe_id).filter(|r| !r.one_of.is_empty() && ready.is_none() && !listed).cloned();
                // The number it keeps in stock is of what it stands on, never of its list.
                let keep = keep.filter(|_| !listed);
                // Authoritative check at consume time (not a stale snapshot):
                // inputs present AND output space available. Failures report WHY.
                let line = |state: AutoState| AutoLine { machine: inst_id.clone(), recipe: recipe.id.clone(), recipe_name: choice.as_ref().map_or_else(|| recipe.name.clone(), |c| c.name.clone()), state };
                let blocked: Option<AutoState> = match world.get::<&Inventory>(player_e) {
                    Ok(inv) => {
                        // First missing input, by name, with the shortfall.
                        // Counts the machine's own feed vessel (the refinery's
                        // drum of crude oil, 2026-10-20), home storage and, for
                        // tap water, the tanks: never the backpack (BUG-150),
                        // and the line says where the machine looks, so logs in
                        // the backpack beside an idle sawmill are never a mystery.
                        let missing = recipe.inputs.iter().find_map(|(id, qty)| {
                            let have = have(id);
                            (have < *qty).then(|| {
                                let name = choice
                                    .as_ref()
                                    .map(|c| c.one_of_words.clone())
                                    .or_else(|| item_registry.and_then(|r| r.items.get(id).map(|d| d.name.clone())))
                                    .unwrap_or_else(|| id.clone());
                                let in_drum = feed.as_ref().is_some_and(|f| f.takes(id));
                                AutoState::Waiting { item: id.clone(), name, short: qty - have, in_drum }
                            })
                        });
                        // Enough on hand (2026-09-26): the machine rests. On
                        // hand counts the backpack as well (counting is not
                        // taking): a mill rests while the player carries the
                        // flour its keep target asks for.
                        let stocked = keep.zip(recipe.product()).and_then(|(k, out)| {
                            (inv.count_item(out) + home_count(out) + Self::standing(world, out) >= k).then(|| {
                                let name = item_registry
                                    .and_then(|r| r.items.get(out).map(|d| d.name.clone()))
                                    .unwrap_or_else(|| out.to_string());
                                AutoState::Resting { item: out.to_string(), name, keep: k }
                            })
                        });
                        if let Some(m) = missing {
                            Some(m)
                        } else if let Some(s) = stocked {
                            Some(s)
                        } else if !to_storage && !Self::outputs_fit(&inv, &recipe, item_registry, vehicle_kits) {
                            Some(AutoState::InventoryFull)
                        } else {
                            None
                        }
                    }
                    Err(_) => Some(AutoState::NoHome),
                };
                if let Some(why) = blocked {
                    statuses.push(line(why));
                    continue;
                }
                // The machine's pose IS the factory pad for vehicle outputs;
                // captured now because the machine may despawn mid-batch.
                let pad = world
                    .get::<&humanity_core::ecs::components::Transform>(machine)
                    .ok()
                    .map(|t| (t.position, t.rotation));
                // Vehicle recipes also need a FREE pad lane before consuming
                // inputs (review fix, v0.679): a full lot pauses the line, the
                // same way a full inventory pauses an item recipe -- otherwise
                // the assembler grinds materials into coincident overlapping
                // vehicles forever.
                if Self::has_vehicle_output(&recipe, vehicle_kits) && !Self::room_for_vehicle(world, pad) {
                    statuses.push(line(AutoState::PadFull));
                    continue;
                }
                // Consume from the machine's own feed vessel first (2026-10-20:
                // the refinery draws the crude oil put into its drum), then
                // home storage (the map decrement is drained from the GUI's
                // placed containers by lib.rs right after this tick). The
                // backpack is never touched (BUG-150).
                let mut owed_l = 0.0_f32;
                for (id, qty) in &recipe.inputs {
                    let from_vessel = containers::take_from_vessel(world, machine, id, *qty);
                    let mut from_home = 0;
                    if let Some(m) = home_stock.as_ref() {
                        if let Ok(mut s) = m.lock() {
                            if let Some(c) = s.get_mut(id) {
                                from_home = (*c).min(qty - from_vessel);
                                *c -= from_home;
                            }
                        }
                    }
                    // What storage lacked of a measure of tap water comes
                    // from the tanks (2026-09-26).
                    if let Some(l) = fluids.and_then(|t| t.tap_litres(id)) {
                        owed_l += (qty - from_vessel - from_home) as f32 * l;
                    }
                }
                if owed_l > 0.0 {
                    crate::fluids::draw_from_tanks(world, owed_l);
                }
                statuses.push(line(AutoState::Starting));
                if let Some(id) = inst_id.as_ref().filter(|_| listed) {
                    crate::home_actions::order_started(data, id, &recipe.id);
                }
                let machine_id = world
                    .get::<&humanity_core::ecs::components::MachineInstanceId>(machine)
                    .ok()
                    .map(|i| i.0.clone());
                self.active_crafts.push(ActiveCraft {
                    recipe_id: recipe.id.clone(),
                    time_remaining: recipe.craft_time.max(0.01),
                    crafter: machine,
                    auto: true,
                    pad,
                    machine_id,
                    waiting_notified: false,
                    pause_notified: false,
                    cook: None,
                    preserve: None,
                });
            }
        }
        auto_lines::publish(data, statuses);

        // Process pending craft requests
        if let Some(recipes) = recipe_registry {
            let requests: Vec<_> = self.pending_requests.drain(..).collect();
            for request in requests {
                let recipe = match recipes.recipes.get(&request.recipe_id).filter(|r| r.one_of.is_empty() && !r.by_machine) {
                    Some(r) => r.clone(),
                    None => {
                        log::warn!("Unknown recipe: {}", request.recipe_id);
                        continue;
                    }
                };

                // Tech-unlock gate: skip if the crafter's skill is below the
                // recipe's required level (the GUI greys these out; this is the
                // authoritative enforcement for any path, incl. bots/NPCs).
                if !Self::meets_skill_requirement(world, request.crafter, &recipe) {
                    log::debug!(
                        "Skill too low to craft {} (needs {:?} Lv {})",
                        recipe.id,
                        recipe.skill_required,
                        recipe.skill_level
                    );
                    continue;
                }

                // Station gate (v0.749, ladder rung 6): a recipe that names a
                // required_station needs that machine PLACED in the home —
                // bread needs a stove, smelting needs a smelter, not a field.
                // The station id is item-style ("stove_0"); strip the suffix
                // to the machine type. Fail-OPEN when the placed-types set is
                // absent (headless tests, worlds without a home) and in
                // creative; AutoRefine machines ARE their station (auto path
                // untouched).
                if !creative {
                    if let Some(station) = recipe
                        .required_station
                        .as_deref()
                        .filter(|s| !s.is_empty() && *s != "none")
                    {
                        let machine_type = station.strip_suffix("_0").unwrap_or(station);
                        let placed_ok = data
                            .get::<std::sync::Mutex<std::collections::HashSet<String>>>(
                                "placed_machine_types",
                            )
                            .and_then(|m| m.lock().ok().map(|set| set.contains(machine_type)))
                            .unwrap_or(true);
                        if !placed_ok {
                            log::debug!(
                                "Cannot craft {}: no {} placed in the home",
                                recipe.id,
                                machine_type
                            );
                            continue;
                        }
                        // Power (2026-09-26): an electric station needs power.
                        // Stations with no electrical role (a workbench, a
                        // fire-fed furnace) are not asked. Only the stations
                        // where the player is count (2026-09-27): the home's
                        // aboard, a planet site's on its ground.
                        let here = data
                            .get::<std::sync::Mutex<crate::construction::StationsWhere>>("stations_where")
                            .and_then(|m| m.lock().ok().map(|w| w.clone()))
                            .unwrap_or_default();
                        let unpowered = here.frame().and_then(|f| Self::station_unpowered_at(world, machine_type, f, data.get::<crate::inventory::ItemRegistry>("item_registry")));
                        if let Some(reason) = unpowered {
                            // A reply to the craft the person pressed: shown at once, in the world
                            // or not (BUG-258, crate::notices).
                            crate::notices::reply(data, words::tf("crafting.refused", &[("name", &recipe.name), ("why", &reason)]));
                            continue;
                        }
                    }
                }

                let name_of = |id: &str| {
                    item_registry
                        .and_then(|r| r.items.get(id).map(|d| d.name.clone()))
                        .unwrap_or_else(|| id.to_string())
                };
                // What this craft says is a reply to the press that asked for it (BUG-258): shown
                // at once, before the person enters a world too (crate::notices).
                let notice = |msg: String| crate::notices::reply(data, msg);

                // Inputs (creative mode bypasses): the backpack first, then
                // the home's storage while the player is where it is, then
                // the tanks for tap water (BUG-147, crafting::home_store). The
                // home's tanks are as far away as its storage, so they count
                // where it does.
                let store = home_store::HomeStore::here(data);
                let plan = match world.get::<&Inventory>(request.crafter) {
                    _ if creative => Vec::new(),
                    Ok(inv) => Self::plan_inputs(&inv, &recipe, &store, |id| match (fluids, store.not_here) {
                        (Some(t), None) => crate::fluids::tap_units(t, world, id),
                        _ => 0,
                    }),
                    Err(_) => {
                        log::warn!("Craft request on entity without Inventory");
                        continue;
                    }
                };
                if !creative {
                    if let Some((id, draw)) = plan.iter().find(|(_, d)| d.short > 0) {
                        // Said plainly (BUG-147): the page greys the button,
                        // but a request can still arrive short (another path,
                        // or the stock changed this frame).
                        let held = if store.reachable() { words::t("crafting.held_both") } else { words::t("crafting.held_backpack") };
                        notice(match store.not_here {
                            None => words::tf("crafting.short_of", &[("name", &recipe.name), ("n", &humanity_core::amount::amount(id, draw.short)), ("item", &name_of(id)), ("held", &held)]),
                            Some(why) => words::tf("crafting.short_of_why", &[("name", &recipe.name), ("n", &humanity_core::amount::amount(id, draw.short)), ("item", &name_of(id)), ("held", &held), ("why", &why)]),
                        });
                        continue;
                    }
                }

                // Hand tools (2026-09-26): each must be in the backpack. Not
                // spent; worn by one use below. Creative mode skips it. A tool
                // kept at home (a canner, 2026-11-21) may instead be in the
                // home's storage, where that storage counts for this craft.
                if !creative {
                    let at_home = |t: &String| recipe.tools_at_home.contains(t) && store.count(t) > 0;
                    let lacking = world
                        .get::<&Inventory>(request.crafter)
                        .ok()
                        .and_then(|inv| recipe.tools.iter().find(|t| inv.count_item(t) == 0 && !at_home(t)).cloned());
                    if let Some(t) = lacking {
                        let (name, tool) = (&recipe.name, name_of(&t));
                        notice(if recipe.tools_at_home.contains(&t) {
                            words::tf("crafting.needs_tool_in_backpack_or_home", &[("name", name), ("tool", &tool)])
                        } else {
                            words::tf("crafting.needs_tool_in_backpack", &[("name", name), ("tool", &tool)])
                        });
                        continue;
                    }
                }

                // Room for the result BEFORE anything is spent (2026-09-25): a
                // manual craft whose outputs cannot fit the backpack is refused
                // with a notice, so its inputs are never consumed into nothing,
                // UNLESS the home's storage is here to take what the backpack
                // cannot (BUG-147: a boat or a spacecraft is never carried).
                // (A backpack that fills DURING a timed craft is covered at
                // completion: the finished craft waits for room, or goes to
                // storage.)
                let (fits, too_big) = world
                    .get::<&Inventory>(request.crafter)
                    .map(|inv| {
                        let big = Self::too_big_for_backpack(&inv, &recipe, item_registry, vehicle_kits);
                        (Self::outputs_fit(&inv, &recipe, item_registry, vehicle_kits), big.map(|l| (l, inv.volume_capacity_l)))
                    })
                    .unwrap_or((true, None));
                let to_home = store.takes_goods(data);
                if !fits && !to_home {
                    // Bigger than the whole backpack, making room is no help:
                    // say where it can be made instead (the review of BUG-147).
                    let (name, whole) = (&recipe.name, |l: f32| format!("{l:.0}"));
                    let msg = match (too_big, store.not_here) {
                        (Some((litres, holds)), None) => {
                            words::tf("crafting.makes_too_big", &[("name", name), ("litres", &whole(litres)), ("holds", &whole(holds))])
                        }
                        (Some((litres, holds)), Some(why)) => {
                            words::tf("crafting.makes_too_big_why", &[("name", name), ("litres", &whole(litres)), ("holds", &whole(holds)), ("why", &why)])
                        }
                        (None, None) => words::tf("crafting.no_room_for", &[("name", name)]),
                        (None, Some(why)) => words::tf("crafting.no_room_for_why", &[("name", name), ("why", &why)]),
                    };
                    notice(msg);
                    continue;
                }

                // Consume inputs immediately (skipped in creative mode).
                if !creative {
                    let owed = match world.get::<&mut Inventory>(request.crafter) {
                        Ok(mut inv) => Self::consume_inputs(&mut inv, &plan, &store, fluids),
                        Err(_) => 0.0,
                    };
                    if owed > 0.0 {
                        crate::fluids::draw_from_tanks(world, owed);
                    }
                    // Each tool loses one use; one that is used up breaks. A
                    // tool kept at home and used from storage is not worn yet
                    // (`wear_item` finds none in the backpack): rung 2 of
                    // docs/design/preserving.md.
                    if let Ok(mut inv) = world.get::<&mut Inventory>(request.crafter) {
                        for t in &recipe.tools {
                            let base = item_registry.map(|r| r.durability_for(t)).unwrap_or(0);
                            let levels = data.get::<quality::QualityLevels>("quality_levels");
                            if inv.wear_item(t, |q| levels.map_or(base, |l| l.durability(base, q))) {
                                notice(crate::recycling::worn_out(data, &mut inv, t));
                            }
                        }
                    }
                }

                // The crafter's pose is the pad for vehicle outputs (a manual
                // vehicle craft rolls out in front of the PLAYER).
                let pad = world
                    .get::<&humanity_core::ecs::components::Transform>(request.crafter)
                    .ok()
                    .map(|t| (t.position, t.rotation));

                // A dish (cooking rung 1, 2026-11-21): how it will come out, from the heat and
                // time the cooking card chose (or the station's pick in Simplified).
                let cook = crate::cooking::start(world, data, &recipe.id, recipe.skill_required.as_deref(), request.crafter);
                // A preserving procedure (preserving rung 1, 2026-11-21): how it will come out, from
                // the method and time the preserving card chose (or the station's pick in Simplified).
                let preserve = crate::preserving::start(data, &recipe.id);

                // If instant craft (time <= 0), produce outputs immediately
                if recipe.craft_time <= 0.0 {
                    Self::deliver_outputs(
                        world,
                        data,
                        &recipe,
                        request.crafter,
                        pad,
                        item_registry,
                        vehicle_kits,
                        false,
                        to_home,
                        crate::notices::reply,
                        self.draws.rng(data),
                        cook.as_ref(),
                        preserve.as_ref(),
                    );
                    log::debug!("Instant craft complete: {}", recipe.id);
                } else {
                    // Queue as active craft with timer
                    self.active_crafts.push(ActiveCraft {
                        recipe_id: recipe.id.clone(),
                        time_remaining: recipe.craft_time,
                        crafter: request.crafter,
                        auto: false,
                        pad,
                        machine_id: None,
                        waiting_notified: false,
                        pause_notified: false,
                        cook,
                        preserve,
                    });
                    log::debug!(
                        "Started crafting {} ({:.1}s)",
                        recipe.id,
                        recipe.craft_time
                    );
                }
            }
        } else {
            // No recipes loaded yet — keep requests for next tick
            if !self.pending_requests.is_empty() {
                log::debug!("Recipe registry not loaded, deferring {} craft requests", self.pending_requests.len());
            }
        }

        // Advance active crafts. Timers run on GAME time (v0.663): scaling by the
        // current time_scale means "accelerated for testing" speeds every craft,
        // not just the wall clock. Absent game_time (unit tests) = raw dt.
        let sdt = crate::time::scaled_dt(dt, data);
        // A craft whose station has no power holds (2026-09-26): its timer
        // stops until power returns, with one notice. An automated machine
        // holds when it is itself unpowered; a manual craft when no machine
        // of its station type is. Stations with no power role never hold.
        // An automated batch belongs to its machine by id, not by the entity
        // captured when it started: a restored batch, or one whose machine was
        // respawned, holds a stale entity (2026-09-26).
        let machines_by_id: std::collections::HashMap<String, hecs::Entity> = world
            .query::<(hecs::Entity, &humanity_core::ecs::components::MachineInstanceId)>()
            .iter()
            .map(|(e, id)| (id.0.clone(), e))
            .collect();
        let held: Vec<bool> = self
            .active_crafts
            .iter()
            .map(|c| {
                if c.auto {
                    let machine = c.machine_id.as_ref().and_then(|id| machines_by_id.get(id)).copied().unwrap_or(c.crafter);
                    world
                        .get::<&humanity_core::ecs::components::PowerConsumer>(machine)
                        .map(|pc| !pc.enabled)
                        .unwrap_or(false)
                } else {
                    recipe_registry
                        .and_then(|r| r.recipes.get(&c.recipe_id))
                        .and_then(|r| r.required_station.as_deref())
                        .map(|s| Self::station_unpowered(world, s.strip_suffix("_0").unwrap_or(s)).is_some())
                        .unwrap_or(false)
                }
            })
            .collect();
        let mut completed = Vec::new();
        for (i, craft) in self.active_crafts.iter_mut().enumerate() {
            if held[i] {
                if !craft.pause_notified {
                    craft.pause_notified = true;
                    let name = recipe_registry
                        .and_then(|r| r.recipes.get(&craft.recipe_id))
                        .map(|r| r.name.clone())
                        .unwrap_or_else(|| craft.recipe_id.clone());
                    if let Some(slot) = data.get::<std::sync::Mutex<Vec<String>>>("player_notices") {
                        if let Ok(mut n) = slot.lock() {
                            n.push(words::tf("crafting.paused_no_power", &[("name", &name)]));
                        }
                    }
                }
                continue;
            }
            craft.pause_notified = false;
            // A machine set faster (Settings > Gameplay > Machine speed) finishes at its new speed.
            // A dish's or a preserve's time is its procedure's own, never cut.
            let own_time = craft.cook.is_some() || craft.preserve.is_some();
            if let Some(r) = recipe_registry.and_then(|r| r.running(&craft.recipe_id)).filter(|_| !own_time) {
                craft.time_remaining = craft.time_remaining.min(r.craft_time.max(0.01));
            }
            craft.time_remaining -= sdt;
            if craft.time_remaining <= 0.0 {
                completed.push(i);
            }
        }

        // Process completions (reverse order to preserve indices)
        let mut still_waiting: Vec<ActiveCraft> = Vec::new();
        for i in completed.into_iter().rev() {
            let mut craft = self.active_crafts.remove(i);

            if let Some(recipes) = recipe_registry {
                if let Some(recipe) = recipes.running(&craft.recipe_id) {
                    // NOTHING IS LOST (2026-09-25). A finished craft whose
                    // outputs will not fit the backpack WAITS for room, with
                    // one notice, instead of being added with the overflow
                    // discarded (the inputs were already spent at the start).
                    // A hand craft finished where the home's storage is sends
                    // there what the backpack cannot take (BUG-147); away from
                    // it (a planet, or a guest on a shared ship) it waits.
                    let store = home_store::HomeStore::here(data);
                    let hand_to_home = !craft.auto && store.takes_goods(data);
                    let target_fits = (craft.auto && to_storage) || hand_to_home || {
                        let t = if craft.auto { player } else { Some(craft.crafter) };
                        t.and_then(|t| world.get::<&Inventory>(t).ok().map(|inv| {
                            Self::outputs_fit(&inv, recipe, item_registry, vehicle_kits)
                        }))
                        .unwrap_or(true)
                    };
                    if !target_fits {
                        if !craft.waiting_notified {
                            craft.waiting_notified = true;
                            // A hand craft says what will deliver it (the
                            // review of BUG-147): a pod never fits a backpack,
                            // so it waits for home storage, not for room. An
                            // automated machine's goods wait for room.
                            let msg = if craft.auto {
                                Self::waiting_notice(&recipe.name, None, None)
                            } else {
                                let too_big = world.get::<&Inventory>(craft.crafter).ok().and_then(|inv| {
                                    Self::too_big_for_backpack(&inv, recipe, item_registry, vehicle_kits)
                                        .map(|l| (l, inv.volume_capacity_l))
                                });
                                Self::waiting_notice(&recipe.name, too_big, store.not_here)
                            };
                            if let Some(slot) = data.get::<std::sync::Mutex<Vec<String>>>("player_notices") {
                                if let Ok(mut n) = slot.lock() {
                                    n.push(msg);
                                }
                            }
                        }
                        craft.time_remaining = 0.0;
                        still_waiting.push(craft);
                        continue;
                    }
                    // AutoRefine crafts carry the MACHINE as crafter (for
                    // per-machine concurrency) but their outputs land in the
                    // HOME inventory the inputs came from -- keyed on the
                    // `auto` FLAG, not a lookup on the crafter entity, because
                    // the machine may have been despawned mid-batch (load_world
                    // respawns every HomeMachine); the batch's consumed inputs
                    // must still come back as outputs (v0.663 review fix).
                    let target = if craft.auto { player } else { Some(craft.crafter) };
                    if let Some(target) = target {
                        Self::deliver_outputs(
                            world,
                            data,
                            recipe,
                            target,
                            craft.pad,
                            item_registry,
                            vehicle_kits,
                            craft.auto && to_storage,
                            hand_to_home,
                            crate::notices::world,
                            self.draws.rng(data),
                            craft.cook.as_ref(),
                            craft.preserve.as_ref(),
                        );
                        log::debug!("Craft complete: {}", recipe.id);
                    }
                }
            }
        }
        self.active_crafts.extend(still_waiting);

        // Stations draw their working watts only while a craft runs at them
        // (2026-09-26): an auto machine is busy while its own batch runs; a
        // manual craft keeps one powered station of its type busy.
        let busy_types: std::collections::HashSet<String> = recipe_registry
            .map(|recipes| {
                self.active_crafts
                    .iter()
                    .filter(|c| !c.auto)
                    .filter_map(|c| recipes.recipes.get(&c.recipe_id)?.required_station.clone())
                    .map(|s| s.strip_suffix("_0").map(str::to_string).unwrap_or(s))
                    .collect()
            })
            .unwrap_or_default();
        let busy_machines: std::collections::HashSet<hecs::Entity> = self
            .active_crafts
            .iter()
            .filter(|c| c.auto)
            .map(|c| c.machine_id.as_ref().and_then(|id| machines_by_id.get(id)).copied().unwrap_or(c.crafter))
            .collect();
        let mut claimed: std::collections::HashSet<String> = std::collections::HashSet::new();
        for (e, (mt, also, load, pc)) in world.query_mut::<(hecs::Entity, (
            &humanity_core::ecs::components::MachineType,
            Option<&humanity_core::ecs::components::WorksAs>,
            &humanity_core::ecs::components::StationLoad,
            &mut humanity_core::ecs::components::PowerConsumer,
        ))>() {
            // A station with a craft on it keeps its working demand even while
            // shed (2026-09-26): dropping it would let the station switch back
            // on, un-hold the craft, and shed again, every other tick.
            let busy = busy_machines.contains(&e) || busy_types.iter().any(|t| mt.serves(also, t) && claimed.insert(t.clone()));
            pc.draw_watts = if busy { load.active_watts } else { load.idle_watts };
        }

        // Publish the in-flight batches for the save (2026-09-25). The list
        // lives inside this system, which nothing outside the SystemRunner can
        // reach, so the save reads this copy instead.
        if let Some(slot) =
            data.get::<std::sync::Mutex<Vec<CraftSave>>>("active_crafts_export")
        {
            if let Ok(mut out) = slot.lock() {
                *out = self.active_crafts.iter().map(ActiveCraft::to_save).collect();
            }
        }
    }
}

impl CraftingSystem {
    /// Does this recipe produce at least one vehicle-class output?
    fn has_vehicle_output(
        recipe: &Recipe,
        vehicle_kits: Option<&crate::vehicles::VehicleKitRegistry>,
    ) -> bool {
        vehicle_kits.is_some_and(|k| {
            recipe.outputs.iter().any(|(id, _)| k.get_vehicle(id).is_some())
        })
    }

    /// Is there somewhere for one more vehicle: a free lane on the machine's own pad, or, for a machine with no
    /// place here (the dock's printer, whose vehicles park at the home's berth), fewer about than a pad holds.
    fn room_for_vehicle(world: &hecs::World, pad: Option<(glam::Vec3, glam::Quat)>) -> bool {
        match pad {
            Some((base, rot)) => Self::free_pad_lane(world, base, rot).is_some(),
            None => world.query::<&humanity_core::ecs::components::Vehicle>().iter().count() < MAX_PAD_LANES as usize,
        }
    }

    /// How many of the vehicle `item` stand about in the world: on hand, for a machine that keeps some ready.
    fn standing(world: &hecs::World, item: &str) -> u32 {
        world.query::<&humanity_core::ecs::components::Vehicle>().iter().filter(|v| v.item_id == item).count() as u32
    }

    /// The world position of pad lane `lane` for a factory at `base`/`rot`.
    fn pad_lane_pos(base: glam::Vec3, rot: glam::Quat, lane: u32) -> glam::Vec3 {
        base + rot * glam::Vec3::new(0.0, 0.0, PAD_OFFSET_M + lane as f32 * PAD_SPACING_M)
    }

    /// First free pad lane at this factory: the lowest lane index whose slot has
    /// no existing Vehicle parked within half a lane's spacing. Occupancy-aware
    /// by QUERYING the world (review fix, v0.679) rather than counting spawns --
    /// it survives restarts for free and reuses lanes that empty out when Stage 3
    /// lets vehicles drive away. None = every lane full (the line should pause).
    fn free_pad_lane(world: &hecs::World, base: glam::Vec3, rot: glam::Quat) -> Option<u32> {
        let clearance_sq = (PAD_SPACING_M * 0.45) * (PAD_SPACING_M * 0.45);
        'lanes: for lane in 0..MAX_PAD_LANES {
            let slot = Self::pad_lane_pos(base, rot, lane);
            for (_v, t) in world
                .query::<(&humanity_core::ecs::components::Vehicle, &humanity_core::ecs::components::Transform)>()
                .iter()
            {
                if (t.position - slot).length_squared() < clearance_sq {
                    continue 'lanes;
                }
            }
            return Some(lane);
        }
        None
    }

    /// Deliver a completed recipe's outputs (economy Phase 2 Stage 2, v0.679):
    /// vehicle-class outputs -- item ids the kit registry resolves as ASSEMBLED
    /// vehicles -- spawn as real Vehicle entities at the factory pad; every other
    /// output lands in `target`'s inventory exactly as before. Fires the XP +
    /// quest-event hooks once per completion, matching the old behavior.
    ///
    /// Pad resolution: the pose captured at batch START (survives a machine
    /// despawned mid-batch; machines don't move), else the crafter/target's
    /// CURRENT Transform (manual crafts follow the player), else the origin.
    #[allow(clippy::too_many_arguments)]
    fn deliver_outputs(
        world: &mut hecs::World,
        data: &DataStore,
        recipe: &Recipe,
        target: hecs::Entity,
        pad: Option<(glam::Vec3, glam::Quat)>,
        item_registry: Option<&crate::inventory::ItemRegistry>,
        vehicle_kits: Option<&crate::vehicles::VehicleKitRegistry>,
        // An automated machine's outputs go to home storage (the Barn) via
        // the "home_stock_outputs" channel instead of the backpack.
        to_storage: bool,
        // A hand craft's goods go to the backpack, and what it cannot take
        // to home storage with their grade (BUG-147, crafting::home_store).
        overflow_home: bool,
        // Where what it says goes (BUG-258, crate::notices): a reply for an instant craft the
        // person just pressed, the world's own line for a craft that finished in time.
        say: fn(&DataStore, String),
        // The system's stream, for a hand craft's grade (BUG-333).
        rng: &mut rand::rngs::StdRng,
        // How a hand-cooked dish came out (cooking rung 1); None for every other craft.
        cook: Option<&crate::cooking::CookResult>,
        // How a preserving procedure came out (preserving rung 1); None for every other craft.
        preserve: Option<&crate::preserving::PreserveResult>,
    ) {
        // Its whole goods, and a whole one of anything its parts have now come to.
        // A machine at home counts the home's storage wherever the person is; a hand craft, only there.
        let home = data.get::<std::sync::Mutex<HashMap<String, u32>>>("home_stock").filter(|_| to_storage || home_store::HomeStore::here(data).reachable());
        let at_home = |id: &str| home.and_then(|m| m.lock().ok()?.get(id).copied()).unwrap_or(0);
        let full = crate::refining::goods_of(data, recipe, at_home);
        let recipe = full.as_ref();
        let graded = Self::deliver_goods(world, data, recipe, target, pad, item_registry, vehicle_kits, to_storage, overflow_home, say, rng, cook, preserve);
        match cook {
            // A burnt dish made nothing: no quest counts it, but the cook still practised.
            Some(c) if c.doneness == crate::cooking::Doneness::Burnt => {
                if let Some(skill) = &recipe.skill_required {
                    crate::skills::award_practice(data, skill, Some(&format!("craft.{}", recipe.id)), 10 + recipe.skill_level * 5, Some(recipe.skill_level), Some(0.0));
                }
            }
            _ => {
                Self::on_craft_complete(data, recipe, graded);
                if let Some(c) = cook {
                    crate::cooking::credit(data, c, &recipe.outputs);
                }
                if let Some(p) = preserve {
                    crate::preserving::credit(data, p, &recipe.outputs);
                }
            }
        }
    }

    /// `deliver_outputs` without the completion hooks: the goods only.
    #[allow(clippy::too_many_arguments)]
    fn deliver_goods(
        world: &mut hecs::World,
        data: &DataStore,
        recipe: &Recipe,
        target: hecs::Entity,
        pad: Option<(glam::Vec3, glam::Quat)>,
        item_registry: Option<&crate::inventory::ItemRegistry>,
        vehicle_kits: Option<&crate::vehicles::VehicleKitRegistry>,
        to_storage: bool,
        overflow_home: bool,
        say: fn(&DataStore, String),
        rng: &mut rand::rngs::StdRng,
        cook: Option<&crate::cooking::CookResult>,
        preserve: Option<&crate::preserving::PreserveResult>,
    ) -> Option<f32> {
        // The hand craft's grade as a 0..1 quality, for the skill XP it teaches (skills.md
        // section 3: a good result teaches more than a careless one). None: not graded.
        let mut graded = None;
        // Split out the vehicle-class outputs (usually none).
        let vehicle_outputs: Vec<(String, u32)> = match vehicle_kits {
            Some(kits) => recipe
                .outputs
                .iter()
                .filter(|(id, _)| kits.get_vehicle(id).is_some())
                .cloned()
                .collect(),
            None => Vec::new(),
        };

        if !vehicle_outputs.is_empty() {
            // A machine with no place here delivers to the home: the app parks what it made at the berth.
            let delivered = pad.is_none() && !overflow_home;
            let (base, rot) = pad
                .or_else(|| {
                    world
                        .get::<&humanity_core::ecs::components::Transform>(target)
                        .ok()
                        .map(|t| (t.position, t.rotation))
                })
                .unwrap_or((glam::Vec3::ZERO, glam::Quat::IDENTITY));
            let kits = vehicle_kits.expect("vehicle_outputs non-empty implies registry");
            for (item_id, qty) in &vehicle_outputs {
                let Some(def) = kits.get_vehicle(item_id) else { continue };
                for _ in 0..*qty {
                    // Occupancy-aware lane pick (review fix, v0.679): querying
                    // the world each time means consecutive BATCHES advance down
                    // the line too, not just multiple units of one completion.
                    // The auto arm refuses to start when no lane is free, so a
                    // full pad here means a MANUAL craft on a full line -- the
                    // human clicked, so deliver anyway at lane 0 with a warning
                    // (same lossy-with-warning contract manual item crafts have).
                    let lane = Self::free_pad_lane(world, base, rot).unwrap_or_else(|| {
                        log::warn!(
                            "Factory pad full ({MAX_PAD_LANES} lanes): {} overlaps lane 0",
                            def.display_name
                        );
                        0
                    });
                    let pos = Self::pad_lane_pos(base, rot, lane);
                    let vehicle = world.spawn((
                        humanity_core::ecs::components::Vehicle { item_id: item_id.clone() },
                        humanity_core::ecs::components::Transform {
                            position: pos,
                            rotation: rot,
                            scale: glam::Vec3::ONE,
                        },
                        humanity_core::ecs::components::Velocity::default(),
                        humanity_core::ecs::components::VehicleSeat {
                            occupant_key: None,
                            seat_type: "pilot".to_string(),
                        },
                        humanity_core::ecs::components::Name(def.display_name.clone()),
                    ));
                    if delivered {
                        let _ = world.insert_one(vehicle, humanity_core::ecs::components::ToPark { size: (def.body_m.0, def.body_m.2) });
                    }
                    log::info!("Factory pad: {} rolled out at {pos}", def.display_name);
                }
            }
        }

        // Non-vehicle outputs land in home storage (an automated machine's)
        // or the inventory. A machine's own vessel never keeps them
        // (2026-10-20): it is the feed its recipe draws on (the refinery's
        // drum of crude oil, `containers::vessel_takes`), or a generator's
        // fuel tank. Until then the refinery's product filled its drum (v0.732),
        // which held one content and so could not keep both gasoline and diesel.
        if vehicle_outputs.len() < recipe.outputs.len() {
            let mut inv_recipe = recipe.clone();
            inv_recipe
                .outputs
                .retain(|(id, _)| !vehicle_outputs.iter().any(|(vid, _)| vid == id));
            // A dish (cooking rung 1): burnt, its food is lost; otherwise its food goes out with
            // the dish's state on its grade byte (cooking::DishState), and the cook is told how it
            // came out.
            if let Some(c) = cook {
                if c.doneness == crate::cooking::Doneness::Burnt {
                    inv_recipe.outputs.retain(|(id, _)| !crate::food::consume_kinds().contains_key(id));
                }
                say(data, crate::cooking::finished_line_for(data, &recipe.id, &recipe.name, c));
            }
            // A preserving procedure (preserving rung 1): its food goes out with its state on the
            // grade byte (preserving::PreserveState), and the person is told how it came out.
            if let Some(p) = preserve {
                say(data, crate::preserving::finished_line(&recipe.name, p));
            }
            let food_state = cook
                .and_then(|c| c.state())
                .and_then(|st| st.to_byte())
                .or_else(|| preserve.map(|p| p.byte()))
                .unwrap_or(0);
            if !inv_recipe.outputs.is_empty() && to_storage {
                if let Some(slot) = data.get::<std::sync::Mutex<Vec<(String, u32)>>>("home_stock_outputs") {
                    if let Ok(mut out) = slot.lock() {
                        out.extend(inv_recipe.outputs.iter().cloned());
                    }
                }
            } else if !inv_recipe.outputs.is_empty() {
                // A hand craft's durable goods are graded by the crafter's
                // skill (2026-09-26, crafting::quality).
                let grade = Self::craft_quality(world, data, recipe, target, rng);
                graded = data.get::<quality::QualityLevels>("quality_levels").and_then(|l| l.fraction(grade));
                let left = match world.get::<&mut Inventory>(target) {
                    Ok(mut inv) => Self::produce_outputs(&mut inv, &inv_recipe, item_registry, grade, food_state),
                    Err(_) => {
                        log::warn!("Craft complete but entity lost Inventory: {}", recipe.id);
                        Vec::new()
                    }
                };
                if !left.is_empty() && overflow_home {
                    // What the backpack cannot take goes to home storage,
                    // grade and all (BUG-147), and the player is told where.
                    home_store::send_to_storage(data, &left);
                    let what = left
                        .iter()
                        .map(|(id, q, _)| {
                            let name = item_registry.and_then(|r| r.items.get(id).map(|d| d.name.clone())).unwrap_or_else(|| id.clone());
                            humanity_core::amount::named(id, *q, &name)
                        })
                        .collect::<Vec<_>>()
                        .join(words::t("common.list_separator"));
                    say(data, words::tf("crafting.went_home", &[("name", &recipe.name), ("items", &what)]));
                } else {
                    for (id, q, _) in &left {
                        log::warn!("Crafting output overflow: {q} of {id} lost (inventory full)");
                    }
                }
            }
        }
        graded
    }
}

#[cfg(test)]
mod refining_chain_tests {
    use super::*;
    use crate::inventory::ItemRegistry;

    /// The rock a drone brings (#5) must come to something: the refinery takes nickel and platinum out
    /// of every kind of it, and a 2-tier alloy (stainless = iron + nickel) proves the rock → metal →
    /// alloy chain, with every input and output a real item.
    #[test]
    fn nickel_platinum_refining_chain_is_wired() {
        let recipes = RecipeRegistry::from_csv(include_bytes!(concat!(
            env!("HUMANITY_REPO_ROOT"),
            "/data/recipes.csv"
        )))
        .expect("recipes.csv");
        let items = ItemRegistry::from_csv(include_bytes!(concat!(
            env!("HUMANITY_REPO_ROOT"),
            "/data/items.csv"
        )))
        .expect("items.csv");

        let valid = |id: &str| items.items.contains_key(id);

        let rock = crate::refining::RockBook::from_ron(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/asteroids/rock.ron"))).expect("rock.ron");
        for kind in &rock.kinds {
            let taken = rock.apart(kind, false).taken;
            for metal in ["nickel_beads_g", "platinum_beads_g"] {
                assert!(valid(metal) && taken.iter().any(|(id, g)| id == metal && *g > 0.0), "{} rock holds {metal}", kind.id);
            }
        }
        for (recipe_id, want_out) in [("smelt_platinum", "platinum_beads_g"), ("smelt_stainless", "stainless_steel_beads_g")] {
            let r = recipes
                .recipes
                .get(recipe_id)
                .unwrap_or_else(|| panic!("missing recipe {recipe_id}"));
            for (id, _) in &r.inputs {
                assert!(valid(id), "{recipe_id} input {id} is not a real item");
            }
            for (id, _) in &r.outputs {
                assert!(valid(id), "{recipe_id} output {id} is not a real item");
            }
            assert!(
                r.outputs.iter().map(|(id, _)| id).chain(r.parts.iter().map(|(id, _)| id)).any(|id| id == want_out),
                "{recipe_id} should produce {want_out}"
            );
        }

        // Multi-tier depth: stainless consumes nickel_beads_g, which the refinery takes out of rock:
        // rock → metal → alloy, not a flat one-step tree.
        let stainless = recipes.recipes.get("smelt_stainless").unwrap();
        assert!(
            stainless.inputs.iter().any(|(id, _)| id == "nickel_beads_g"),
            "stainless steel should consume nickel (a refined intermediate)"
        );
    }
}

#[cfg(test)]
mod power_tests {
    use super::*;
    use crate::construction::PlanetSite;
    use humanity_core::ecs::components::{MachineType, PowerConsumer, StationLoad, WorksAs};

    /// ONE PASS ANSWERS AS ONE QUESTION A STATION DOES, aboard and at a site: a stove switched off beside one with power, one
    /// switched off alone, one on no grid at a site, a bench that needs none, and a refinery that is a smelter too.
    #[test]
    fn the_stations_without_power_in_one_pass() {
        let mut world = hecs::World::new();
        let site = PlanetSite { body: "earth".into(), origin: glam::DVec3::new(0.0, 6_371_000.0, 0.0) };
        let on = |enabled| PowerConsumer { enabled, ..Default::default() };
        let is = |m: &str| MachineType(m.into());
        world.spawn((is("stove"), on(false)));
        world.spawn((is("stove"), on(true)));
        world.spawn((is("oven"), on(false)));
        world.spawn((is("bench"),));
        world.spawn((is("refinery"), WorksAs(vec!["smelter".into(), "kiln".into()]), on(false)));
        world.spawn((is("kiln"), on(true)));
        world.spawn((is("stove"), StationLoad { active_watts: 900.0, idle_watts: 2.0 }, site.clone()));
        for (frame, want) in [(None, &["oven", "refinery", "smelter"][..]), (Some(&site), &["stove"][..])] {
            let found = CraftingSystem::unpowered_stations(&world, frame);
            assert_eq!(found, want.iter().map(|s| s.to_string()).collect::<std::collections::HashSet<_>>(), "in {frame:?}");
            for station in ["stove", "oven", "bench", "refinery", "smelter", "kiln", "none"] {
                assert_eq!(found.contains(station), CraftingSystem::station_unpowered_at(&world, station, frame, None).is_some(), "{station} in {frame:?}");
            }
        }
    }
}

#[cfg(test)]
mod skill_xp_tests {
    use super::*;
    use humanity_core::ecs::components::Controllable;
    use crate::inventory::{Inventory, ItemRegistry};
    use crate::skills::SkillXPEvent;

    /// End-to-end: clicking Craft on a recipe with a `skill_required` pushes a
    /// scaled XP grant onto the shared channel when the craft completes (proves
    /// the skill_required column is parsed + the completion hook fires).
    #[test]
    fn completing_a_craft_awards_skill_xp() {
        // A tiny INSTANT recipe (craft_time 0) that trains metallurgy at level 2.
        let recipe_csv = b"id,name,category,inputs,outputs,craft_time_sec,station_required,skill_required,skill_level,description\n\
            test_smelt,Test Smelt,smelting,iron_ore_0:1,iron_beads_g:2500,0,,metallurgy,2,test\n";
        let recipes = RecipeRegistry::from_csv(recipe_csv).expect("recipes");
        let items = ItemRegistry::from_csv(include_bytes!(concat!(
            env!("HUMANITY_REPO_ROOT"),
            "/data/items.csv"
        )))
        .expect("items.csv");

        let mut data = DataStore::new();
        data.insert("recipe_registry", recipes);
        data.insert("item_registry", items);
        data.insert("cheat_stock_materials", std::sync::Mutex::new(false));
        data.insert(
            "craft_request",
            std::sync::Mutex::new(Option::<String>::None),
        );
        data.insert("xp_grants", std::sync::Mutex::new(Vec::<SkillXPEvent>::new()));

        let mut world = hecs::World::new();
        let mut inv = Inventory::new(16);
        inv.add_item("iron_ore_0", 1, 99);
        world.spawn((inv, Controllable));

        // The GUI sets craft_request when the player clicks Craft.
        *data
            .get::<std::sync::Mutex<Option<String>>>("craft_request")
            .unwrap()
            .lock()
            .unwrap() = Some("test_smelt".to_string());

        let mut sys = CraftingSystem::new();
        sys.tick(&mut world, 0.016, &data); // instant craft completes this tick

        let grants = data
            .get::<std::sync::Mutex<Vec<SkillXPEvent>>>("xp_grants")
            .unwrap()
            .lock()
            .unwrap();
        assert_eq!(grants.len(), 1, "one completed craft → one XP grant");
        assert_eq!(grants[0].skill_id, "metallurgy");
        assert_eq!(grants[0].amount, 20, "10 + skill_level(2)*5 = 20");
    }

    /// #8b tech-unlock: a recipe with a skill_level requirement is BLOCKED when the
    /// crafter is under-level (no output, inputs untouched) and ALLOWED once they
    /// reach the level — enforced authoritatively in CraftingSystem, not just the GUI.
    #[test]
    fn skill_gate_blocks_under_level_then_allows() {
        use crate::skills::{PlayerSkills, SkillProgress, SkillXPEvent};

        // Instant recipe requiring metallurgy Lv 3.
        let recipe_csv = b"id,name,category,inputs,outputs,craft_time_sec,station_required,skill_required,skill_level,description\n\
            test_forge,Test Forge,smelting,iron_ore_0:1,iron_beads_g:2500,0,,metallurgy,3,test\n";
        let recipes = RecipeRegistry::from_csv(recipe_csv).expect("recipes");
        let items = ItemRegistry::from_csv(include_bytes!(concat!(
            env!("HUMANITY_REPO_ROOT"),
            "/data/items.csv"
        )))
        .expect("items.csv");

        let mut data = DataStore::new();
        data.insert("recipe_registry", recipes);
        data.insert("item_registry", items);
        data.insert("cheat_stock_materials", std::sync::Mutex::new(false));
        data.insert(
            "craft_request",
            std::sync::Mutex::new(Option::<String>::None),
        );
        data.insert("xp_grants", std::sync::Mutex::new(Vec::<SkillXPEvent>::new()));

        let mut world = hecs::World::new();
        let mut inv = Inventory::new(16);
        inv.add_item("iron_ore_0", 2, 99);
        let mut skills = PlayerSkills::new();
        skills
            .skills
            .insert("metallurgy".to_string(), SkillProgress { level: 1, xp: 0 });
        let player = world.spawn((inv, Controllable, skills));

        let mut sys = CraftingSystem::new();
        let request = |data: &DataStore| {
            *data
                .get::<std::sync::Mutex<Option<String>>>("craft_request")
                .unwrap()
                .lock()
                .unwrap() = Some("test_forge".to_string());
        };

        // Lv 1 < required Lv 3 → blocked (no iron; ore not consumed).
        request(&data);
        sys.tick(&mut world, 0.016, &data);
        {
            let inv = world.get::<&Inventory>(player).unwrap();
            assert_eq!(inv.count_item("iron_beads_g"), 0, "under-level craft is blocked");
            assert_eq!(inv.count_item("iron_ore_0"), 2, "blocked craft consumes nothing");
        }

        // Raise metallurgy to Lv 3 → the same craft now succeeds.
        world
            .get::<&mut PlayerSkills>(player)
            .unwrap()
            .skills
            .insert("metallurgy".to_string(), SkillProgress { level: 3, xp: 0 });
        request(&data);
        sys.tick(&mut world, 0.016, &data);
        {
            let inv = world.get::<&Inventory>(player).unwrap();
            assert_eq!(inv.count_item("iron_beads_g"), 2500, "at-level craft succeeds");
            assert_eq!(inv.count_item("iron_ore_0"), 1, "the craft consumed one ore");
        }
    }

    /// A tiny world for the "nothing is lost" tests (2026-09-25): one recipe
    /// that turns a small input into a BIG output (40 L each), a backpack,
    /// and the notice channel.
    fn big_output_world(craft_time: f32) -> (DataStore, hecs::World, hecs::Entity) {
        let recipe_csv = format!(
            "id,name,category,inputs,outputs,craft_time_sec,station_required,skill_required,skill_level,description\n\
             make_crate,Make Crate,crafting,plank_0:1,crate_big_0:1,{craft_time},,,0,test\n"
        );
        let mut data = DataStore::new();
        data.insert("recipe_registry", RecipeRegistry::from_csv(recipe_csv.as_bytes()).unwrap());
        data.insert(
            "item_registry",
            ItemRegistry::from_csv(
                b"id,name,weight_kg,stack_size,volume_l\nplank_0,Plank,1,99,1\ncrate_big_0,Big Crate,5,5,40\n",
            )
            .unwrap(),
        );
        data.insert("cheat_stock_materials", std::sync::Mutex::new(false));
        data.insert("craft_request", std::sync::Mutex::new(Option::<String>::None));
        crate::notices::register(&mut data);
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(16);
        inv.add_item("plank_0", 5, 99);
        let player = world.spawn((inv, Controllable));
        (data, world, player)
    }

    /// Tap water (2026-09-26, fluids as litres): a recipe that needs a measure
    /// of tap water draws it from the home tanks when the backpack has none,
    /// and is refused, spending nothing, when the tanks are too low too.
    #[test]
    fn a_recipe_draws_its_water_from_the_tanks() {
        let recipe_csv = "id,name,category,inputs,outputs,craft_time_sec,station_required,skill_required,skill_level,description\n\
             knead,Knead,cooking,flour_0:2|water_purified_0:1,dough_0:1,0,,,0,test\n";
        let mut data = DataStore::new();
        data.insert("recipe_registry", RecipeRegistry::from_csv(recipe_csv.as_bytes()).unwrap());
        data.insert(
            "item_registry",
            ItemRegistry::from_csv(
                b"id,name,weight_kg,stack_size,volume_l\nflour_0,Flour,0.5,20,1\nwater_purified_0,Water,1,10,1.8\ndough_0,Dough,1,10,1\n",
            )
            .unwrap(),
        );
        data.insert("cheat_stock_materials", std::sync::Mutex::new(false));
        data.insert("craft_request", std::sync::Mutex::new(Option::<String>::None));
        crate::notices::register(&mut data);
        let mut ft = crate::fluids::FluidTable::default();
        ft.tap.insert("water_purified_0".into(), 1.0);
        data.insert("fluid_table", ft);
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(16);
        inv.add_item("flour_0", 4, 20);
        let player = world.spawn((inv, Controllable));
        let tank = world.spawn((humanity_core::ecs::components::WaterTank { liters: 1.5, capacity_l: 100.0 },));
        let craft = |world: &mut hecs::World| {
            *data.get::<std::sync::Mutex<Option<String>>>("craft_request").unwrap().lock().unwrap() =
                Some("knead".into());
            CraftingSystem::new().tick(world, 0.016, &data);
        };
        craft(&mut world);
        assert_eq!(world.get::<&Inventory>(player).unwrap().count_item("dough_0"), 1, "made with tank water");
        let left = world.get::<&humanity_core::ecs::components::WaterTank>(tank).unwrap().liters;
        assert!((left - 0.5).abs() < 1e-4, "one litre came out of the tank: {left}");
        craft(&mut world);
        let inv = world.get::<&Inventory>(player).unwrap();
        assert_eq!(inv.count_item("dough_0"), 1, "the tank is too low: refused");
        assert_eq!(inv.count_item("flour_0"), 2, "a refused craft spends nothing");
    }

    /// Hand tools (2026-09-26): a recipe that needs a tool is refused, with a
    /// notice and nothing spent, until the tool is in the backpack; each craft
    /// wears the tool by one use, and at its durability the tool breaks.
    #[test]
    fn a_craft_needs_its_tool_and_wears_it_out() {
        let recipe_csv = "id,name,category,inputs,outputs,craft_time_sec,station_required,skill_required,skill_level,description\n\
             nail_board,Nail Board,construction,plank_0:1,board_0:1,0,,,0,test\n";
        let mut rules = tools::ToolRules::default();
        rules.recipes.insert("nail_board".into(), vec!["hammer_0".into()]);
        let mut data = DataStore::new();
        data.insert("recipe_registry", RecipeRegistry::from_csv(recipe_csv.as_bytes()).unwrap().with_tools(&rules));
        data.insert(
            "item_registry",
            ItemRegistry::from_csv(
                b"id,name,weight_kg,stack_size,volume_l,durability\nplank_0,Plank,1,99,1,0\nboard_0,Board,1,99,1,0\nhammer_0,Hammer,0.8,1,0.3,2\n",
            )
            .unwrap(),
        );
        data.insert("cheat_stock_materials", std::sync::Mutex::new(false));
        data.insert("craft_request", std::sync::Mutex::new(Option::<String>::None));
        crate::notices::register(&mut data);
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(16);
        inv.add_item("plank_0", 5, 99);
        let player = world.spawn((inv, Controllable));
        let craft = |world: &mut hecs::World| {
            *data.get::<std::sync::Mutex<Option<String>>>("craft_request").unwrap().lock().unwrap() =
                Some("nail_board".into());
            CraftingSystem::new().tick(world, 0.016, &data);
        };
        let count = |world: &hecs::World, id: &str| world.get::<&Inventory>(player).unwrap().count_item(id);

        craft(&mut world);
        assert_eq!(count(&world, "board_0"), 0, "no hammer: refused");
        assert_eq!(count(&world, "plank_0"), 5, "nothing spent");
        assert!(notices(&data).iter().any(|n| n.contains("Hammer")), "{:?}", notices(&data));

        world.get::<&mut Inventory>(player).unwrap().add_item("hammer_0", 1, 1);
        craft(&mut world);
        assert_eq!(count(&world, "board_0"), 1);
        assert_eq!(count(&world, "hammer_0"), 1, "a tool is not an ingredient");
        craft(&mut world);
        assert_eq!(count(&world, "board_0"), 2);
        assert_eq!(count(&world, "hammer_0"), 0, "two uses: the hammer wore out");
        assert!(notices(&data).iter().any(|n| n.contains("wore out")), "{:?}", notices(&data));
    }

    /// A tool kept at home (tools.ron `at_home`, 2026-11-21): a canner in the home's storage serves a
    /// craft where that storage counts, as the craft's ingredients do, and is not taken out of it; a
    /// carried tool (the knife) in storage does not, and neither does the canner where the home's
    /// storage does not count. Seen red 2026-11-21 with the `at_home` closure made to answer false:
    /// "a canner in home storage serves the craft: ["Can Carrots needs a Utility Knife in your
    /// backpack.", "Can Carrots needs a Pressure Canner in your backpack or home storage."]".
    #[test]
    fn a_tool_kept_at_home_serves_from_home_storage() {
        use std::collections::HashMap;
        use std::sync::Mutex;
        let recipe_csv = "id,name,category,inputs,outputs,craft_time_sec,station_required,skill_required,skill_level,description\n\
             can_carrots,Can Carrots,cooking,carrot_0:1,canned_carrots_0:1,0,,,0,test\n";
        let mut rules = tools::ToolRules::default();
        rules.recipes.insert("can_carrots".into(), vec!["knife_utility_0".into(), "pressure_canner_0".into()]);
        rules.at_home = vec!["pressure_canner_0".into()];
        let mut data = DataStore::new();
        data.insert("recipe_registry", RecipeRegistry::from_csv(recipe_csv.as_bytes()).unwrap().with_tools(&rules));
        data.insert(
            "item_registry",
            ItemRegistry::from_csv(
                b"id,name,weight_kg,stack_size,volume_l,durability\ncarrot_0,Carrot,0.1,99,0.3,0\ncanned_carrots_0,Canned Carrots,0.5,12,0.5,0\nknife_utility_0,Utility Knife,0.2,1,0.07,120\npressure_canner_0,Pressure Canner,6,1,22,500\n",
            )
            .unwrap(),
        );
        data.insert("cheat_stock_materials", Mutex::new(false));
        data.insert("craft_request", Mutex::new(Option::<String>::None));
        data.insert(home_store::HOME_STORAGE_HERE, Mutex::new(true));
        data.insert("home_stock", Mutex::new(HashMap::from([("pressure_canner_0".to_string(), 1u32), ("knife_utility_0".to_string(), 1u32)])));
        crate::notices::register(&mut data);
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(16);
        inv.add_item("carrot_0", 3, 99);
        let player = world.spawn((inv, Controllable));
        let craft = |world: &mut hecs::World| {
            *data.get::<Mutex<Option<String>>>("craft_request").unwrap().lock().unwrap() = Some("can_carrots".into());
            CraftingSystem::new().tick(world, 0.016, &data);
        };
        let count = |world: &hecs::World, id: &str| world.get::<&Inventory>(player).unwrap().count_item(id);
        let stored = |id: &str| data.get::<Mutex<HashMap<String, u32>>>("home_stock").unwrap().lock().unwrap().get(id).copied().unwrap_or(0);

        craft(&mut world);
        assert_eq!(count(&world, "canned_carrots_0"), 0, "the knife is a carried tool: in storage it does not serve");
        assert!(notices(&data).iter().any(|n| n.contains("needs a Utility Knife in your backpack.")), "{:?}", notices(&data));

        world.get::<&mut Inventory>(player).unwrap().add_item("knife_utility_0", 1, 1);
        craft(&mut world);
        assert_eq!(count(&world, "canned_carrots_0"), 1, "a canner in home storage serves the craft: {:?}", notices(&data));
        assert_eq!(stored("pressure_canner_0"), 1, "a tool is not spent: the canner stays in storage");
        assert_eq!(count(&world, "pressure_canner_0"), 0, "and it is not put in the backpack");

        // Where the home's storage does not count (a guest's craft), the stored canner does not serve.
        *data.get::<Mutex<bool>>(home_store::HOME_STORAGE_HERE).unwrap().lock().unwrap() = false;
        craft(&mut world);
        assert_eq!(count(&world, "canned_carrots_0"), 1, "away from home the stored canner does not serve");
        assert!(notices(&data).iter().any(|n| n.contains("Pressure Canner in your backpack or home storage")), "{:?}", notices(&data));
    }

    /// Station power (2026-09-26): a craft at an electric station is refused,
    /// with a notice and nothing spent, while the station has no power; once
    /// powered it runs, and the station draws its working watts only while
    /// the craft runs, dropping back to idle when it finishes.
    #[test]
    fn an_electric_station_needs_power_and_draws_it_only_while_working() {
        use humanity_core::ecs::components::{MachineType, PowerConsumer, StationLoad};
        let recipe_csv = "id,name,category,inputs,outputs,craft_time_sec,station_required,skill_required,skill_level,description\n\
             fry,Fry,cooking,egg_0:1,fried_egg_0:1,2,stove_0,,0,test\n";
        let mut data = DataStore::new();
        data.insert("recipe_registry", RecipeRegistry::from_csv(recipe_csv.as_bytes()).unwrap());
        data.insert(
            "item_registry",
            ItemRegistry::from_csv(b"id,name,weight_kg,stack_size,volume_l\negg_0,Egg,0.06,12,0.1\nfried_egg_0,Fried Egg,0.05,12,0.1\n").unwrap(),
        );
        data.insert("cheat_stock_materials", std::sync::Mutex::new(false));
        data.insert("craft_request", std::sync::Mutex::new(Option::<String>::None));
        crate::notices::register(&mut data);
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(16);
        inv.add_item("egg_0", 3, 12);
        let player = world.spawn((inv, Controllable));
        let stove = world.spawn((
            MachineType("stove".into()),
            StationLoad { active_watts: 1200.0, idle_watts: 0.0 },
            PowerConsumer { draw_watts: 0.0, priority: 2, enabled: false },
        ));
        let mut sys = CraftingSystem::new();
        let request = |data: &DataStore| {
            *data.get::<std::sync::Mutex<Option<String>>>("craft_request").unwrap().lock().unwrap() = Some("fry".into());
        };

        request(&data);
        sys.tick(&mut world, 0.016, &data);
        assert_eq!(world.get::<&Inventory>(player).unwrap().count_item("egg_0"), 3, "no power: nothing spent");
        assert!(notices(&data).iter().any(|n| n.contains("no power")), "{:?}", notices(&data));

        world.get::<&mut PowerConsumer>(stove).unwrap().enabled = true;
        request(&data);
        sys.tick(&mut world, 0.016, &data);
        assert_eq!(world.get::<&Inventory>(player).unwrap().count_item("egg_0"), 2, "powered: the craft started");
        assert_eq!(world.get::<&PowerConsumer>(stove).unwrap().draw_watts, 1200.0, "working draw while it cooks");
        // The power fails partway: the craft holds, with one notice, and
        // carries on when the power returns.
        world.get::<&mut PowerConsumer>(stove).unwrap().enabled = false;
        sys.tick(&mut world, 3.0, &data);
        sys.tick(&mut world, 3.0, &data);
        assert_eq!(world.get::<&Inventory>(player).unwrap().count_item("fried_egg_0"), 0, "paused without power");
        assert_eq!(notices(&data).iter().filter(|n| n.contains("paused")).count(), 1, "{:?}", notices(&data));
        world.get::<&mut PowerConsumer>(stove).unwrap().enabled = true;
        sys.tick(&mut world, 3.0, &data);
        assert_eq!(world.get::<&Inventory>(player).unwrap().count_item("fried_egg_0"), 1);
        sys.tick(&mut world, 0.016, &data);
        assert_eq!(world.get::<&PowerConsumer>(stove).unwrap().draw_watts, 0.0, "idle again once done");
    }

    /// Automated machines file their output in home storage (2026-09-26),
    /// and a machine with a keep target rests while that many are on hand.
    #[test]
    fn an_auto_machine_fills_home_storage_and_rests_when_stocked() {
        let recipe_csv = "id,name,category,inputs,outputs,craft_time_sec,station_required,skill_required,skill_level,description\n\
             mill,Mill,refining,grain_0:4,flour_0:3,0.5,,,0,test\n";
        let mut data = DataStore::new();
        data.insert("recipe_registry", RecipeRegistry::from_csv(recipe_csv.as_bytes()).unwrap());
        data.insert(
            "item_registry",
            ItemRegistry::from_csv(b"id,name,weight_kg,stack_size,volume_l\ngrain_0,Grain,0.5,20,0.9\nflour_0,Flour,0.5,20,0.9\n").unwrap(),
        );
        data.insert("cheat_stock_materials", std::sync::Mutex::new(false));
        data.insert("craft_request", std::sync::Mutex::new(Option::<String>::None));
        crate::notices::register(&mut data);
        let mut stock = std::collections::HashMap::new();
        stock.insert("grain_0".to_string(), 40u32);
        data.insert("home_stock", std::sync::Mutex::new(stock));
        data.insert("home_stock_outputs", std::sync::Mutex::new(Vec::<(String, u32)>::new()));
        let mut world = hecs::World::new();
        let player = world.spawn((Inventory::new(16), Controllable));
        world.spawn((humanity_core::ecs::components::AutoRefine { recipe_id: "mill".to_string(), keep: Some(6) },));
        let mut sys = CraftingSystem::new();
        let filed = |data: &DataStore| -> u32 {
            data.get::<std::sync::Mutex<Vec<(String, u32)>>>("home_stock_outputs")
                .unwrap()
                .lock()
                .unwrap()
                .iter()
                .filter(|(id, _)| id == "flour_0")
                .map(|(_, q)| *q)
                .sum()
        };
        // Stand in for the main loop: what was filed joins home storage.
        let settle = |data: &DataStore| {
            let out: Vec<(String, u32)> = std::mem::take(
                &mut *data.get::<std::sync::Mutex<Vec<(String, u32)>>>("home_stock_outputs").unwrap().lock().unwrap(),
            );
            let mut s = data
                .get::<std::sync::Mutex<std::collections::HashMap<String, u32>>>("home_stock")
                .unwrap()
                .lock()
                .unwrap();
            for (id, q) in out {
                *s.entry(id).or_insert(0) += q;
            }
        };
        for _ in 0..10 {
            sys.tick(&mut world, 1.0, &data);
            assert_eq!(world.get::<&Inventory>(player).unwrap().count_item("flour_0"), 0, "not into the backpack");
            let _ = filed(&data);
            settle(&data);
        }
        let s = data.get::<std::sync::Mutex<std::collections::HashMap<String, u32>>>("home_stock").unwrap();
        let s = s.lock().unwrap();
        let flour = s.get("flour_0").copied().unwrap_or(0);
        assert!(flour >= 6 && flour <= 9, "milled up to the keep target and rested: {flour} flour");
        assert!(s.get("grain_0").copied().unwrap_or(0) >= 28, "the rest of the grain stays whole");
    }

    /// Hand-made durable goods carry a grade from the crafter's skill; the
    /// materials in the same craft stay ungraded (2026-09-26).
    #[test]
    fn a_hand_made_tool_is_graded_and_its_materials_are_not() {
        let recipe_csv = "id,name,category,inputs,outputs,craft_time_sec,station_required,skill_required,skill_level,description\n\
             forge_hammer,Forge Hammer,crafting,iron_0:1,hammer_0:1|chips_0:1,0,,,0,test\n";
        let mut data = DataStore::new();
        data.insert("recipe_registry", RecipeRegistry::from_csv(recipe_csv.as_bytes()).unwrap());
        data.insert(
            "item_registry",
            ItemRegistry::from_csv(b"id,name,weight_kg,stack_size,volume_l,durability\niron_0,Iron,1,20,0.2,0\nhammer_0,Hammer,0.8,1,0.3,200\nchips_0,Chips,0.1,50,0.1,0\n").unwrap(),
        );
        let bytes = std::fs::read(concat!(env!("HUMANITY_REPO_ROOT"), "/data/manufacturing.ron")).unwrap();
        data.insert("quality_levels", quality::QualityLevels::from_ron(&bytes).unwrap());
        data.insert("cheat_stock_materials", std::sync::Mutex::new(false));
        data.insert("craft_request", std::sync::Mutex::new(Option::<String>::None));
        crate::notices::register(&mut data);
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(16);
        inv.add_item("iron_0", 1, 20);
        let player = world.spawn((inv, Controllable));
        *data.get::<std::sync::Mutex<Option<String>>>("craft_request").unwrap().lock().unwrap() = Some("forge_hammer".into());
        CraftingSystem::new().tick(&mut world, 0.016, &data);
        let inv = world.get::<&Inventory>(player).unwrap();
        let grade_of = |id: &str| inv.slots.iter().flatten().find(|s| s.item_id == id).map(|s| s.quality);
        // No skill: a beginner, poor or standard work.
        let g = grade_of("hammer_0").expect("the hammer was made");
        assert!((2..=3).contains(&g), "a beginner's hammer is poor or standard: {g}");
        assert_eq!(grade_of("chips_0"), Some(0), "materials stay ungraded");
    }

    /// With the real electrical system ticking (2026-09-26): a stove on an
    /// island that cannot carry it starts one craft (idle it draws nothing),
    /// is shed as soon as it works, and then stays shed, so the craft is
    /// paused once and the player is told once. It used to flip on and off
    /// every tick, start more crafts and repeat the notice.
    #[test]
    fn a_stove_short_of_power_pauses_once_and_stays_paused() {
        use humanity_core::ecs::components::{MachineType, PowerCircuit, PowerConsumer, PowerGenerator, StationLoad};
        use crate::electrical::{ElectricalSystem, PowerStatus};
        let recipe_csv = "id,name,category,inputs,outputs,craft_time_sec,station_required,skill_required,skill_level,description\n\
             fry,Fry,cooking,egg_0:1,fried_egg_0:1,2,stove_0,,0,test\n";
        let mut data = DataStore::new();
        data.insert("recipe_registry", RecipeRegistry::from_csv(recipe_csv.as_bytes()).unwrap());
        data.insert(
            "item_registry",
            ItemRegistry::from_csv(b"id,name,weight_kg,stack_size,volume_l\negg_0,Egg,0.06,12,0.1\nfried_egg_0,Fried Egg,0.05,12,0.1\n").unwrap(),
        );
        data.insert("cheat_stock_materials", std::sync::Mutex::new(false));
        data.insert("craft_request", std::sync::Mutex::new(Option::<String>::None));
        crate::notices::register(&mut data);
        data.insert("power_status", std::sync::Mutex::new(PowerStatus::default()));
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(16);
        inv.add_item("egg_0", 6, 12);
        let player = world.spawn((inv, Controllable));
        world.spawn((PowerGenerator { output_watts: 100.0, fuel_per_second: 0.0, active: true }, PowerCircuit { island: 0 }));
        world.spawn((
            MachineType("stove".into()),
            StationLoad { active_watts: 1200.0, idle_watts: 0.0 },
            PowerConsumer { draw_watts: 0.0, priority: 2, enabled: true },
            PowerCircuit { island: 0 },
        ));
        let mut power = ElectricalSystem::new(&humanity_core::storage::data_dir());
        let mut sys = CraftingSystem::new();
        for _ in 0..24 {
            *data.get::<std::sync::Mutex<Option<String>>>("craft_request").unwrap().lock().unwrap() = Some("fry".into());
            power.tick(&mut world, 0.1, &data);
            sys.tick(&mut world, 0.1, &data);
        }
        let inv = world.get::<&Inventory>(player).unwrap();
        assert_eq!(inv.count_item("egg_0"), 5, "one craft started, the rest refused");
        assert_eq!(inv.count_item("fried_egg_0"), 0, "and it stays paused without power");
        let paused = notices(&data).iter().filter(|n| n.contains("paused")).count();
        assert_eq!(paused, 1, "told once: {:?}", notices(&data));
    }

    /// An automated batch restored from a save still belongs to its machine by
    /// id (2026-09-26): its crafter entity is a stand-in until the machine
    /// respawns, so the power hold must look the machine up by id.
    #[test]
    fn a_restored_batch_holds_on_its_own_machines_power() {
        use humanity_core::ecs::components::{MachineInstanceId, PowerConsumer};
        let (data, mut world, player) = big_output_world(5.0);
        let machine = world.spawn((MachineInstanceId("bench_1".into()), PowerConsumer { draw_watts: 0.0, priority: 2, enabled: false }));
        let mut sys = CraftingSystem::new();
        sys.active_crafts.push(ActiveCraft {
            recipe_id: "make_crate".into(),
            time_remaining: 1.0,
            crafter: player,
            auto: true,
            pad: None,
            machine_id: Some("bench_1".into()),
            waiting_notified: false,
            pause_notified: false,
            cook: None,
            preserve: None,
        });
        sys.tick(&mut world, 5.0, &data);
        assert_eq!(sys.active_crafts.len(), 1, "held: its machine has no power");
        world.get::<&mut PowerConsumer>(machine).unwrap().enabled = true;
        sys.tick(&mut world, 5.0, &data);
        assert!(sys.active_crafts.is_empty(), "runs once the machine has power");
    }

    fn notices(data: &DataStore) -> Vec<String> {
        crate::notices::said(&data)
    }

    /// A manual craft whose output cannot fit is REFUSED before its inputs are
    /// spent, with a notice. It used to consume the inputs and discard the
    /// output with only a log line.
    #[test]
    fn a_craft_with_no_room_is_refused_before_spending_anything() {
        let (data, mut world, player) = big_output_world(0.0);
        // Fill the backpack's volume so a 40 L crate cannot fit.
        world.get::<&mut Inventory>(player).unwrap().volume_current_l = 64.0;
        *data.get::<std::sync::Mutex<Option<String>>>("craft_request").unwrap().lock().unwrap() =
            Some("make_crate".into());
        let mut sys = CraftingSystem::new();
        sys.tick(&mut world, 0.016, &data);
        let inv = world.get::<&Inventory>(player).unwrap();
        assert_eq!(inv.count_item("plank_0"), 5, "no input spent");
        assert_eq!(inv.count_item("crate_big_0"), 0);
        assert_eq!(notices(&data).len(), 1, "the player is told why: {:?}", notices(&data));
    }

    /// A timed craft that started with room, but whose backpack filled while
    /// it ran, WAITS when it finishes (one notice), then delivers as soon as
    /// there is room. Nothing is discarded.
    #[test]
    fn a_finished_craft_waits_for_room_instead_of_being_discarded() {
        let (data, mut world, player) = big_output_world(5.0);
        *data.get::<std::sync::Mutex<Option<String>>>("craft_request").unwrap().lock().unwrap() =
            Some("make_crate".into());
        let mut sys = CraftingSystem::new();
        sys.tick(&mut world, 1.0, &data); // started, input spent
        assert_eq!(world.get::<&Inventory>(player).unwrap().count_item("plank_0"), 4);
        world.get::<&mut Inventory>(player).unwrap().volume_current_l = 64.0; // filled meanwhile
        for _ in 0..10 {
            sys.tick(&mut world, 1.0, &data);
        }
        assert_eq!(world.get::<&Inventory>(player).unwrap().count_item("crate_big_0"), 0, "no room yet");
        assert_eq!(notices(&data).len(), 1, "told once, not every tick");
        world.get::<&mut Inventory>(player).unwrap().volume_current_l = 0.0; // room made
        sys.tick(&mut world, 1.0, &data);
        assert_eq!(world.get::<&Inventory>(player).unwrap().count_item("crate_big_0"), 1, "delivered once there is room");
    }
}

#[cfg(test)]
mod auto_refine_tests {
    use super::*;
    use humanity_core::ecs::components::{AutoRefine, Controllable};
    use crate::inventory::{Inventory, ItemRegistry};

    fn real_data() -> DataStore {
        let mut data = DataStore::new();
        data.insert(
            "recipe_registry",
            RecipeRegistry::from_csv(include_bytes!(concat!(
                env!("HUMANITY_REPO_ROOT"),
                "/data/recipes.csv"
            )))
            .expect("recipes.csv"),
        );
        data.insert(
            "item_registry",
            ItemRegistry::from_csv(include_bytes!(concat!(
                env!("HUMANITY_REPO_ROOT"),
                "/data/items.csv"
            )))
            .expect("items.csv"),
        );
        data
    }

    /// Put `stock` in home storage, the only store an automated machine draws
    /// on since BUG-150 (its inputs used to come from the backpack first). No
    /// "home_stock_outputs" channel here, so a machine's goods land in the
    /// backpack, as they do wherever there is no home storage to file into.
    fn stock_home(data: &mut DataStore, stock: &[(&str, u32)]) {
        let stock: std::collections::HashMap<String, u32> = stock.iter().map(|(id, q)| (id.to_string(), *q)).collect();
        data.insert("home_stock", std::sync::Mutex::new(stock));
    }

    fn stored(data: &DataStore, id: &str) -> u32 {
        data.get::<std::sync::Mutex<std::collections::HashMap<String, u32>>>("home_stock")
            .and_then(|m| m.lock().ok().map(|s| s.get(id).copied().unwrap_or(0)))
            .unwrap_or(0)
    }

    /// THE REFINERY RUNS ON THE CRUDE OIL IN ITS DRUM (2026-10-20). Its drum
    /// is its feed: with ten crude oil Stored in it and none in home storage it
    /// draws them, and its gasoline and diesel go to home storage, not into the
    /// drum (which holds one content at a time). The craft still trains a skill
    /// (2026-09-25: the refinery filling its drum used to skip the completion
    /// hook). Until then it took crude oil from home storage only and filled
    /// its drum with its product, so crude oil Stored in the drum sat there.
    ///
    /// Seen red with the machine's own vessel left out of its inputs and its
    /// feed list (as they were before), 2026-10-20: "the crude oil in its drum
    /// was used: 10 left (the card read [\"Refine Crude Oil — waiting for Crude
    /// Oil x10 in home storage\"])", while ten sat in the drum.
    #[test]
    fn the_refinery_runs_on_the_crude_oil_in_its_drum() {
        use crate::inventory::containers::{Container, ContainerRegistry};
        use crate::skills::SkillXPEvent;
        let mut data = real_data();
        data.insert(
            "container_registry",
            ContainerRegistry::from_bytes(
                include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/containers/types.csv")),
                include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/containers/content_classes.ron")),
            )
            .expect("container registry"),
        );
        data.insert("xp_grants", std::sync::Mutex::new(Vec::<SkillXPEvent>::new()));
        data.insert("home_stock_outputs", std::sync::Mutex::new(Vec::<(String, u32)>::new()));
        data.insert(auto_lines::LINES_KEY, std::sync::Mutex::new(Vec::<auto_lines::AutoLine>::new()));
        stock_home(&mut data, &[]);
        let mut world = hecs::World::new();
        world.spawn((Inventory::new(16), Controllable));
        // Ten crude oil in its drum, Stored the way the machine card's Store does.
        let mut drum = Container::new("steel_fuel_drum", 200.0);
        let creg = data.get::<ContainerRegistry>("container_registry").unwrap();
        let unit_l = data.get::<ItemRegistry>("item_registry").unwrap().volume_for("oil_crude_0");
        assert_eq!(
            creg.try_store(&mut drum, "oil_crude_0", "flammable", unit_l, 10),
            crate::inventory::containers::StoreOutcome::Stored { quantity: 10 }
        );
        let refinery = world.spawn((AutoRefine { recipe_id: "refine_crude".to_string(), keep: None }, drum));
        let mut sys = CraftingSystem::new();
        sys.tick(&mut world, 1.0, &data);
        let status = auto_lines::lines(&data);
        for _ in 0..160 {
            sys.tick(&mut world, 1.0, &data); // refine_crude is a 150 s recipe
        }
        let drum = world.get::<&Container>(refinery).unwrap();
        assert_eq!(drum.current_qty, 0, "the crude oil in its drum was used: {} left (the card read {status:?})", drum.current_qty);
        assert_eq!(drum.current_content_item, None, "and the drum holds no product");
        let mut filed = data.get::<std::sync::Mutex<Vec<(String, u32)>>>("home_stock_outputs").unwrap().lock().unwrap().clone();
        filed.sort();
        assert_eq!(filed, vec![("diesel_0".to_string(), 4), ("gasoline_0".to_string(), 6)], "its fuels went to home storage");
        let grants = data.get::<std::sync::Mutex<Vec<SkillXPEvent>>>("xp_grants").unwrap().lock().unwrap().clone();
        assert_eq!(grants.len(), 1, "the craft still trained a skill");
    }

    /// GASOLINE AND DIESEL (2026-10-20). The fuel refinery's recipe distils
    /// crude oil into both at EIA's split of a barrel's volume (46.6% gasoline,
    /// 29.7% diesel), each the nearest whole litre to that share of the crude's
    /// own items.csv volume (10 crude of 1.25 L: 6 gasoline and 4 diesel), they
    /// are litre items at their cited densities, and the backup generator in
    /// both homes burns the gasoline. "Refined Fuel" stood in for both and is
    /// gone from the data.
    ///
    /// Seen red on the data before (2026-10-20): "the fuel refinery's recipe
    /// makes [(\"fuel_refined_0\", 2)]: gasoline and diesel" (and items.csv had no
    /// gasoline_0). The split, seen red on the first gasoline recipe, which took
    /// a crude unit as about a litre: "gasoline_0: 5 L from 12.5 L of crude oil,
    /// where EIA's 46.6% is 5.82 L" (2026-10-20).
    #[test]
    fn the_refinery_makes_gasoline_and_diesel_and_the_generator_burns_the_gasoline() {
        let data = real_data();
        let recipes = data.get::<RecipeRegistry>("recipe_registry").unwrap();
        let items = data.get::<ItemRegistry>("item_registry").unwrap();
        let home = crate::grow_machines::load_home(
            &std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/machines/home.ron"),
        )
        .expect("home.ron");
        let auto = home.catalog["fuel_refinery"].auto_recipe.clone().expect("the refinery runs by itself");
        let r = &recipes.recipes[&auto];
        assert_eq!(r.inputs, vec![("oil_crude_0".to_string(), 10)], "from ten crude oil");
        let crude_l = 10.0 * items.volume_for("oil_crude_0");
        for (id, share) in [("gasoline_0", 0.466_f32), ("diesel_0", 0.297)] {
            let made_l = r.outputs.iter().find(|(o, _)| o == id).map_or(0.0, |(_, n)| *n as f32 * items.volume_for(id));
            let want = crude_l * share;
            assert!(
                (made_l - want).abs() <= 0.5,
                "{id}: {made_l} L from {crude_l} L of crude oil, where EIA's {:.1}% is {want:.2} L",
                share * 100.0
            );
        }
        let mut made = r.outputs.clone();
        made.sort();
        assert_eq!(
            made,
            vec![("diesel_0".to_string(), 4), ("gasoline_0".to_string(), 6)],
            "the fuel refinery's recipe makes {:?}: gasoline and diesel",
            r.outputs
        );
        for (id, kg) in [("gasoline_0", 0.745), ("diesel_0", 0.847)] {
            let d = items.items.get(id).unwrap_or_else(|| panic!("{id} is an item"));
            assert!((d.mass_kg - kg).abs() < 1e-6 && (d.volume_l - 1.0).abs() < 1e-6, "{id}: a litre at {kg} kg");
            assert_eq!(d.content_class, "flammable", "{id}");
        }
        assert!(!items.items.contains_key("fuel_refined_0"), "Refined Fuel is retired");
        for file in ["home.ron", "home_solo.ron"] {
            let h = crate::grow_machines::load_home(
                &std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/machines").join(file),
            )
            .expect("home");
            assert_eq!(h.catalog["generator_portable"].fuels(), ["gasoline_0".to_string()], "{file}");
        }
    }

    /// Economy automation Phase 1 (v0.663): a smelter machine with an AutoRefine
    /// marker refines ore sitting in HOME STORAGE into iron with ZERO craft
    /// clicks -- inputs consumed, timed batch, output delivered. No skill gate:
    /// owning the machine is the unlock.
    #[test]
    fn auto_refine_smelts_home_stock_without_a_craft_click() {
        let mut data = real_data();
        stock_home(&mut data, &[("iron_ore_0", 2), ("coal_0", 1)]);
        let mut world = hecs::World::new();
        let player = world.spawn((Inventory::new(16), Controllable));
        world.spawn((AutoRefine { recipe_id: "smelt_iron".to_string(), keep: None },));

        let mut sys = CraftingSystem::new();
        for _ in 0..12 {
            sys.tick(&mut world, 1.0, &data); // smelt_iron is a 10s recipe
        }
        let inv = world.get::<&Inventory>(player).unwrap();
        assert_eq!(inv.count_item("iron_beads_g"), 5000, "ore auto-refined into iron");
        assert_eq!(stored(&data, "iron_ore_0"), 0, "inputs were consumed");
        assert_eq!(stored(&data, "coal_0"), 0, "coal was consumed");
    }

    /// THE LIVING-ECOSYSTEM CHAIN (operator vision, 2026-07-01): commission ONE
    /// mining drone and then touch nothing -- the drone brings home a load of rock (2026-12-22; ore
    /// until then), the refinery takes it apart into iron and the rest, and the
    /// workbench auto-crafts some of the iron + a wood plank into a hammer. Raw rock in
    /// space becomes a tool on the shelf with zero further interaction.
    ///
    /// Since BUG-150 (2026-10-04) the home stock is HOME STORAGE, as in a
    /// session: the drone files its haul there and the machines draw only on
    /// it, never on the backpack, and this test plays the main loop's part
    /// (each tick, what was filed is put away). The backpack is never touched.
    #[test]
    fn full_chain_drone_rock_becomes_a_hammer_untouched() {
        use humanity_core::ecs::components::AsteroidBody;

        let mut data = real_data();
        crate::refining::load_into(&mut data, &std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
        crate::refining::set_pace(&mut data, crate::refining::Pace::Simplified { faster: 60.0 });
        // The ONLY player action in this test: commission the drone.
        data.insert("commission_drone", std::sync::Mutex::new(Some("rock".to_string())));
        // The home already holds the hammer's wood; the IRON comes from space.
        stock_home(&mut data, &[("wood_plank_0", 1)]);
        data.insert("home_stock_outputs", std::sync::Mutex::new(Vec::<(String, u32)>::new()));
        // The main loop after each tick: what was filed joins home storage.
        let put_away = |data: &DataStore| {
            let filed: Vec<(String, u32)> = std::mem::take(
                &mut *data.get::<std::sync::Mutex<Vec<(String, u32)>>>("home_stock_outputs").unwrap().lock().unwrap(),
            );
            let mut s = data
                .get::<std::sync::Mutex<std::collections::HashMap<String, u32>>>("home_stock")
                .unwrap()
                .lock()
                .unwrap();
            for (id, q) in filed {
                *s.entry(id).or_insert(0) += q;
            }
        };

        let mut world = hecs::World::new();
        let player = world.spawn((Inventory::new(16), Controllable));
        world.spawn((AsteroidBody {
            id: "rock".to_string(),
            name: "rock".to_string(),
            kind: "metallic".into(),
            diameter_m: 100.0,
            rock_t: 2.0e6,
            position: [0.0, 0.0, 0.0],
        },));
        world.spawn((AutoRefine { recipe_id: "refine_rock".to_string(), keep: None },));
        world.spawn((AutoRefine { recipe_id: "craft_hammer".to_string(), keep: None },));

        let mut drones = crate::mining::DroneSystem::new();
        let mut crafting = CraftingSystem::new();
        for _ in 0..60 {
            drones.tick(&mut world, 1.0, &data);
            crafting.tick(&mut world, 1.0, &data);
            put_away(&data);
        }

        assert!(
            stored(&data, "hammer_0") >= 1,
            "drone rock should have become a hammer with zero interaction (have: iron={} g, rock={} g)",
            stored(&data, "iron_beads_g"),
            stored(&data, "rock_metal_g"),
        );
        let inv = world.get::<&Inventory>(player).unwrap();
        assert_eq!(inv.slots.iter().flatten().count(), 0, "the backpack was never touched");
    }

    /// Review fix (2026-07-01): creative mode must NOT turn auto machines into
    /// item printers -- automation always requires real inputs, so an empty
    /// home stock produces nothing even with creative_mode on (which is the
    /// app's default and used to mint hammers from the title screen forever).
    #[test]
    fn creative_mode_does_not_let_machines_print_items() {
        let mut data = real_data();
        data.insert("creative_mode", std::sync::Mutex::new(true));
        let mut world = hecs::World::new();
        let player = world.spawn((Inventory::new(16), Controllable)); // EMPTY stock
        world.spawn((AutoRefine { recipe_id: "smelt_iron".to_string(), keep: None },));
        world.spawn((AutoRefine { recipe_id: "craft_hammer".to_string(), keep: None },));

        let mut sys = CraftingSystem::new();
        for _ in 0..30 {
            sys.tick(&mut world, 1.0, &data);
        }
        let inv = world.get::<&Inventory>(player).unwrap();
        assert_eq!(inv.count_item("iron_beads_g"), 0, "no inputs = no iron, even creative");
        assert_eq!(inv.count_item("hammer_0"), 0, "no inputs = no hammers, even creative");
    }

    /// Review fix (2026-07-01): two machines sharing recipe inputs must not
    /// both start from ONE batch of stock (the same-tick TOCTOU that minted two
    /// batches from 2 ore + 1 coal). Exactly one batch's output may appear.
    #[test]
    fn two_machines_sharing_inputs_cannot_duplicate() {
        let mut data = real_data();
        stock_home(&mut data, &[("iron_ore_0", 2), ("coal_0", 1)]);
        let mut world = hecs::World::new();
        let player = world.spawn((Inventory::new(16), Controllable));
        world.spawn((AutoRefine { recipe_id: "smelt_iron".to_string(), keep: None },));
        world.spawn((AutoRefine { recipe_id: "smelt_iron".to_string(), keep: None },)); // second smelter

        let mut sys = CraftingSystem::new();
        for _ in 0..25 {
            sys.tick(&mut world, 1.0, &data);
        }
        let inv = world.get::<&Inventory>(player).unwrap();
        assert_eq!(
            inv.count_item("iron_beads_g"),
            5000,
            "one batch of inputs must yield exactly one batch of iron, never two"
        );
    }

    /// Review fix (2026-07-01): a machine despawned mid-batch (load_world
    /// respawns every HomeMachine on Enter World) must not destroy the batch --
    /// the consumed inputs still come back as outputs into the home inventory.
    #[test]
    fn machine_despawned_mid_batch_still_delivers_to_home() {
        let mut data = real_data();
        stock_home(&mut data, &[("iron_ore_0", 2), ("coal_0", 1)]);
        let mut world = hecs::World::new();
        let player = world.spawn((Inventory::new(16), Controllable));
        let smelter = world.spawn((AutoRefine { recipe_id: "smelt_iron".to_string(), keep: None },));

        let mut sys = CraftingSystem::new();
        sys.tick(&mut world, 1.0, &data); // batch starts (inputs consumed)
        assert_eq!(stored(&data, "iron_ore_0"), 0, "batch consumed the ore");
        world.despawn(smelter).unwrap(); // the world-reload despawn
        for _ in 0..12 {
            sys.tick(&mut world, 1.0, &data);
        }
        let inv = world.get::<&Inventory>(player).unwrap();
        assert_eq!(
            inv.count_item("iron_beads_g"),
            5000,
            "the in-flight batch must complete into the home inventory, not vanish"
        );
    }

    /// Craft batches survive a restart (2026-09-25). A batch's inputs are spent
    /// when it starts, so dropping it at exit destroyed them. The save carries
    /// it by machine instance id, and after the restart the RESPAWNED machine
    /// (a new entity) must read as busy with it, not start a second batch
    /// beside it. Stock for two batches, so a double start would show.
    #[test]
    fn in_flight_batch_survives_a_restart_without_doubling_up() {
        use humanity_core::ecs::components::MachineInstanceId;
        let mut data = real_data();
        data.insert("active_crafts_export", std::sync::Mutex::new(Vec::<CraftSave>::new()));
        data.insert("restore_active_crafts", std::sync::Mutex::new(Option::<Vec<CraftSave>>::None));
        let smelter = || (AutoRefine { recipe_id: "smelt_iron".to_string(), keep: None }, MachineInstanceId("smelter_1".to_string()));

        // Session 1: the batch starts and is 3 s in when the game closes.
        stock_home(&mut data, &[("iron_ore_0", 4), ("coal_0", 2)]);
        let mut world = hecs::World::new();
        world.spawn((Inventory::new(16), Controllable));
        world.spawn(smelter());
        let mut sys = CraftingSystem::new();
        sys.tick(&mut world, 3.0, &data);
        let saved = data
            .get::<std::sync::Mutex<Vec<CraftSave>>>("active_crafts_export")
            .unwrap()
            .lock()
            .unwrap()
            .clone();
        assert_eq!(saved.len(), 1, "the batch is published for the save");
        assert_eq!(saved[0].machine_id.as_deref(), Some("smelter_1"));
        assert!(saved[0].auto && (saved[0].time_remaining - 7.0).abs() < 1e-4);

        // Session 2: the saved home storage (one batch already spent), a new
        // system, the batch restored before the home's machines exist.
        stock_home(&mut data, &[("iron_ore_0", 2), ("coal_0", 1)]);
        let mut world = hecs::World::new();
        let player = world.spawn((Inventory::new(16), Controllable));
        let mut sys = CraftingSystem::new();
        *data
            .get::<std::sync::Mutex<Option<Vec<CraftSave>>>>("restore_active_crafts")
            .unwrap()
            .lock()
            .unwrap() = Some(saved);
        sys.tick(&mut world, 0.0, &data);
        world.spawn(smelter()); // world entry spawns the machine: a NEW entity
        sys.tick(&mut world, 1.0, &data);
        assert_eq!(
            stored(&data, "iron_ore_0"),
            2,
            "the respawned machine is busy with the restored batch, not starting another"
        );
        for _ in 0..20 {
            sys.tick(&mut world, 1.0, &data);
        }
        let inv = world.get::<&Inventory>(player).unwrap();
        assert_eq!(inv.count_item("iron_beads_g"), 2 * 5000, "the restored batch delivered, then the next one ran");
        assert_eq!(stored(&data, "iron_ore_0"), 0);
    }

    /// Review fix (2026-07-01): a FULL home inventory must stop batches from
    /// starting at all (no input consumption), instead of grinding the whole
    /// stock into overflow-discarded outputs.
    #[test]
    fn full_inventory_blocks_batch_start_without_consuming() {
        let mut data = real_data();
        // No home storage channel to file into, so the iron would go to the
        // backpack; the inputs wait in home storage (BUG-150).
        stock_home(&mut data, &[("iron_ore_0", 4), ("coal_0", 2)]);
        let mut world = hecs::World::new();
        // A backpack with no VOLUME left for any iron. (Until 2026-09-25 this
        // was "2 slots, both taken", but slots grow for any volume-legal add
        // since v0.735, so slots are not what makes a backpack full.)
        let mut inv = Inventory::new(2);
        inv.volume_current_l = inv.volume_capacity_l;
        let player = world.spawn((inv, Controllable));
        world.spawn((AutoRefine { recipe_id: "smelt_iron".to_string(), keep: None },));

        let mut sys = CraftingSystem::new();
        for _ in 0..25 {
            sys.tick(&mut world, 1.0, &data);
        }
        assert_eq!(stored(&data, "iron_ore_0"), 4, "inputs untouched while outputs cannot fit");
        assert_eq!(stored(&data, "coal_0"), 2, "coal untouched while outputs cannot fit");
        assert_eq!(world.get::<&Inventory>(player).unwrap().count_item("iron_beads_g"), 0);
    }

    /// Craft timers run on GAME time (v0.663): at time_scale 10 a 10s recipe
    /// completes in ~1s of real dt; at scale 1 it takes the full 10s.
    #[test]
    fn craft_timers_respect_time_scale() {
        let mut data = real_data();
        let mut gt = crate::time::GameTime::default();
        gt.time_scale = 10.0;
        data.insert("game_time", std::sync::Mutex::new(gt));
        stock_home(&mut data, &[("iron_ore_0", 2), ("coal_0", 1)]);

        let mut world = hecs::World::new();
        let player = world.spawn((Inventory::new(16), Controllable));
        world.spawn((AutoRefine { recipe_id: "smelt_iron".to_string(), keep: None },));

        let mut sys = CraftingSystem::new();
        // 3 ticks of 1s at 10x = 30 scaled seconds; the 10s smelt must be done.
        for _ in 0..3 {
            sys.tick(&mut world, 1.0, &data);
        }
        let inv = world.get::<&Inventory>(player).unwrap();
        assert!(
            inv.has_item("iron_beads_g", 5000),
            "at 10x time scale the 10s smelt completes within 3 real seconds"
        );
    }
}

#[cfg(test)]
mod vehicle_factory_tests {
    use super::*;
    use humanity_core::ecs::components::{AutoRefine, Controllable, Name, Transform, Vehicle};
    use crate::inventory::{Inventory, ItemRegistry};
    use crate::vehicles::VehicleKitRegistry;

    /// Real data files: recipes (assemble_truck among them), items, and the vehicle
    /// kit registry -- the factory branch resolves vehicle outputs through it.
    fn factory_data() -> DataStore {
        let mut data = DataStore::new();
        data.insert(
            "recipe_registry",
            RecipeRegistry::from_csv(include_bytes!(concat!(
                env!("HUMANITY_REPO_ROOT"),
                "/data/recipes.csv"
            )))
            .expect("recipes.csv"),
        );
        data.insert(
            "item_registry",
            ItemRegistry::from_csv(include_bytes!(concat!(
                env!("HUMANITY_REPO_ROOT"),
                "/data/items.csv"
            )))
            .expect("items.csv"),
        );
        data.insert(
            "vehicle_kit_registry",
            VehicleKitRegistry::from_ron(include_bytes!(concat!(
                env!("HUMANITY_REPO_ROOT"),
                "/data/vehicles/kits.ron"
            )))
            .expect("kits.ron"),
        );
        data
    }

    /// What the shipped recipe asks for one truck: its own weight in metal, rubber and plastic,
    /// read from the recipe so these tests follow it (they held a copy of the bill until
    /// 2026-12-22).
    pub(super) fn truck_bill(data: &DataStore) -> Vec<(String, u32)> {
        data.get::<RecipeRegistry>("recipe_registry").unwrap().recipes["assemble_truck"].inputs.clone()
    }

    /// One truck's materials in the BACKPACK: what a hand craft spends.
    fn truck_materials(data: &DataStore, inv: &mut Inventory) {
        for (id, need) in truck_bill(data) {
            inv.add_item(&id, need, 1_000_000);
        }
    }

    /// One truck's materials in HOME STORAGE, the only store the assembler,
    /// an automated machine, draws on since BUG-150.
    fn truck_materials_at_home(data: &mut DataStore) {
        let stock: std::collections::HashMap<String, u32> = truck_bill(data).into_iter().collect();
        data.insert("home_stock", std::sync::Mutex::new(stock));
    }

    fn stored(data: &DataStore, id: &str) -> u32 {
        data.get::<std::sync::Mutex<std::collections::HashMap<String, u32>>>("home_stock")
            .and_then(|m| m.lock().ok().map(|s| s.get(id).copied().unwrap_or(0)))
            .unwrap_or(0)
    }

    fn assembler_at(world: &mut hecs::World, pos: glam::Vec3) -> hecs::Entity {
        world.spawn((
            AutoRefine { recipe_id: "assemble_truck".to_string(), keep: None },
            Transform { position: pos, rotation: glam::Quat::IDENTITY, scale: glam::Vec3::ONE },
        ))
    }

    fn vehicles(world: &mut hecs::World) -> Vec<(String, glam::Vec3)> {
        world
            .query_mut::<(&Vehicle, &Transform)>()
            .into_iter()
            .map(|(v, t)| (v.item_id.clone(), t.position))
            .collect()
    }

    /// THE STAGE 2 HEADLINE: an assembler machine with materials in the home
    /// stock rolls a REAL truck onto the pad in front of it, untouched -- the
    /// vehicle is a world entity, NOT an inventory item.
    #[test]
    fn auto_assembler_rolls_a_truck_onto_the_pad() {
        let mut data = factory_data();
        truck_materials_at_home(&mut data);
        let mut world = hecs::World::new();
        let player = world.spawn((Inventory::new(16), Controllable));
        let machine_pos = glam::Vec3::new(10.0, 0.0, -4.0);
        assembler_at(&mut world, machine_pos);

        let mut sys = CraftingSystem::new();
        for _ in 0..185 {
            sys.tick(&mut world, 1.0, &data); // assemble_truck is a 180 s recipe
        }

        let v = vehicles(&mut world);
        assert_eq!(v.len(), 1, "one truck rolled out");
        assert_eq!(v[0].0, "truck_pickup_0");
        let expected = machine_pos + glam::Vec3::new(0.0, 0.0, PAD_OFFSET_M);
        assert!(
            (v[0].1 - expected).length() < 1e-3,
            "truck at the pad in front of the machine (got {:?}, want {expected:?})",
            v[0].1
        );
        // The spawned entity is a full vehicle (seat + name), same tuple Stage 1 deploys.
        assert_eq!(
            world.query_mut::<(&Vehicle, &Name)>().into_iter().count(),
            1,
            "vehicle carries a Name"
        );
        let inv = world.get::<&Inventory>(player).unwrap();
        assert_eq!(inv.count_item("truck_pickup_0"), 0, "the truck is NOT an inventory item");
        for (id, _) in truck_bill(&data) {
            assert_eq!(stored(&data, &id), 0, "{id} consumed");
        }
    }

    /// v0.737 (operator field report: "there IS iron in my inventory and/or
    /// garage"): auto machines draw from HOME STORAGE, the mirrored home-stock
    /// map (lib.rs drains that decrement from the GUI containers after the
    /// tick). Since BUG-150 (2026-10-04) it is the only place they draw from:
    /// a backpack holding a whole truck's materials is left alone, and the
    /// truck is built from what home storage holds, its spare steel kept.
    /// (Until BUG-150 this test pinned the opposite, "backpack first".)
    #[test]
    fn auto_machine_builds_from_home_stock_and_leaves_the_backpack_alone() {
        let mut data = factory_data();
        truck_materials_at_home(&mut data);
        let bill = truck_bill(&data);
        let steel = bill.iter().find(|(id, _)| id == "steel_beads_g").map(|(_, n)| *n).expect("a truck takes steel");
        data.get::<std::sync::Mutex<std::collections::HashMap<String, u32>>>("home_stock")
            .unwrap()
            .lock()
            .unwrap()
            .insert("steel_beads_g".to_string(), steel + 5_000); // one truck's, and 5 kg spare
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(16);
        truck_materials(&data, &mut inv); // a whole truck's worth, carried
        let player = world.spawn((inv, Controllable));
        assembler_at(&mut world, glam::Vec3::ZERO);

        let mut sys = CraftingSystem::new();
        for _ in 0..185 {
            sys.tick(&mut world, 1.0, &data);
        }

        assert_eq!(vehicles(&mut world).len(), 1, "truck built from home storage");
        assert_eq!(stored(&data, "rubber_pellets_g"), 0, "home storage gave the rubber");
        assert_eq!(stored(&data, "steel_beads_g"), 5_000, "and the steel, its spare kept");
        let inv = world.get::<&Inventory>(player).unwrap();
        for (id, need) in bill {
            assert_eq!(inv.count_item(&id), need, "the backpack is left alone: {id}");
        }
    }

    /// A FULL backpack must not stall the assembly line: the vehicle output
    /// needs no inventory slot (outputs_fit skips vehicle-class outputs), so
    /// production proceeds where a normal recipe would be blocked.
    #[test]
    fn full_inventory_does_not_block_the_assembly_line() {
        let mut data = factory_data();
        truck_materials_at_home(&mut data);
        let mut world = hecs::World::new();
        // Exactly 4 slots, all holding junk. ZERO free slots and no stack
        // headroom for anything new.
        let mut inv = Inventory::new(4);
        for junk in ["hammer_0", "bandage_0", "wrench_0", "rope_0"] {
            inv.add_item(junk, 1, 1);
        }
        assert_eq!(inv.slots.iter().filter(|s| s.is_none()).count(), 0, "no free slot");
        world.spawn((inv, Controllable));
        assembler_at(&mut world, glam::Vec3::ZERO);

        let mut sys = CraftingSystem::new();
        for _ in 0..185 {
            sys.tick(&mut world, 1.0, &data);
        }
        assert_eq!(vehicles(&mut world).len(), 1, "truck produced despite a full backpack");
    }

    /// The machine despawning mid-batch (load_world respawns every HomeMachine)
    /// must not lose the vehicle: it rolls out at the pad captured at START.
    #[test]
    fn machine_despawned_mid_batch_still_rolls_out_at_the_pad() {
        let mut data = factory_data();
        truck_materials_at_home(&mut data);
        let mut world = hecs::World::new();
        world.spawn((Inventory::new(16), Controllable));
        let machine_pos = glam::Vec3::new(-7.0, 0.0, 2.0);
        let machine = assembler_at(&mut world, machine_pos);

        let mut sys = CraftingSystem::new();
        sys.tick(&mut world, 1.0, &data); // batch starts, pad captured
        world.despawn(machine).expect("despawn machine mid-batch");
        for _ in 0..185 {
            sys.tick(&mut world, 1.0, &data);
        }

        let v = vehicles(&mut world);
        assert_eq!(v.len(), 1, "the batch's consumed inputs still became a vehicle");
        let expected = machine_pos + glam::Vec3::new(0.0, 0.0, PAD_OFFSET_M);
        assert!(
            (v[0].1 - expected).length() < 1e-3,
            "vehicle at the CAPTURED pad (got {:?}, want {expected:?})",
            v[0].1
        );
    }

    /// A MANUAL vehicle craft (the player clicks Assemble Pickup Truck at the station)
    /// rolls the truck out in front of the PLAYER, not into the inventory.
    #[test]
    fn manual_vehicle_craft_spawns_at_the_crafter_not_in_inventory() {
        let data = factory_data();
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(16);
        truck_materials(&data, &mut inv);
        // assemble_truck requires mechanics level 2 (gating starts at 2).
        let mut skills = crate::skills::PlayerSkills::new();
        skills.skills.insert(
            "mechanics".to_string(),
            crate::skills::SkillProgress { level: 2, xp: 0 },
        );
        let player_pos = glam::Vec3::new(1.0, 0.0, 1.0);
        let player = world.spawn((
            inv,
            Controllable,
            skills,
            Transform { position: player_pos, rotation: glam::Quat::IDENTITY, scale: glam::Vec3::ONE },
        ));

        let mut sys = CraftingSystem::new();
        sys.request_craft("assemble_truck".to_string(), player);
        for _ in 0..185 {
            sys.tick(&mut world, 1.0, &data);
        }

        let v = vehicles(&mut world);
        assert_eq!(v.len(), 1, "manual craft produced the truck");
        let inv = world.get::<&Inventory>(player).unwrap();
        assert_eq!(inv.count_item("truck_pickup_0"), 0, "not an inventory item");
        assert!(
            (v[0].1 - player_pos).length() <= PAD_OFFSET_M + 1e-3,
            "truck rolled out next to the player"
        );
    }


    /// Live production status (v0.681, operator feedback): an idle assembler
    /// says exactly WHY ("waiting for Steel Beads 1,200 kg"), and a running batch
    /// reports a live percentage instead of an authored "assembling" string.
    #[test]
    fn production_status_reports_why_idle_and_live_progress() {
        let mut data = factory_data();
        data.insert(auto_lines::LINES_KEY, std::sync::Mutex::new(Vec::<auto_lines::AutoLine>::new()));
        let mut world = hecs::World::new();
        // Empty stock: the line must WAIT and say what for.
        world.spawn((Inventory::new(16), Controllable));
        assembler_at(&mut world, glam::Vec3::ZERO);

        let mut sys = CraftingSystem::new();
        sys.tick(&mut world, 1.0, &data);
        let status = auto_lines::lines(&data);
        assert_eq!(status.len(), 1);
        assert!(
            matches!(&status[0].state, auto_lines::AutoState::Waiting { name, short: 1_200_000, in_drum: false, .. } if name == "Steel Beads"),
            "idle line names the first missing input and where it looks: {status:?}"
        );

        // Stock the materials in home storage (BUG-150: where the machine
        // looks): the next ticks report starting, then a percent.
        truck_materials_at_home(&mut data);
        sys.tick(&mut world, 1.0, &data); // starts
        for _ in 0..89 {
            sys.tick(&mut world, 1.0, &data); // about 90 s into the 180 s batch
        }
        let status = auto_lines::lines(&data);
        assert_eq!(status.len(), 1);
        assert!(
            matches!(status[0].state, auto_lines::AutoState::Working { .. }),
            "mid-batch line reports live progress: {status:?}"
        );
    }

    /// A MACHINE WITH NO PLACE HERE DELIVERS TO THE HOME: the dock's printer, which has no pose, finishes a
    /// truck out of home storage, and the truck waits to be parked at the home's berth (`ToPark`, with its body's
    /// size). With a pad's worth of vehicles standing about already it starts none.
    #[test]
    fn a_machine_with_no_place_here_delivers_the_vehicle_to_the_home() {
        use humanity_core::ecs::components::ToPark;
        for (standing, made) in [(0, 1), (MAX_PAD_LANES, 0)] {
            let mut data = factory_data();
            truck_materials_at_home(&mut data);
            let mut world = hecs::World::new();
            world.spawn((Inventory::new(16), Controllable));
            world.spawn((AutoRefine { recipe_id: "assemble_truck".to_string(), keep: None },));
            for n in 0..standing {
                let at = Transform { position: glam::Vec3::X * n as f32 * 6.0, rotation: glam::Quat::IDENTITY, scale: glam::Vec3::ONE };
                world.spawn((Vehicle { item_id: "rover_0".to_string() }, at));
            }
            let mut sys = CraftingSystem::new();
            for _ in 0..185 {
                sys.tick(&mut world, 1.0, &data);
            }
            let waiting: Vec<(String, (f32, f32))> = world.query::<(&Vehicle, &ToPark)>().iter().map(|(v, p)| (v.item_id.clone(), p.size)).collect();
            assert_eq!(waiting.len(), made, "beside {standing} standing vehicles: {waiting:?}");
            if made == 1 {
                assert!(waiting[0].0 == "truck_pickup_0" && waiting[0].1 .0 > 4.0, "a truck, with its length: {waiting:?}");
            }
            assert_eq!(stored(&data, "steel_beads_g") > 0, made == 0, "its materials are {}", if made == 0 { "left alone" } else { "used" });
        }
    }

    /// The dock printer's data hangs together: each vehicle it finishes is a recipe of its own station whose
    /// output is a vehicle in kits.ron, and the machine that runs them is the ship's, in no home's layout.
    #[test]
    fn the_dock_printers_data_is_wired() {
        let (data, kits) = (factory_data(), VehicleKitRegistry::from_ron(include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/vehicles/kits.ron"))).expect("kits.ron"));
        let recipes = data.get::<RecipeRegistry>("recipe_registry").unwrap();
        for (recipe_id, vehicle_item) in [("build_rover", "rover_0"), ("assemble_truck", "truck_pickup_0"), ("assemble_nova", "car_nova_1975_0")] {
            let r = &recipes.recipes[recipe_id];
            assert_eq!((r.required_station.as_deref(), r.outputs[0].0.as_str()), (Some("dock_printer_0"), vehicle_item), "{recipe_id}");
            assert!(kits.get_vehicle(vehicle_item).is_some(), "{vehicle_item} resolves as a vehicle in kits.ron");
        }
        let catalog = humanity_ship::machines::MachineCatalog::load(Some(std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data/machines"))));
        let dock = &catalog.defs()["dock_printer"];
        assert_eq!((dock.shared, dock.auto_recipe.as_deref()), (true, Some("dock_prints")));
        for home in ["home.ron", "home_cell.ron", "home_solo.ron"] {
            let text = std::fs::read_to_string(format!("{}/data/machines/{home}", env!("HUMANITY_REPO_ROOT"))).unwrap();
            assert!(!text.contains("\"dock_printer\""), "{home} places the ship's own printer");
        }
    }
}

#[cfg(test)]
mod factory_review_fix_tests {
    use super::*;
    use humanity_core::ecs::components::{AutoRefine, Controllable, Transform, Vehicle, VehicleSeat, Velocity};
    use crate::inventory::{Inventory, ItemRegistry};
    use crate::vehicles::VehicleKitRegistry;

    fn factory_data() -> DataStore {
        let mut data = DataStore::new();
        data.insert(
            "recipe_registry",
            RecipeRegistry::from_csv(include_bytes!(concat!(
                env!("HUMANITY_REPO_ROOT"),
                "/data/recipes.csv"
            )))
            .expect("recipes.csv"),
        );
        data.insert(
            "item_registry",
            ItemRegistry::from_csv(include_bytes!(concat!(
                env!("HUMANITY_REPO_ROOT"),
                "/data/items.csv"
            )))
            .expect("items.csv"),
        );
        data.insert(
            "vehicle_kit_registry",
            VehicleKitRegistry::from_ron(include_bytes!(concat!(
                env!("HUMANITY_REPO_ROOT"),
                "/data/vehicles/kits.ron"
            )))
            .expect("kits.ron"),
        );
        data.insert("abort_active_crafts", std::sync::Mutex::new(false));
        data
    }

    /// Materials for `n` trucks in HOME STORAGE, the only store the assembler, an
    /// automated machine, draws on since BUG-150.
    fn trucks_at_home(data: &mut DataStore, n: u32) {
        let bill = super::vehicle_factory_tests::truck_bill(data);
        let stock: std::collections::HashMap<String, u32> = bill.into_iter().map(|(id, need)| (id, need * n)).collect();
        data.insert("home_stock", std::sync::Mutex::new(stock));
    }

    fn stored(data: &DataStore, id: &str) -> u32 {
        data.get::<std::sync::Mutex<std::collections::HashMap<String, u32>>>("home_stock")
            .and_then(|m| m.lock().ok().map(|s| s.get(id).copied().unwrap_or(0)))
            .unwrap_or(0)
    }

    fn assembler_at(world: &mut hecs::World, pos: glam::Vec3) -> hecs::Entity {
        world.spawn((
            AutoRefine { recipe_id: "assemble_truck".to_string(), keep: None },
            Transform { position: pos, rotation: glam::Quat::IDENTITY, scale: glam::Vec3::ONE },
        ))
    }

    fn truck_positions(world: &mut hecs::World) -> Vec<glam::Vec3> {
        world
            .query_mut::<(&Vehicle, &Transform)>()
            .into_iter()
            .map(|(_v, t)| t.position)
            .collect()
    }

    /// Review fix (v0.679): consecutive batches must park in DIFFERENT lanes.
    /// The pre-fix per-call lane counter reset every completion, so batch after
    /// batch spawned coincident trucks at the identical pad point.
    #[test]
    fn second_batch_parks_in_the_next_lane() {
        let mut data = factory_data();
        trucks_at_home(&mut data, 2); // materials for exactly TWO trucks
        let mut world = hecs::World::new();
        world.spawn((Inventory::new(16), Controllable));
        assembler_at(&mut world, glam::Vec3::ZERO);

        let mut sys = CraftingSystem::new();
        for _ in 0..370 {
            sys.tick(&mut world, 1.0, &data); // two back-to-back 180 s batches
        }

        let v = truck_positions(&mut world);
        assert_eq!(v.len(), 2, "both batches produced");
        let gap = (v[0] - v[1]).length();
        assert!(
            (gap - PAD_SPACING_M).abs() < 1e-3,
            "the second truck parks one lane down, not inside the first (gap {gap})"
        );
    }

    /// Review fix (v0.679): a FULL pad pauses the assembly line -- the batch is
    /// never started and NO inputs are consumed (the item-recipe grinder guard,
    /// extended to pad space). Freeing a lane resumes production.
    #[test]
    fn assembly_line_pauses_when_the_pad_is_full_and_resumes_when_freed() {
        let mut data = factory_data();
        trucks_at_home(&mut data, 1);
        let mut world = hecs::World::new();
        world.spawn((Inventory::new(16), Controllable));
        assembler_at(&mut world, glam::Vec3::ZERO);
        // Park a vehicle in EVERY lane.
        let mut parked = Vec::new();
        for lane in 0..MAX_PAD_LANES {
            parked.push(world.spawn((
                Vehicle { item_id: "truck_pickup_0".to_string() },
                Transform {
                    position: CraftingSystem::pad_lane_pos(
                        glam::Vec3::ZERO,
                        glam::Quat::IDENTITY,
                        lane,
                    ),
                    rotation: glam::Quat::IDENTITY,
                    scale: glam::Vec3::ONE,
                },
                Velocity::default(),
                VehicleSeat { occupant_key: None, seat_type: "pilot".to_string() },
            )));
        }

        let mut sys = CraftingSystem::new();
        for _ in 0..190 {
            sys.tick(&mut world, 1.0, &data);
        }
        assert!(stored(&data, "steel_beads_g") > 0, "full pad: the line PAUSES with inputs unconsumed");
        assert_eq!(
            truck_positions(&mut world).len() as u32,
            MAX_PAD_LANES,
            "no new truck while the pad is full"
        );

        // Drive one off the lot (Stage 3 someday; despawn stands in for it).
        world.despawn(parked[3]).unwrap();
        for _ in 0..190 {
            sys.tick(&mut world, 1.0, &data);
        }
        assert_eq!(stored(&data, "steel_beads_g"), 0, "line resumed once a lane freed");
        assert_eq!(
            truck_positions(&mut world).len() as u32,
            MAX_PAD_LANES,
            "the freed lane holds the new truck"
        );
    }

    /// Review fix (v0.679): applying a save mid-batch REWINDS the world -- the
    /// in-flight batch must be dropped (the abort flag the apply site raises),
    /// exactly like an app restart, or the rewound inventory would ALSO receive
    /// the batch's truck (materials + vehicle from one batch of inputs).
    #[test]
    fn world_rewind_aborts_in_flight_batches() {
        let mut data = factory_data();
        trucks_at_home(&mut data, 1);
        let mut world = hecs::World::new();
        world.spawn((Inventory::new(16), Controllable));
        assembler_at(&mut world, glam::Vec3::ZERO);

        let mut sys = CraftingSystem::new();
        sys.tick(&mut world, 1.0, &data); // batch starts, inputs consumed

        // The launcher applies a save: the main loop raises the abort flag
        // (the apply itself would also restore inventory + despawn vehicles;
        // irrelevant here -- we assert the batch side).
        *data
            .get::<std::sync::Mutex<bool>>("abort_active_crafts")
            .unwrap()
            .lock()
            .unwrap() = true;

        for _ in 0..190 {
            sys.tick(&mut world, 1.0, &data);
        }
        assert!(
            truck_positions(&mut world).is_empty(),
            "the aborted batch must never deliver its truck"
        );
        // NOTE the follow-on: with materials still gone (this test never ran the
        // actual apply), the machine cannot restart -- matching restart semantics
        // where an unsaved in-flight batch simply vanishes and the SAVE decides
        // what materials exist.
    }
}

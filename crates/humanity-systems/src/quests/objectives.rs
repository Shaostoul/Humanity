//! Quest objective types — what the player needs to accomplish for each step.

use serde::{Deserialize, Serialize};

/// A single step in a quest chain.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestStep {
    /// Human-readable description of what to do (e.g., "Gather 10 wood").
    /// It is the HUD's quest line: shown as "<text> (1/8)" and cut at 64
    /// characters (src/gui/pages/hud.rs). It may name what the player's own
    /// front door opens on with `{front_door_opens_on}` (`quests::step_text`).
    pub description: String,
    /// The objective that must be satisfied to complete this step.
    pub objective: QuestObjective,
    /// Where it is done, a place of data/entities/destinations.ron, for a step that is no `Travel`: a quest that shows the way leads
    /// there (`QuestDef::shows_way`). Doing it anywhere else counts as well.
    #[serde(default)]
    pub place: Option<String>,
}

impl QuestStep {
    /// The place this step sends the player to.
    pub fn goes_to(&self) -> Option<&str> {
        match &self.objective {
            QuestObjective::Travel { destination } => Some(destination),
            _ => self.place.as_deref(),
        }
    }
}

/// Specific objective types that the quest system can evaluate.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum QuestObjective {
    /// Collect items — checked against player inventory.
    Gather { item_id: String, quantity: u32 },
    /// Craft items — tracked via progress counter from crafting system.
    Craft { recipe_id: String, quantity: u32 },
    /// Make items by ANY recipe that produces them (2026-10-02): counts the
    /// units made, whichever way. Smelting iron with coal and with graphite
    /// are two recipes; "make 5 kg of iron" is one goal, and a `Craft` step
    /// naming one recipe left the other route uncounted. The crafting system
    /// reports what it produces as a `make_<item_id>` event with how many (grams for a
    /// material, `humanity_core::amount`).
    Make { item_id: String, quantity: u32 },
    /// Harvest crops — tracked via progress counter from farming system.
    Harvest { crop_id: String, quantity: u32 },
    /// Build a structure — tracked via progress counter from construction system.
    Build { blueprint_id: String },
    /// Be at a destination (data/entities/destinations.ron). Complete while
    /// the player stands in it AND this is the step they are on (2026-10-04):
    /// walking past a place before the step that asks for it does not count,
    /// so the opening's last step, out of your own front door, ends where the
    /// player is, not wherever they happened to pass the door earlier.
    Travel { destination: String },
    /// Talk to an NPC — tracked via progress counter from interaction system.
    Talk { npc_id: String },
    /// Eat (2026-10-04, the opening): the food system reports each item the
    /// player actually eats as `eat_<item_id>` (FoodSystem, the consume
    /// channel the Eat button feeds), so a click on food the player does not
    /// have counts nothing. `item_id` None counts any food, Some only that item.
    /// Drinking is not eating.
    Eat {
        #[serde(default)]
        item_id: Option<String>,
        quantity: u32,
    },
    /// Plant (2026-10-04, the opening): the farming system reports each crop
    /// the player plants, from a seed in the backpack, a tower or a bed, as
    /// `plant_<plant_id>`. A crop the showcase garden or a save puts there is
    /// not planted by the player and counts nothing. `crop_id` None counts any
    /// crop, Some only that one (a plants.csv id).
    Plant {
        #[serde(default)]
        crop_id: Option<String>,
        quantity: u32,
    },
    /// Open a view of the game (2026-10-04, the opening): the interface
    /// reports each view as `view_<view>` the moment it comes on screen.
    /// "vitals" is the Avatar page's Status section, every vital with its
    /// numbers (src/gui/pages/inventory.rs).
    View { view: String },
    /// Drink (2026-11-20, E1 of docs/design/quest-chains.md 2.10): the food
    /// system reports each drink the body actually took as `drink_<item_id>`,
    /// where `eat_` is reported, so a click on a drink the player does not
    /// carry counts nothing, and eating never counts. `item_id` None counts
    /// any drink, Some only that one.
    Drink {
        #[serde(default)]
        item_id: Option<String>,
        quantity: u32,
    },
    /// Keep a reading in a band (2026-11-20, E2): `reading` is one of
    /// `quests::readings::READINGS` ("vital.hydration", "intake.water_l_24h"),
    /// held at `min` or more and `max` or less. `hours` 0 means reach it once;
    /// more means hold it that many game hours without a break (leaving the
    /// band, or `at`, starts the count again). `at` names a destination
    /// (data/entities/destinations.ron) the player must stand in. Checked on
    /// the current step only, on the game clock, so time away from the game
    /// neither counts nor breaks it.
    Keep {
        reading: String,
        #[serde(default)]
        min: Option<f32>,
        #[serde(default)]
        max: Option<f32>,
        #[serde(default)]
        hours: f32,
        #[serde(default)]
        at: Option<String>,
    },
    /// Do something the game itself notices (2026-12-27, a guest's first steps): `act` is one of
    /// `quests::ACTS`, reported as `do_<act>` the moment it happens.
    Do { act: String },
    /// Learn (2026-11-20, E3): open a guide during play. `page` is
    /// "library:<file stem>" (a Library guide, data/library/<file>.md) or
    /// "how_to:<id>" (a how-to, data/how_to/). The pages report each one the
    /// player opens as `learn_<page>`; opening counts.
    Learn { page: String },
    /// Cook (2026-11-21, cooking rung 1, docs/design/cooking.md): the crafting system reports each
    /// unit of food a hand-cooked dish made that came out cooked through (done or overcooked, AND
    /// safe; never undercooked, never burnt) as `cooked_<item_id>` (`cooking::credit`), so a dish
    /// the cook got wrong counts nothing. `item_id` None counts any dish, Some only that one.
    Cook {
        #[serde(default)]
        item_id: Option<String>,
        quantity: u32,
    },
    /// Preserve (2026-11-21, preserving rung 1, docs/design/preserving.md): the crafting system
    /// reports each unit of food a preserving procedure made that came out SAFE (dry enough, or
    /// canned by the tested process; never one that spoils, never a botulism risk) as
    /// `preserved_<item_id>` (`preserving::credit`). `item_id` None counts any, Some only that one.
    Preserve {
        #[serde(default)]
        item_id: Option<String>,
        quantity: u32,
    },
}

//! Food system -- nutrition, spoilage, cooking, and meal quality.
//!
//! Loads nutrition profiles, preservation methods, cooking methods, meal quality
//! levels, and temperature zones from `data/food_system.ron`, and the list of
//! which items are food (and which profile each one uses) from
//! `data/food/item_profiles.ron`.
//!
//! WHAT COUNTS AS FOOD is decided by that list and nothing else. An item that
//! is not in it cannot be eaten or drunk and never spoils. Until 2026-09-25
//! this was guessed from item-id prefixes, which made the grain mill and grain
//! silo edible (`grain_`), fish scales edible (`fish_`), gave 18 of the 26
//! cooking-recipe outputs no nutrition at all, and let legumes never spoil.

use std::collections::HashMap;
use std::path::Path;

use serde::Deserialize;

use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;

/// One nutrition profile from `data/food_system.ron` (by food category). Only the
/// fields the nutrition loop consumes are modeled; the rest (macros, vitamins,
/// minerals, description) are ignored by serde.
#[derive(Debug, Clone, Deserialize)]
pub struct NutritionProfile {
    /// Profile id, e.g. `fruit`, `raw_vegetables`, `cooked_meat`.
    pub id: String,
    /// Category: `protein`, `produce`, `staple`, `preserved`, `beverage`,
    /// `meal`, `baked`, `fat`, `sweetener`. Drives hydration: a `beverage`
    /// hydrates like a drink and is the only thing the Drink action accepts.
    #[serde(default)]
    pub category: String,
    /// Energy density (kcal / 100 g) — drives satiation gain.
    #[serde(default)]
    pub calories_per_100g: u32,
    /// Grams per 100 g of protein, carbohydrate, fat and fibre. In the rows
    /// copied from USDA the carbohydrate is "by difference" and already holds
    /// the fibre, which is why the water is its own field (`water_g`) and not
    /// what is left over.
    #[serde(default)]
    pub protein_g: f32,
    #[serde(default)]
    pub carbs_g: f32,
    #[serde(default)]
    pub fat_g: f32,
    #[serde(default)]
    pub fiber_g: f32,
    /// Grams of water per 100 g, USDA's own figure for the row's base food
    /// (2026-10-20, `water_share`). None means the row does not say, which
    /// the load warns about and the coverage test refuses: such a food puts
    /// back no water. Written as a plain number (`water_g: 88.13`), not
    /// `Some(..)`: RON wants the wrapper for an Option unless told otherwise.
    #[serde(default, deserialize_with = "plain_some")]
    pub water_g: Option<f32>,
    /// Hours the food stays safe under the storage it normally gets (see the
    /// header of food_system.ron). Drives the spoilage timer, in real seconds
    /// like every other survival clock here.
    #[serde(default)]
    pub spoilage_rate_hours: f32,
    /// Probability (0..1) of illness when eaten raw. 0 for cooked/preserved food.
    #[serde(default)]
    pub raw_consumption_risk: f32,
    /// Vitamins A, B, C, D, E and K per 100 g as shares of the US FDA Daily Value (the file's
    /// header), read for the intake ledger (2026-11-20, P3; `intake.rs`).
    #[serde(default)]
    pub vitamins: Vitamins,
    /// Iron, calcium, zinc and potassium, milligrams per 100 g, read for the intake ledger.
    #[serde(default)]
    pub minerals: Minerals,
}

/// A profile's vitamins, as data/food_system.ron writes them: `(A: .., B: .., C: .., D: .., E: .., K: ..)`.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub struct Vitamins {
    #[serde(rename = "A", default)]
    pub a: f32,
    #[serde(rename = "B", default)]
    pub b: f32,
    #[serde(rename = "C", default)]
    pub c: f32,
    #[serde(rename = "D", default)]
    pub d: f32,
    #[serde(rename = "E", default)]
    pub e: f32,
    #[serde(rename = "K", default)]
    pub k: f32,
}

/// A profile's minerals, milligrams per 100 g: `(iron: .., calcium: .., zinc: .., potassium: ..)`.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub struct Minerals {
    #[serde(default)]
    pub iron: f32,
    #[serde(default)]
    pub calcium: f32,
    #[serde(default)]
    pub zinc: f32,
    #[serde(default)]
    pub potassium: f32,
}

/// An optional number written plainly in the data (`water_g: 88.13`): present
/// is Some, absent (with `#[serde(default)]`) is None.
fn plain_some<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<f32>, D::Error> {
    f32::deserialize(d).map(Some)
}

impl NutritionProfile {
    /// The share of this food's mass that is water, 0 to 1: its `water_g`
    /// over 100 (2026-10-20, USDA's figure, cited on each row of
    /// data/food_system.ron). A cucumber's group is 92% water, bread 36%,
    /// a cookie 6%. It was first worked out as what is left of 100 g once the
    /// protein, carbohydrate, fat and fibre are off, which suits a drink but
    /// not a food: USDA's carbohydrate already holds the fibre and a food's
    /// minerals are not small, so dry beans came to minus 9 g.
    pub fn water_share(&self) -> f32 {
        self.water_g.filter(|w| w.is_finite()).map_or(0.0, |w| (w / 100.0).clamp(0.0, 1.0))
    }
}

/// `data/food/item_profiles.ron`: which items are food, and the nutrition
/// profile each one uses. The ONLY source of edibility (see the module doc).
#[derive(Debug, Default, Deserialize)]
pub struct ItemProfiles {
    /// (item id, nutrition profile id) for every item a person can eat or drink.
    pub items: Vec<(String, String)>,
    /// (item id, reason) for items that items.csv files under category "food"
    /// but that nobody eats. The runtime never reads this; it lets the
    /// coverage test insist that every food-category item was decided.
    #[serde(default)]
    pub not_food: Vec<(String, String)>,
    /// (item id, litres) for every item a person drinks (2026-10-20): how much
    /// one Drink of it is, so a drink puts back the water it carries
    /// (`FoodSystem::drink_points`). Every beverage item must have a row (the
    /// coverage test in food.rs insists).
    #[serde(default)]
    pub drinks: Vec<(String, f32)>,
    /// (item id, grams eaten) for every item a person eats (2026-10-20): the
    /// food in one item, its items.csv weight less USDA's refuse (peel, core,
    /// shell, bone), so eating puts back what that much food carries
    /// (`FoodSystem::portion_g`). Every food that is not a drink must have a
    /// row (the coverage test in food.rs insists).
    #[serde(default)]
    pub portions: Vec<(String, f32)>,
}

impl ItemProfiles {
    /// Path of the list, relative to the data directory.
    pub const FILE: &'static str = "food/item_profiles.ron";

    /// Disk first (modding), the embedded copy when the disk copy is missing or
    /// this version cannot read it (BUG-163), the same way food_system.ron
    /// loads. With neither the list is empty, which means nothing is edible:
    /// loud in the log, never a crash.
    pub fn load(data_dir: &Path) -> Self {
        humanity_core::embedded_data::load_data_or_embedded(data_dir, Self::FILE, humanity_core::data_parse::parse_ron).unwrap_or_else(|e| {
            log::warn!("{e}; nothing is edible until it is fixed");
            Self::default()
        })
    }
}

/// Which items a person eats or drinks, from the same two files the food
/// system reads (item_profiles.ron and food_system.ron): item id to true when
/// it is drunk (a beverage profile), false when it is eaten. Anything absent
/// is not food.
/// 2026-09-26: the inventory's Eat and Drink buttons ask this instead of
/// guessing from the item id, which offered Drink on the water pump, the
/// water tester and empty bottles.
/// 2026-10-03: read disk first like every other loader, the copy built into
/// the exe only when the data folder has none (or, since BUG-163, a copy this
/// version cannot read). It read the built-in copy
/// only, so an edit to either file changed nothing here until a rebuild, and
/// the source stamp (BUG-133) could not see that the binary was behind.
pub fn consume_kinds() -> &'static HashMap<String, bool> {
    &kinds().0
}

/// How long `item` keeps at room temperature, in game seconds, from the same two files; None when it is not food.
pub fn keeps_s(item: &str) -> Option<f64> {
    kinds().1.get(item).copied()
}

/// `consume_kinds` and `keeps_s` of every food.
fn kinds() -> &'static (HashMap<String, bool>, HashMap<String, f64>) {
    static KINDS: std::sync::OnceLock<(HashMap<String, bool>, HashMap<String, f64>)> = std::sync::OnceLock::new();
    KINDS.get_or_init(|| {
        let dir = humanity_core::storage::data_dir();
        let list = ItemProfiles::load(&dir);
        let data: Option<FoodData> =
            humanity_core::embedded_data::load_data_or_embedded(&dir, "food_system.ron", humanity_core::data_parse::parse_ron)
                .map_err(|e| log::warn!("{e}; no item offers Eat or Drink"))
                .ok();
        let (mut out, mut keeps) = (HashMap::new(), HashMap::new());
        if let Some(data) = data {
            for (item, profile) in &list.items {
                if let Some(p) = data.nutrition_profiles.iter().find(|p| &p.id == profile) {
                    out.insert(item.clone(), p.category == "beverage");
                    keeps.insert(item.clone(), f64::from(p.spoilage_rate_hours) * 3600.0);
                }
            }
        }
        (out, keeps)
    })
}

/// One temperature zone from `food_system.ron` (2026-10-04, first-hour audit S6): food kept in
/// air from `temp_min_c` up to `temp_max_c` spoils `spoilage_rate_multiplier` times as fast as
/// at room temperature, the zones' baseline (1.0). Only the fields the spoilage clock uses are
/// modeled; the name and description are ignored by serde.
#[derive(Debug, Clone, Deserialize)]
pub struct TemperatureZone {
    pub id: String,
    pub temp_min_c: f32,
    pub temp_max_c: f32,
    pub spoilage_rate_multiplier: f32,
}

/// Top-level RON schema for `data/food_system.ron`.
#[derive(Debug, Default, Deserialize)]
pub struct FoodData {
    pub nutrition_profiles: Vec<NutritionProfile>,
    /// Drying and canning as procedures against spoilage (preserving rung 1, 2026-11-21,
    /// `crate::preserving`; it replaced the unsourced `preservation_methods` multipliers).
    #[serde(default)]
    pub preserving: crate::preserving::PreservingData,
    /// The heat around the food, per method (cooking rung 1, 2026-11-21, `crate::cooking`).
    pub cooking_methods: Vec<crate::cooking::CookingMethod>,
    /// A hand-cooked dish's grade, acted on when it is eaten (cooking rung 1).
    pub meal_quality_levels: Vec<crate::cooking::MealQuality>,
    pub temperature_zones: Vec<TemperatureZone>,
    /// How each kind of food heats through, when it is done and when it is safe (cooking rung 1).
    #[serde(default)]
    pub food_classes: Vec<crate::cooking::FoodClass>,
    /// Every hand-cooked recipe that is a heat procedure (cooking rung 1).
    #[serde(default)]
    pub dishes: Vec<crate::cooking::Dish>,
    /// (recipe, why) for the stove and oven recipes that are not dishes.
    #[serde(default)]
    pub not_dishes: Vec<(String, String)>,
}

impl FoodData {
    /// How fast food spoils in air at `temp_c`, against room temperature (2026-10-04,
    /// first-hour audit S6): the multiplier of the zone whose range holds it (a range holds
    /// its lower end), the coldest zone's below the table and the hottest's above it. 1.0
    /// with no zones loaded.
    pub fn spoilage_multiplier_at(&self, temp_c: f32) -> f64 {
        let zones = &self.temperature_zones;
        if let Some(z) = zones.iter().find(|z| temp_c >= z.temp_min_c && temp_c < z.temp_max_c) {
            return f64::from(z.spoilage_rate_multiplier);
        }
        // Beyond the table: its nearest end.
        let coldest = zones.iter().min_by(|a, b| a.temp_min_c.total_cmp(&b.temp_min_c));
        let hottest = zones.iter().max_by(|a, b| a.temp_max_c.total_cmp(&b.temp_max_c));
        match (coldest, hottest) {
            (Some(c), _) if temp_c < c.temp_min_c => f64::from(c.spoilage_rate_multiplier),
            (_, Some(h)) if temp_c >= h.temp_max_c => f64::from(h.spoilage_rate_multiplier),
            _ => 1.0,
        }
    }

    /// The multiplier of the zone named `id` (a vessel that keeps its own zone, the freezer
    /// chest's "frozen"); None when no zone has that name.
    pub fn zone_multiplier(&self, id: &str) -> Option<f64> {
        self.temperature_zones.iter().find(|z| z.id == id).map(|z| f64::from(z.spoilage_rate_multiplier))
    }
}

/// The DataStore slot (an `f64` in a `Mutex`) where the FoodSystem counts the aging owed to
/// the food in home storage (2026-10-04, first-hour audit S6): game seconds at room
/// temperature, the home air's zone applied. The stored items are the GUI's pool
/// (`GuiState.build.placed_items`), so the frame puts it on them after the tick
/// (`engine::stock_piles::age_home_storage`, which also registers the slot).
pub const STORAGE_AGING_KEY: &str = "food_storage_aging_s";

// SPOILAGE (rebuilt 2026-10-04, first-hour audit S6). Every holder of food
// carries its own clock: a backpack stack (`ItemStack::age_s`), an item in home
// storage (`PlacedItem::age_s`: the Barn, the home's other places, a built
// chest) and a vessel's contents (`Container::content_age_s`). The clock is in
// game seconds at room temperature: each tick adds the tick's game seconds
// times the temperature zone where the food is kept (`temperature_zones` in
// food_system.ron, `FoodData::spoilage_multiplier_at`). The air around the
// player for what they carry; the home's air for its storage and vessels; the
// zone a vessel keeps (`ContainerType::keeps_zone`), the freezer's "frozen".
// A food is spoiled once its clock reaches its profile's `spoilage_rate_hours`,
// so green peas go in days and dried beans in a year, slower in the cold. The
// clock moves with the food (moving it keeps it; items joining a stack give it
// their count-weighted average, `inventory::blend_age`) and is saved with it.
// It used to live in a side table keyed by (entity, backpack slot), so food in
// storage never aged, and a move to another slot or a restart made it fresh.

// ── Nutrition tuning (real-time seconds). Vitals run 0..100. ──────────────
// v0.1005 REAL SCALE (operator: "my character keeps dying from dehydration
// [in minutes]. Can we set that to real scale? ... takes like three ish
// days to die from dehydration"): all survival clocks now run at human
// biology rates in REAL seconds - the two-realities axiom applied to
// vitals. Dehydration: ~2 days to drain + ~1 day of damage = ~3 days to
// kill. Starvation: ~1 week to drain + ~2 weeks of damage = ~3 weeks.
// The Settings > Gameplay "Vitals drain" slider still scales all of it
// (the "vitals_drain_scale" DataStore slot) for anyone who wants game-y
// pacing back.
/// Satiation lost per real second (full -> empty in ~7 days; the hungry
/// threshold at 25 lands around day 5).
const SATIATION_DECAY_PER_SEC: f32 = 100.0 / 604_800.0;
/// Hydration lost per real second (full -> empty in ~2 days; thirsty from
/// around day 1.5).
pub(crate) const HYDRATION_DECAY_PER_SEC: f32 = 100.0 / 172_800.0;
/// Below this satiation the `hungry` condition applies.
const HUNGRY_THRESHOLD: f32 = 25.0;
/// Below this hydration the `thirsty` condition applies.
const THIRSTY_THRESHOLD: f32 = 25.0;
/// At/above this satiation after a meal, the `well_fed` buff applies.
const WELL_FED_THRESHOLD: f32 = 70.0;
/// The food energy a day of living takes, in kcal (2026-10-20): the 2,000 the
/// US Nutrition Facts label is written against, "2,000 calories a day is used
/// for general nutrition advice" (21 CFR 101.9(d)(9)). The vitamins in
/// data/food_system.ron are fractions of the FDA Daily Values, which assume
/// the same 2,000. The homes plan their Food loop at 2,200 a person
/// (data/machines/home_solo.ron), so a home that meets its loop feeds its
/// resident with a tenth to spare.
pub(crate) const DAILY_KCAL: f32 = 2000.0;
/// Satiation points one kcal eaten is worth (2026-10-20), read off the clock
/// above the way HYDRATION_PER_LITRE is: the bar loses 100 points in a week,
/// 14.3 a day, so a day's food (DAILY_KCAL) puts back a day's hunger and a
/// point is 140 kcal. A food puts back its grams (`FoodSystem::portion_g`)
/// times its kcal per 100 g, at this. Until then an item gave 0.15 points
/// for each kcal in 100 g of its food whatever it weighed: a 300 g loaf of
/// bread 40 points, nearly three days of hunger, and a 50 g bunch of basil
/// as much as 100 g of it.
pub(crate) const SATIATION_PER_KCAL: f32 = SATIATION_DECAY_PER_SEC * 86_400.0 / DAILY_KCAL;
/// The food in one item that has no row in item_profiles.ron's `portions`:
/// 100 g, the amount every profile is written for. Said loudly in the log at
/// load; the coverage test keeps every shipped food from needing it.
const FALLBACK_PORTION_G: f32 = 100.0;
/// Hydration points a litre of water is worth (2026-09-28), read off the
/// clock above: it empties 100 points in two days, at the roughly 2.5 L a day
/// a resting adult loses (urine, breath and skin: Jequier and Constant 2010,
/// "Water as an essential nutrient", Eur. J. Clin. Nutr. 64), so a point is
/// about 50 mL. What sweat costs on top (`body_heat::HeatOutcome::sweat_l`).
///
/// A DRINK PUTS BACK THE WATER IT CARRIES (2026-10-20): its litres
/// (`drinks` in data/food/item_profiles.ron) times the share of it that is
/// water (`NutritionProfile::water_share`) times this. So the 2.5 L a day the
/// body loses is five 500 mL bottles of water, which is the scale people
/// live on: the European Food Safety Authority sets an adult's adequate
/// intake of water from all sources, food included, at 2.0 L a day for women
/// and 2.5 L for men (EFSA NDA Panel, "Scientific Opinion on Dietary
/// reference values for water", EFSA Journal 2010; 8(3):1459). Until then
/// every drink gave 30 points, 1.5 L, whatever it was: a cup of coffee
/// equalled a litre of milk and three of them a day kept anyone watered.
///
/// FOOD PUTS BACK THE WATER IT CARRIES TOO (2026-10-20): its grams
/// (`portions` in item_profiles.ron) times its water share, a kilogram of
/// water a litre. EFSA's intakes above count food's water, which the opinion
/// takes as 20 to 30% of the total. A 300 g cucumber is 0.27 L of water, 5.4
/// points; a 300 g loaf of bread 0.11 L, 2.2. It used to be 10 points for
/// any produce and 3 for anything else.
pub(crate) const HYDRATION_PER_LITRE: f32 = 20.0;
/// One drink of a beverage that has no row in item_profiles.ron's `drinks`:
/// a cup, 8 US fluid ounces (237 g in USDA FoodData Central's portion for
/// brewed coffee, SR Legacy NDB 14209). Said loudly in the log at load; the
/// coverage test keeps every shipped beverage from needing it.
const FALLBACK_DRINK_L: f32 = 0.237;
/// Health drained per second while fully starved / dehydrated (real scale,
/// v0.1005: an empty tank kills over ~2 weeks starved / ~1 day dehydrated,
/// so dehydration stays the far deadlier clock, matching human biology).
const STARVE_DAMAGE_PER_SEC: f32 = 100.0 / 1_209_600.0;
const DEHYDRATE_DAMAGE_PER_SEC: f32 = 100.0 / 86_400.0;
/// Conditions (hungry/thirsty) are refreshed to this many seconds each tick
/// while their trigger holds, so they linger briefly then fade once you recover.
const CONDITION_LINGER: f32 = 3.0;
/// Fallback durations (seconds) if status_effects.csv isn't loaded. Food
/// poisoning's is its Realistic course in game seconds, two days (BUG-162).
const FALLBACK_WELL_FED_S: f32 = 1800.0;
const FALLBACK_FOOD_POISONING_S: f32 = 172_800.0;
/// Botulism's Realistic course when status_effects.csv has no row for it (preserving rung 1):
/// the row's own figure, a game choice said so there.
const FALLBACK_BOTULISM_S: f32 = 604_800.0;
const FALLBACK_RESTED_S: f32 = 3600.0;
/// Energy lost per game second while awake (real scale): full to the fatigue line
/// (`FATIGUED_THRESHOLD`, 25, a game choice) in 17 waking hours, the point at which being awake
/// alone impairs a person: Williamson and Feyer 2000, "Moderate sleep deprivation produces
/// impairments in cognitive and motor performance equivalent to legally prescribed levels of
/// alcohol intoxication", Occup Environ Med 57(10):649-655 (abstract): "After 17-19 hours without
/// sleep, corresponding to 2230 and 0100, performance on some tests was equivalent or worse than
/// that at a BAC of 0.05%." The game takes the first of those hours.
///
/// So a regular day (awake 16 hours around the 8 the bed sleeps, `sleep::SLEEP_HOURS`) ends tired,
/// at about 29, and not fatigued: being low at bedtime is real (sleep pressure builds through the
/// waking day: the homeostatic process of Borbély 1982, "A two process model of sleep
/// regulation", Hum Neurobiol 1(3):195-204), and
/// the fatigue slowdown means you stayed up late or spent Energy on hard work (abilities.rs).
/// Until 2026-11-21 it was 75 over 16 hours (v0.1005), which put every regular sleeper on the line
/// each evening, so the survival quest A Night's Sleep had to tell people to nap. The Vitals drain
/// setting scales it (Off, the simplified mode, drains nothing; Real time is this rate).
pub(crate) const ENERGY_DECAY_PER_SEC: f32 = 75.0 / (17.0 * 3600.0);
/// Below this energy the `fatigued` speed debuff applies; resting refills to full.
const FATIGUED_THRESHOLD: f32 = 25.0;
// ── Environment vitals (oxygen + body temperature; driven by EnvironmentContext). ──
// How fast the oxygen runs down and comes back: data/medical/bad_air.ron (`bad_air::NoOxygen`).
/// Health lost a second once the oxygen is all gone.
const SUFFOCATION_DAMAGE_PER_SEC: f32 = 8.0;
// Body temperature is `systems::body_heat` (2026-09-27): a heat balance of
// the body, its clothes and the weather, not a drift toward the air.
// ── Sanitation (organic waste → compost → fertilizer). ──
/// Waste accrued per real second while living, + per meal eaten (real
/// scale, v0.1005: background rise fills over ~3 days; meals dominate).
const WASTE_RISE_PER_SEC: f32 = 100.0 / 259_200.0;
const WASTE_PER_MEAL: f32 = 4.0;
/// Above this waste the `unsanitary` debuff applies (compost to clear it).
const UNSANITARY_THRESHOLD: f32 = 75.0;
/// Waste units consumed per unit of fertilizer produced when composting.
const WASTE_PER_FERTILIZER: f32 = 25.0;

// ── Urine: the household's largest nitrogen stream (2026-09-26). ──
//
// A person makes urine every day they live, and it carries most of the
// nitrogen a body gives back: 4.0 kg N a year of the 4.55 kg in all excreta
// (Jonsson et al. 2004, "Guidelines on the Use of Urine and Faeces in Crop
// Production", EcoSanRes 2004-2, Table 1, Swedish defaults). Before this the
// game had no urine at all: the waste meter composted into bags of compost
// at compost's 7% first-season nitrogen, and the nitrogen urine carries was
// simply not there.
//
// It rides the same sanitation path as the waste. While the player lives,
// their urine collects in the home's sealed tank, counted in PERSON-DAYS
// because the source says to ("the calculation should preferably be based
// upon the number of persons and days that it has been collected from",
// p. 7), and the Compost action that empties the waste also draws off every
// whole person-day as one `urine_stored_0` (1.5 kg, 10.9 g N; its analysis
// and the WHO month before harvest are in data/garden/nutrients.ron). The
// fraction of a day stays in the tank. The home has no urine-diverting
// toilet placed yet (data/home_outline.json lists it as "not in game yet"),
// so this stands in for its tank. It and the waste meter are saved with the
// game (2026-10-04, first-hour audit S1): the tank is the world's `UrineTank`,
// the waste meter is `Vitals::waste`.

/// The item one person-day of stored urine becomes.
const URINE_ITEM: &str = "urine_stored_0";
/// Real seconds in one person-day of urine: a person makes one person-day's
/// worth a day, on the same real clock the waste meter rises on.
const SECONDS_PER_URINE_DAY: f64 = 86_400.0;
/// The sealed tank holds this many person-days, then overflows to the septic
/// tank, where it is lost to the garden. A GAME CHOICE, not a measurement:
/// 20 L, the size of the game's water jerrycan (items.csv), because
/// households collect urine in jerrycans (Ouagadougou's "yellow jerry cans",
/// Richert et al. 2010, "Practical Guidance on the Use of Urine in Crop
/// Production", p. 25, which gives no size). At 1.5 L a person-day (550 kg a
/// year, Jonsson et al. 2004 Table 1) that is 13.3 person-days: about two
/// weeks of one person between Compost presses before any is lost.
const URINE_TANK_PERSON_DAYS: f64 = 20.0 / 1.5;

/// Add `dt` real seconds of one living person's urine to the tank, capped at
/// its size (the overflow goes to the septic tank). Returns the new level.
fn collect_urine(tank_person_days: f64, dt: f64) -> f64 {
    (tank_person_days + dt.max(0.0) / SECONDS_PER_URINE_DAY).min(URINE_TANK_PERSON_DAYS)
}

/// The home's sealed urine tank (2026-09-26): person-days of urine waiting for the Compost
/// action to draw them off as `URINE_ITEM`. One per world. It lived inside the running
/// FoodSystem until 2026-10-04 (first-hour audit S1), so every launch emptied it; as a world
/// component the save keeps it (`save_load`, `WorldSave::urine_tank_person_days`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct UrineTank {
    pub person_days: f64,
}

/// The world's one urine tank, spawned the first time it is needed.
fn urine_tank_entity(world: &mut hecs::World) -> hecs::Entity {
    if let Some((e, _)) = world.query::<(hecs::Entity, &UrineTank)>().iter().next() {
        return e;
    }
    world.spawn((UrineTank::default(),))
}

/// The tank's level for the save, in person-days (0 with no tank yet).
pub fn urine_tank_level(world: &hecs::World) -> f64 {
    world.query::<(hecs::Entity, &UrineTank)>().iter().next().map_or(0.0, |(_e, t)| t.person_days)
}

/// Put a save's tank level back (`save_load::apply_save_to_world`), within the tank's size.
/// An empty level on a world with no tank yet adds none.
pub fn set_urine_tank(world: &mut hecs::World, person_days: f64) {
    let level = if person_days.is_finite() { person_days.clamp(0.0, URINE_TANK_PERSON_DAYS) } else { 0.0 };
    if let Some((_e, t)) = world.query_mut::<(hecs::Entity, &mut UrineTank)>().into_iter().next() {
        t.person_days = level;
    } else if level > 0.0 {
        world.spawn((UrineTank { person_days: level },));
    }
}

/// Which button a consume request came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Consume {
    /// The Eat button: anything that is food.
    Eat,
    /// The Drink button: only foods whose profile is a `beverage`.
    Drink,
}

/// Status-effect durations a meal can apply, resolved once per tick.
struct MealEffects {
    /// A fresh course of food poisoning in this Illness mode, game seconds.
    poisoning_s: f32,
    /// A fresh course of botulism in this Illness mode, game seconds (preserving rung 1).
    botulism_s: f32,
    /// The Illness mode, for what a second exposure adds (`Illnesses::again`).
    illness_mode: crate::illness::Mode,
    well_fed_s: f32,
    nourished_s: f32,
    /// How long each status effect a meal grade can give lasts (cooking rung 1,
    /// food_system.ron `meal_quality_levels`), game seconds; 0 for one with no row.
    meal_fx_s: Vec<(String, f32)>,
}

// ── EXACT AT ANY FRAME RATE (BUG-164, 2026-10-05) ─────────────────────────────
//
// At time speed 1 a frame is a sixtieth of a second or less, and the body's
// daily needs move by millionths of a point in one: thirst takes 0.0000096 of
// a point a frame at 60 frames a second, hunger 0.0000028. An f32 between 64
// and 128 moves in steps of 0.0000076, so every frame's change was rounded to
// a whole number of steps. There, at 60 frames a second, satiation never fell
// (a new character starts at 80, so hunger never came) and thirst ran at 0.79
// times its rate; at 144 thirst ran 1.9 times too fast, and above about 152 it
// stopped. Starving took no health from a body above 32 at 60 frames a second,
// the waste meter stopped rising above 64 at 144 (above 32 at 240), and an
// illness's countdown, an f32 that moves in steps of 1/64 s at two days, never
// ran at 144 frames a second or more. Since v0.1005.1 (2026-07-27), when the
// needs moved to real-scale clocks.
//
// THE RULE FOR THE WHOLE BODY: every per-frame change is worked out in f64,
// and nothing f32 rounding holds back is lost.
// - An effect's time left is an f64 (`ActiveEffect::remaining`).
// - A meter that stays an f32 for everything else that reads it (the vitals and
//   Health: the HUD, the save, the abilities, combat) takes its change through
//   `change_exactly`, which keeps what rounding held back in the body's
//   `BodyCarry` and adds it to the next frame's change, the way the water tanks
//   carry theirs (BUG-096). The meter is then always within half a step of its
//   exact value, at any frame rate and any time speed.
// The carry is not saved: it is under half a step (0.000004 of a point near
// 100), which a save loses once.

/// What f32 rounding has held back from one body's meters (BUG-164), in each
/// meter's own units, owed to the next frame's change. Kept by the FoodSystem
/// per body, beside its heat state.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct BodyCarry {
    satiation: f64,
    hydration: f64,
    energy: f64,
    oxygen: f64,
    waste: f64,
    health: f64,
}

/// Change `meter` by `delta`, held within `lo..=hi`, so that nothing is lost to
/// rounding: the exact result (the meter, what `carry` held back last time, and
/// `delta`, all in f64) is held within the bounds, the meter becomes its nearest
/// f32, and what that rounding held back is left in `carry` for the next change.
/// What a bound takes off (an empty or a full meter) is not carried: an empty
/// stomach cannot go below empty. A change that is not a number changes nothing.
/// The fire system uses it too, for what a fire takes from anything that is not a body.
pub(crate) fn change_exactly(meter: &mut f32, carry: &mut f64, delta: f64, lo: f32, hi: f32) {
    let exact = f64::from(*meter) + *carry + delta;
    if !exact.is_finite() {
        *carry = 0.0;
        return;
    }
    let held = exact.min(f64::from(hi)).max(f64::from(lo));
    *meter = held as f32;
    *carry = held - f64::from(*meter);
}

/// Tracks nutrition, spoilage, and cooking.
pub struct FoodSystem {
    pub data: FoodData,
    /// Edible item id -> index into `data.nutrition_profiles`, built from
    /// `data/food/item_profiles.ron`. An item absent from this map is not food.
    item_profile: HashMap<String, usize>,
    /// Litres in one drink of each beverage (item_profiles.ron `drinks`,
    /// 2026-10-20; `drink_points`).
    drink_l: HashMap<String, f32>,
    /// Grams of food in one of each food that is not a drink (item_profiles.ron
    /// `portions`, 2026-10-20; `portion_g`).
    portion_g: HashMap<String, f32>,
    /// A night's sleep in a bed while it runs (2026-09-27, `systems::sleep`).
    asleep: Option<crate::sleep::Asleep>,
    /// Each living body's heat state (2026-09-27, `systems::body_heat`). Only
    /// the core temperature is saved (in `Vitals`); the rest restarts from it.
    body_heat: HashMap<hecs::Entity, crate::body_heat::Tracked>,
    /// What rounding has held back from each body's meters (BUG-164,
    /// `change_exactly`). Not saved: each is under half an f32 step.
    carry: HashMap<hecs::Entity, BodyCarry>,
    /// What an illness does to the body's water and what the player is told
    /// (BUG-162, `systems::illness`, data/medical/illnesses.ron).
    illnesses: crate::illness::Illnesses,
    /// What the medical items' Use does (BUG-162, `systems::treatment`,
    /// data/medical/treatments.ron).
    treatments: crate::treatment::Treatments,
    /// What a bite or a burn leaves and how a body heals by itself (first-hour audit S8,
    /// `systems::wounds`, data/medical/wounds.ron).
    wounds: crate::wounds::Wounds,
    /// The illness a raw or spoiled meal can bring and a wound going bad, drawn from the run's
    /// seed when it set one (BUG-333, `sim_seed::Stream`): rolled on the thread's own generator,
    /// the routine soak's person fell ill in some runs and not others.
    draws: crate::sim_seed::Stream,
    /// The cooking tables (2026-11-21, `crate::cooking`): which items are hand-cooked dishes, their
    /// food classes (what an unsafe one keeps of its raw food's risk, what an overcooked one loses)
    /// and the meal grades' effects, all read off food_system.ron with the rest.
    cooking: crate::cooking::Cooking,
    /// The preserving tables (2026-11-21, `crate::preserving`): which items are preserved by hand,
    /// the fresh food a spoiling one keeps as, which jars carry a botulism risk, the jar eating one
    /// hands back.
    preserving: crate::preserving::Preserving,
    /// Where the medical files are, and the language their words were read in (`follow_language`).
    data_dir: std::path::PathBuf,
    language: &'static str,
}

impl FoodSystem {
    pub fn new(data_dir: &Path) -> Self {
        // Disk-first (modding), embedded fallback (v0.744) — a zero-file
        // install keeps its nutrition/cooking data, and so does a data folder
        // whose copy this version cannot read (BUG-163).
        let data: FoodData =
            humanity_core::embedded_data::load_data_or_embedded(data_dir, "food_system.ron", humanity_core::data_parse::parse_ron)
                .unwrap_or_else(|e| {
                    log::warn!("{e}; no food data this session");
                    FoodData::default()
                });
        log::info!("Loaded food data: {} nutrition profiles, {} cooking methods", data.nutrition_profiles.len(), data.cooking_methods.len());

        // Resolve the item list against the profiles once, so a lookup per
        // inventory slot per tick is one hash probe. A row naming a profile
        // that does not exist is dropped with a warning (and fails the
        // coverage test), rather than silently feeding the item as something else.
        let list = ItemProfiles::load(data_dir);
        let mut item_profile = HashMap::with_capacity(list.items.len());
        for (item_id, profile_id) in &list.items {
            match data.nutrition_profiles.iter().position(|p| &p.id == profile_id) {
                Some(idx) => {
                    item_profile.insert(item_id.clone(), idx);
                }
                None => log::warn!(
                    "{}: {item_id} names nutrition profile '{profile_id}', which food_system.ron does not define; it is not edible",
                    ItemProfiles::FILE
                ),
            }
        }
        log::info!("Loaded {} edible items from {}", item_profile.len(), ItemProfiles::FILE);
        let drink_l: HashMap<String, f32> =
            list.drinks.iter().filter(|(_, l)| l.is_finite() && *l > 0.0).cloned().collect();
        let portion_g: HashMap<String, f32> =
            list.portions.iter().filter(|(_, g)| g.is_finite() && *g > 0.0).cloned().collect();
        for (item_id, &idx) in &item_profile {
            let profile = &data.nutrition_profiles[idx];
            if profile.category == "beverage" && !drink_l.contains_key(item_id) {
                log::warn!(
                    "{}: {item_id} is drunk but has no row in `drinks`, so one drink of it is taken as a {FALLBACK_DRINK_L} L cup",
                    ItemProfiles::FILE
                );
            }
            if profile.category != "beverage" && !portion_g.contains_key(item_id) {
                log::warn!(
                    "{}: {item_id} is eaten but has no row in `portions`, so one of it is taken as {FALLBACK_PORTION_G} g",
                    ItemProfiles::FILE
                );
            }
        }
        for p in &data.nutrition_profiles {
            if p.water_g.is_none() {
                log::warn!("food_system.ron: profile '{}' has no water_g, so it puts back no water", p.id);
            }
        }
        let cooking = crate::cooking::Cooking::from_food_data(&data);
        let preserving = crate::preserving::Preserving::from_food_data(&data);
        let illnesses = crate::illness::Illnesses::load(data_dir);
        let treatments = crate::treatment::Treatments::load(data_dir);
        let wounds = crate::wounds::Wounds::load(data_dir);
        log::info!(
            "Loaded {} illness(es), {} wound(s) and {} medical item(s) with a Use",
            illnesses.illnesses.len(),
            wounds.wounds.len(),
            treatments.treatments.len()
        );
        Self {
            data,
            item_profile,
            drink_l,
            portion_g,
            asleep: None,
            body_heat: HashMap::new(),
            carry: HashMap::new(),
            illnesses,
            treatments,
            wounds,
            draws: crate::sim_seed::Stream::new(crate::sim_seed::FOOD),
            cooking,
            preserving,
            data_dir: data_dir.to_path_buf(),
            language: humanity_core::data_words::language(),
        }
    }

    /// Read the illnesses', wounds' and treatments' words again when the person has chosen another
    /// language (2026-12-22): their rules are the same files', so nothing about a body changes.
    fn follow_language(&mut self) {
        let language = humanity_core::data_words::language();
        if self.language != language {
            self.language = language;
            self.illnesses = crate::illness::Illnesses::load(&self.data_dir);
            self.treatments = crate::treatment::Treatments::load(&self.data_dir);
            self.wounds = crate::wounds::Wounds::load(&self.data_dir);
        }
    }

    /// The nutrition profile of an item, or None when it is not food.
    fn profile_for(&self, item_id: &str) -> Option<&NutritionProfile> {
        self.item_profile
            .get(item_id)
            .map(|&idx| &self.data.nutrition_profiles[idx])
    }

    /// Grams of food in one `item_id` (2026-10-20), or None when it is not
    /// food. A food's row in item_profiles.ron `portions`; a drink's litres
    /// (`drinks`) taken as that many kilograms, which reads milk and juice 3
    /// to 5% light (a cup of whole milk is 244 g).
    pub(crate) fn portion_g(&self, item_id: &str) -> Option<f32> {
        let profile = self.profile_for(item_id)?;
        Some(if profile.category == "beverage" {
            self.drink_l.get(item_id).copied().unwrap_or(FALLBACK_DRINK_L) * 1000.0
        } else {
            self.portion_g.get(item_id).copied().unwrap_or(FALLBACK_PORTION_G)
        })
    }

    /// The Hydration points eating or drinking one `item_id` puts back in a
    /// well body (2026-10-20): the water it carries, its grams times the
    /// share of it that is water, a kilogram a litre, at `HYDRATION_PER_LITRE`.
    pub(crate) fn water_points(&self, item_id: &str) -> Option<f32> {
        let profile = self.profile_for(item_id)?;
        Some(self.portion_g(item_id)? * profile.water_share() / 1000.0 * HYDRATION_PER_LITRE)
    }

    /// The Hydration points one drink of `item_id` puts back (2026-10-20):
    /// `water_points`, for a drink only. None when it is not a drink.
    #[cfg(test)]
    pub(crate) fn drink_points(&self, item_id: &str) -> Option<f32> {
        self.profile_for(item_id).filter(|p| p.category == "beverage")?;
        self.water_points(item_id)
    }

    /// The Satiation points eating or drinking one fresh `item_id` puts back
    /// (2026-10-20): the food energy in its grams, at `SATIATION_PER_KCAL`.
    pub(crate) fn satiation_points(&self, item_id: &str) -> Option<f32> {
        let profile = self.profile_for(item_id)?;
        let kcal = self.portion_g(item_id)? / 100.0 * profile.calories_per_100g as f32;
        Some(kcal * SATIATION_PER_KCAL)
    }

    /// What one fresh `item_id` carries into the body, for the intake ledger (2026-11-20, P3):
    /// its grams (`portion_g`) of everything its profile carries, the water as `water_points`
    /// reckons it. None when it is not food.
    pub(crate) fn intake_of(&self, item_id: &str) -> Option<crate::intake::Intake> {
        let p = self.profile_for(item_id)?;
        let per_100 = f64::from(self.portion_g(item_id)?) / 100.0;
        let g = |v: f32| per_100 * f64::from(v);
        let (v, m) = (p.vitamins, p.minerals);
        Some(crate::intake::Intake {
            water_l: f64::from(self.water_points(item_id).unwrap_or(0.0) / HYDRATION_PER_LITRE),
            kcal: g(p.calories_per_100g as f32),
            protein_g: g(p.protein_g),
            carbs_g: g(p.carbs_g),
            fat_g: g(p.fat_g),
            fiber_g: g(p.fiber_g),
            vitamins_dv: [g(v.a), g(v.b), g(v.c), g(v.d), g(v.e), g(v.k)],
            minerals_mg: [g(m.iron), g(m.calcium), g(m.zinc), g(m.potassium)],
        })
    }

    /// How long (game seconds at room temperature) this item stays fresh, or None
    /// when it is not food and therefore never spoils.
    fn freshness_secs(&self, item_id: &str) -> Option<f64> {
        self.profile_for(item_id).map(|p| f64::from(p.spoilage_rate_hours) * 3600.0)
    }

    /// How long a stack of `item_id` whose grade byte is `quality` stays fresh: a preserved food
    /// that came out spoiling (not dry, an acid jar under-processed; preserving rung 1) keeps only
    /// as long as its fresh food; everything else by its own profile.
    fn freshness_of(&self, item_id: &str, quality: u8) -> Option<f64> {
        match self.preserving.keeps_as(item_id, quality) {
            Some(fresh) => self.freshness_secs(fresh).or_else(|| self.freshness_secs(item_id)),
            None => self.freshness_secs(item_id),
        }
    }

    /// Eat or drink one `item_id` from the first living player (Inventory + Vitals +
    /// StatusEffects, no `Dead`) who carries it, applying the food's nutrition. Items that
    /// are not food, and non-beverages sent to Drink, are ignored; a dead body's
    /// request is refused and logged (2026-11-15). True when
    /// it was eaten or drunk (2026-10-04: the tick reports an eaten item to
    /// the quests, the opening's "eat something" step). While an illness is
    /// taking water, a drink puts back only the share of its water the body
    /// keeps (BUG-162, `Illnesses::drink_kept`), and falling ill tells the
    /// player what is happening and what helps (on `data`'s notice channel).
    fn consume(
        &mut self,
        world: &mut hecs::World,
        item_id: &str,
        how: Consume,
        fx: &MealEffects,
        returns: Option<(&str, u32)>,
        data: &DataStore,
    ) -> bool {
        use humanity_core::ecs::components::{StatusEffects, Vitals};
        use crate::inventory::Inventory;

        let Some(profile) = self.profile_for(item_id) else {
            log::debug!("[Food] {how:?} request for {item_id} ignored: not food ({})", ItemProfiles::FILE);
            return false;
        };
        let is_beverage = profile.category == "beverage";
        if how == Consume::Drink && !is_beverage {
            log::debug!("[Food] Drink request for {item_id} ignored: '{}' is not a beverage", profile.id);
            return false;
        }
        let calories = profile.calories_per_100g as f32;
        let risk = profile.raw_consumption_risk;
        // Its own copy, so the illness roll below can draw on the system's stream (BUG-333).
        let profile_id = profile.id.clone();
        // What one of it carries (2026-10-20): its grams' food energy and
        // water (`portion_g`). A cup is not a jug, a cucumber waters you more
        // than a loaf, and a loaf feeds you more than a cucumber.
        let satiation_gain = self.satiation_points(item_id).unwrap_or(0.0);
        let hydration_gain = self.water_points(item_id).unwrap_or(0.0);
        // What it carries into the body, for the intake ledger (P3), and when.
        let took = self.intake_of(item_id).unwrap_or_default();
        let now_s = crate::time::elapsed_now(data);
        // A hand-cooked dish (cooking rung 1, 2026-11-21): its food class says what an unsafe one
        // keeps of its raw food's risk and what an overcooked one loses again of its vitamins.
        let made_by = self.cooking.dish_for_item(item_id);
        let class = made_by.and_then(|d| self.cooking.class(&d.class)).cloned();
        let unsafe_risk = made_by
            .and_then(|d| self.cooking.raw_profile_of(d))
            .and_then(|raw| self.data.nutrition_profiles.iter().find(|p| p.id == raw))
            .map(|p| p.raw_consumption_risk);
        let dish_keeps = made_by.and_then(|d| self.cooking.keeps_of(d));

        // Spoiled = the stack's own clock past the food's time (§3), read per stack below: a
        // preserved food that came out spoiling keeps only as long as its fresh food.
        let mut dead_carrier = false;
        for (inv, vitals, effects, dead, ledger) in world.query_mut::<(
            &mut Inventory,
            &mut Vitals,
            &mut StatusEffects,
            Option<&humanity_core::ecs::components::Dead>,
            Option<&mut crate::intake::IntakeLedger>,
        )>() {
            if !inv.has_item(item_id, 1) {
                continue;
            }
            // A dead body eats and drinks nothing (2026-11-15, headless increment 3's finding):
            // a request that arrives after death (a stale press, a script, the dev IPC) is
            // refused, the way `use_item` skips the dead, and said so below.
            if dead.is_some() {
                dead_carrier = true;
                continue;
            }
            // Spoiled food (aged by the spoilage pass in tick, §3) nourishes
            // far less and always poisons -- eating it is never a free meal.
            // Must match remove_item's OWN consumption order below (last-to-
            // first) or this can inspect a different stack's age than the one
            // actually eaten when the same item_id occupies more than one
            // slot (e.g. a fresh stack plus an older, spoiled one after
            // add_item split it across slots).
            let is_spoiled = inv
                .slots
                .iter()
                .rev()
                .flatten()
                .find(|stack| stack.item_id == item_id)
                .is_some_and(|stack| stack.age_s >= self.freshness_of(item_id, stack.quality).unwrap_or(f64::INFINITY));
            // The same stack's dish state (cooking::DishState on its grade byte), 0 when it was not
            // cooked by hand. Only an item a dish makes carries one.
            let dish = class.as_ref().and_then(|_| {
                let byte = inv.slots.iter().rev().flatten().find(|stack| stack.item_id == item_id).map_or(0, |stack| stack.quality);
                crate::cooking::DishState::from_byte(byte)
            });
            // An unsafe dish (undercooked meat or eggs, beans never boiled long enough) keeps its
            // raw food's risk; cooked to its safety line it keeps its own (0 for every dish).
            let risk = match dish {
                Some(d) if !d.safe => unsafe_risk.unwrap_or(risk).max(risk),
                _ => risk,
            };
            // A low-acid jar not canned by the tested pressure process (preserving rung 1): its
            // botulism risk, read off the same stack's grade byte.
            let botulism_jar = {
                let byte = inv.slots.iter().rev().flatten().find(|stack| stack.item_id == item_id).map_or(0, |stack| stack.quality);
                self.preserving.botulism(item_id, byte)
            };

            inv.remove_item(item_id, 1);
            // Drinking from a vessel hands the empty vessel back (2026-09-26,
            // data/containers/fluids.ron), ready to fill at a tank again.
            // A slot is made for it, so a full pack never drops it (2026-09-26).
            if let Some((empty, max_stack)) = returns {
                let occupied = inv.slots.iter().filter(|s| s.is_some()).count();
                inv.ensure_slots(occupied + 1);
                inv.add_item(empty, 1, max_stack);
            }
            let nutrition_mult = if is_spoiled { 0.25 } else { 1.0 };
            // While an illness takes water (vomiting, diarrhoea), the body
            // keeps only part of a drink's: all of an oral rehydration
            // solution's, less of plain water's, least of a sugary or
            // caffeinated drink's (BUG-162, data/medical/illnesses.ron).
            // Decided before this meal can make anyone ill.
            let kept = if is_beverage { self.illnesses.drink_kept(effects, item_id) } else { 1.0 };
            vitals.satiation = (vitals.satiation + satiation_gain * nutrition_mult).min(vitals.satiation_max);
            vitals.hydration =
                (vitals.hydration + hydration_gain * nutrition_mult * kept).min(vitals.hydration_max);
            // The intake ledger (P3): what the body took in, as the meters were just given it
            // (spoiled food a quarter, a drink's water only the share an illness lets it keep),
            // whether or not a full meter could hold it.
            if let Some(ledger) = ledger {
                let mult = f64::from(nutrition_mult);
                let mut got = crate::intake::Intake::default().plus(&took);
                got.water_l *= mult * f64::from(kept);
                got.kcal *= mult;
                got.protein_g *= mult;
                got.carbs_g *= mult;
                got.fat_g *= mult;
                got.fiber_g *= mult;
                got.vitamins_dv.iter_mut().chain(got.minerals_mg.iter_mut()).for_each(|x| *x *= mult);
                // Overcooked, a dish loses its vitamin C and B group a second time, by its class's
                // USDA retention factors (cooking rung 1): what was really eaten.
                if let (Some(d), Some(k)) = (dish, dish_keeps) {
                    if d.doneness == crate::cooking::Doneness::Overcooked {
                        got.vitamins_dv[2] *= f64::from(k.c);
                        got.vitamins_dv[1] *= f64::from(k.b);
                    }
                }
                ledger.add(now_s, &got);
            }
            // Eating solid food leaves a little organic waste (scraps) to
            // compost later; a drink leaves none.
            if !is_beverage {
                vitals.waste = (vitals.waste + WASTE_PER_MEAL).min(vitals.waste_max);
            }
            // Spoiled food always poisons; otherwise raw food risks illness while
            // cooked/preserved food (risk 0) is safe.
            // Illness and injury Off (2026-11-11): spoiled or raw food never makes anyone ill.
            // The roll is the system's own stream, from the run's seed when it set one (BUG-333).
            if fx.illness_mode != crate::illness::Mode::Off && (is_spoiled || (risk > 0.0 && rand::RngExt::random::<f32>(self.draws.rng(data)) < risk)) {
                let already = effects.has("food_poisoning");
                log::info!(
                    "[Food] {item_id} consumed {} -> food poisoning{}",
                    if is_spoiled { "spoiled" } else { "raw" },
                    if already { " again, while still ill" } else { "!" }
                );
                match self.illnesses.get("food_poisoning") {
                    // Ill again while it still lasts (2026-10-05): it does not
                    // start over. The time left grows by at most what the data
                    // says (nothing, for Food Poisoning), and the player is told
                    // so, with the time it still has to run. It used to restart
                    // the whole course without a word.
                    Some(ill) if already => {
                        let fresh = f64::from(fx.poisoning_s);
                        if let Some((before, after)) = self.illnesses.again(ill, effects, fresh, fx.illness_mode) {
                            let msg = crate::illness::Illnesses::again_notice(ill, before, after);
                            crate::sleep::notice(data, msg);
                        }
                    }
                    // Falling ill: the course in this Illness mode, and the
                    // player is told in plain words what is happening, how long
                    // it lasts and what helps.
                    Some(ill) => {
                        effects.apply("food_poisoning", fx.poisoning_s);
                        let msg = crate::illness::Illnesses::onset_notice(ill, fx.poisoning_s, fx.illness_mode);
                        crate::sleep::notice(data, msg);
                    }
                    // No illness data (a broken install): the effect alone, and
                    // still never started over.
                    None if !already => effects.apply("food_poisoning", fx.poisoning_s),
                    None => {}
                }
            }
            // Botulism from a jar that carries its risk (preserving rung 1): the chance is a game
            // choice (food_system.ron `botulism_risk`), the illness a serious one
            // (data/medical/illnesses.ron). Illness Off: never.
            if botulism_jar
                && fx.illness_mode != crate::illness::Mode::Off
                && !effects.has("botulism")
                && rand::RngExt::random::<f32>(self.draws.rng(data)) < self.preserving.data.botulism_risk
            {
                log::info!("[Food] {item_id} consumed from a jar with a botulism risk -> botulism");
                effects.apply("botulism", fx.botulism_s);
                if let Some(ill) = self.illnesses.get("botulism") {
                    crate::sleep::notice(data, crate::illness::Illnesses::onset_notice(ill, fx.botulism_s, fx.illness_mode));
                }
            }
            // A satisfying meal grants well_fed (stamina regen) + well_nourished
            // (a tangible +10% move speed via the camera speed_multiplier).
            // Water has no food energy, so a glass of it is not a meal.
            if calories > 0.0 && vitals.satiation >= WELL_FED_THRESHOLD {
                effects.apply("well_fed", fx.well_fed_s);
                effects.apply("well_nourished", fx.nourished_s);
            }
            // A hand-cooked dish's meal grade does what the data says (cooking rung 1,
            // food_system.ron meal_quality_levels): each of its effects on its chance.
            if let Some(level) = dish.and_then(|d| self.cooking.meals.get(usize::from(d.meal))) {
                for id in &level.status_effects {
                    let lasts = fx.meal_fx_s.iter().find(|(e, _)| e == id).map_or(0.0, |(_, s)| *s);
                    if lasts > 0.0 && rand::RngExt::random::<f32>(self.draws.rng(data)) < level.status_effect_chance {
                        effects.apply(id, lasts);
                    }
                }
            }
            log::info!(
                "[Food] {} {item_id} ({}): satiation {:.0}/{:.0}, hydration {:.0}/{:.0}",
                if how == Consume::Drink { "drank" } else { "ate" },
                profile_id,
                vitals.satiation,
                vitals.satiation_max,
                vitals.hydration,
                vitals.hydration_max,
            );
            return true; // first player only
        }
        if dead_carrier {
            log::info!("[Food] {how:?} request for {item_id} refused: the body carrying it is dead");
        }
        false
    }

    /// Use one medical `item_id` from the first living player who carries it
    /// (BUG-162): its row in data/medical/treatments.ron decides what it does
    /// (`treatment::apply`). One is used up only when it helped. Either way the
    /// player is told, and when it could not help, what does help with any
    /// illness or wound they have (2026-10-12, `systems::wounds`). An item with
    /// no row has no Use, and is left alone.
    fn use_item(
        &self,
        world: &mut hecs::World,
        item_id: &str,
        registry: Option<&crate::status_effects::StatusEffectRegistry>,
        data: &DataStore,
    ) {
        use humanity_core::ecs::components::{Dead, Health, StatusEffects};
        use crate::inventory::Inventory;

        let Some(t) = self.treatments.get(item_id) else {
            log::debug!("[Medical] Use of {item_id} ignored: it has no row in {}", crate::treatment::Treatments::FILE);
            return;
        };
        for (inv, health, effects, dead) in
            world.query_mut::<(&mut Inventory, &mut Health, &mut StatusEffects, Option<&Dead>)>()
        {
            if dead.is_some() || !inv.has_item(item_id, 1) {
                continue;
            }
            let out = crate::treatment::apply(t, health, effects, registry, &self.wounds);
            let mut message = out.message;
            if out.used {
                inv.remove_item(item_id, 1);
                crate::push_effect_event(data, vec![item_id.to_string(), "heal".into()], None, 0.0);
            } else {
                for line in self.illnesses.helps_lines(effects, registry) {
                    crate::words::add_sentence(&mut message, &line);
                }
                for w in self.wounds.lines(effects, registry) {
                    crate::words::add_sentence(&mut message, &crate::words::tf("illness.for_name", &[("name", &w.name), ("help", &w.line)]));
                }
            }
            log::info!("[Medical] {} {item_id}: {message}", if out.used { "used" } else { "kept" });
            crate::sleep::notice(data, message);
            return; // first player only
        }
    }
}

impl System for FoodSystem {
    fn name(&self) -> &str {
        "FoodSystem"
    }

    fn tick(&mut self, world: &mut hecs::World, dt: f32, data: &DataStore) {
        use humanity_core::ecs::components::{Health, Name, StatusEffects, Vitals};
        use crate::inventory::{Inventory, ItemRegistry};
        use crate::status_effects::StatusEffectRegistry;
        // THE BODY ON THE ONE CLOCK (2026-09-27, decision-briefs.md Brief 6).
        // The body's daily needs (hunger, thirst, the waking day's tiredness,
        // waste, urine, starving and dehydration, food spoiling) run on game
        // seconds, so the time-speed setting speeds them with the crops, the
        // tanks and the sun, and a night asleep costs a night of them. What
        // answers to this moment runs on real seconds (`dt`): breath, body
        // heat, a burn's g-load and timed status effects, because the player
        // moves and acts in real seconds, and at 72x a held breath would
        // otherwise last half a real second. At time speed 1 the two agree.
        // An ILLNESS (a `disease` effect, BUG-162) and a WOUND (a `wound`
        // effect, first-hour audit S8) are the exceptions among the effects:
        // each runs its course over game minutes to weeks, so it counts game
        // seconds, as does healing by itself. A fire's heat on the skin counts
        // real seconds, like breath.
        let game_dt = crate::time::scaled_dt(dt, data);
        self.follow_language();
        // Settings > Gameplay > Illness (BUG-162, systems::illness): how long
        // an illness lasts and how much water it takes.
        let illness_mode = crate::illness::Mode::from_store(data);
        // Settings > Gameplay > Death (2026-11-11): Off holds the player's health at its floor.
        let death_mode = crate::death_pack::DeathMode::from_store(data);

        // ── 1. EAT / DRINK: drain the consume_request (Eat button) and
        //    drink_request (Drink button) channels, written by the main-loop
        //    bridge, and apply the item's nutrition profile to the first player
        //    (Inventory + Vitals + StatusEffects) that actually has the item.
        //    Both go through consume(): whether an item is food, and what it
        //    does for you, comes from data/food/item_profiles.ron.
        let registry = data.get::<StatusEffectRegistry>("status_effect_registry");
        let item_registry = data.get::<ItemRegistry>("item_registry");
        let consumed = data
            .get::<std::sync::Mutex<Option<String>>>("consume_request")
            .and_then(|m| m.lock().ok().and_then(|mut s| s.take()));
        let drank = data
            .get::<std::sync::Mutex<Option<String>>>("drink_request")
            .and_then(|m| m.lock().ok().and_then(|mut s| s.take()));
        if consumed.is_some() || drank.is_some() {
            let effect_s = |id: &str, fallback: f32| {
                registry.map(|r| r.duration(id)).filter(|d| *d > 0.0).unwrap_or(fallback)
            };
            let fx = MealEffects {
                // The Realistic course, or Forgiving's share of it.
                poisoning_s: effect_s("food_poisoning", FALLBACK_FOOD_POISONING_S)
                    * self.illnesses.course_share(illness_mode),
                botulism_s: effect_s("botulism", FALLBACK_BOTULISM_S) * self.illnesses.course_share(illness_mode),
                illness_mode,
                well_fed_s: effect_s("well_fed", FALLBACK_WELL_FED_S),
                nourished_s: effect_s("well_nourished", FALLBACK_WELL_FED_S),
                meal_fx_s: self
                    .cooking
                    .meals
                    .iter()
                    .flat_map(|m| m.status_effects.iter())
                    .map(|id| (id.clone(), effect_s(id, 0.0)))
                    .collect(),
            };
            let fluids = data.get::<crate::fluids::FluidTable>("fluid_table");
            // A drink hands back its vessel, an eaten jar its empty canning jar (preserving rung 1).
            // (Owned, so the closure holds no borrow of the system across `consume`; built only on a
            // frame with an eat or drink request.)
            let jars: Vec<(String, String)> = self
                .preserving
                .data
                .procedures
                .iter()
                .filter_map(|p| p.jar.clone().map(|j| (p.makes.clone(), j)))
                .collect();
            let empty_of = |id: &str| {
                fluids
                    .and_then(|t| t.empty_of(id))
                    .or_else(|| jars.iter().find(|(made, _)| made == id).map(|(_, jar)| jar.as_str()))
                    .map(|e| (e.to_string(), crate::inventory::stack_limit(item_registry, e)))
            };
            if let Some(item_id) = consumed {
                let back = empty_of(&item_id);
                // Eaten, it counts for an Eat quest step (2026-10-04, the
                // opening's "eat something"): reported here, where the item
                // leaves the backpack, so a click on food the player does not
                // carry counts nothing.
                if self.consume(world, &item_id, Consume::Eat, &fx, back.as_ref().map(|(e, m)| (e.as_str(), *m)), data) {
                    crate::quests::push_quest_event(data, crate::quests::eat_event_key(&item_id));
                }
            }
            if let Some(item_id) = drank {
                let back = empty_of(&item_id);
                // Drunk, it counts for a Drink quest step (2026-11-20, E1): only a drink the
                // body took, never a click on one the player does not carry. Drinking is not
                // eating, so it reports no eat_ event.
                if self.consume(world, &item_id, Consume::Drink, &fx, back.as_ref().map(|(e, m)| (e.as_str(), *m)), data) {
                    crate::quests::push_quest_event(data, crate::quests::drink_event_key(&item_id));
                }
            }
        }

        // ── 1a. USE (BUG-162): the medical item the Inventory's Use button
        //    was clicked on, from the use_item_request channel lib.rs's
        //    inventory bridge fills. What it does is its row in
        //    data/medical/treatments.ron (systems::treatment).
        if let Some(item_id) = crate::treatment::take_request(data) {
            self.use_item(world, &item_id, registry, data);
        }
        // ── 1a'. THE MEDBAY (2026-11-21, systems::medbay): its treatment, asked for in a medbay,
        //    ends the illnesses it treats (botulism); asked for anywhere else it is refused with
        //    words that say where to go.
        if crate::medbay::take_request(data) {
            let at = crate::medbay::here(data);
            for (effects, _c) in world.query_mut::<(&mut StatusEffects, &humanity_core::ecs::components::Controllable)>() {
                let (msg, treated) = crate::medbay::treat(&self.illnesses, effects, registry, at);
                log::info!("[Food] medbay treatment (at a medbay: {at}, treated: {treated})");
                crate::sleep::notice(data, msg);
                break; // first player only
            }
        }

        // ── 1b. REST: drain the rest_request channel (the Rest button): a short
        //    rest, a ten-minute nap (systems::sleep::short_rest). It takes the
        //    edge off; only a night in a bed refills energy (2026-09-27).
        let do_rest = data
            .get::<std::sync::Mutex<bool>>("rest_request")
            .and_then(|m| m.lock().ok().map(|mut s| std::mem::replace(&mut *s, false)))
            .unwrap_or(false);
        if do_rest {
            for (vitals, effects) in world.query_mut::<(&mut Vitals, &mut StatusEffects)>() {
                let msg = crate::sleep::short_rest(vitals, effects, ENERGY_DECAY_PER_SEC);
                log::info!("[Survival] short rest: {msg}");
                crate::sleep::notice(data, msg);
                break; // first player only
            }
        }
        // ── 1b'. SLEEP (2026-09-27): a night in a built bed. The clock runs
        //    fast through it and the player wakes rested (systems::sleep).
        let rested_s = registry
            .map(|r| r.duration("rested"))
            .filter(|d| *d > 0.0)
            .unwrap_or(FALLBACK_RESTED_S);
        crate::sleep::tick(&mut self.asleep, world, data, rested_s);

        // Player environment context (sealed, the air and its oxygen, the wind,
        // what the player is doing) for the oxygen + body heat vitals, computed
        // in the main loop (engine::survival_env). Absent = safe defaults: a
        // sealed, comfortable room.
        let env = data
            .get::<humanity_core::ecs::components::EnvironmentContext>("environment_context")
            .cloned()
            .unwrap_or_default();
        let (env_o2_kpa, env_g_load) = (f64::from(env.o2_kpa()), env.g_load);
        let (no_oxygen, realistic_air) = (&crate::bad_air::numbers(data).no_oxygen, crate::life_support::is_realistic(data));
        let exposure = crate::body_heat::Exposure::from_context(&env);
        let heat_mode = crate::body_heat::Mode::from_store(data);
        // Asleep in a bed the body makes the least heat (ASHRAE: 0.7 met).
        let activity_met =
            if self.asleep.is_some() { humanity_core::ecs::components::MET_SLEEPING } else { env.activity_met };
        // The crew g-tolerance row, if flight data loaded at all. Absent = the
        // drive is not modelled here, so nobody is crushed by a missing file.
        let g_tolerance = data
            .get::<crate::flight::FlightData>("flight_data")
            .and_then(|f| f.tolerance("crew").cloned());

        // ── 1c. COMPOST: drain compost_request -> turn the player's accumulated waste
        //    into fertilizer items (the food -> waste -> compost -> soil cycle) + clear it.
        let do_compost = data
            .get::<std::sync::Mutex<bool>>("compost_request")
            .and_then(|m| m.lock().ok().map(|mut s| std::mem::replace(&mut *s, false)))
            .unwrap_or(false);
        // Urine collects in the sealed tank while the player lives, on the
        // same real clock the waste meter rises on (see URINE_ITEM).
        let player_alive = world
            .query::<(&Vitals, &humanity_core::ecs::components::Controllable, Option<&humanity_core::ecs::components::Dead>)>()
            .iter()
            .any(|(_, _, dead)| dead.is_none());
        if player_alive {
            let tank = urine_tank_entity(world);
            if let Ok(mut t) = world.get::<&mut UrineTank>(tank) {
                t.person_days = collect_urine(t.person_days, f64::from(game_dt));
            }
        }
        if do_compost {
            let tank = urine_tank_entity(world);
            let mut tank_level = world.get::<&UrineTank>(tank).map_or(0.0, |t| t.person_days);
            let max_stack = crate::inventory::stack_limit(item_registry, "fertilizer_0");
            // First entity that owns both an inventory and vitals = the player
            // (consistent with the eat pass; no Controllable filter needed).
            for (inv, vitals) in world.query_mut::<(&mut Inventory, &mut Vitals)>() {
                let units = (vitals.waste / WASTE_PER_FERTILIZER).floor() as u32;
                if units > 0 {
                    // Volume-gated (Stage A slice 2): a full pack loses the
                    // surplus fertilizer — logged, never silent.
                    let unit_vol = item_registry
                        .map(|r| r.volume_for("fertilizer_0"))
                        .unwrap_or(0.0);
                    let lost = inv.add_item_volume_gated("fertilizer_0", units, max_stack, unit_vol);
                    if lost > 0 {
                        log::warn!("[Sanitation] pack full: {lost}x fertilizer_0 lost");
                    }
                    log::info!("[Sanitation] composted waste -> {units}x fertilizer_0");
                    // Skills rung 1: handling waste safely trains hygiene and sanitation (and farming,
                    // for the compost it makes): data/skills/practice.json.
                    crate::skills::practice(data, "compost_waste", None);
                }
                // The same action draws the urine tank off: every whole
                // person-day becomes one stored urine for the garden. What
                // does not fit the pack stays in the tank for next time.
                let person_days = tank_level.floor().max(0.0) as u32;
                if person_days > 0 {
                    let unit_vol = item_registry.map(|r| r.volume_for(URINE_ITEM)).unwrap_or(0.0);
                    let stack = item_registry.map(|r| r.max_stack_for(URINE_ITEM)).unwrap_or(20);
                    let lost = inv.add_item_volume_gated(URINE_ITEM, person_days, stack, unit_vol);
                    let taken = person_days.saturating_sub(lost);
                    tank_level -= f64::from(taken);
                    log::info!("[Sanitation] drew off {taken}x {URINE_ITEM} ({lost} left in the tank)");
                }
                vitals.waste = 0.0;
                break; // first player only
            }
            if let Ok(mut t) = world.get::<&mut UrineTank>(tank) {
                t.person_days = tank_level;
            }
        }

        // ── 2. DECAY + CONDITIONS: every entity with Vitals gets hungrier/thirstier/
        //    short-of-breath/colder; low levels apply conditions; empty/extreme levels
        //    drain Health; timed buffs/debuffs count down and expire. All Health loss
        //    this tick is accumulated and applied once (Option<&mut Health> moves).
        //    v0.745 (loop-map rung 1): status-effect damage/healing-over-time acts
        //    here too, the largest drain source is remembered as the DEATH CAUSE,
        //    and a Controllable (player) reaching 0 health DIES: Dead is inserted
        //    after the pass and the cause is published to the "player_death" slot
        //    for the death screen.
        let mut player_died: Option<(hecs::Entity, String)> = None;
        // Worn gear's insulation (2026-09-27): each item's `clo` in
        // data/equipment.csv, added to the everyday outfit, feeds the body
        // heat model. (Until then a `cold_resist` stat scaled the freezing
        // damage, which did nothing to keep anyone warm.)
        let equipment = data
            .get::<crate::equipment::EquipmentRegistry>("equipment_registry");
        let mut heat_seen: Vec<hecs::Entity> = Vec::new();
        // Settings > Gameplay "Vitals drain" slider (v0.791): scales how fast
        // hunger/thirst/energy fall. 1.0 = normal, 0.0 = paused survival needs.
        // Written every frame by lib.rs from the persisted setting.
        let drain_scale = data
            .get::<std::sync::Mutex<f32>>("vitals_drain_scale")
            .and_then(|m| m.lock().ok().map(|g| *g))
            .unwrap_or(1.0)
            .clamp(0.0, 5.0);
        // What the player is told this tick when an illness passes (BUG-162),
        // and of their wounds (first-hour audit S8).
        let mut passed: Vec<String> = Vec::new();
        // An illness (a `disease` effect) and a wound count game seconds; the
        // rest, real ones (BUG-162, systems::illness; systems::wounds).
        let on_game_clock = |id: &str| registry.and_then(|r| r.get(id)).is_some_and(|d| d.on_game_clock());
        // Asleep in a bed, a body heals faster (systems::wounds).
        let sleeping = self.asleep.is_some();
        for (e, (vitals, effects, health, ctrl, dead, outfit, injuries)) in world.query_mut::<(hecs::Entity, (
            &mut Vitals,
            &mut StatusEffects,
            Option<&mut Health>,
            Option<&humanity_core::ecs::components::Controllable>,
            Option<&humanity_core::ecs::components::Dead>,
            Option<&humanity_core::ecs::components::Outfit>,
            Option<&mut crate::wounds::Injuries>,
        ))>() {
            heat_seen.push(e);
            let clo = crate::body_heat::BASE_OUTFIT_CLO
                + match (equipment, outfit) {
                    (Some(reg), Some(o)) => reg.clo_total(o.equipped.values().map(|s| s.as_str())),
                    _ => 0.0,
                };
            // The dead do not hunger: vitals freeze until respawn so the death
            // screen is stable (no double-death, no draining while paused).
            if dead.is_some() {
                // What hurt them as they died (the killing bite) leaves no
                // wound on the body they respawn in.
                if let Some(inj) = injuries {
                    inj.pending.clear();
                }
                continue;
            }
            // Every change below is worked out in f64, and a meter takes it
            // through `change_exactly` with this body's carry (BUG-164, the
            // EXACT AT ANY FRAME RATE note above).
            let carry = self.carry.entry(e).or_default();
            let (game_s, real_s, drain) = (f64::from(game_dt), f64::from(dt), f64::from(drain_scale));
            let mut health_drain = 0.0_f64;
            // What the wounds do this tick (first-hour audit S8, systems::wounds).
            let mut wound_tick = crate::wounds::BodyTick::default();
            // Largest single drain source this tick -- becomes the death line
            // ("You died: starvation") if this is the tick that reaches zero.
            let mut worst: (&str, f64) = ("", 0.0);

            let hunger = f64::from(SATIATION_DECAY_PER_SEC) * drain * game_s;
            change_exactly(&mut vitals.satiation, &mut carry.satiation, -hunger, 0.0, f32::INFINITY);
            // Thirst: the day's clock, and the water an illness takes while it
            // lasts (BUG-162, systems::illness): food poisoning's vomiting and
            // diarrhoea, on the game clock, by the Illness mode. The illness
            // does no harm of its own: the harm is the empty Hydration bar
            // below, when the player has not drunk enough. The Vitals drain
            // slider scales both.
            let ill_l = self.illnesses.water_l(effects, illness_mode, game_dt);
            let thirst = (f64::from(HYDRATION_DECAY_PER_SEC) * game_s + ill_l * f64::from(HYDRATION_PER_LITRE)) * drain;
            change_exactly(&mut vitals.hydration, &mut carry.hydration, -thirst, 0.0, f32::INFINITY);
            // What this body felt before this tick, so a condition newly on is a game event for the
            // person's notices (notifications rung 3; the player's body only, below).
            let short_of_air = |fx: &StatusEffects| fx.has("hypoxia") || fx.has("suffocation");
            let before = (effects.has("hungry"), effects.has("thirsty"), short_of_air(effects));
            if vitals.satiation < HUNGRY_THRESHOLD {
                effects.apply("hungry", CONDITION_LINGER);
            } else {
                effects.remove("hungry");
            }
            if vitals.hydration < THIRSTY_THRESHOLD {
                effects.apply("thirsty", CONDITION_LINGER);
            } else {
                effects.remove("thirsty");
            }
            if vitals.satiation <= 0.0 {
                let amt = f64::from(STARVE_DAMAGE_PER_SEC) * game_s;
                health_drain += amt;
                if amt > worst.1 {
                    worst = ("starvation", amt);
                }
            }
            if vitals.hydration <= 0.0 {
                let amt = f64::from(DEHYDRATE_DAMAGE_PER_SEC) * game_s;
                health_drain += amt;
                if amt > worst.1 {
                    worst = ("dehydration", amt);
                }
            }

            // Energy drains while awake; low energy -> fatigued (speed debuff, #3b),
            // unless a short rest is still keeping a tired (not exhausted)
            // person alert (systems::sleep::short_rest, 2026-09-27).
            // Not while asleep in a bed (BUG-337, 2026-11-20): the night's game seconds drained it
            // too, 37.5 points at the night's speed, so every sleeper went under the fatigue
            // line asleep and was put back at waking; a quest holding Energy over a day saw it.
            // An effect that tires (`energy_use` in data/status_effects.csv: stuffy air, systems::bad_air)
            // runs it down faster.
            let energy_use = registry.map_or(1.0, |r| r.net_stat_multiplier(effects.active.iter().map(|a| a.id.as_str()), "energy_use"));
            let tiring = if sleeping { 0.0 } else { f64::from(ENERGY_DECAY_PER_SEC) * f64::from(energy_use) * drain * game_s };
            change_exactly(&mut vitals.energy, &mut carry.energy, -tiring, 0.0, f32::INFINITY);
            if vitals.energy < FATIGUED_THRESHOLD && !crate::sleep::nap_holds_off_fatigue(vitals.energy, effects) {
                effects.apply("fatigued", CONDITION_LINGER);
            } else {
                effects.remove("fatigued");
            }

            // Oxygen: it comes back where there is enough, and runs down the faster the less there is
            // -> hypoxia then suffocation.
            let (delta, lo, hi) = no_oxygen.change(env_o2_kpa, realistic_air, f64::from(vitals.oxygen), f64::from(vitals.oxygen_max), real_s);
            change_exactly(&mut vitals.oxygen, &mut carry.oxygen, delta, lo as f32, hi as f32);
            if vitals.oxygen <= 0.0 {
                effects.remove("hypoxia");
                effects.apply("suffocation", CONDITION_LINGER);
                let amt = f64::from(SUFFOCATION_DAMAGE_PER_SEC) * real_s;
                health_drain += amt;
                if amt > worst.1 {
                    worst = ("suffocation", amt);
                }
            } else if f64::from(vitals.oxygen) < crate::bad_air::CLEAR_ABOVE {
                effects.remove("suffocation");
                effects.apply("hypoxia", CONDITION_LINGER);
            } else {
                effects.remove("hypoxia");
                effects.remove("suffocation");
            }
            // Newly hungry, thirsty or short of air: the player's body tells the notices (rung 3,
            // `systems::push_game_event`; folded there, and off by default for the first two).
            if ctrl.is_some() {
                let now = (effects.has("hungry"), effects.has("thirsty"), short_of_air(effects));
                for (was, is, id) in [(before.0, now.0, "hungry"), (before.1, now.1, "thirsty"), (before.2, now.2, "short_of_air")] {
                    if is && !was {
                        crate::push_game_event(data, id, "");
                    }
                }
            }

            // Body heat (2026-09-27, systems::body_heat): the core temperature
            // is a heat balance of the body's own heat, its clothes, and the
            // air, wind, wet and shelter around it (the Gagge two-node model),
            // shown and harmful per the Settings mode. It used to drift straight
            // to the air temperature, which made 15 C hypothermic in 4.5 s.
            let tracked = self
                .body_heat
                .entry(e)
                .or_insert_with(|| crate::body_heat::Tracked::new(vitals.body_temp_c, heat_mode));
            let heat = crate::body_heat::vitals_tick(
                tracked,
                &mut vitals.body_temp_c,
                effects,
                &exposure,
                clo,
                activity_met,
                heat_mode,
                dt,
                CONDITION_LINGER,
            );
            // Sweat costs water (2026-09-28): out of hydration on top of the
            // daily clock (an hour walking in dry 35 C air is about 0.2 L,
            // 4 points; hard work in the heat is several times that). The
            // Vitals drain slider scales it like the other needs.
            let sweat = f64::from(heat.sweat_l) * f64::from(HYDRATION_PER_LITRE) * drain;
            change_exactly(&mut vitals.hydration, &mut carry.hydration, -sweat, 0.0, f32::INFINITY);
            if heat.harm > 0.0 {
                let amt = f64::from(heat.harm);
                health_drain += amt;
                if amt > worst.1 {
                    worst = (heat.cause, amt);
                }
            }

            // ── SUSTAINED ACCELERATION ──
            // A hard burn is felt everywhere aboard, sealed hull or not. Harm
            // ramps from the tolerance row's safe band, so ordinary cruise (a
            // twentieth of a g on top of the drum's spin) is silent and an
            // evasion burn is not. Nothing here is scripted: the same vector
            // sum that tilts the drum floor also fills this number.
            //
            // Zero-g is deliberately NOT harmful. Weightlessness has real
            // long-term costs, but they are bone and muscle over months, which
            // belongs in a medical model rather than in a per-second drain.
            if let Some(ref tol) = g_tolerance {
                let rate = crate::flight::harm_per_sec(tol, env_g_load);
                if rate > 0.0 {
                    effects.apply("high_g", CONDITION_LINGER);
                    let amt = f64::from(rate) * real_s;
                    health_drain += amt;
                    if amt > worst.1 {
                        worst = ("crushed by acceleration", amt);
                    }
                } else {
                    effects.remove("high_g");
                }
            }

            // Organic waste accrues while living; high waste -> the unsanitary debuff.
            let made = f64::from(WASTE_RISE_PER_SEC) * game_s;
            change_exactly(&mut vitals.waste, &mut carry.waste, made, f32::NEG_INFINITY, vitals.waste_max);
            if vitals.waste > UNSANITARY_THRESHOLD {
                effects.apply("unsanitary", CONDITION_LINGER);
            } else {
                effects.remove("unsanitary");
            }

            // ── WOUNDS (first-hour audit S8, systems::wounds): what hurt this
            // body since its last tick becomes its wounds (a bite's bleeding, a
            // fire's burn, and the health the fire takes), and the wounds on it
            // take what they take (bleeding, an infected wound), on the game
            // clock and by the Illness and injury mode.
            if let Some(inj) = injuries {
                self.wounds.take_injuries(inj, effects, registry, illness_mode, real_s, &mut wound_tick);
            }
            // Illness and injury Off (2026-11-11): any illness or wound on the body heals at once,
            // so turning it off mid-illness ends the illness rather than letting it run on.
            if illness_mode == crate::illness::Mode::Off {
                let gone: Vec<String> = self.wounds.on(effects).map(|w| w.effect.clone()).chain(self.illnesses.on(effects).map(|i| i.effect.clone())).collect();
                for id in gone {
                    effects.remove(&id);
                }
            }
            self.wounds.harm(effects, illness_mode, game_s, &mut wound_tick);
            for (cause, amt) in &wound_tick.harm {
                health_drain += amt;
                if *amt > worst.1 {
                    worst = (cause.as_str(), *amt);
                }
            }

            // ── EFFECT TICK (v0.745, loop-map rung 1): damage/healing-over-time
            // rows from status_effects.csv finally act. Per-tick values are
            // normalized to a continuous per-second rate by tick_interval_s
            // (0 = the value is already per second): poisoned's 4 dmg / 3 s
            // drains 1.33/s; regeneration's 5 heal / 3 s restores ~1.67/s.
            // An illness's or a wound's own rows count game seconds, like its
            // course (a wound's are 0: what it does is in wounds.ron).
            let mut effect_heal = 0.0_f64;
            if let Some(reg) = registry {
                for active in &effects.active {
                    if let Some(def) = reg.get(&active.id) {
                        let interval =
                            if def.tick_interval_s > 0.0 { def.tick_interval_s } else { 1.0 };
                        let clock = if def.on_game_clock() { game_s } else { real_s };
                        if def.damage_per_tick > 0.0 {
                            let amt = f64::from(def.damage_per_tick / interval) * clock;
                            health_drain += amt;
                            if amt > worst.1 {
                                worst = (def.name.as_str(), amt);
                            }
                        }
                        if def.healing_per_tick > 0.0 {
                            effect_heal += f64::from(def.healing_per_tick / interval) * clock;
                        }
                    }
                }
            }

            // Apply the tick's accumulated Health drain + healing (all sources),
            // exactly (BUG-164): starving's 0.0000014 a frame at 60 frames a
            // second is below an f32's step on a healthy body.
            // A Controllable (the player) whose health reaches zero THIS tick
            // dies: recorded here, Dead inserted after the query borrow ends.
            if let Some(health) = health {
                // ── AN ILLNESS'S OWN HARM (2026-11-21, systems::illness): by the Illness and
                // injury mode, on the game clock. Botulism kills in Realistic unless a medbay
                // treats it (systems::medbay); in Forgiving it never takes the body below its
                // floor, so it is serious but survivable.
                let after_others = (f64::from(health.current) - health_drain) as f32;
                for (effect, amt) in self.illnesses.harm(effects, illness_mode, game_s, after_others, health.max) {
                    health_drain += amt;
                    if amt > worst.1 {
                        worst = (registry.and_then(|r| r.get(&effect)).map_or("an illness", |d| d.name.as_str()), amt);
                    }
                }
                // ── HEALING BY ITSELF (first-hour audit S8, systems::wounds):
                // slowly when nothing took health this tick, faster asleep,
                // slower while Hungry or Thirsty, never while bleeding,
                // infected or ill. It replaced Well Fed's 1 health a second.
                let asleep = sleeping && ctrl.is_some();
                effect_heal +=
                    self.wounds.healing(effects, registry, illness_mode, health.max, asleep, health_drain > 0.0, game_s);
                let before = health.current;
                if health_drain > 0.0 || effect_heal > 0.0 {
                    // Death Off (2026-11-11): the player's health stops at the floor, never at 0.
                    let floor = if ctrl.is_some() { death_mode.health_floor().min(before.max(0.0)) } else { 0.0 };
                    change_exactly(&mut health.current, &mut carry.health, effect_heal - health_drain, floor, health.max);
                }
                if ctrl.is_some() && before > 0.0 && health.current <= 0.0 {
                    let cause =
                        if worst.0.is_empty() { "injuries".to_string() } else { worst.0.to_string() };
                    // Dried out while an illness was taking water: say which
                    // (BUG-162), so the death line points at what to do.
                    let cause = match self.illnesses.drying_illness(effects, registry) {
                        Some(ill) if cause == "dehydration" => format!("dehydration from {ill}"),
                        _ => cause,
                    };
                    player_died = Some((e, cause));
                }
            }

            // Expire timed effects (conditions were just refreshed, so they
            // survive dt). An illness counts game seconds and passes on its
            // own; the player is told when it has (BUG-162).
            let step = |id: &str| if on_game_clock(id) { game_dt } else { dt };
            if ctrl.is_some() {
                for active in &effects.active {
                    if active.remaining - f64::from(step(&active.id)) <= 0.0 {
                        if let Some(ill) = self.illnesses.get(&active.id) {
                            passed.push(ill.passed_words());
                        }
                    }
                }
            }
            // Wounds that go bad as this step passes, the wounds that heal, and
            // the care kept as long as the wounds it covers (systems::wounds).
            let step_s = |id: &str| f64::from(step(id));
            let draws = &mut self.draws;
            self.wounds.going_bad(effects, registry, illness_mode, step_s, || rand::RngExt::random::<f32>(draws.rng(data)), &mut wound_tick);
            if ctrl.is_some() {
                passed.append(&mut wound_tick.notices);
                passed.extend(self.wounds.healed(effects, step_s));
            }
            self.wounds.keep_care(effects);
            effects.tick_with(step);
        }
        // Forget the heat state and the carry of bodies that are gone.
        self.body_heat.retain(|e, _| heat_seen.contains(e));
        self.carry.retain(|e, _| heat_seen.contains(e));
        for msg in passed {
            crate::sleep::notice(data, msg);
        }

        // Death (v0.745): mark the player Dead + publish the cause for the death
        // screen (the "player_death" DataStore slot; lib.rs surfaces it). Done
        // outside the query pass because hecs cannot insert mid-borrow.
        if let Some((entity, cause)) = player_died {
            // The Dead marker carries the cause, which the save keeps with the body
            // (first-hour audit S1, 2026-10-04).
            let _ = world.insert_one(entity, humanity_core::ecs::components::Dead { cause: cause.clone(), ..Default::default() });
            if let Some(slot) = data.get::<std::sync::Mutex<Option<String>>>("player_death") {
                if let Ok(mut s) = slot.lock() {
                    *s = Some(cause.clone());
                }
            }
            log::info!("[Vitals] player died: {cause}");
        }

        // ── 3. SPOILAGE: food ages wherever it is kept (2026-10-04, first-hour
        //    audit S6; the module's SPOILAGE note). Each holder's clock gains this
        //    tick's game seconds times the temperature zone where the food is.
        //    The item itself stays as-is (no item-def swap, so it still stacks and
        //    sells as the same item_id); consume() (§1) reads the eaten stack's
        //    clock and applies the consequence: a quarter of the food and a
        //    certain poisoning.
        let aged = |multiplier: f64| f64::from(game_dt) * multiplier;
        // What is carried ages in the air around the player: the home's air
        // aboard, the weather outside. Every inventory on an entity is the
        // player's today.
        let carried = self.data.spoilage_multiplier_at(env.ambient_temp_c);
        for (inv, name) in world.query_mut::<(&mut Inventory, Option<&Name>)>() {
            for (slot_idx, stack) in inv.slots.iter_mut().enumerate() {
                let Some(stack) = stack.as_mut() else { continue };
                // Only food spoils, on its own profile's timescale.
                let Some(keeps) = self.freshness_of(&stack.item_id, stack.quality) else { continue };
                let before = stack.age_s;
                stack.age_s += aged(carried);
                if before < keeps && stack.age_s >= keeps {
                    let owner = name.map_or("someone", |n| n.0.as_str());
                    log::info!("[Food] {owner}'s {} (slot {slot_idx}) has spoiled after {:.0} s", stack.item_id, stack.age_s);
                }
            }
        }
        // The home's own air ages its vessels and its storage; before the home's
        // air space exists, the default room air.
        let home_c = world
            .query::<(&crate::atmosphere::HomeAir, &crate::atmosphere::EnclosedSpace)>()
            .iter()
            .next()
            .map(|(_, space)| space.atmosphere.temperature_k - 273.15)
            .unwrap_or(humanity_core::ecs::components::EnvironmentContext::default().ambient_temp_c);
        let at_home = self.data.spoilage_multiplier_at(home_c);
        // A vessel ages its food in the zone it keeps (a freezer chest's
        // "frozen", data/containers/types.csv `keeps_zone`), else in the home's air.
        let containers = data.get::<crate::inventory::containers::ContainerRegistry>("container_registry");
        for c in world.query_mut::<&mut crate::inventory::containers::Container>() {
            let food = c.current_content_item.as_deref().filter(|_| c.current_qty > 0);
            if food.and_then(|item| self.freshness_secs(item)).is_none() {
                continue;
            }
            let kept = containers
                .and_then(|r| r.container_type(&c.container_type_id))
                .and_then(|t| t.keeps_zone.as_deref())
                .and_then(|z| self.data.zone_multiplier(z));
            c.content_age_s += aged(kept.unwrap_or(at_home));
        }
        // Home storage (the Barn, the home's other places, built chests) ages in
        // the home's air. It is the GUI's pool, so its share is handed over for
        // the frame to put on it (`engine::stock_piles::age_home_storage`).
        if let Some(owed) = data.get::<std::sync::Mutex<f64>>(STORAGE_AGING_KEY) {
            if let Ok(mut owed) = owed.lock() {
                *owed += aged(at_home);
            }
        }
    }
}

#[cfg(test)]
mod nutrition_tests {
    use super::*;
    use humanity_core::ecs::components::{Health, StatusEffects, Vitals};
    use humanity_core::ecs::systems::System;
    use humanity_core::hot_reload::data_store::DataStore;
    use crate::inventory::Inventory;
    use crate::status_effects::StatusEffectRegistry;
    use std::path::Path;

    fn data_dir() -> &'static Path {
        Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"))
    }

    /// DataStore with the status-effect registry + the consume_request channel,
    /// mirroring the runtime wiring in lib.rs.
    fn make_store() -> DataStore {
        let mut data = DataStore::new();
        let reg = StatusEffectRegistry::from_csv(include_bytes!(concat!(
            env!("HUMANITY_REPO_ROOT"),
            "/data/status_effects.csv"
        )))
        .expect("status_effects.csv");
        data.insert("status_effect_registry", reg);
        data.insert(
            "consume_request",
            std::sync::Mutex::new(Option::<String>::None),
        );
        data.insert("rest_request", std::sync::Mutex::new(false));
        data.insert("compost_request", std::sync::Mutex::new(false));
        data.insert("drink_request", std::sync::Mutex::new(Option::<String>::None));
        data.insert("player_death", std::sync::Mutex::new(Option::<String>::None));
        data
    }

    fn vitals(satiation: f32, hydration: f32) -> Vitals {
        Vitals {
            satiation,
            hydration,
            energy: 100.0,
            oxygen: 100.0,
            body_temp_c: 37.0,
            waste: 0.0,
            satiation_max: 100.0,
            hydration_max: 100.0,
            energy_max: 100.0,
            oxygen_max: 100.0,
            waste_max: 100.0,
        }
    }

    /// v0.791 Settings > Gameplay "Vitals drain": the slider scales hunger/
    /// thirst/energy decay; 0 pauses survival needs entirely.
    #[test]
    fn vitals_drain_scale_slows_and_pauses_decay() {
        let mut sys = FoodSystem::new(data_dir());
        let mut data = make_store();
        data.insert("vitals_drain_scale", std::sync::Mutex::new(0.0_f32));
        let mut world = hecs::World::new();
        let e = world.spawn((
            Inventory::new(4),
            vitals(50.0, 50.0),
            StatusEffects::default(),
            Health { current: 100.0, max: 100.0 },
        ));
        // Scale 0: an hour passes, nothing drains.
        sys.tick(&mut world, 3600.0, &data);
        {
            let v = world.get::<&Vitals>(e).unwrap();
            assert_eq!(v.satiation, 50.0, "satiation paused at scale 0");
            assert_eq!(v.hydration, 50.0, "hydration paused at scale 0");
            assert_eq!(v.energy, 100.0, "energy paused at scale 0");
        }
        // Scale 2: decays exactly twice the base rate.
        *data
            .get::<std::sync::Mutex<f32>>("vitals_drain_scale")
            .unwrap()
            .lock()
            .unwrap() = 2.0;
        sys.tick(&mut world, 10.0, &data);
        let v = world.get::<&Vitals>(e).unwrap();
        assert!((v.hydration - (50.0 - HYDRATION_DECAY_PER_SEC * 2.0 * 10.0)).abs() < 1e-3);
        assert!((v.satiation - (50.0 - SATIATION_DECAY_PER_SEC * 2.0 * 10.0)).abs() < 1e-3);
    }

    /// The body's daily needs follow the one game clock (2026-09-27): at time
    /// speed 72, ten real seconds cost 72 times the hunger, thirst, tiredness
    /// and waste they cost at 1; the moment-to-moment body does not scale
    /// (breath comes back at the same real rate). Thirst is both since
    /// 2026-09-29: the daily clock, which scales, plus sweat, which the body
    /// heat model makes in real seconds like breath, so only the clock's share
    /// of it is 72 times larger (the body here starts at 37 C, a little over
    /// neutral, and sweats a little). Red check, run: the decay on raw `dt`
    /// instead of `game_dt` makes the 72x drops equal the 1x ones and the
    /// ratio assertions fail.
    #[test]
    fn the_time_speed_runs_the_bodys_daily_needs_and_not_its_breath() {
        let drops = |speed: f32| -> [f32; 5] {
            let mut sys = FoodSystem::new(data_dir());
            let data = make_store();
            let mut data = data;
            let mut gt = crate::time::GameTime::default();
            gt.time_scale = speed;
            data.insert("game_time", std::sync::Mutex::new(gt));
            let mut world = hecs::World::new();
            let mut v = vitals(1.0, 1.0);
            v.oxygen = 50.0;
            let e = world.spawn((Inventory::new(4), v, StatusEffects::default(), Health { current: 100.0, max: 100.0 }));
            sys.tick(&mut world, 2.0, &data);
            let v = world.get::<&Vitals>(e).unwrap();
            [1.0 - v.satiation, 1.0 - v.hydration, 100.0 - v.energy, v.waste, v.oxygen - 50.0]
        };
        let slow = drops(1.0);
        let fast = drops(72.0);
        for (i, name) in [(0, "hunger"), (2, "tiredness"), (3, "waste")] {
            assert!(slow[i] > 0.0, "{name} moves at 1x");
            assert!((fast[i] / slow[i] / 72.0 - 1.0).abs() < 0.01, "{name}: {} vs {}", fast[i], slow[i]);
        }
        // Thirst: the same real-second sweat at both speeds, so the difference
        // is the daily clock's share, 71 times its 1x amount over 2 s.
        let clock_extra = 71.0 * HYDRATION_DECAY_PER_SEC * 2.0;
        assert!(slow[1] > 0.0, "thirst moves at 1x");
        assert!(((fast[1] - slow[1]) / clock_extra - 1.0).abs() < 0.01, "thirst: {} vs {}", fast[1], slow[1]);
        assert_eq!(fast[4], slow[4], "breath recovers in real seconds at any time speed");
    }

    /// Clothing keeps a body warm (2026-09-27): the winter coat's 0.70 clo
    /// (data/equipment.csv, ISO 7730's parka) goes on top of the everyday
    /// outfit, so at -20 C in a 5 m/s wind, standing, the coated person's core
    /// is still near 36.6 C after 3 hours while the one in everyday clothes has
    /// cooled to about 35.1 C, shivering tiring. (Until 2026-09-27 a coat only scaled the
    /// freezing damage, and this test's environment was inserted as the wrong
    /// type, so it ran in a warm room and passed whatever the coat did.)
    /// Red check: drop the Outfit's `clo_total` from the food system's
    /// clothing and the two cores are the same.
    #[test]
    fn a_winter_coat_keeps_the_core_warm() {
        use humanity_core::ecs::components::{EnvironmentContext, Outfit};
        let mut sys = FoodSystem::new(data_dir());
        let mut data = make_store();
        let equip = crate::equipment::EquipmentRegistry::from_csv(include_bytes!(
            concat!(env!("HUMANITY_REPO_ROOT"), "/data/equipment.csv")
        ))
        .expect("equipment.csv");
        data.insert("equipment_registry", equip);
        data.insert(
            "environment_context",
            EnvironmentContext {
                sealed: false,
                ambient_temp_c: -20.0,
                relative_humidity: 0.7,
                wind_m_s: 5.0,
                ..Default::default()
            },
        );

        let mut world = hecs::World::new();
        let bare = world.spawn((Inventory::new(4), vitals(80.0, 80.0), StatusEffects::default(), Health::default()));
        let mut coat_outfit = Outfit::default();
        coat_outfit.equipped.insert("chest".to_string(), "coat_winter_0".to_string());
        let coated =
            world.spawn((Inventory::new(4), vitals(80.0, 80.0), StatusEffects::default(), Health::default(), coat_outfit));

        for _ in 0..(3 * 60) {
            sys.tick(&mut world, 60.0, &data);
        }
        let bare_c = world.get::<&Vitals>(bare).unwrap().body_temp_c;
        let coated_c = world.get::<&Vitals>(coated).unwrap().body_temp_c;
        assert!(coated_c > 36.0, "the coat held the core: {coated_c}");
        assert!(coated_c > bare_c + 0.5, "coated {coated_c}, everyday clothes {bare_c}");
        // Conditions linger 3 s past their trigger, so a minute-long tick
        // expires them inside itself; look after a frame-sized one.
        sys.tick(&mut world, 1.0, &data);
        assert!(world.get::<&StatusEffects>(bare).unwrap().has("shivering"), "the cold body shivers");
    }

    /// SWEAT COSTS WATER (2026-09-28). An hour walking in dry 35 C air
    /// against the same hour at 20 C: the heat's sweat comes out of hydration
    /// on top of the daily clock, which both pay alike. Red check, run: not
    /// taking `sweat_l` out of hydration makes the two drops equal and fails
    /// the first assertion.
    #[test]
    fn sweat_costs_water() {
        use humanity_core::ecs::components::EnvironmentContext;
        let hour_walking_at = |air_c: f32| {
            let mut sys = FoodSystem::new(data_dir());
            let mut data = make_store();
            data.insert(
                "environment_context",
                EnvironmentContext {
                    sealed: false,
                    ambient_temp_c: air_c,
                    relative_humidity: 0.3,
                    wind_m_s: 1.0,
                    activity_met: humanity_core::ecs::components::MET_WALKING,
                    ..Default::default()
                },
            );
            let mut world = hecs::World::new();
            let e = world.spawn((Inventory::new(4), vitals(80.0, 80.0), StatusEffects::default(), Health::default()));
            for _ in 0..60 {
                sys.tick(&mut world, 60.0, &data);
            }
            let left = world.get::<&Vitals>(e).unwrap().hydration;
            80.0 - left
        };
        let (hot, mild) = (hour_walking_at(35.0), hour_walking_at(20.0));
        // Measured 2026-09-28: 6.63 points at 35 C against 3.20 at 20 C (the
        // daily clock alone is 2.08 an hour): about 0.17 L more sweat.
        const SWEAT_MARGIN_POINTS: f32 = 3.0;
        assert!(hot > mild + SWEAT_MARGIN_POINTS, "an hour walking: {hot:.2} points at 35 C, {mild:.2} at 20 C");
        assert!(mild - HYDRATION_DECAY_PER_SEC * 3600.0 < 1.5, "walking at 20 C sweats only a little: {mild:.2}");
    }

    /// v0.745 EFFECT TICK (loop-map rung 1): damage/healing-over-time rows in
    /// status_effects.csv finally act. poisoned (4 dmg / 3 s) drains health at
    /// 1.33/s; regeneration (5 heal / 3 s) restores it. Pinned with exact
    /// rates so a CSV rebalance shows up as a test diff, not a surprise.
    /// (Food poisoning was the example until BUG-162, 2026-10-05: it takes
    /// water now, not health; systems::illness and illness_tests.rs. Then
    /// infected_wound until 2026-10-12: a wound's harm is in wounds.ron now,
    /// systems::wounds and wounds_tests.rs.)
    #[test]
    fn status_effect_damage_and_healing_tick_on_health() {
        let mut sys = FoodSystem::new(data_dir());
        let data = make_store();
        let mut world = hecs::World::new();
        let mut fx = StatusEffects::default();
        fx.apply("poisoned", 60.0);
        let e = world.spawn((Inventory::new(4), vitals(80.0, 80.0), fx, Health::default()));

        // 3 simulated seconds of poison at 4/3 dmg/s -> 4 damage.
        for _ in 0..3 {
            sys.tick(&mut world, 1.0, &data);
        }
        let after_poison = world.get::<&Health>(e).unwrap().current;
        assert!(
            (95.9..96.1).contains(&after_poison),
            "poisoned drained 4 HP over 3s, got {after_poison}"
        );

        // Swap the poison for regeneration (5 heal / 3 s): health climbs back.
        {
            let mut fx = world.get::<&mut StatusEffects>(e).unwrap();
            fx.remove("poisoned");
            fx.apply("regeneration", 300.0);
        }
        for _ in 0..3 {
            sys.tick(&mut world, 1.0, &data);
        }
        let after_regen = world.get::<&Health>(e).unwrap().current;
        assert!(
            after_regen > after_poison + 3.0,
            "regeneration healed (was {after_poison}, now {after_regen})"
        );
    }

    /// v0.745 DEATH (loop-map rung 1): a Controllable whose health reaches zero
    /// gets the Dead component and the death CAUSE lands in the player_death
    /// slot for the death screen. Dead entities stop decaying (no double death).
    #[test]
    fn player_death_inserts_dead_and_records_the_cause() {
        use humanity_core::ecs::components::{Controllable, Dead};
        let mut sys = FoodSystem::new(data_dir());
        let data = make_store();
        let mut world = hecs::World::new();
        // Starving: satiation 0 drains health every tick.
        let mut v = vitals(0.0, 80.0);
        v.energy = 100.0;
        let e = world.spawn((
            Inventory::new(4),
            v,
            StatusEffects::default(),
            Health { current: 2.0, max: 100.0 },
            Controllable,
        ));

        // Real-scale clocks (v0.1005): starvation drains ~100 HP over two
        // weeks, so 2 HP takes ~6.7 hours - three 3-hour ticks cover it,
        // while hydration (80, ~2-day drain) only falls ~19 points and
        // stays far from zero, keeping the cause unambiguously starvation.
        for _ in 0..3 {
            sys.tick(&mut world, 10_800.0, &data);
        }
        assert!(world.get::<&Dead>(e).is_ok(), "player marked Dead at 0 HP");
        let cause = data
            .get::<std::sync::Mutex<Option<String>>>("player_death")
            .unwrap()
            .lock()
            .unwrap()
            .clone();
        assert_eq!(cause.as_deref(), Some("starvation"), "cause recorded for the death screen");

        // Dead = frozen: hydration would keep decaying if the pass still ran.
        let hyd_before = world.get::<&Vitals>(e).unwrap().hydration;
        sys.tick(&mut world, 3600.0, &data);
        let hyd_after = world.get::<&Vitals>(e).unwrap().hydration;
        assert_eq!(hyd_before, hyd_after, "vitals freeze while dead");
    }

    /// Eating a cooked/preserved food restores satiation + hydration on the
    /// player's ECS Vitals, consumes the item, and never causes food poisoning
    /// (canned_food has raw_consumption_risk 0, so the outcome is deterministic).
    #[test]
    fn eating_cooked_food_feeds_the_player_safely() {
        let mut sys = FoodSystem::new(data_dir());
        // The typed nutrition profiles must have loaded from food_system.ron.
        assert!(
            sys.data.nutrition_profiles.iter().any(|p| p.id == "canned_food"),
            "nutrition profiles parsed from food_system.ron"
        );

        let data = make_store();
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(16);
        inv.add_item("canned_food_0", 1, 99);
        let player = world.spawn((inv, vitals(40.0, 50.0), StatusEffects::default(), Health::default()));

        *data
            .get::<std::sync::Mutex<Option<String>>>("consume_request")
            .unwrap()
            .lock()
            .unwrap() = Some("canned_food_0".to_string());

        sys.tick(&mut world, 1.0, &data);

        let inv = world.get::<&Inventory>(player).unwrap();
        let v = world.get::<&Vitals>(player).unwrap();
        let effects = world.get::<&StatusEffects>(player).unwrap();
        assert_eq!(inv.count_item("canned_food_0"), 0, "the eaten item is consumed");
        assert!(v.satiation > 40.0, "satiation rose from eating (40 -> {})", v.satiation);
        assert!(v.hydration > 49.0, "hydration rose from eating (50 -> {})", v.hydration);
        assert!(
            !effects.has("food_poisoning"),
            "cooked/preserved food (risk 0) never poisons"
        );
    }

    /// Which of 48 bites of raw meat (raw_consumption_risk 0.4) made the eater ill, the run's seed
    /// set to `seed` (`sim_seed::SLOT`, as the soak sets it) or left out (the windowed game).
    fn raw_bites(seed: Option<u64>) -> Vec<bool> {
        let mut sys = FoodSystem::new(data_dir());
        let mut data = make_store();
        if let Some(s) = seed {
            data.insert(crate::sim_seed::SLOT, s);
        }
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(16);
        inv.add_item("raw_meat_0", 48, 99);
        let player = world.spawn((inv, vitals(40.0, 80.0), StatusEffects::default(), Health::default()));
        (0..48)
            .map(|_| {
                *data.get::<std::sync::Mutex<Option<String>>>("consume_request").unwrap().lock().unwrap() = Some("raw_meat_0".to_string());
                sys.tick(&mut world, 1.0, &data);
                let mut fx = world.get::<&mut StatusEffects>(player).unwrap();
                let ill = fx.has("food_poisoning");
                fx.remove("food_poisoning");
                ill
            })
            .collect()
    }

    /// THE ILLNESS A RAW MEAL CAN BRING IS DRAWN FROM THE RUN'S SEED (BUG-333, 2026-11-20): a run
    /// that sets its seed (the soak, the step ladder) makes the same bites ill every time, so the
    /// headless routine soak repeats; another seed draws other bites; and the windowed game, which
    /// sets none, keeps drawing from the operating system's entropy, as before.
    ///
    /// Seen red 2026-11-20 before the fix, the roll on the thread's shared generator
    /// (`rand::random`), which no seed reaches: "two runs of one seed made different bites ill",
    /// left `[false, true, false, false, true, true, false, true, ...]`, on both runs it was given.
    #[test]
    fn a_seeded_runs_raw_meals_make_the_same_bites_ill() {
        let a = raw_bites(Some(7));
        assert!(a.iter().any(|&ill| ill) && a.iter().any(|&ill| !ill), "48 bites at a 0.4 risk were all alike: {a:?}");
        assert_eq!(a, raw_bites(Some(7)), "two runs of one seed made different bites ill");
        assert_ne!(a, raw_bites(Some(8)), "two seeds made the same bites ill: the seed does not reach the roll");
        assert_ne!(raw_bites(None), raw_bites(None), "two runs with no seed made the same bites ill: the windowed game lost its entropy");
    }

    /// Eating a SPOILED item (its stack's clock past its time, §3 of tick())
    /// always causes food poisoning and grants far less nutrition than eating the
    /// same fresh item -- even though cooked_meat's own raw_consumption_risk is 0.
    /// (roast_chicken_0 is a real items.csv row that uses the cooked_meat
    /// profile; these tests used an invented `cooked_meat_0` id until
    /// 2026-09-25, which only worked while edibility was guessed from prefixes.)
    #[test]
    fn eating_spoiled_food_poisons_and_reduces_nutrition() {
        let mut sys = FoodSystem::new(data_dir());
        let data = make_store();

        let mut world = hecs::World::new();
        let mut inv = Inventory::new(8);
        inv.add_item("roast_chicken_0", 1, 99);
        let player = world.spawn((inv, vitals(40.0, 50.0), StatusEffects::default(), Health::default()));

        // Age the stack past its time, as the spoilage pass (§3) does once
        // its profile's hours have gone by.
        let keeps = sys.freshness_secs("roast_chicken_0").expect("roast chicken is food");
        {
            let mut inv = world.get::<&mut Inventory>(player).unwrap();
            let stack = inv
                .slots
                .iter_mut()
                .flatten()
                .find(|st| st.item_id == "roast_chicken_0")
                .expect("roast_chicken_0 in the pack");
            stack.age_s = keeps + 1.0;
        }

        *data
            .get::<std::sync::Mutex<Option<String>>>("consume_request")
            .unwrap()
            .lock()
            .unwrap() = Some("roast_chicken_0".to_string());
        sys.tick(&mut world, 0.0, &data);

        let v = world.get::<&Vitals>(player).unwrap();
        let effects = world.get::<&StatusEffects>(player).unwrap();
        assert!(
            effects.has("food_poisoning"),
            "spoiled cooked_meat (own risk=0) still poisons once spoiled"
        );
        // The bird's 1,005 g of meat at 165 kcal/100 g is 1,658 kcal, 11.8
        // points fresh, which would land near 51.8; the 0.25x spoiled
        // multiplier holds it near 43.
        assert!(
            v.satiation < 50.0,
            "spoiled food gives much less satiation than fresh (got {})",
            v.satiation
        );
    }

    /// When the SAME item_id occupies two separate slots (a fresh stack plus
    /// an older, spoiled one -- a normal reachable state once `add_item`
    /// splits a stack across slots after the first one fills), eating must
    /// check the spoilage of whichever slot `remove_item` ACTUALLY consumes
    /// from (last-to-first, see `Inventory::remove_item`), not just the
    /// first matching slot found. This is the exact bug an adversarial
    /// review caught in the initial BUG-044 fix.
    #[test]
    fn spoilage_check_matches_the_slot_remove_item_actually_consumes() {
        let mut sys = FoodSystem::new(data_dir());
        let data = make_store();

        let mut world = hecs::World::new();
        let mut inv = Inventory::new(8);
        // Two separate stacks of the same item_id: slot 0 (fresh) and slot 3
        // (will be marked spoiled). remove_item consumes last-to-first, so a
        // single eat should draw from slot 3, not slot 0.
        inv.slots[0] = Some(crate::inventory::ItemStack::new("roast_chicken_0".to_string(), 1, 99));
        inv.slots[3] = Some(crate::inventory::ItemStack::new("roast_chicken_0".to_string(), 1, 99));
        let player = world.spawn((inv, vitals(40.0, 50.0), StatusEffects::default(), Health::default()));

        // Slot 0 fresh, slot 3 (the one that will actually be eaten) past
        // its time.
        let keeps = sys.freshness_secs("roast_chicken_0").expect("roast chicken is food");
        world.get::<&mut Inventory>(player).unwrap().slots[3].as_mut().unwrap().age_s = keeps + 1.0;

        *data
            .get::<std::sync::Mutex<Option<String>>>("consume_request")
            .unwrap()
            .lock()
            .unwrap() = Some("roast_chicken_0".to_string());
        sys.tick(&mut world, 0.0, &data);

        // Exactly one unit should have been removed, from slot 3 (last
        // matching slot) -- slot 0's fresh stack must be untouched.
        let inv = world.get::<&Inventory>(player).unwrap();
        assert!(inv.slots[0].is_some(), "the fresh stack in slot 0 must be untouched");
        assert!(inv.slots[3].is_none(), "the spoiled stack in slot 3 is the one actually eaten");
        drop(inv);

        let effects = world.get::<&StatusEffects>(player).unwrap();
        assert!(
            effects.has("food_poisoning"),
            "the slot actually eaten (3) was spoiled -- must poison regardless of slot 0's fresh state"
        );
    }

    /// Below the hunger threshold the decay pass applies the `hungry` condition;
    /// at zero satiation the player loses Health (starvation).
    #[test]
    fn low_satiation_triggers_hungry_then_starvation_damage() {
        let mut sys = FoodSystem::new(data_dir());
        let data = make_store(); // consume_request stays None — no eating

        let mut world = hecs::World::new();
        let player = world.spawn((
            Inventory::new(4),
            vitals(10.0, 80.0),
            StatusEffects::default(),
            Health::default(),
        ));

        sys.tick(&mut world, 1.0, &data);
        assert!(
            world.get::<&StatusEffects>(player).unwrap().has("hungry"),
            "low satiation applies the hungry condition"
        );

        // Drive satiation to empty; the next tick should drain health (starvation).
        world.get::<&mut Vitals>(player).unwrap().satiation = 0.0;
        let before = world.get::<&Health>(player).unwrap().current;
        sys.tick(&mut world, 1.0, &data);
        let after = world.get::<&Health>(player).unwrap().current;
        assert!(after < before, "starvation drains health ({before} -> {after})");
    }

    /// Low energy applies the `fatigued` speed debuff. The Rest button is a
    /// short rest now (2026-09-27, systems::sleep::short_rest): a ten-minute
    /// nap that lifts the fatigue slowdown for a while but gives back only
    /// ten minutes of sleep, so a night in a bed is still what restores energy.
    /// Red check: the old Rest set energy to full, which `energy < 25` catches.
    #[test]
    fn low_energy_fatigues_and_a_short_rest_takes_the_edge_off() {
        let mut sys = FoodSystem::new(data_dir());
        let data = make_store();

        let mut world = hecs::World::new();
        let mut tired = vitals(80.0, 80.0);
        tired.energy = 20.0;
        let player = world.spawn((Inventory::new(4), tired, StatusEffects::default(), Health::default()));

        // Low energy -> fatigued after a tick.
        sys.tick(&mut world, 1.0, &data);
        assert!(
            world.get::<&StatusEffects>(player).unwrap().has("fatigued"),
            "low energy applies the fatigued speed debuff"
        );

        // Rest -> a nap: fatigue lifted, energy barely moved.
        *data
            .get::<std::sync::Mutex<bool>>("rest_request")
            .unwrap()
            .lock()
            .unwrap() = true;
        sys.tick(&mut world, 1.0, &data);
        let energy = world.get::<&Vitals>(player).unwrap().energy;
        assert!(energy > 20.0 && energy < 25.0, "a nap, not a night (got {energy})");
        let fx = world.get::<&StatusEffects>(player).unwrap();
        assert!(fx.has("refreshed"), "the nap refreshed the player");
        assert!(!fx.has("fatigued"), "and lifted the fatigue slowdown");
    }

    /// Short of air is a game event for the person's notices (notifications rung 3) ONCE, when the
    /// player's body first goes short of oxygen, not every tick it stays so, and never for a body
    /// that is not the player's. Seen red 2026-11-01 with the `ctrl` check taken out: the crew
    /// member beside the player raised one too ("the player's body only").
    #[test]
    fn going_short_of_air_is_one_game_event_for_the_player() {
        use humanity_core::ecs::components::{Controllable, EnvironmentContext};
        let mut sys = FoodSystem::new(data_dir());
        let mut data = make_store();
        data.insert(crate::GAME_EVENTS_KEY, std::sync::Mutex::new(Vec::<(String, String)>::new()));
        data.insert("environment_context", EnvironmentContext { sealed: false, pressure_kpa: 0.0, ..Default::default() });
        let mut world = hecs::World::new();
        world.spawn((Inventory::new(4), vitals(80.0, 80.0), StatusEffects::default(), Health::default(), Controllable));
        world.spawn((Inventory::new(4), vitals(80.0, 80.0), StatusEffects::default(), Health::default()));
        for _ in 0..50 {
            sys.tick(&mut world, 1.0, &data);
        }
        let raised = data.get::<std::sync::Mutex<Vec<(String, String)>>>(crate::GAME_EVENTS_KEY).unwrap().lock().unwrap().clone();
        let air: Vec<_> = raised.iter().filter(|(id, _)| id == "short_of_air").collect();
        assert_eq!(air.len(), 1, "the player's body only, once: {raised:?}");
    }

    /// Exposure to vacuum (an exposed, airless EnvironmentContext) drains
    /// oxygen: hypoxia, then suffocation and health loss within a minute;
    /// re-sealing recovers the oxygen. The body does NOT freeze in that minute:
    /// a person's core takes hours to cool (systems::body_heat), and the old
    /// drift model's "below 35 C within 30 s at -40 C" is the defect this
    /// test used to assert.
    #[test]
    fn exposure_drains_oxygen_and_recovers_when_sealed() {
        use humanity_core::ecs::components::EnvironmentContext;
        let mut sys = FoodSystem::new(data_dir());
        let mut data = make_store();
        data.insert(
            "environment_context",
            EnvironmentContext {
                sealed: false,
                ambient_temp_c: -40.0,
                pressure_kpa: 0.0,
                ..Default::default()
            },
        );

        let mut world = hecs::World::new();
        let player = world.spawn((
            Inventory::new(4),
            vitals(80.0, 80.0),
            StatusEffects::default(),
            Health::default(),
        ));

        for _ in 0..50 {
            sys.tick(&mut world, 1.0, &data);
        }
        {
            let v = world.get::<&Vitals>(player).unwrap();
            assert!(v.oxygen < 50.0, "oxygen drained while exposed (got {})", v.oxygen);
            assert!(v.body_temp_c > 36.5, "a minute does not freeze a body (got {})", v.body_temp_c);
            let fx = world.get::<&StatusEffects>(player).unwrap();
            assert!(fx.has("hypoxia") || fx.has("suffocation"), "an oxygen condition applied");
            assert!(!fx.has("hypothermia"), "no hypothermia in a minute");
        }
        assert!(
            world.get::<&Health>(player).unwrap().current < 100.0,
            "suffocation damaged health"
        );

        // Re-seal the environment → oxygen recovers, oxygen conditions clear.
        data.insert("environment_context", EnvironmentContext::default());
        for _ in 0..15 {
            sys.tick(&mut world, 1.0, &data);
        }
        let v = world.get::<&Vitals>(player).unwrap();
        let fx = world.get::<&StatusEffects>(player).unwrap();
        assert!(v.oxygen > 50.0, "oxygen recovered when sealed (got {})", v.oxygen);
        assert!(
            !fx.has("hypoxia") && !fx.has("suffocation"),
            "oxygen conditions cleared when sealed"
        );
    }

    /// THE DEFECT (2026-09-27): outside at 15 C in still air, in everyday
    /// clothes, walking, a person is comfortable all day. Through the food
    /// system in both modes: the core stays between 36.5 and 37.5 C for 8 h,
    /// nothing is hypothermic, and no health is lost. SEEN RED on 2026-09-27:
    /// the same run on the old drift model (the core moved toward the air at
    /// 0.5 C a second) failed with "hypothermia at 15 C after 4.5 s", and the
    /// constants it ran on would have killed the player about 47 s later.
    #[test]
    fn outside_at_15c_a_walking_person_lasts_hours() {
        use humanity_core::ecs::components::EnvironmentContext;
        use crate::body_heat;
        for mode in [body_heat::Mode::Realistic, body_heat::Mode::Forgiving] {
            let mut sys = FoodSystem::new(data_dir());
            let mut data = make_store();
            data.insert(body_heat::MODE_KEY, mode);
            data.insert(
                "environment_context",
                EnvironmentContext {
                    sealed: false,
                    ambient_temp_c: 15.0,
                    relative_humidity: 0.6,
                    wind_m_s: 0.0,
                    activity_met: humanity_core::ecs::components::MET_WALKING,
                    ..Default::default()
                },
            );
            let mut world = hecs::World::new();
            let p = world.spawn((Inventory::new(4), vitals(80.0, 80.0), StatusEffects::default(), Health::default()));
            for tick in 0..(8 * 360) {
                sys.tick(&mut world, 10.0, &data);
                let c = world.get::<&Vitals>(p).unwrap().body_temp_c;
                assert!((36.5..37.5).contains(&c), "{mode:?}: core {c} after {} s", (tick + 1) * 10);
            }
            let fx = world.get::<&StatusEffects>(p).unwrap();
            assert!(!fx.has("hypothermia") && !fx.has("shivering"), "{mode:?}: comfortable");
            assert_eq!(world.get::<&Health>(p).unwrap().current, 100.0, "{mode:?}: unharmed");
        }
    }

    /// Waste accrues → the `unsanitary` debuff; Compost turns it into fertilizer and
    /// clears it (the food → waste → compost → fertilizer cycle).
    #[test]
    fn waste_accrues_unsanitary_and_composts_to_fertilizer() {
        let mut sys = FoodSystem::new(data_dir());
        let data = make_store();

        let mut world = hecs::World::new();
        let mut v = vitals(80.0, 80.0);
        v.waste = 80.0; // already above UNSANITARY_THRESHOLD (75)
        let player = world.spawn((Inventory::new(8), v, StatusEffects::default(), Health::default()));

        sys.tick(&mut world, 1.0, &data);
        assert!(
            world.get::<&StatusEffects>(player).unwrap().has("unsanitary"),
            "high waste applies the unsanitary debuff"
        );

        // Compost → fertilizer + waste cleared + unsanitary lifts.
        *data
            .get::<std::sync::Mutex<bool>>("compost_request")
            .unwrap()
            .lock()
            .unwrap() = true;
        sys.tick(&mut world, 1.0, &data);
        let fert = world.get::<&Inventory>(player).unwrap().count_item("fertilizer_0");
        let waste = world.get::<&Vitals>(player).unwrap().waste;
        assert!(fert >= 3, "compost produced fertilizer (80/25 ≈ 3, got {fert})");
        assert!(waste < 5.0, "compost cleared the waste (got {waste})");
        assert!(
            !world.get::<&StatusEffects>(player).unwrap().has("unsanitary"),
            "composting lifted the unsanitary debuff"
        );
    }

    /// The urine tank (2026-09-26): a living player's urine collects at one
    /// person-day per real day, the Compost action draws off every whole
    /// person-day as one stored urine and leaves the fraction in the tank,
    /// and past 13.3 person-days (a 20 L tank at 1.5 L a day) the rest
    /// overflows to the septic tank. Seen red by dropping the tank's cap in
    /// `collect_urine` (forty days made 40 more, not 13).
    #[test]
    fn urine_collects_by_the_person_day_and_the_tank_overflows_after_two_weeks() {
        let mut sys = FoodSystem::new(data_dir());
        let mut data = make_store();
        data.insert("vitals_drain_scale", std::sync::Mutex::new(0.0_f32));
        let mut world = hecs::World::new();
        let player = world.spawn((
            Inventory::new(8),
            vitals(80.0, 80.0),
            StatusEffects::default(),
            Health::default(),
            humanity_core::ecs::components::Controllable,
        ));
        let compost = |sys: &mut FoodSystem, world: &mut hecs::World| {
            *data.get::<std::sync::Mutex<bool>>("compost_request").unwrap().lock().unwrap() = true;
            sys.tick(world, 1.0, &data);
            world.get::<&Inventory>(player).unwrap().count_item(URINE_ITEM)
        };

        sys.tick(&mut world, 1.5 * 86_400.0, &data);
        assert_eq!(compost(&mut sys, &mut world), 1, "a day and a half: one whole person-day");
        sys.tick(&mut world, 0.5 * 86_400.0, &data);
        assert_eq!(compost(&mut sys, &mut world), 2, "the half day left in the tank made the second");
        sys.tick(&mut world, 40.0 * 86_400.0, &data);
        assert_eq!(
            compost(&mut sys, &mut world),
            2 + 13,
            "the tank holds 13.3 person-days; the rest of forty went to the septic tank"
        );
    }

    /// A pack with every slot full still gets the empty bottle back
    /// (2026-09-26: it used to be dropped).
    #[test]
    fn a_full_pack_still_gets_the_empty_bottle_back() {
        let mut data = make_store();
        let bytes = std::fs::read(concat!(env!("HUMANITY_REPO_ROOT"), "/data/containers/fluids.ron")).unwrap();
        data.insert("fluid_table", crate::fluids::FluidTable::from_ron(&bytes).unwrap());
        let mut sys = FoodSystem::new(data_dir());
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(2);
        inv.add_item("water_bottle_0", 2, 10);
        inv.add_item("bread_0", 1, 10);
        let player = world.spawn((inv, vitals(80.0, 40.0), StatusEffects::default(), Health::default()));
        *data.get::<std::sync::Mutex<Option<String>>>("drink_request").unwrap().lock().unwrap() =
            Some("water_bottle_0".to_string());
        sys.tick(&mut world, 1.0, &data);
        let inv = world.get::<&Inventory>(player).unwrap();
        assert_eq!(inv.count_item("water_bottle_0"), 1);
        assert_eq!(inv.count_item("water_bottle_empty_0"), 1, "the empty came back into a new slot");
    }

    /// A DEAD BODY EATS AND DRINKS NOTHING (2026-11-15). Headless increment 3's
    /// builder found that an Eat or Drink request reaching the food system fed a
    /// body already dead: the soak's routine now stops at death, but the system
    /// did not refuse, so any request (a stale button press, a script, the dev
    /// IPC) still emptied the pack into a corpse's meters. Refused, said in the
    /// log, both requests taken so they are not eaten after a respawn.
    ///
    /// RED FIRST, 2026-11-15, run before `consume` checked for `Dead`:
    /// "the bread is still in the dead body's pack: left: 0, right: 1".
    #[test]
    fn a_dead_body_cannot_eat_or_drink_through_a_request() {
        use humanity_core::ecs::components::Dead;
        let mut data = make_store();
        let bytes = std::fs::read(concat!(env!("HUMANITY_REPO_ROOT"), "/data/containers/fluids.ron")).unwrap();
        data.insert("fluid_table", crate::fluids::FluidTable::from_ron(&bytes).unwrap());
        let mut sys = FoodSystem::new(data_dir());
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(8);
        inv.add_item("water_bottle_0", 1, 99);
        inv.add_item("bread_0", 1, 99);
        let dead = Dead { cause: "dehydration".to_string(), ..Default::default() };
        let body = world.spawn((inv, vitals(20.0, 20.0), StatusEffects::default(), Health { current: 0.0, max: 100.0 }, dead));
        *data.get::<std::sync::Mutex<Option<String>>>("consume_request").unwrap().lock().unwrap() = Some("bread_0".to_string());
        *data.get::<std::sync::Mutex<Option<String>>>("drink_request").unwrap().lock().unwrap() = Some("water_bottle_0".to_string());
        sys.tick(&mut world, 1.0, &data);
        {
            let inv = world.get::<&Inventory>(body).unwrap();
            assert_eq!(inv.count_item("bread_0"), 1, "the bread is still in the dead body's pack");
            assert_eq!(inv.count_item("water_bottle_0"), 1, "the bottle is still in the dead body's pack");
            assert_eq!(inv.count_item("water_bottle_empty_0"), 0, "no empty bottle handed back: nothing was drunk");
            let v = world.get::<&Vitals>(body).unwrap();
            assert!(v.satiation <= 20.0 && v.hydration <= 20.0, "a dead body's meters do not rise: {} / {}", v.satiation, v.hydration);
        }
        for slot in ["consume_request", "drink_request"] {
            assert!(data.get::<std::sync::Mutex<Option<String>>>(slot).unwrap().lock().unwrap().is_none(), "{slot} was taken, not kept for later");
        }
        // Alive again (a respawn takes `Dead` away), the same request is eaten.
        world.remove_one::<Dead>(body).unwrap();
        *data.get::<std::sync::Mutex<Option<String>>>("consume_request").unwrap().lock().unwrap() = Some("bread_0".to_string());
        sys.tick(&mut world, 1.0, &data);
        assert_eq!(world.get::<&Inventory>(body).unwrap().count_item("bread_0"), 0, "a living body eats it");
    }

    /// Drinking a bottle hands the empty bottle back (2026-09-26): the vessel
    /// comes from data/containers/fluids.ron.
    #[test]
    fn drinking_a_bottle_hands_the_empty_bottle_back() {
        let mut data = make_store();
        let bytes = std::fs::read(concat!(env!("HUMANITY_REPO_ROOT"), "/data/containers/fluids.ron")).unwrap();
        data.insert("fluid_table", crate::fluids::FluidTable::from_ron(&bytes).unwrap());
        let mut sys = FoodSystem::new(data_dir());
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(8);
        inv.add_item("water_bottle_0", 1, 99);
        let player = world.spawn((inv, vitals(80.0, 40.0), StatusEffects::default(), Health::default()));
        *data.get::<std::sync::Mutex<Option<String>>>("drink_request").unwrap().lock().unwrap() =
            Some("water_bottle_0".to_string());
        sys.tick(&mut world, 1.0, &data);
        let inv = world.get::<&Inventory>(player).unwrap();
        assert_eq!(inv.count_item("water_bottle_0"), 0, "drunk");
        assert_eq!(inv.count_item("water_bottle_empty_0"), 1, "the empty bottle comes back");
        assert!(world.get::<&Vitals>(player).unwrap().hydration > 40.0);
    }

    /// The Eat and Drink buttons ask consume_kinds (2026-09-26): water and
    /// bottles are drunk, bread is eaten, and the water pump, the tester and
    /// an empty bottle are neither.
    #[test]
    fn consume_kinds_says_what_is_drunk_what_is_eaten_and_what_is_neither() {
        let k = consume_kinds();
        assert_eq!(k.get("water_purified_0"), Some(&true));
        assert_eq!(k.get("water_bottle_0"), Some(&true));
        assert_eq!(k.get("bread_0"), Some(&false));
        for id in ["water_pump_0", "water_tester_0", "water_bottle_empty_0", "shampoo_bottle_0", "water_jerrycan_0"] {
            assert!(k.get(id).is_none(), "{id} is not food");
        }
    }

    /// The Drink action consumes a beverage and restores hydration (mirrors Eat).
    #[test]
    fn drinking_restores_hydration() {
        let data = make_store();
        let mut sys = FoodSystem::new(data_dir());
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(8);
        inv.add_item("water_purified_0", 1, 99);
        let player = world.spawn((inv, vitals(80.0, 40.0), StatusEffects::default(), Health::default()));

        *data
            .get::<std::sync::Mutex<Option<String>>>("drink_request")
            .unwrap()
            .lock()
            .unwrap() = Some("water_purified_0".to_string());
        sys.tick(&mut world, 1.0, &data);

        assert_eq!(
            world.get::<&Inventory>(player).unwrap().count_item("water_purified_0"),
            0,
            "drinking consumed the water"
        );
        assert!(
            world.get::<&Vitals>(player).unwrap().hydration > 40.0,
            "drinking restored hydration"
        );
    }

    /// A DRINK COUNTS FOR A DRINK STEP AND EATING DOES NOT (2026-11-20, E1 of
    /// docs/design/quest-chains.md). The food system reports a drink the body took as
    /// `drink_<item>`, and nothing for a drink asked for that is not carried; eating reports
    /// `eat_<item>` and no drink. Seen red 2026-11-21 with the drink's report missing: "the drink is
    /// reported / left: [] / right: [\"drink_water_purified_0\"]".
    #[test]
    fn a_drink_is_reported_as_a_drink_and_eating_is_not() {
        let mut data = make_store();
        data.insert("quest_events", crate::quests::QuestEvents::default());
        let mut sys = FoodSystem::new(data_dir());
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(8);
        inv.add_item("water_purified_0", 1, 99);
        inv.add_item("ration_basic_0", 1, 99);
        world.spawn((inv, vitals(50.0, 40.0), StatusEffects::default(), Health::default()));
        let events = crate::quests::take_events;
        let ask = |data: &DataStore, slot: &str, item: &str| {
            *data.get::<std::sync::Mutex<Option<String>>>(slot).unwrap().lock().unwrap() = Some(item.to_string());
        };
        ask(&data, "drink_request", "water_purified_0");
        sys.tick(&mut world, 0.0, &data);
        assert_eq!(events(&data), vec![("drink_water_purified_0".to_string(), 1)], "the drink is reported");
        ask(&data, "drink_request", "water_purified_0");
        sys.tick(&mut world, 0.0, &data);
        assert!(events(&data).is_empty(), "a drink asked for and not carried is not reported");
        ask(&data, "consume_request", "ration_basic_0");
        sys.tick(&mut world, 0.0, &data);
        assert_eq!(events(&data), vec![("eat_ration_basic_0".to_string(), 1)], "eating reports a meal, never a drink");
    }

    // ── Which items are food: data/food/item_profiles.ron (2026-09-25) ──
    //
    // Each test below failed against the old id-prefix logic (same data files,
    // prefix functions still deciding); see the commit message for the run.

    /// The columns of items.csv these tests need.
    #[derive(serde::Deserialize)]
    struct ItemRow {
        id: String,
        #[serde(default)]
        category: String,
        #[serde(default)]
        weight_kg: f32,
    }

    fn items_csv() -> Vec<ItemRow> {
        let bytes = std::fs::read(data_dir().join("items.csv")).expect("read data/items.csv");
        humanity_core::data_parse::parse_csv(&bytes).expect("parse data/items.csv")
    }

    /// A fresh world holding one player who carries a single `item_id`.
    fn player_with(item_id: &str, satiation: f32, hydration: f32) -> (hecs::World, hecs::Entity) {
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(8);
        inv.add_item(item_id, 1, 99);
        let player = world.spawn((
            inv,
            vitals(satiation, hydration),
            StatusEffects::default(),
            Health::default(),
        ));
        (world, player)
    }

    fn request(data: &DataStore, channel: &str, item_id: &str) {
        *data
            .get::<std::sync::Mutex<Option<String>>>(channel)
            .unwrap()
            .lock()
            .unwrap() = Some(item_id.to_string());
    }

    /// Every items.csv row filed under category "food" has been decided: it has
    /// a nutrition profile, or item_profiles.ron lists it as not food with a
    /// reason (the medical supplies, trees and flowers items.csv files there).
    /// Also keeps the list honest: every id it names exists in items.csv, none
    /// is listed twice, every profile it names exists and spoils on a real
    /// timescale.
    #[test]
    fn every_food_category_item_has_a_profile_or_a_stated_reason() {
        use std::collections::HashSet;
        let sys = FoodSystem::new(data_dir());
        let list = ItemProfiles::load(data_dir());
        let rows = items_csv();
        let not_food: HashSet<&str> = list.not_food.iter().map(|(id, _)| id.as_str()).collect();

        let undecided: Vec<&str> = rows
            .iter()
            .filter(|r| r.category == "food")
            .map(|r| r.id.as_str())
            .filter(|id| sys.profile_for(id).is_none() && !not_food.contains(id))
            .collect();
        assert!(
            undecided.is_empty(),
            "{} items.csv food items have no nutrition profile and no not_food reason in \
             data/food/item_profiles.ron: {undecided:?}",
            undecided.len()
        );

        let known: HashSet<&str> = rows.iter().map(|r| r.id.as_str()).collect();
        let mut seen = HashSet::new();
        for (id, _) in list.items.iter().chain(list.not_food.iter()) {
            assert!(seen.insert(id.as_str()), "{id} is listed twice in item_profiles.ron");
            assert!(known.contains(id.as_str()), "item_profiles.ron names {id}, which items.csv does not define");
        }
        for (id, reason) in &list.not_food {
            assert!(!reason.trim().is_empty(), "{id} is listed as not food without a reason");
        }
        for (id, profile_id) in &list.items {
            let p = sys.profile_for(id).unwrap_or_else(|| {
                panic!("{id} uses profile '{profile_id}', which food_system.ron does not define")
            });
            assert!(p.spoilage_rate_hours > 0.0, "profile '{}' has no spoilage time", p.id);
        }
    }

    /// Every drink says how much it is (2026-10-20): each item whose profile is
    /// a beverage has a row in item_profiles.ron's `drinks`, each row names a
    /// beverage, once, with a real amount, and a vessel that is filled at a tank
    /// (data/containers/fluids.ron) drinks the litres it was filled with.
    #[test]
    fn every_drink_says_how_many_litres_it_is() {
        use std::collections::HashSet;
        let sys = FoodSystem::new(data_dir());
        let list = ItemProfiles::load(data_dir());
        let beverages: Vec<&str> = list
            .items
            .iter()
            .map(|(id, _)| id.as_str())
            .filter(|id| sys.profile_for(id).is_some_and(|p| p.category == "beverage"))
            .collect();
        assert!(beverages.len() >= 8, "the shipped data has its drinks: {beverages:?}");
        let mut seen = HashSet::new();
        for (id, litres) in &list.drinks {
            assert!(seen.insert(id.as_str()), "{id} is listed twice in `drinks`");
            assert!(beverages.contains(&id.as_str()), "`drinks` names {id}, which is not a drink");
            assert!(*litres > 0.0 && *litres <= 25.0, "{id}: one drink of {litres} L");
        }
        let missing: Vec<&&str> = beverages.iter().filter(|id| !seen.contains(**id)).collect();
        assert!(missing.is_empty(), "drinks with no litres in item_profiles.ron `drinks`: {missing:?}");
        let fluids = crate::fluids::FluidTable::load(data_dir());
        for f in &fluids.fillables {
            if let Some((_, l)) = list.drinks.iter().find(|(id, _)| *id == f.full) {
                assert!((l - f.litres).abs() < 1e-6, "{} is filled with {} L and drunk as {l} L", f.full, f.litres);
            }
        }
    }

    /// A CUP IS NOT A JUG (2026-10-20). A drink puts back the water it carries:
    /// a 500 mL bottle of water 10 points, a litre jug 20, a litre of whole
    /// milk its 88.13% water (USDA's figure, the profile's water_g), a cup of
    /// coffee 237 mL of it, each at HYDRATION_PER_LITRE, through the real
    /// Drink action.
    ///
    /// Seen red on the old rule (every drink 30 points, `DRINK_HYDRATION`):
    /// "Water Bottle (0.5 L) put back 30.00 points; the water it carries is
    /// 10.00" (2026-10-20, the fixed rule swapped back for a flat 30).
    #[test]
    fn a_drink_puts_back_the_water_it_carries() {
        let sys_for = || FoodSystem::new(data_dir());
        let drink = |item: &str| -> f32 {
            let mut sys = sys_for();
            let data = make_store();
            let mut world = hecs::World::new();
            let mut inv = Inventory::new(8);
            inv.add_item(item, 1, 99);
            let p = world.spawn((inv, vitals(80.0, 10.0), StatusEffects::default(), Health::default()));
            request(&data, "drink_request", item);
            sys.tick(&mut world, 0.0, &data);
            assert_eq!(world.get::<&Inventory>(p).unwrap().count_item(item), 0, "{item} was drunk");
            let now = world.get::<&Vitals>(p).unwrap().hydration;
            now - 10.0
        };
        for (item, name, litres, water) in [
            ("water_bottle_0", "Water Bottle", 0.5, 0.9998),
            ("water_purified_0", "Purified Water", 1.0, 0.9998),
            ("milk_0", "Milk", 1.0, 0.8813),
            ("coffee_0", "Coffee", 0.237, 0.9939),
        ] {
            let want = litres * water * HYDRATION_PER_LITRE;
            let got = drink(item);
            assert!(
                (got - want).abs() < 0.01,
                "{name} ({litres} L) put back {got:.2} points; the water it carries is {want:.2}"
            );
        }
        let (bottle, jug, cup) = (drink("water_bottle_0"), drink("water_purified_0"), drink("coffee_0"));
        assert!(jug > bottle && bottle > cup, "a jug {jug:.1}, a bottle {bottle:.1}, a cup {cup:.1}");
    }

    /// Everything the cooking recipes make is either food with a profile or
    /// listed as not food (the spice mix). Before the list, 18 of the 26
    /// cooking outputs (stew, cake, pie, omelette, juice...) did nothing when eaten.
    #[test]
    fn every_cooking_recipe_output_is_decided() {
        #[derive(serde::Deserialize)]
        struct RecipeRow {
            #[serde(default)]
            category: String,
            #[serde(default)]
            outputs: String,
        }
        let sys = FoodSystem::new(data_dir());
        let list = ItemProfiles::load(data_dir());
        let bytes = std::fs::read(data_dir().join("recipes.csv")).expect("read data/recipes.csv");
        let recipes: Vec<RecipeRow> = humanity_core::data_parse::parse_csv(&bytes).expect("parse recipes.csv");
        let mut undecided = Vec::new();
        for r in recipes.iter().filter(|r| r.category == "cooking") {
            for out in r.outputs.split('|') {
                let id = out.split(':').next().unwrap_or("").trim();
                if id.is_empty() {
                    continue;
                }
                if sys.profile_for(id).is_none() && !list.not_food.iter().any(|(nf, _)| nf == id) {
                    undecided.push(id.to_string());
                }
            }
        }
        assert!(undecided.is_empty(), "cooking recipes make undecided items: {undecided:?}");
    }

    /// The grain mill and the grain silo are machines. The old prefix rule
    /// ("grain_") made both edible and tracked them for spoilage.
    #[test]
    fn grain_mill_and_grain_silo_are_not_food() {
        let mut sys = FoodSystem::new(data_dir());
        let data = make_store();
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(8);
        inv.add_item("grain_mill_0", 1, 1);
        inv.add_item("grain_silo_0", 1, 1);
        let player = world.spawn((inv, vitals(40.0, 50.0), StatusEffects::default(), Health::default()));

        for machine in ["grain_mill_0", "grain_silo_0"] {
            request(&data, "consume_request", machine);
            sys.tick(&mut world, 0.0, &data);
            assert_eq!(
                world.get::<&Inventory>(player).unwrap().count_item(machine),
                1,
                "{machine} was eaten"
            );
        }
        assert_eq!(world.get::<&Vitals>(player).unwrap().satiation, 40.0, "a machine fed the player");
        assert!(sys.profile_for("grain_mill_0").is_none() && sys.profile_for("grain_silo_0").is_none());
        // An hour later neither machine has aged: only food spoils.
        sys.tick(&mut world, 3600.0, &data);
        let aged: Vec<f64> = world.get::<&Inventory>(player).unwrap().slots.iter().flatten().map(|s| s.age_s).collect();
        assert!(aged.iter().all(|a| *a == 0.0), "machines are aging like food: {aged:?}");
    }

    /// A cooked dish a recipe makes actually feeds you: the meat stew raises
    /// satiation by exactly the food energy in its 700 g pot (107 kcal/100 g,
    /// USDA FNDDS "Stew, beef": 749 kcal) at SATIATION_PER_KCAL, and is used up.
    #[test]
    fn eating_the_meat_stew_raises_satiation() {
        let data = make_store();
        let mut sys = FoodSystem::new(data_dir());
        let (mut world, player) = player_with("stew_meat_0", 40.0, 50.0);
        request(&data, "consume_request", "stew_meat_0");
        sys.tick(&mut world, 0.0, &data);

        assert_eq!(
            world.get::<&Inventory>(player).unwrap().count_item("stew_meat_0"),
            0,
            "the stew was eaten"
        );
        let satiation = world.get::<&Vitals>(player).unwrap().satiation;
        assert!(satiation > 40.0, "eating the stew raised satiation (40 -> {satiation})");
        let per_100g = sys.profile_for("stew_meat_0").expect("stew has a profile").calories_per_100g as f32;
        let grams = ItemProfiles::load(data_dir()).portions.iter().find(|(id, _)| id == "stew_meat_0").expect("the stew's portion").1;
        let kcal = grams / 100.0 * per_100g;
        assert!(
            (satiation - (40.0 + kcal * SATIATION_PER_KCAL)).abs() < 1e-3,
            "stew gave {} satiation, expected its {kcal} kcal x {SATIATION_PER_KCAL}",
            satiation - 40.0
        );
    }

    /// Every food says how much of it is eaten (2026-10-20): each item in
    /// item_profiles.ron's `items` that is not a drink has one row in
    /// `portions`, no row names a drink or anything that is not food, and no
    /// row says more grams than items.csv weighs the item or under a third of
    /// it (USDA's largest refuse here, sweet corn's husk and cob, leaves 36%).
    ///
    /// Seen red with sweet corn's row taken out of the data: "foods with no
    /// grams in item_profiles.ron `portions`: [\"vegetable_corn_0\"]"
    /// (2026-10-20).
    #[test]
    fn every_food_says_how_much_of_it_is_eaten() {
        use std::collections::{HashMap, HashSet};
        let sys = FoodSystem::new(data_dir());
        let list = ItemProfiles::load(data_dir());
        let weight_g: HashMap<String, f32> = items_csv().into_iter().map(|r| (r.id, r.weight_kg * 1000.0)).collect();
        let foods: Vec<&str> = list
            .items
            .iter()
            .map(|(id, _)| id.as_str())
            .filter(|id| sys.profile_for(id).is_some_and(|p| p.category != "beverage"))
            .collect();
        assert!(foods.len() >= 150, "the shipped data has its foods: {}", foods.len());
        let mut seen = HashSet::new();
        for (id, grams) in &list.portions {
            assert!(seen.insert(id.as_str()), "{id} is listed twice in `portions`");
            assert!(foods.contains(&id.as_str()), "`portions` names {id}, which is not a food that is eaten");
            let w = weight_g.get(id).copied().unwrap_or(0.0);
            assert!(w > 0.0, "{id} has no weight in items.csv");
            assert!(grams.is_finite() && *grams <= w + 0.01, "{id}: {grams} g eaten of an item items.csv weighs {w} g");
            assert!(*grams >= w / 3.0, "{id}: {grams} g eaten of {w} g, under a third of it");
        }
        let missing: Vec<&&str> = foods.iter().filter(|id| !seen.contains(**id)).collect();
        assert!(missing.is_empty(), "foods with no grams in item_profiles.ron `portions`: {missing:?}");
    }

    /// Every profile says how much water it carries (2026-10-20): a water_g
    /// that, with the protein, fat and carbohydrate (USDA's by difference,
    /// fibre inside it), comes to no more than 100 g of each 100 g and leaves
    /// at most 20 g for the minerals (and the field ration's packaging).
    ///
    /// Seen red with the bread row's water_g taken out: "profile 'bread' has no
    /// water_g" (2026-10-20).
    #[test]
    fn every_profile_says_how_much_water_it_carries() {
        let sys = FoodSystem::new(data_dir());
        assert!(sys.data.nutrition_profiles.len() >= 40, "the profiles loaded");
        for p in &sys.data.nutrition_profiles {
            let w = p.water_g.unwrap_or_else(|| panic!("profile '{}' has no water_g", p.id));
            assert!((0.0..=100.0).contains(&w), "profile '{}': {w} g of water in 100 g", p.id);
            let total = w + p.protein_g + p.fat_g + p.carbs_g;
            assert!(
                (80.0..=101.5).contains(&total),
                "profile '{}': water, protein, fat and carbohydrate come to {total} g of 100 g",
                p.id
            );
        }
    }

    /// EATING FOLLOWS THE FOOD'S PORTION (2026-10-20), through the real Eat
    /// action. A 300 g cucumber (291 g eaten) is mostly water and a 300 g loaf
    /// of bread little: each puts back its grams' water at HYDRATION_PER_LITRE
    /// and its grams' food energy at SATIATION_PER_KCAL, so the cucumber waters
    /// you more and the loaf feeds you more. A day's 2,000 kcal puts back what
    /// the bar loses in a day.
    ///
    /// Seen red on the old rule (0.15 Satiation per kcal in 100 g, 10
    /// Hydration for produce and 3 for the rest): "Cucumber put back 3.75
    /// Satiation and 10.00 Hydration; its 291 g carry 0.52 and 5.36"
    /// (2026-10-20, the old rule swapped back in; the stew test went red
    /// with it).
    #[test]
    fn eating_follows_the_food_s_portion() {
        let list = ItemProfiles::load(data_dir());
        let eat = |item: &str| -> (f32, f32) {
            let mut sys = FoodSystem::new(data_dir());
            let data = make_store();
            let (mut world, p) = player_with(item, 10.0, 10.0);
            request(&data, "consume_request", item);
            sys.tick(&mut world, 0.0, &data);
            assert_eq!(world.get::<&Inventory>(p).unwrap().count_item(item), 0, "{item} was eaten");
            let v = world.get::<&Vitals>(p).unwrap();
            (v.satiation - 10.0, v.hydration - 10.0)
        };
        let sys = FoodSystem::new(data_dir());
        let mut got = std::collections::HashMap::new();
        for (item, name) in [("vegetable_cucumber_0", "Cucumber"), ("bread_0", "Bread"), ("fruit_banana_0", "Banana")] {
            let profile = sys.profile_for(item).expect("food");
            let grams = list.portions.iter().find(|(id, _)| id == item).expect("a portion").1;
            let water = profile.water_g.expect("its water") / 100.0;
            let want_sat = grams / 100.0 * profile.calories_per_100g as f32 * SATIATION_PER_KCAL;
            let want_hyd = grams * water / 1000.0 * HYDRATION_PER_LITRE;
            let (sat, hyd) = eat(item);
            assert!(
                (sat - want_sat).abs() < 0.01 && (hyd - want_hyd).abs() < 0.01,
                "{name} put back {sat:.2} Satiation and {hyd:.2} Hydration; its {grams} g carry {want_sat:.2} and {want_hyd:.2}"
            );
            got.insert(item, (sat, hyd));
        }
        let (cucumber, bread) = (got["vegetable_cucumber_0"], got["bread_0"]);
        assert!(cucumber.1 > 2.0 * bread.1, "a cucumber waters {:.2}, a loaf {:.2}", cucumber.1, bread.1);
        assert!(bread.0 > 10.0 * cucumber.0, "a loaf feeds {:.2}, a cucumber {:.2}", bread.0, cucumber.0);
        let day = SATIATION_DECAY_PER_SEC * 86_400.0;
        assert!((DAILY_KCAL * SATIATION_PER_KCAL - day).abs() < 1e-4, "a day's food puts back a day's hunger, {day:.2} points");
    }

    /// Every item on the list can really be consumed through the button the
    /// GUI shows for it, and does something: Drink for beverages, Eat otherwise.
    #[test]
    fn every_listed_item_can_be_eaten_or_drunk() {
        let list = ItemProfiles::load(data_dir());
        assert!(!list.items.is_empty(), "item_profiles.ron loaded no items");
        for (id, _) in &list.items {
            let data = make_store();
            let mut sys = FoodSystem::new(data_dir());
            let beverage = sys.profile_for(id).is_some_and(|p| p.category == "beverage");
            let (mut world, player) = player_with(id, 40.0, 40.0);
            request(&data, if beverage { "drink_request" } else { "consume_request" }, id);
            sys.tick(&mut world, 0.0, &data);
            let v = world.get::<&Vitals>(player).unwrap();
            assert_eq!(world.get::<&Inventory>(player).unwrap().count_item(id), 0, "{id} was not consumed");
            assert!(
                v.satiation > 40.0 || v.hydration > 40.0,
                "{id} was consumed but did nothing (satiation {}, hydration {})",
                v.satiation,
                v.hydration
            );
        }
    }

    /// Legumes spoil on their own profile's clock. Green peas (legumes_fresh)
    /// go off in days; dry beans (legumes_dry) sitting in the same pack for
    /// the same time are still fine. The old prefix rule never tracked legumes
    /// at all, so neither ever spoiled.
    #[test]
    fn a_fresh_legume_spoils_on_its_profile_timescale_and_a_dry_one_keeps() {
        let mut sys = FoodSystem::new(data_dir());
        let mut data = make_store();
        // Pause hunger and thirst: this test is about the spoilage clock only.
        data.insert("vitals_drain_scale", std::sync::Mutex::new(0.0_f32));
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(4);
        inv.slots[0] = Some(crate::inventory::ItemStack::new("legume_pea_0".to_string(), 1, 99));
        inv.slots[1] = Some(crate::inventory::ItemStack::new("legume_bean_0".to_string(), 1, 99));
        let player = world.spawn((inv, vitals(80.0, 80.0), StatusEffects::default(), Health::default()));

        // The clocks are the profiles' own, and they are the right scale:
        // green peas keep days (FoodKeeper 3-5), dry beans a year or more.
        let hours = |id: &str| sys.profile_for(id).map(|p| p.spoilage_rate_hours).unwrap();
        let pea_keeps = sys.freshness_secs("legume_pea_0").expect("green peas are food");
        let bean_keeps = sys.freshness_secs("legume_bean_0").expect("dry beans are food");
        assert_eq!(pea_keeps, f64::from(hours("legume_pea_0")) * 3600.0);
        assert_eq!(bean_keeps, f64::from(hours("legume_bean_0")) * 3600.0);
        assert!(hours("legume_pea_0") <= 7.0 * 24.0, "green peas keep {} h", hours("legume_pea_0"));
        assert!(hours("legume_bean_0") >= 180.0 * 24.0, "dry beans keep {} h", hours("legume_bean_0"));
        let spoiled = |world: &hecs::World, slot: usize, keeps: f64| {
            world.get::<&Inventory>(player).unwrap().slots[slot].as_ref().unwrap().age_s >= keeps
        };

        // One minute short of the pea's limit (at room temperature, the
        // default air): still fresh.
        sys.tick(&mut world, (pea_keeps - 60.0) as f32, &data);
        assert!(!spoiled(&world, 0, pea_keeps), "peas spoiled before their time");
        // Two minutes later: spoiled. The dry beans beside them are fine.
        sys.tick(&mut world, 120.0, &data);
        assert!(spoiled(&world, 0, pea_keeps), "peas never spoiled");
        assert!(!spoiled(&world, 1, bean_keeps), "dry beans spoiled on the green-pea clock");
    }

    /// Drink takes only beverages. The GUI offers Drink for every item whose
    /// id starts with `water_` (pump, tank, purifier...), and the old handler
    /// consumed whatever arrived and added hydration, so a water pump could
    /// be drunk. Bread is food but not a drink. Juice is both a drink and a
    /// little food.
    #[test]
    fn drink_accepts_only_beverages() {
        let data = make_store();
        let mut sys = FoodSystem::new(data_dir());
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(8);
        for id in ["water_pump_0", "bread_0", "juice_0"] {
            inv.add_item(id, 1, 99);
        }
        let player = world.spawn((inv, vitals(40.0, 40.0), StatusEffects::default(), Health::default()));

        for refused in ["water_pump_0", "bread_0"] {
            request(&data, "drink_request", refused);
            sys.tick(&mut world, 0.0, &data);
            assert_eq!(
                world.get::<&Inventory>(player).unwrap().count_item(refused),
                1,
                "{refused} was drunk"
            );
        }
        {
            let v = world.get::<&Vitals>(player).unwrap();
            assert_eq!((v.satiation, v.hydration), (40.0, 40.0), "a refused drink changed vitals");
        }

        request(&data, "drink_request", "juice_0");
        sys.tick(&mut world, 0.0, &data);
        let v = world.get::<&Vitals>(player).unwrap();
        assert_eq!(world.get::<&Inventory>(player).unwrap().count_item("juice_0"), 0);
        assert!(v.hydration > 40.0, "juice hydrates");
        assert!(v.satiation > 40.0, "juice carries its sugar's calories");
    }
}

#[cfg(test)]
mod g_load_wiring_tests {
    use super::*;
    use humanity_core::hot_reload::data_store::DataStore;
    use crate::status_effects::StatusEffectRegistry;

    // Local copies rather than widening nutrition_tests' visibility: these
    // tests are about the g-load wiring and should not make another module's
    // internals public just to borrow a fixture.
    fn data_dir() -> &'static Path {
        Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"))
    }

    fn make_store() -> DataStore {
        let mut data = DataStore::new();
        let reg = StatusEffectRegistry::from_csv(include_bytes!(concat!(
            env!("HUMANITY_REPO_ROOT"),
            "/data/status_effects.csv"
        )))
        .expect("status_effects.csv");
        data.insert("status_effect_registry", reg);
        data.insert("consume_request", std::sync::Mutex::new(Option::<String>::None));
        data.insert("rest_request", std::sync::Mutex::new(false));
        data.insert("compost_request", std::sync::Mutex::new(false));
        data.insert("drink_request", std::sync::Mutex::new(Option::<String>::None));
        data.insert("player_death", std::sync::Mutex::new(Option::<String>::None));
        data
    }

    fn vitals(satiation: f32, hydration: f32) -> Vitals {
        Vitals {
            satiation,
            hydration,
            energy: 100.0,
            oxygen: 100.0,
            body_temp_c: 37.0,
            waste: 0.0,
            satiation_max: 100.0,
            hydration_max: 100.0,
            energy_max: 100.0,
            oxygen_max: 100.0,
            waste_max: 100.0,
        }
    }
    use humanity_core::ecs::components::{EnvironmentContext, Health, StatusEffects, Vitals};
    use crate::flight::{felt_gravity, FlightData, FlightState};

    fn flight_data() -> FlightData {
        FlightData::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"))
    }

    /// Put the player in an environment at a given felt gravity and run one
    /// tick. This drives the REAL FoodSystem through the REAL DataStore slots,
    /// so it proves the wiring rather than re-testing the arithmetic.
    fn health_lost_at(g: f32, secs: f32) -> (f32, bool) {
        let mut sys = FoodSystem::new(data_dir());
        let mut data = make_store();
        data.insert("flight_data", flight_data());
        data.insert(
            "environment_context",
            EnvironmentContext { g_load: g, ..Default::default() },
        );
        let mut world = hecs::World::new();
        let e = world.spawn((
            vitals(80.0, 80.0),
            StatusEffects::default(),
            Health { current: 100.0, max: 100.0 },
        ));
        sys.tick(&mut world, secs, &data);
        let health = world.get::<&Health>(e).unwrap().current;
        let flagged = world.get::<&StatusEffects>(e).unwrap().has("high_g");
        (100.0 - health, flagged)
    }

    /// Ordinary cruise must be completely silent. If this ever fails, living
    /// aboard a moving ship has become a slow death.
    #[test]
    fn cruise_gravity_costs_the_crew_nothing() {
        let (lost, flagged) = health_lost_at(1.005, 60.0);
        assert!(lost.abs() < 1e-4, "lost {lost} health at cruise");
        assert!(!flagged, "high_g must not be flagged at cruise");
    }

    /// Weightlessness is not an injury. Its real costs are bone and muscle over
    /// months, which belong in a medical model, not a per-second drain.
    #[test]
    fn zero_g_is_not_harmful() {
        let (lost, flagged) = health_lost_at(0.0, 60.0);
        assert!(lost.abs() < 1e-4, "lost {lost} health in free fall");
        assert!(!flagged);
    }

    /// The operator's scenario, end to end through the real system: a sustained
    /// evasion burn hurts, flags the condition, and does so at a rate that
    /// kills in well under a minute.
    #[test]
    fn an_evasion_burn_injures_and_then_kills_the_crew() {
        let burn = FlightState { thrust_g: 5.0, spin_g: 1.0, dampeners_online: true };
        let felt = felt_gravity(&burn, &flight_data().dampener).felt_g;
        assert!(felt > 4.9, "dampeners must not rescue a 5 g burn; felt {felt}");

        let (lost, flagged) = health_lost_at(felt, 1.0);
        assert!(lost > 0.0, "a 5 g burn must hurt");
        assert!(flagged, "the high_g condition must be visible to the player");

        let seconds_to_die = 100.0 / lost;
        assert!(
            (10.0..=60.0).contains(&seconds_to_die),
            "death in {seconds_to_die:.0}s is outside the band that reads as \
             'get to a couch NOW' rather than instant or ignorable"
        );
    }

    /// The condition must CLEAR when the burn eases, or one hard burn would
    /// leave the player permanently debuffed.
    #[test]
    fn the_condition_clears_once_the_burn_eases() {
        let mut sys = FoodSystem::new(data_dir());
        let mut data = make_store();
        data.insert("flight_data", flight_data());
        data.insert(
            "environment_context",
            EnvironmentContext { g_load: 5.0, ..Default::default() },
        );
        let mut world = hecs::World::new();
        let e = world.spawn((
            vitals(80.0, 80.0),
            StatusEffects::default(),
            Health { current: 100.0, max: 100.0 },
        ));
        sys.tick(&mut world, 0.5, &data);
        assert!(world.get::<&StatusEffects>(e).unwrap().has("high_g"), "burn should flag");

        data.insert(
            "environment_context",
            EnvironmentContext { g_load: 1.0, ..Default::default() },
        );
        sys.tick(&mut world, 0.5, &data);
        assert!(
            !world.get::<&StatusEffects>(e).unwrap().has("high_g"),
            "the condition must clear once the burn eases"
        );
    }

    /// Fail-safe: with no flight data loaded, nobody is ever harmed. The loader
    /// degrades to empty on a missing or malformed file, and this pins that a
    /// degraded load cannot start crushing people.
    #[test]
    fn absent_flight_data_harms_nobody_even_at_lethal_g() {
        let mut sys = FoodSystem::new(data_dir());
        let mut data = make_store();
        // deliberately NO "flight_data" slot
        data.insert(
            "environment_context",
            EnvironmentContext { g_load: 50.0, ..Default::default() },
        );
        let mut world = hecs::World::new();
        let e = world.spawn((
            vitals(80.0, 80.0),
            StatusEffects::default(),
            Health { current: 100.0, max: 100.0 },
        ));
        sys.tick(&mut world, 5.0, &data);
        assert_eq!(
            world.get::<&Health>(e).unwrap().current,
            100.0,
            "a missing flight.ron must never damage the player"
        );
    }
}

/// Food spoils wherever it is kept (first-hour audit S6, 2026-10-04). Native only: the tests
/// walk the save and the GUI's storage pool, which the relay build does not have.
#[cfg(all(test, feature = "native"))]
#[path = "food_spoilage_tests.rs"]
mod spoilage_tests;

/// Being ill and the medical items' Use button (BUG-162, 2026-10-05): the stomach illness
/// takes water over game hours and passes, drinking puts it back, and Use does what each
/// medical item's data says.
#[cfg(test)]
#[path = "illness_tests.rs"]
mod illness_tests;

/// The body at frame rate (BUG-164, 2026-10-05): hunger, thirst, an illness's water and its
/// countdown ticked one frame at a time at time speed 1, at 60, 144 and 240 frames a second.
#[cfg(test)]
#[path = "food_frame_rate_tests.rs"]
mod frame_rate_tests;

/// Wounds and healing (first-hour audit S8, 2026-10-12): a bite bleeds and leaves a wound, a
/// fire burns deeper the longer it lasts, a wound can go bad, and a body heals by itself.
/// Native only: one test walks the save.
#[cfg(all(test, feature = "native"))]
#[path = "wounds_tests.rs"]
mod wounds_tests;

/// The helpers other crates' tests share with the wounds and spoilage tests: apart from the tests
/// so that the crate split can put them behind its `test-support` feature (rung 2). Native only,
/// as the tests they came from are.
#[cfg(all(any(test, feature = "test-support"), feature = "native"))]
#[path = "food_fixtures.rs"]
pub mod fixtures;

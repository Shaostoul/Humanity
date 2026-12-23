//! Economy system — credits, trading, age-based starting balance.
//!
//! Core mechanic: every player starts with 1 credit per day they've been alive.
//! A 36-year-old starts with ~13,149 credits. A teenager with ~5,475.
//! Passive income: 1 credit per game day just for existing (v0.747: REAL —
//! paid into the player's Wallet component; was a TODO log line).
//!
//! Data: data/economy.ron (formula, earning rates, trade fees)
//!       data/trade_goods.ron (250 item base values -> TradeGoodsRegistry; every id is an item, see the test every_shipped_trade_good_is_an_item)
//!
//! What the trading post pays for a better craft grade, and the parts price
//! that keeps it from paying people to loop its own goods: `parts` (BUG-146).

pub mod parts;

use humanity_core::hot_reload::data_store::DataStore;
use humanity_core::ecs::systems::System;
use crate::words;
use humanity_core::amount::amount;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Mutex;

/// One tradeable good's base value (a data/trade_goods.ron row). NPC prices
/// derive from base_value per the file's own formulas: vendors SELL at 1.25x
/// (25 percent markup) and BUY at 0.5x (they need margin). A price is for one of
/// a thing counted each and for one KILOGRAM of a material counted in grams
/// (`humanity_core::amount`), so a gram of steel never costs a whole credit.
#[derive(Debug, Clone, Deserialize)]
pub struct TradeGood {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub category: String,
    pub base_value: u32,
    #[serde(default)]
    pub weight_kg: f32,
    #[serde(default)]
    pub description: String,
}

/// All trade goods keyed by item id. Lives in the DataStore under
/// `"trade_goods_registry"` (v0.747, closure ladder rung 3).
#[derive(Debug, Default)]
pub struct TradeGoodsRegistry {
    pub goods: HashMap<String, TradeGood>,
    /// What each good some recipe makes from goods the post sells costs to make:
    /// its parts bought there, and the work (BUG-146, BUG-643,
    /// `parts::parts_prices`). It caps what a better grade fetches
    /// (`vendor_buy_price_graded`). Empty until `with_parts_prices` fills it,
    /// as `engine::registries` does at load; empty, every grade is paid its
    /// full multiple, the pricing that looped.
    pub parts: HashMap<String, parts::Making>,
}

impl TradeGoodsRegistry {
    pub fn from_ron(bytes: &[u8]) -> Result<Self, String> {
        let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
        let rows: Vec<TradeGood> = ron::from_str(text).map_err(|e| e.to_string())?;
        let mut goods = HashMap::new();
        for row in rows {
            goods.insert(row.id.clone(), row);
        }
        Ok(Self { goods, parts: HashMap::new() })
    }

    /// Work out what every good costs to make from the items and recipes the game
    /// loaded (BUG-146). Call once all three are loaded; `engine::registries`
    /// does, so the trading post never pays a grade more than its parts cost.
    /// Tap water is counted at nothing, as a craft draws it from the home's
    /// tanks (`parts::tap_water`, 2026-10-05): its items come from the same
    /// data/containers/fluids.ron the crafts read (disk first, the copy built
    /// into the game when it is missing), read here because the loader reaches
    /// the trade goods before the fluid table. What the work is worth, and which
    /// stations a machine runs with nobody there, are read the same way
    /// (`parts::Work`, BUG-643). `data_dir` is the folder the goods came from:
    /// until BUG-675 these two came from the app's own whichever it was given.
    pub fn with_parts_prices(
        self,
        data_dir: &std::path::Path,
        items: &crate::inventory::ItemRegistry,
        recipes: &crate::crafting::RecipeRegistry,
    ) -> Self {
        let fluids = crate::fluids::FluidTable::load(data_dir);
        let work = parts::Work::load(data_dir, recipes);
        self.with_parts_prices_from(items, recipes, &parts::tap_water(&fluids), &work)
    }

    /// `with_parts_prices` with the tap water items and the work given.
    pub fn with_parts_prices_from(
        mut self,
        items: &crate::inventory::ItemRegistry,
        recipes: &crate::crafting::RecipeRegistry,
        tap: &[String],
        work: &parts::Work,
    ) -> Self {
        self.parts = parts::parts_prices(items, &self, recipes, tap, work);
        self
    }

    /// What making one `id` (one kilogram, for a material) costs from goods bought
    /// at the post, or made from goods bought there; None when nothing it sells
    /// can be made into `id`.
    pub fn parts_price(&self, id: &str) -> Option<parts::Making> {
        self.parts.get(id).map(|each| each.times(f64::from(humanity_core::amount::price_unit(id))))
    }

    pub fn get(&self, id: &str) -> Option<&TradeGood> {
        self.goods.get(id)
    }

    /// What an NPC vendor CHARGES the player for one, or for one kilogram of a
    /// material (base x 1.25, rounded up, min 1).
    pub fn vendor_sell_price(&self, id: &str) -> Option<i64> {
        self.get(id).map(|g| ((g.base_value as f64 * 1.25).ceil() as i64).max(1))
    }

    /// What an NPC vendor PAYS the player for one, or for one kilogram of a
    /// material (base x 0.5, rounded down): the price of an ungraded or
    /// standard good, before the parts limit (`vendor_buy_price_graded`).
    pub fn vendor_buy_price(&self, id: &str) -> Option<i64> {
        self.get(id).map(|g| (g.base_value as f64 * 0.5).floor() as i64)
    }

    /// What an NPC vendor PAYS for one `id` (one kilogram of a material) of
    /// craft grade `quality` (0 = ungraded), by `parts::graded_pay`: the
    /// standard price for ungraded and standard goods, a lower grade's multiple
    /// of it below standard, the grade's multiple above, and never more than
    /// it costs to make, the work included (BUG-146, BUG-643). None when the vendor does not trade `id`, or
    /// does not buy that grade at all (defective). `levels` None: everything is
    /// ungraded.
    pub fn vendor_buy_price_graded(
        &self,
        id: &str,
        quality: u8,
        levels: Option<&crate::crafting::quality::QualityLevels>,
    ) -> Option<i64> {
        let standard = self.vendor_buy_price(id)?;
        // Food's byte is a hand-cooked dish's state, never a craft grade (cooking rung 1).
        let quality = crate::cooking::craft_grade(id, quality);
        let m = levels.map_or(1.0, |l| l.price_multiplier(quality));
        parts::graded_pay(standard, self.parts_price(id), m)
    }

    /// The credits `qty` of `id` come to at `unit_price` for one of them (one
    /// kilogram of a material), rounded in the post's favour: up when it
    /// charges, down when it pays, once for the whole sale.
    fn total(id: &str, unit_price: i64, qty: u32, charging: bool) -> i64 {
        let (gross, unit) = (unit_price * i64::from(qty), i64::from(humanity_core::amount::price_unit(id)));
        if charging { (gross + unit - 1) / unit } else { gross / unit }
    }

    /// What the post charges for `qty` of `id`.
    pub fn charge(&self, id: &str, qty: u32) -> Option<i64> {
        self.vendor_sell_price(id).map(|p| Self::total(id, p, qty, true))
    }

    /// What the post pays for `qty` of `id` at grade `quality`.
    pub fn pay(&self, id: &str, qty: u32, quality: u8, levels: Option<&crate::crafting::quality::QualityLevels>) -> Option<i64> {
        self.vendor_buy_price_graded(id, quality, levels).map(|p| Self::total(id, p, qty, false))
    }

    pub fn len(&self) -> usize {
        self.goods.len()
    }
}

// ── Equipment (v0.750, closure ladder rung 8 / progression doc Part 3) ──
// Lives beside the trade registry because both are sparse per-item stat
// tables joined on items.csv ids.

/// One data/equipment.csv row: what an item DOES when worn. Slots reference
/// data/inventory/equipment_slots.json; stat_modifiers speak the
/// status_effects.csv `stat:value:op` grammar (ONE modifier grammar, ever).
#[derive(Debug, Clone, Deserialize)]
pub struct EquipmentDef {
    pub id: String,
    pub slot: String,
    /// Thermal insulation in clo (2026-09-27), added to the everyday outfit
    /// by the body heat model (`systems::body_heat`). Sources per row in the
    /// csv header.
    #[serde(default)]
    pub clo: f32,
    #[serde(default)]
    pub armor_kinetic: f32,
    #[serde(default)]
    pub armor_thermal: f32,
    #[serde(default)]
    pub armor_energy: f32,
    #[serde(default)]
    pub armor_chemical: f32,
    #[serde(default)]
    pub armor_radiation: f32,
    #[serde(default)]
    pub damage: f32,
    #[serde(default)]
    pub damage_type: String,
    #[serde(default)]
    pub range_m: f32,
    #[serde(default)]
    pub stat_modifiers: String,
    #[serde(default)]
    pub description: String,
    /// How a held thing is held (character animation rung 2b, 2026-11-10): a row of
    /// data/characters/grips.ron; empty for what is worn.
    #[serde(default)]
    pub grip: String,
    /// The combat skill a landed strike with it trains (skills rung 1): blades, impact_weapons,
    /// polearms; empty for what is not a weapon (bare hands train unarmed).
    #[serde(default)]
    pub skill: String,
}

/// All equipment stats keyed by item id. DataStore: `"equipment_registry"`.
#[derive(Debug, Default)]
pub struct EquipmentRegistry {
    pub defs: HashMap<String, EquipmentDef>,
}

impl EquipmentRegistry {
    pub fn from_csv(data: &[u8]) -> Result<Self, String> {
        let rows: Vec<EquipmentDef> = humanity_core::data_parse::parse_csv(data)?;
        let mut defs = HashMap::new();
        for row in rows {
            defs.insert(row.id.clone(), row);
        }
        Ok(Self { defs })
    }

    pub fn get(&self, id: &str) -> Option<&EquipmentDef> {
        self.defs.get(id)
    }

    /// Fold every WORN item's `stat_modifiers` for one stat — the same
    /// multiply/add math as StatusEffectRegistry::net_stat_multiplier, so
    /// gear and buffs never diverge in grammar. `worn` is the Outfit map's
    /// item ids.
    pub fn net_stat_multiplier<'a>(
        &self,
        worn: impl IntoIterator<Item = &'a str>,
        stat: &str,
    ) -> f32 {
        let mut mult = 1.0_f32;
        for id in worn {
            if let Some(def) = self.get(id) {
                for m in def.stat_modifiers.split('|') {
                    let mut parts = m.split(':');
                    let (Some(s), Some(v), Some(op)) =
                        (parts.next(), parts.next(), parts.next())
                    else {
                        continue;
                    };
                    if s != stat {
                        continue;
                    }
                    let Ok(value) = v.parse::<f32>() else { continue };
                    match op {
                        "multiply" => mult *= value,
                        "add" => mult += value,
                        _ => {}
                    }
                }
            }
        }
        mult.max(0.0)
    }

    /// Sum worn items' armor columns into the Armor component's
    /// per-damage-type resistance map (keys match CombatSystem's damage_type
    /// strings), capped at 0.85 per type so no outfit is ever immune. (v0.761)
    pub fn armor_from_worn<'a>(
        &self,
        worn: impl IntoIterator<Item = &'a str>,
    ) -> HashMap<String, f32> {
        let mut map: HashMap<String, f32> = HashMap::new();
        for id in worn {
            if let Some(def) = self.get(id) {
                for (key, v) in [
                    ("kinetic", def.armor_kinetic),
                    ("thermal", def.armor_thermal),
                    ("energy", def.armor_energy),
                    ("chemical", def.armor_chemical),
                    ("radiation", def.armor_radiation),
                ] {
                    if v > 0.0 {
                        *map.entry(key.to_string()).or_insert(0.0) += v;
                    }
                }
            }
        }
        for v in map.values_mut() {
            *v = v.min(0.85);
        }
        map
    }

    /// The insulation worn items add, clo (2026-09-27): garment values
    /// summed, the method the ASHRAE and ISO garment tables are built for.
    /// Items with no row add nothing.
    pub fn clo_total<'a>(&self, worn: impl IntoIterator<Item = &'a str>) -> f32 {
        worn.into_iter().filter_map(|id| self.get(id)).map(|d| d.clo.max(0.0)).sum()
    }

    /// Sum a stat's `add` values across worn items as an ABSOLUTE bonus
    /// (carry_capacity works in kg, not a multiplier).
    pub fn stat_add_total<'a>(&self, worn: impl IntoIterator<Item = &'a str>, stat: &str) -> f32 {
        let mut total = 0.0_f32;
        for id in worn {
            if let Some(def) = self.get(id) {
                for m in def.stat_modifiers.split('|') {
                    let mut parts = m.split(':');
                    if parts.next() == Some(stat) {
                        if let (Some(v), Some("add")) = (parts.next(), parts.next()) {
                            total += v.parse::<f32>().unwrap_or(0.0);
                        }
                    }
                }
            }
        }
        total
    }
}

/// Buy `qty` of `item_id` from an NPC vendor: charges the wallet and fills the
/// pack; what does not fit goes home by the freight door (`to_home`, the list of
/// goods the home's storage takes in), and with no home to send it to the whole
/// purchase is refused rather than losing paid goods. Pure over the borrowed parts
/// so it is directly testable; engine/frame_settles.rs calls it. Returns a
/// human-readable receipt or refusal.
pub fn vendor_buy(
    inv: &mut crate::inventory::Inventory,
    credits: &mut i64,
    goods: &TradeGoodsRegistry,
    items: Option<&crate::inventory::ItemRegistry>,
    item_id: &str,
    qty: u32,
    to_home: Option<&Mutex<Vec<(String, u32)>>>,
) -> Result<String, String> {
    let total = goods.charge(item_id, qty).ok_or_else(|| words::tf("vendor.not_traded", &[("item", &trade_name(goods, item_id))]))?;
    if *credits < total {
        return Err(words::tf("vendor.short_of_credits", &[("total", &total)]));
    }
    let max_stack = crate::inventory::stack_limit(items, item_id);
    let unit_vol = items.map(|r| r.volume_for(item_id)).unwrap_or(0.0);
    // Refuse on overflow BEFORE charging: paid goods must never be lost.
    let lost = inv.add_item_volume_gated(item_id, qty, max_stack, unit_vol);
    if lost > 0 {
        let Some(Ok(mut door)) = to_home.map(|m| m.lock()) else {
            // Roll back what did fit, and its room.
            inv.remove_item(item_id, qty - lost);
            inv.volume_current_l = (inv.volume_current_l - (qty - lost) as f32 * unit_vol).max(0.0);
            return Err(words::t("vendor.no_room").to_string());
        };
        door.push((item_id.to_string(), lost));
    }
    *credits -= total;
    let (n, item, home) = (amount(item_id, qty), trade_name(goods, item_id), amount(item_id, lost));
    Ok(if lost > 0 {
        words::tf("vendor.bought_sent_home", &[("n", &n), ("item", &item), ("total", &total), ("home", &home)])
    } else {
        words::tf("vendor.bought", &[("n", &n), ("item", &item), ("total", &total)])
    })
}

/// Sell `qty` of a material out of home storage, which leaves by the freight door:
/// tonnes no backpack could carry (docs/design/ore-to-parts.md rung 5). Materials
/// only, for they have no grade and home storage does not say which of its hammers
/// is the good one. The caller takes it out of the containers
/// (engine::stock_piles::sell_from_storage).
pub fn vendor_sell_from_home(
    home: &crate::crafting::home_store::HomeStore,
    credits: &mut i64,
    goods: &TradeGoodsRegistry,
    item_id: &str,
    qty: u32,
) -> Result<String, String> {
    let not_traded = || words::tf("vendor.not_traded", &[("item", &trade_name(goods, item_id))]);
    if !humanity_core::amount::in_grams(item_id) {
        return Err(not_traded());
    }
    let total = goods.pay(item_id, qty, 0, None).ok_or_else(not_traded)?;
    let have = home.count(item_id);
    if have < qty {
        return Err(words::tf("vendor.only_have", &[("n", &amount(item_id, have)), ("item", &trade_name(goods, item_id))]));
    }
    home.take(item_id, qty);
    *credits += total;
    Ok(words::tf("vendor.sold", &[("n", &amount(item_id, qty)), ("item", &trade_name(goods, item_id)), ("total", &total)]))
}

/// What a receipt calls a good: its own name, the id when the post does not know it.
fn trade_name<'a>(goods: &'a TradeGoodsRegistry, item_id: &'a str) -> &'a str {
    goods.get(item_id).map_or(item_id, |g| &g.name)
}

/// Sell `qty` of `item_id` to an NPC vendor: removes the items and pays what
/// `TradeGoodsRegistry::pay` says (0.5x base, a grade's multiple of it, and
/// never more than the parts cost).
pub fn vendor_sell(
    inv: &mut crate::inventory::Inventory,
    credits: &mut i64,
    goods: &TradeGoodsRegistry,
    item_id: &str,
    qty: u32,
    quality: u8,
    levels: Option<&crate::crafting::quality::QualityLevels>,
) -> Result<String, String> {
    if goods.vendor_buy_price(item_id).is_none() {
        return Err(words::tf("vendor.not_traded", &[("item", &item_id)]));
    }
    // One grade at a time, at that grade's price (2026-09-26): a good hammer
    // fetches more than a poor one, and defective goods are not bought. Above
    // standard, never more than the parts cost at the post (BUG-146).
    let Some(total) = goods.pay(item_id, qty, quality, levels) else {
        return Err(words::t("vendor.no_defective").to_string());
    };
    let have: u32 = inv
        .slots
        .iter()
        .flatten()
        .filter(|s| s.item_id == item_id && s.quality == quality)
        .map(|s| s.quantity)
        .sum();
    if have < qty {
        return Err(words::tf("vendor.only_have", &[("n", &amount(item_id, have)), ("item", &trade_name(goods, item_id))]));
    }
    inv.remove_graded(item_id, qty, quality);
    *credits += total;
    Ok(words::tf("vendor.sold", &[("n", &amount(item_id, qty)), ("item", &trade_name(goods, item_id)), ("total", &total)]))
}

/// Economy system: manages credits, passive income, and market pricing.
pub struct EconomySystem {
    /// Credits per day alive (from economy.ron, default 1.0)
    pub credits_per_day_alive: f32,
    /// Passive income per real-time day (default 1.0)
    pub passive_income_per_day: f32,
    /// Seconds of passive income accumulated since last payout
    passive_timer: f32,
}

impl EconomySystem {
    pub fn new() -> Self {
        Self {
            credits_per_day_alive: 1.0,
            passive_income_per_day: 1.0,
            passive_timer: 0.0,
        }
    }

    /// Test hook: put the passive-income timer `seconds` away from a payout.
    #[cfg(test)]
    fn force_payout_in(&mut self, seconds: f32) {
        self.passive_timer = crate::time::EARTH_DAY_S as f32 - seconds;
    }

    /// Calculate starting credits from a birth date string (YYYY-MM-DD format).
    /// Returns floor(days_alive * credits_per_day_alive).
    pub fn calculate_starting_credits(&self, birth_date_str: &str) -> u64 {
        let parts: Vec<&str> = birth_date_str.split('-').collect();
        if parts.len() != 3 {
            return 0;
        }
        let year: i32 = parts[0].parse().unwrap_or(2000);
        let month: u32 = parts[1].parse().unwrap_or(1);
        let day: u32 = parts[2].parse().unwrap_or(1);

        // Simple days-since-epoch calculation (approximate, good enough for credits)
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let now_days = now / 86400;

        // Convert birth date to approximate days since epoch
        // (rough calculation: doesn't account for all leap years perfectly)
        let birth_days = {
            let y = year as u64;
            let m = month as u64;
            let d = day as u64;
            // Days from year
            let mut total = y * 365 + y / 4 - y / 100 + y / 400;
            // Days from month (approximate)
            let month_days: [u64; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
            for i in 0..(m.min(12) - 1) as usize {
                total += month_days[i];
            }
            total += d;
            // Offset to Unix epoch (Jan 1, 1970)
            total.saturating_sub(719528) // days from year 0 to 1970
        };

        let days_alive = now_days.saturating_sub(birth_days);
        (days_alive as f32 * self.credits_per_day_alive) as u64
    }
}

impl System for EconomySystem {
    fn name(&self) -> &str {
        "economy"
    }

    fn tick(&mut self, world: &mut hecs::World, dt: f32, data: &DataStore) {
        // Passive income (v0.747, REAL): 1 credit per GAME day into every
        // Wallet — "nobody is ever stuck at zero" (economy.ron's design
        // note). The day is the calendar's (hours in a day, from Settings) on
        // the one game clock (2026-09-27): game seconds, at the time speed.
        self.passive_timer += crate::time::scaled_dt(dt, data);
        let day_seconds = data
            .get::<std::sync::Mutex<crate::time::GameTime>>("game_time")
            .and_then(|m| m.lock().ok().map(|g| g.seconds_per_day()))
            .unwrap_or(crate::time::EARTH_DAY_S) as f32;
        if self.passive_timer >= day_seconds {
            self.passive_timer -= day_seconds;
            let income = self.passive_income_per_day as i64;
            for wallet in world.query_mut::<&mut humanity_core::ecs::components::Wallet>() {
                wallet.credits += income;
            }
            log::debug!("Passive income: +{income} CR");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_starting_credits() {
        let econ = EconomySystem::new();
        // Someone born in 1988 should have roughly 13,000-14,000 credits in 2026
        let credits = econ.calculate_starting_credits("1988-01-29");
        assert!(credits > 10000, "Expected >10000 credits, got {}", credits);
        assert!(credits < 20000, "Expected <20000 credits, got {}", credits);
    }

    #[test]
    fn test_invalid_date() {
        let econ = EconomySystem::new();
        assert_eq!(econ.calculate_starting_credits("invalid"), 0);
    }

    fn shipped_goods() -> TradeGoodsRegistry {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/trade_goods.ron");
        TradeGoodsRegistry::from_ron(&std::fs::read(path).unwrap()).unwrap()
    }

    /// data/items.csv through ItemRegistry, the runtime's own loader.
    fn shipped_items() -> crate::inventory::ItemRegistry {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/items.csv");
        crate::inventory::ItemRegistry::from_csv(&std::fs::read(path).unwrap()).unwrap()
    }

    /// data/recipes.csv through RecipeRegistry::from_csv, the runtime's own loader.
    fn shipped_recipes() -> crate::crafting::RecipeRegistry {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/recipes.csv");
        crate::crafting::RecipeRegistry::from_csv(&std::fs::read(path).unwrap()).unwrap()
    }

    /// What the work of making a thing is worth, as the shipped data has it (BUG-643).
    fn shipped_work(recipes: &crate::crafting::RecipeRegistry) -> parts::Work {
        parts::Work::load(&shipped_data(), recipes)
    }

    fn shipped_data() -> std::path::PathBuf {
        std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    // What the vendor charges for an item it stocks, and what a recipe's
    // inputs cost at a set of prices: the walk's own helpers, shared with the
    // game's parts prices since BUG-146 (2026-10-05).
    use super::parts::{inputs_cost, vendor_charge};

    /// What the vendor pays for a trade good (nothing for anything else).
    fn vendor_pays(goods: &TradeGoodsRegistry, id: &str) -> f64 {
        parts::standard_each(goods, id)
    }

    /// The cheapest credits-to-item cost of every item a player can get for
    /// credits (BUG-145): buy it from the vendor, or craft it from cheaper
    /// inputs, selling the byproducts. Returns the recipes that have inputs
    /// (a recipe with none is gathering, not buying), sorted by id so a walk
    /// and its messages are the same on every run, and the costs. Settles in
    /// a few rounds; a cost that keeps falling means a cycle of recipes makes
    /// goods from nothing, itself a loop. The walk is `parts::cheapest_costs`
    /// (it moved there for BUG-146), byproducts at the standard price, and tap
    /// water at nothing, as a craft draws it from the home's tanks (the review
    /// of BUG-146, 2026-10-05).
    fn cheapest_costs<'a>(
        items: &crate::inventory::ItemRegistry,
        goods: &TradeGoodsRegistry,
        recipes: &'a crate::crafting::RecipeRegistry,
    ) -> (Vec<&'a crate::crafting::Recipe>, HashMap<String, f64>) {
        use crate::fluids::FluidTable;
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(FluidTable::FILE);
        let tap = parts::tap_water(&FluidTable::from_ron(&std::fs::read(path).unwrap()).unwrap());
        let walk = parts::cheapest_costs(items, goods, recipes, &tap, &shipped_work(recipes), &|id: &str| vendor_pays(goods, id));
        assert!(walk.settled, "item costs never settle: a cycle of recipes makes goods from nothing");
        (parts::recipe_book(recipes), walk.costs)
    }

    /// v0.747 (ladder rung 3): the shipped trade_goods.ron parses and the price
    /// formulas match the file's own documentation (sell 1.25x up, buy 0.5x down).
    #[test]
    fn trade_goods_registry_parses_shipped_file_with_documented_prices() {
        let reg = shipped_goods();
        assert!(reg.len() >= 200, "expected the full catalog, got {}", reg.len());
        let iron = reg.get("iron_ore_0").expect("iron ore is traded");
        assert_eq!(iron.base_value, 5);
        assert_eq!(reg.vendor_sell_price("iron_ore_0"), Some(7)); // ceil(6.25)
        assert_eq!(reg.vendor_buy_price("iron_ore_0"), Some(2)); // floor(2.5)
        assert_eq!(reg.vendor_sell_price("nope"), None);
    }

    /// BUG-143 (2026-10-04): every trade good is an item. The vendor's catalog
    /// (built in src/lib.rs) keeps only goods whose id is ALSO an items.csv id,
    /// so a trade good that is not an item is dropped without a word and the
    /// shop never offers it. 140 of the 300 were, clay_0 among them while
    /// items.csv calls it clay_raw_0. Items are read through ItemRegistry, the
    /// runtime's own loader, so a malformed new items.csv row (which the loader
    /// skips) fails here too. Also fails on an id listed twice, since the
    /// registry keeps only the last row. Seen red on the original files:
    ///   140 trade goods in data/trade_goods.ron are not items in
    ///   data/items.csv, so the vendor never offers them: ["clay_0", "dirt_0",
    ///   "bamboo_0", "sulfur_0", "saltpeter_0", "tin_ore_0", ... "oil_fish_0"]
    #[test]
    fn every_shipped_trade_good_is_an_item() {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let items = crate::inventory::ItemRegistry::from_csv(
            &std::fs::read(root.join("data/items.csv")).unwrap(),
        )
        .unwrap();
        let text = std::fs::read_to_string(root.join("data/trade_goods.ron")).unwrap();
        let rows: Vec<TradeGood> = ron::from_str(&text).unwrap();
        assert!(rows.len() >= 200, "expected the full catalog, got {}", rows.len());

        let mut seen = std::collections::HashSet::new();
        let twice: Vec<&str> =
            rows.iter().map(|g| g.id.as_str()).filter(|id| !seen.insert(*id)).collect();
        assert!(
            twice.is_empty(),
            "trade goods listed twice in data/trade_goods.ron (the registry keeps only the last): {twice:?}"
        );

        let missing: Vec<&str> = rows
            .iter()
            .map(|g| g.id.as_str())
            .filter(|id| !items.items.contains_key(*id))
            .collect();
        assert!(
            missing.is_empty(),
            "{} trade goods in data/trade_goods.ron are not items in data/items.csv, so the vendor \
             never offers them: {missing:?}",
            missing.len()
        );
    }

    /// BUG-145 (2026-10-04): no recipe turns goods the vendor sells into goods
    /// it buys back for more, which would be an endless money loop at any
    /// trading post. The vendor charges `vendor_sell_price` (1.25x base,
    /// rounded up) and pays `pay` (0.5x base, rounded down, and never more than
    /// the parts cost), what `vendor_buy` and `vendor_sell` settle with, and it
    /// stocks the goods src/lib.rs puts in its catalog: trade goods that are
    /// also items.csv items. Recipes are read by RecipeRegistry::from_csv,
    /// the runtime's own loader.
    ///
    /// An input counts as obtainable when the vendor sells it OR a recipe
    /// makes it from obtainable inputs, at the cheaper of the two: a loop
    /// does not need the vendor to sell every input, since buying logs,
    /// sawing planks and building a bow from the planks loops just as well
    /// as buying the planks. A crafting step that also yields byproducts is
    /// credited with what the vendor pays for them. A recipe with no inputs
    /// is gathering, not buying, and is left out. Prices are for ungraded and
    /// standard goods; a better grade earns more (QualityLevels), which is
    /// a separate question.
    ///
    /// Seen red on the data before the fix, 24 recipes, 18 of them looping
    /// through a crafted input ("n/a": an input the vendor does not sell):
    ///   24 recipes make goods the vendor buys back for more than their inputs
    ///   cost, an endless money loop (BUG-145):
    ///   assemble_computer: inputs cost 50.88 at the cheapest (buying them all: 100), the outputs sell for 100
    ///   build_mech_heavy: inputs cost 2365.83 at the cheapest (buying them all: n/a), the outputs sell for 10000
    ///   build_spacecraft_pod: inputs cost 814.58 at the cheapest (buying them all: 876), the outputs sell for 2500
    ///   craft_bow_recurve: inputs cost 7.50 at the cheapest (buying them all: 19), the outputs sell for 12
    ///   craft_stim_pack: inputs cost 13.00 at the cheapest (buying them all: 13), the outputs sell for 85
    ///   make_wire: inputs cost 12.25 at the cheapest (buying them all: 13), the outputs sell for 15
    ///   ... (and 18 more)
    ///
    /// Seen red again once tap water was priced as a craft gets it, drawn from
    /// the home's tanks for nothing (the review of BUG-146, 2026-10-05), on the
    /// recipes before that review's fix:
    ///   3 recipes make goods the vendor buys back for more than their inputs
    ///   cost, an endless money loop (BUG-145):
    ///   cook_honey: inputs cost 0.00 at the cheapest (buying them all: 2), the outputs sell for 2
    ///   craft_antibiotics: inputs cost 6.67 at the cheapest (buying them all: 13), the outputs sell for 10
    ///   craft_healing_potion: inputs cost 6.00 at the cheapest (buying them all: 17), the outputs sell for 7
    #[test]
    fn no_recipe_resells_for_more_than_its_inputs_cost() {
        let items = shipped_items();
        let recipes = shipped_recipes();
        // As the game loads it: with the parts prices, past which the post never pays (2026-12-22).
        let goods = shipped_goods().with_parts_prices(&shipped_data(), &items, &recipes);
        assert!(recipes.recipes.len() >= 300, "expected the full recipe book, got {}", recipes.recipes.len());
        let (book, cheapest) = cheapest_costs(&items, &goods, &recipes);
        let work = shipped_work(&recipes);

        let mut checked = 0;
        let mut loops = Vec::new();
        for r in &book {
            // The work of a recipe no machine makes is paid for, and nothing more (BUG-643).
            let Some(cost) = inputs_cost(r, &cheapest).map(|c| c + work.least(r)) else { continue };
            checked += 1;
            let sells = r.outputs.iter().filter_map(|(id, q)| goods.pay(id, *q, 0, None)).sum::<i64>() as f64;
            if sells > cost + 1e-9 {
                let bought: Option<f64> =
                    r.inputs.iter().map(|(id, q)| vendor_charge(&items, &goods, id).map(|c| c * *q as f64)).sum();
                let bought = bought.map_or("n/a".to_string(), |b| format!("{b}"));
                loops.push(format!(
                    "{}: inputs cost {cost:.2} at the cheapest (buying them all: {bought}), the outputs sell for {sells}",
                    r.id
                ));
            }
        }
        // Proof the walk reached the recipe book, so a green run is not an
        // empty one (a renamed column would leave nothing to check).
        assert!(checked >= 300, "only {checked} recipes have inputs the vendor sells or can be crafted from them");
        assert!(
            loops.is_empty(),
            "{} recipes make goods the vendor buys back for more than their inputs cost, an endless \
             money loop (BUG-145):\n  {}",
            loops.len(),
            loops.join("\n  ")
        );
    }

    /// The items.csv ids whose category is "vehicle".
    fn shipped_vehicle_ids() -> std::collections::HashSet<String> {
        #[derive(serde::Deserialize)]
        struct Row {
            id: String,
            #[serde(default)]
            category: String,
        }
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/items.csv");
        let rows: Vec<Row> = humanity_core::data_parse::parse_csv(&std::fs::read(path).unwrap()).unwrap();
        rows.into_iter().filter(|r| r.category == "vehicle").map(|r| r.id).collect()
    }

    /// Vehicle bills of materials (2026-10-04, after BUG-145): a recipe that
    /// builds a vehicle puts about the vehicle's own weight of parts into it,
    /// up to a quarter more for offcuts, never less. The vehicle recipes used
    /// to put 38 to 203 kg of parts into vehicles of 180 kg to 50 t, so BUG-145
    /// could only stop them reselling for more than their parts by pricing a
    /// spacecraft pod under a sedan. Weights are items.csv weight_kg through
    /// ItemRegistry; a vehicle is an items.csv row of category "vehicle".
    ///
    /// Only `build_` recipes are held to it. The vehicle assembler's
    /// `assemble_` recipes belong to the vehicle-kit system
    /// (data/vehicles/kits.ron) and are not real bills yet. build_raft is
    /// exempt: items.csv lists the raft as 20 kg of bamboo, but no bamboo-pole
    /// item exists, and its six 8 kg pine logs are already a light raft for
    /// one person; that is a question for the raft's item row.
    ///
    /// Seen red on the bills before the fix, 25 of the 28 recipes it checks
    /// (the two bicycles and the hand cart passed), among them:
    ///   build_spacecraft_freighter: 203.0 kg of parts for a 50000.0 kg vehicle (x0.00)
    ///   build_spacecraft_pod: 38.6 kg of parts for a 2000.0 kg vehicle (x0.02)
    ///   build_sled: 10.5 kg of parts for a 5.0 kg vehicle (x2.10)
    #[test]
    fn vehicle_recipes_weigh_what_the_vehicle_weighs() {
        const EXEMPT: &[&str] = &["build_raft"];
        let vehicles = shipped_vehicle_ids();
        let items = shipped_items();
        let recipes = shipped_recipes();
        let mut ids: Vec<&String> = recipes.recipes.keys().collect();
        ids.sort();
        let mut checked = 0;
        let mut off = Vec::new();
        for id in ids {
            let r = &recipes.recipes[id];
            if !r.id.starts_with("build_") || EXEMPT.contains(&r.id.as_str()) {
                continue;
            }
            let Some((out, q)) = r.outputs.iter().find(|(o, _)| vehicles.contains(o)) else { continue };
            checked += 1;
            let made = items.mass_for(out) as f64 * *q as f64;
            let parts: f64 = r.inputs.iter().map(|(i, n)| items.mass_for(i) as f64 * *n as f64).sum();
            let ratio = parts / made;
            if !(1.0..=1.25).contains(&ratio) {
                off.push(format!("{}: {parts:.1} kg of parts for a {made:.1} kg vehicle (x{ratio:.2})", r.id));
            }
        }
        // The vehicle recipes are reached: 29 build_ recipes make a vehicle,
        // 28 once the raft is set aside.
        assert!(checked >= 28, "only {checked} build_ recipes make an items.csv vehicle");
        assert!(
            off.is_empty(),
            "{} vehicle recipes put more than a quarter over, or less than, the vehicle's own weight of \
             parts into it (items.csv weight_kg):\n  {}",
            off.len(),
            off.join("\n  ")
        );
    }

    /// The other side of BUG-145 for vehicles (2026-10-04): a vehicle the
    /// vendor stocks is priced at least at what its parts cost at the
    /// cheapest, so the finished machine is never sold for less than the
    /// goods it is built from (BUG-145 had to price the light mech at 2500
    /// while its parts cost 1317, and with the full bill of materials they
    /// cost 74960). With no_recipe_resells_for_more_than_its_inputs_cost this
    /// holds every recipe-built vehicle's base value between its inputs' cost
    /// and twice it. Costs come from the same cheapest walk.
    ///
    /// Seen red on the BUG-145 prices with the full bills, 11 of the 12
    /// recipes (the rowboat's 70 covered its 57), among them:
    ///   build_bicycle: base value 50, but its parts cost 91.08 at the cheapest
    ///   build_spacecraft_pod: base value 1550, but its parts cost 44424.67 at the cheapest
    ///   build_spacecraft_freighter: base value 5200, but its parts cost 406708.09 at the cheapest
    #[test]
    fn no_vehicle_sells_for_less_than_its_parts() {
        let items = shipped_items();
        let goods = shipped_goods();
        let recipes = shipped_recipes();
        let (book, cheapest) = cheapest_costs(&items, &goods, &recipes);
        let mut checked = 0;
        let mut under = Vec::new();
        for r in &book {
            let Some(cost) = inputs_cost(r, &cheapest) else { continue };
            for (out, q) in &r.outputs {
                let Some(g) = goods.get(out) else { continue };
                if g.category != "vehicle" || vendor_charge(&items, &goods, out).is_none() {
                    continue;
                }
                checked += 1;
                let worth = g.base_value as f64 * *q as f64;
                if worth < cost - 1e-9 {
                    under.push(format!(
                        "{}: base value {worth}, but its parts cost {cost:.2} at the cheapest",
                        r.id
                    ));
                }
            }
        }
        // Proof the walk reached the vehicles: 12 recipes build a vehicle the
        // vendor stocks (two bicycles, the hand cart, the motorcycle, two
        // boats, four spacecraft and two mechs).
        assert!(checked >= 12, "only {checked} recipes build a vehicle the vendor stocks");
        assert!(
            under.is_empty(),
            "{} vehicles are priced under what their parts cost, so building one costs more than \
             buying it:\n  {}",
            under.len(),
            under.join("\n  ")
        );
    }

    /// A sale is priced by grade (2026-09-26): a good tool fetches more than
    /// an ungraded one, a defective one nothing. Since BUG-146 the price above
    /// standard is `vendor_buy_price_graded`'s (the grade's multiple, capped by
    /// what it costs to make), on the registry as the game loads it. The tool is
    /// the first durable good whose parts cost well over what a standard one
    /// fetches (a hammer's no longer do, now its iron is weighed truly).
    #[test]
    fn a_sale_is_priced_by_grade() {
        use crate::inventory::Inventory;
        let goods = shipped_goods().with_parts_prices(&shipped_data(), &shipped_items(), &shipped_recipes());
        let levels = crate::crafting::quality::QualityLevels::from_ron(
            &std::fs::read(concat!(env!("HUMANITY_REPO_ROOT"), "/data/manufacturing.ron")).unwrap(),
        )
        .unwrap();
        let items = shipped_items();
        let mut tools: Vec<&str> = goods.goods.keys().map(String::as_str).filter(|id| items.durability_for(id) > 0).collect();
        tools.sort_unstable();
        let dear = |id: &str| goods.vendor_buy_price(id).is_some_and(|b| b >= 5 && goods.parts_price(id).is_some_and(|p| p.least > 2.0 * b as f64));
        let tool = tools.into_iter().find(|id| dear(id)).expect("a durable good whose parts cost more than twice what it fetches");
        let base = goods.vendor_buy_price(tool).unwrap();
        let graded = |q: u8| goods.vendor_buy_price_graded(tool, q, Some(&levels)).unwrap();
        let sell = |quality: u8| {
            let mut inv = Inventory::new(4);
            inv.add_item_q(tool, 1, 1, quality);
            let mut credits = 0i64;
            vendor_sell(&mut inv, &mut credits, &goods, tool, 1, quality, Some(&levels)).unwrap();
            credits
        };
        assert_eq!(sell(0), base, "ungraded: the base price");
        assert_eq!(sell(3), base, "standard: the base price");
        assert_eq!(sell(2), (base as f64 * 0.4).floor() as i64, "poor: 0.4x");
        assert_eq!(sell(4), graded(4), "good: the graded price");
        assert!(sell(4) > base, "good fetches more than standard");
        // Defective: refused, and the tool is kept.
        let mut inv = Inventory::new(4);
        inv.add_item_q(tool, 1, 1, 1);
        let mut credits = 0i64;
        assert!(vendor_sell(&mut inv, &mut credits, &goods, tool, 1, 1, Some(&levels)).is_err());
        assert_eq!((inv.count_item(tool), credits), (1, 0), "nothing taken, nothing paid");
        // Selling the masterwork sells the masterwork, not the defective one beside it.
        let mut inv = Inventory::new(4);
        inv.add_item_q(tool, 1, 1, 6);
        inv.add_item_q(tool, 1, 1, 1);
        let mut credits = 0i64;
        vendor_sell(&mut inv, &mut credits, &goods, tool, 1, 6, Some(&levels)).unwrap();
        assert_eq!(credits, graded(6), "the masterwork's price");
        assert!(credits > graded(4), "a masterwork fetches more than a good one");
        let left: Vec<u8> = inv.slots.iter().flatten().map(|s| s.quality).collect();
        assert_eq!(left, vec![1], "the defective one is still in the pack");
    }

    /// A MATERIAL IS PRICED BY THE KILOGRAM and paid for by the gram (ore-to-parts.md rung 1): the
    /// whole sale is rounded once, up when the post charges and down when it pays, so 20 g is never
    /// free to buy, never worth a whole credit to sell, and many small sales never beat one big one.
    #[test]
    fn a_material_is_priced_by_the_kilogram_and_paid_for_by_the_gram() {
        use crate::inventory::Inventory;
        let ron = r#"[(id: "steel_beads_g", name: "Steel Beads", base_value: 8), (id: "hammer_0", name: "Hammer", base_value: 15)]"#;
        let goods = TradeGoodsRegistry::from_ron(ron.as_bytes()).unwrap();
        assert_eq!((goods.vendor_sell_price("steel_beads_g"), goods.vendor_buy_price("steel_beads_g")), (Some(10), Some(4)), "a kilogram");
        assert_eq!([20, 1_000, 1_050, 3_500].map(|g| goods.charge("steel_beads_g", g).unwrap()), [1, 10, 11, 35]);
        assert_eq!([20, 249, 250, 3_500].map(|g| goods.pay("steel_beads_g", g, 0, None).unwrap()), [0, 0, 1, 14]);
        assert_eq!((goods.charge("hammer_0", 2), goods.pay("hammer_0", 2, 0, None)), (Some(38), Some(14)), "a thing counted each, as ever");

        let (mut inv, mut credits) = (Inventory::new(4), 100i64);
        let said = vendor_buy(&mut inv, &mut credits, &goods, None, "steel_beads_g", 3_500, None).unwrap();
        assert_eq!((said.as_str(), credits), ("Bought 3.5 kg Steel Beads for 35 CR", 65));
        assert_eq!(vendor_sell(&mut inv, &mut credits, &goods, "steel_beads_g", 4_000, 0, None), Err("You only have 3.5 kg Steel Beads".to_string()));
        assert_eq!(vendor_sell(&mut inv, &mut credits, &goods, "steel_beads_g", 3_500, 0, None).unwrap(), "Sold 3.5 kg Steel Beads for 14 CR");
        assert_eq!((credits, inv.count_item("steel_beads_g")), (79, 0));
    }

    /// THE FREIGHT DOOR (2026-12-22): 100 kg of steel beads is more than a pack holds. Aboard, what does not
    /// fit goes home, every gram bought is somewhere, and the receipt says where; away from the ship the
    /// whole purchase is refused and nothing is charged. A tonne leaves home storage the same way.
    ///
    /// Seen red 2026-12-22 with a refused purchase keeping the pack's room: "some in the pack and some home:
    /// ... 100 kg of it did not fit your pack".
    #[test]
    fn what_a_pack_cannot_take_goes_home_by_the_freight_door() {
        use crate::inventory::{Inventory, ItemRegistry};
        let goods = shipped_goods();
        let items = ItemRegistry::from_csv(&std::fs::read(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/items.csv")).unwrap()).unwrap();
        let pack = || Inventory { volume_capacity_l: 10.0, ..Inventory::new(4) };
        let (id, qty) = ("steel_beads_g", 100_000);
        let price = goods.charge(id, qty).unwrap();

        let (mut inv, mut credits) = (pack(), price);
        assert!(vendor_buy(&mut inv, &mut credits, &goods, Some(&items), id, qty, None).is_err(), "no home here: it does not fit");
        assert_eq!((credits, inv.count_item(id)), (price, 0), "and nothing is charged");

        let door = Mutex::new(Vec::new());
        let said = vendor_buy(&mut inv, &mut credits, &goods, Some(&items), id, qty, Some(&door)).unwrap();
        let sent: u32 = door.lock().unwrap().iter().map(|(_, n)| n).sum();
        assert!(sent > 0 && inv.count_item(id) > 0, "some in the pack and some home: {said}");
        assert_eq!((sent + inv.count_item(id), credits), (qty, 0), "every gram bought is somewhere, and paid for once");
        assert!(said.contains(&amount(id, sent)), "{said}");

        let mut data = DataStore::new();
        data.insert("home_stock", Mutex::new(HashMap::from([(id.to_string(), 1_000_000u32), ("hammer_0".to_string(), 3)])));
        let home = crate::crafting::home_store::HomeStore::here(&data);
        assert!(vendor_sell_from_home(&home, &mut credits, &goods, id, 1_000_001).is_err(), "no more than there is");
        assert!(vendor_sell_from_home(&home, &mut credits, &goods, "hammer_0", 1).is_err(), "a hammer has a grade: it is sold from the pack");
        assert_eq!((credits, home.count(id)), (0, 1_000_000), "nothing sold yet");
        vendor_sell_from_home(&home, &mut credits, &goods, id, 1_000_000).unwrap();
        assert_eq!((credits, home.count(id)), (goods.pay(id, 1_000_000, 0, None).unwrap(), 0), "a tonne out, paid for by the kilogram");
    }

    /// Buying charges the wallet + lands the items; refusals (broke, full pack)
    /// change NOTHING - paid goods are never lost and refusals never charge.
    #[test]
    fn vendor_buy_and_sell_round_trip() {
        use crate::inventory::Inventory;
        let goods = shipped_goods();
        let mut inv = Inventory::new(8);
        let mut credits: i64 = 20;

        // Buy 2 iron ore at 7 CR each.
        let receipt = vendor_buy(&mut inv, &mut credits, &goods, None, "iron_ore_0", 2, None).unwrap();
        assert!(receipt.contains("14 CR"), "{receipt}");
        assert_eq!(credits, 6);
        assert_eq!(inv.count_item("iron_ore_0"), 2);

        // Too broke for 2 more: refused, nothing changes.
        let err = vendor_buy(&mut inv, &mut credits, &goods, None, "iron_ore_0", 2, None).unwrap_err();
        assert!(err.contains("Not enough credits"), "{err}");
        assert_eq!(credits, 6);
        assert_eq!(inv.count_item("iron_ore_0"), 2);

        // Sell both back at 2 CR each.
        let receipt = vendor_sell(&mut inv, &mut credits, &goods, "iron_ore_0", 2, 0, None).unwrap();
        assert!(receipt.contains("4 CR"), "{receipt}");
        assert_eq!(credits, 10);
        assert_eq!(inv.count_item("iron_ore_0"), 0);

        // Selling what you don't have: refused.
        assert!(vendor_sell(&mut inv, &mut credits, &goods, "iron_ore_0", 1, 0, None).is_err());
    }

    /// v0.750 (ladder rung 8): the shipped equipment.csv parses; the stat
    /// folds match the status-effect grammar (multiply/add), and the absolute
    /// add total works for carry capacity.
    #[test]
    fn equipment_registry_parses_and_folds_stats() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/equipment.csv");
        let reg = EquipmentRegistry::from_csv(&std::fs::read(path).unwrap()).unwrap();
        assert!(reg.defs.len() >= 12, "shipped gear set, got {}", reg.defs.len());
        let coat = reg.get("coat_winter_0").expect("winter coat is gear");
        assert_eq!(coat.slot, "chest");

        // Winter kit (2026-09-27, the body heat model's clo): parka 0.70 +
        // knit hat 0.03 + winter gloves 0.05 + boots 0.08 = 0.86 clo over the
        // everyday outfit; a pickaxe insulates nothing.
        let worn = ["coat_winter_0", "hat_beanie_0", "gloves_winter_0", "boots_work_0", "pickaxe_0"];
        let clo = reg.clo_total(worn.iter().copied());
        assert!((clo - 0.86).abs() < 1e-4, "kit totals 0.86 clo, got {clo}");

        // Hiking boots multiply speed.
        let speed = reg.net_stat_multiplier(["boots_hiking_0"].iter().copied(), "speed");
        assert!((speed - 1.05).abs() < 1e-4, "boots are 1.05x, got {speed}");

        // Backpacks add carry kg.
        let carry = reg.stat_add_total(["backpack_large_0"].iter().copied(), "carry_capacity");
        assert!((carry - 25.0).abs() < 1e-4, "large pack adds 25 kg, got {carry}");
    }

    /// v0.761: the armor columns bite - a worn kit sums per-damage-type
    /// resistances into the Armor map, capped so no outfit is immune.
    #[test]
    fn armor_from_worn_sums_and_caps() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/equipment.csv");
        let reg = EquipmentRegistry::from_csv(&std::fs::read(path).unwrap()).unwrap();

        // Combat helmet + work boots: kinetic 0.45 + 0.15 = 0.60.
        let map = reg.armor_from_worn(["helmet_combat_0", "boots_work_0"].iter().copied());
        assert!((map.get("kinetic").copied().unwrap_or(0.0) - 0.60).abs() < 1e-4);

        // Winter kit resists thermal hits: coat 0.35 + beanie 0.05 + gloves 0.10.
        let map = reg.armor_from_worn(
            ["coat_winter_0", "hat_beanie_0", "gloves_winter_0"].iter().copied(),
        );
        assert!((map.get("thermal").copied().unwrap_or(0.0) - 0.50).abs() < 1e-4);

        // Cap: stacking the same big piece many times never exceeds 0.85.
        let stack = ["helmet_combat_0"; 5];
        let map = reg.armor_from_worn(stack.iter().copied());
        assert!(map.get("kinetic").copied().unwrap_or(0.0) <= 0.85);

        // Cosmetics with no gear row contribute nothing.
        let map = reg.armor_from_worn(["some_cosmetic_scarf"].iter().copied());
        assert!(map.is_empty());
    }

    /// v0.747: passive income is REAL - a game-day boundary pays 1 CR into
    /// every Wallet ("nobody is ever stuck at zero").
    #[test]
    fn passive_income_pays_the_wallet_each_game_day() {
        use humanity_core::ecs::components::Wallet;
        use humanity_core::ecs::systems::System;
        let mut world = hecs::World::new();
        let e = world.spawn((Wallet { credits: 0 },));
        let data = DataStore::new();
        let mut sys = EconomySystem::new();
        sys.force_payout_in(1.0);
        sys.tick(&mut world, 0.5, &data); // not yet
        assert_eq!(world.get::<&Wallet>(e).unwrap().credits, 0);
        sys.tick(&mut world, 1.0, &data); // crosses the day boundary
        assert_eq!(world.get::<&Wallet>(e).unwrap().credits, 1);
    }
}

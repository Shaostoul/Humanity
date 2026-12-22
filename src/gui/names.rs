//! What a page calls a thing that a data file names by its id: an item, a plant, a station, a kind
//! (2026-12-22, the Chinese translation). A recipe says `iron_ore_0`, a trading post's shelf says
//! `raw_material`. Until this file each page made words of an id by itself, by taking its
//! underscores out, which is English in every language, and sometimes not the thing's own name
//! ("Clay Raw" for "Raw Clay").
//!
//! An item's or a plant's name comes from its registry, which holds it in the person's language.
//! A kind's words are keys, `kinds.<id>` in data/i18n/en.json. A thing none of them knows (a mod's,
//! say) shows its id made readable, never a blank.

use std::collections::HashMap;

use humanity_core::i18n::{has, t_dyn};
use humanity_systems::inventory::ItemRegistry;

use crate::gui::GuiState;

/// An id made readable: "iron_ore_0" is "Iron Ore" and "iron_beads_g" "Iron Beads". Its trailing number
/// goes, and so does the `_g` of a thing counted in grams.
pub fn readable(id: &str) -> String {
    id.strip_suffix("_g").unwrap_or(id).trim_end_matches(|c: char| c == '_' || c.is_ascii_digit())
        .split(['_', '-', ' '])
        .filter(|s| !s.is_empty())
        .map(|w| {
            let mut ch = w.chars();
            ch.next().map(|f| f.to_uppercase().collect::<String>() + ch.as_str()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The words for a kind: an item's category, subcategory or material, a trading post's shelf, a
/// building piece's category, what a structure provides. The id itself is what code compares.
pub fn kind(id: &str) -> String {
    let key = format!("kinds.{}", id.to_lowercase().replace(' ', "_"));
    if has(&key) { t_dyn(&key).to_string() } else { readable(id) }
}

/// The words for one of the Market's own choices (`humanity_protocol::market_payloads`'s lists: a unit,
/// a way of delivering, a condition). A listing stores and sends the id; a person reads this.
pub fn market(id: &str) -> String {
    let key = format!("market.words.{id}");
    if has(&key) { t_dyn(&key).to_string() } else { id.replace('_', " ") }
}

/// An item's name.
pub fn item(items: &ItemRegistry, id: &str) -> String {
    items.items.get(id).map_or_else(|| readable(id), |d| d.name.clone())
}

/// A plant's name (`GuiState.prefs.plant_names`).
pub fn plant(plants: &HashMap<String, String>, id: &str) -> String {
    plants.get(id).cloned().unwrap_or_else(|| readable(id))
}

/// A crafting station's name, from a recipe's `smelter_0` or a blueprint's `smelter`: the item a
/// person places, else the home's machine of that type (a vehicle assembler is no item).
pub fn station(state: &GuiState, id: &str) -> String {
    let machine = id.strip_suffix("_0").unwrap_or(id);
    if let Some(d) = state.prefs.item_registry.items.get(&format!("{machine}_0")) {
        return d.name.clone();
    }
    match state.homes.home_machines.as_ref().and_then(|h| h.catalog.get(machine)) {
        Some(d) if !d.label.is_empty() => d.label.clone(),
        _ => readable(machine),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every kind the shipped files name has words: a new one is added with `scripts/i18n-add.js`.
    #[test]
    fn every_kind_the_data_names_has_words() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let read = |f: &str| std::fs::read_to_string(data.join(f)).expect(f);
        let mut kinds: std::collections::BTreeSet<String> = Default::default();
        let items = ItemRegistry::from_csv(read("items.csv").as_bytes()).expect("items.csv");
        for d in items.items.values() {
            kinds.extend([d.category.clone(), d.subcategory.clone(), d.base_material.clone()]);
        }
        for f in ["trade_goods.ron", "machines/catalog.ron", "blueprints/basic.ron", "blueprints/structure_types.ron", "blueprints/wall_materials.ron"] {
            let text = read(f);
            let named = text.match_indices("category: \"").filter_map(|(at, m)| text[at + m.len()..].split('"').next());
            kinds.extend(named.map(str::to_string));
        }
        kinds.remove("");
        assert!(kinds.len() > 200, "the files were read: {}", kinds.len());
        let wordless: Vec<&String> = kinds.iter().filter(|k| !has(&format!("kinds.{}", k.to_lowercase().replace(' ', "_")))).collect();
        assert!(wordless.is_empty(), "no words for {wordless:?}: add kinds.<id> with scripts/i18n-add.js");
    }

    /// Every choice the Market's protocol lists has words.
    #[test]
    fn every_market_choice_has_words() {
        use humanity_protocol::market_payloads as v;
        let lists = [
            v::PROVIDER_KINDS, v::CONTACT_CHANNELS, v::LOCATION_MODES, v::PRICE_MODES, v::PRICE_UNITS, v::FULFILLMENT_MODES,
            v::SETTLEMENT_CONTACTS, v::GOOD_CONDITIONS, v::GOOD_AVAILABILITY, v::SERVICE_ACTIONS, v::SCHEDULE_KINDS,
        ];
        let wordless: Vec<&str> = lists.iter().flat_map(|l| l.iter().copied()).filter(|id| !has(&format!("market.words.{id}"))).collect();
        assert!(wordless.is_empty(), "no words for {wordless:?}: add market.words.<id> with scripts/i18n-add.js");
    }

    /// An item is called by its own name, and one no file knows by its id made readable.
    #[test]
    fn an_item_is_called_by_its_name() {
        let text = std::fs::read(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/items.csv")).expect("items.csv");
        let items = ItemRegistry::from_csv(&text).expect("items.csv");
        assert_eq!(item(&items, "clay_raw_0"), items.items["clay_raw_0"].name);
        assert_ne!(item(&items, "clay_raw_0"), readable("clay_raw_0"), "the file's name, not the id's words");
        assert_eq!(item(&items, "a_mods_thing_0"), "A Mods Thing");
        assert_eq!(item(&items, "a_mods_dust_g"), "A Mods Dust");
        assert_eq!(kind("a mod's kind"), "A Mod's Kind");
        assert_eq!(kind("Life support"), "Life support");
    }
}

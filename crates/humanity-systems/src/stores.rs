//! THE SHIP'S STORES (2026-12-24, docs/design/ship-stores.md): what a home's stores hatch gives out and takes back.
//! There is no money in the game (the operator: "Let's keep anything involving money to the real world only."), so nothing
//! here has a price. You take what you need and give back what you do not, and what comes back is used again.
//!
//! WHAT THEY KEEP is data/ship/stores.ron, a list of items.csv ids on shelves; they never run out of any of it ("Resources
//! from fleet storage are infinite until further notice."). THEY TAKE BACK ANYTHING, in any state.
//!
//! The window is src/gui/pages/ship_stores.rs; engine/frame_settles.rs carries out what is pressed there.

use std::path::Path;
use std::sync::Mutex;

use humanity_core::amount::amount;
use serde::Deserialize;

use crate::crafting::home_store::HomeStore;
use crate::inventory::{Inventory, ItemRegistry};
use crate::words;

/// The file, relative to the data dir.
pub const FILE: &str = "ship/stores.ron";
/// The [`Stores`] in the DataStore.
pub const KEY: &str = "ship_stores";

/// One shelf: a kind of thing (named as an item's category is) and the items.csv ids on it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shelf {
    pub id: String,
    pub items: Vec<String>,
}

/// data/ship/stores.ron.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stores {
    pub shelves: Vec<Shelf>,
}

impl Stores {
    pub fn parse(bytes: &[u8]) -> Result<Stores, String> {
        ron::from_str(std::str::from_utf8(bytes).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
    }

    pub fn load(data_dir: &Path) -> Result<Stores, String> {
        humanity_core::embedded_data::load_data_or_embedded(data_dir, FILE, Stores::parse)
    }

    pub fn keep(&self, id: &str) -> bool {
        self.items().any(|i| i == id)
    }

    pub fn items(&self) -> impl Iterator<Item = &str> {
        self.shelves.iter().flat_map(|s| s.items.iter().map(String::as_str))
    }
}

/// What an item is called, or its id when the game does not know it.
fn name<'a>(items: &'a ItemRegistry, id: &'a str) -> &'a str {
    items.items.get(id).map_or(id, |i| i.name.as_str())
}

/// Take `qty` of `id` out of the stores into the pack; what does not fit goes home by the freight door (`to_home`, the list of
/// goods the home's storage takes in), and with no home to send it to nothing is taken. Says what happened.
pub fn take(inv: &mut Inventory, stores: &Stores, items: &ItemRegistry, id: &str, qty: u32, to_home: Option<&Mutex<Vec<(String, u32)>>>) -> Result<String, String> {
    let item = name(items, id);
    if !stores.keep(id) || !items.items.contains_key(id) {
        return Err(words::tf("ship_stores.not_kept", &[("item", &item)]));
    }
    let unit_vol = items.volume_for(id);
    let over = inv.add_item_volume_gated(id, qty, crate::inventory::stack_limit(Some(items), id), unit_vol);
    if over > 0 {
        let Some(Ok(mut door)) = to_home.map(|m| m.lock()) else {
            // Put back what did fit, and its room.
            inv.remove_item(id, qty - over);
            inv.volume_current_l = (inv.volume_current_l - (qty - over) as f32 * unit_vol).max(0.0);
            return Err(words::t("ship_stores.no_room").to_string());
        };
        door.push((id.to_string(), over));
        return Ok(words::tf("ship_stores.taken_sent_home", &[("n", &amount(id, qty)), ("item", &item), ("home", &amount(id, over))]));
    }
    Ok(words::tf("ship_stores.taken", &[("n", &amount(id, qty)), ("item", &item)]))
}

/// Give `qty` of `id` of craft grade `quality` back out of the pack. Any item, in any state.
pub fn give_back(inv: &mut Inventory, items: &ItemRegistry, id: &str, qty: u32, quality: u8) -> Result<String, String> {
    let have = inv.slots.iter().flatten().filter(|s| s.item_id == id && s.quality == quality).map(|s| s.quantity).sum();
    enough(items, id, have, qty)?;
    inv.remove_graded(id, qty, quality);
    Ok(given(items, id, qty))
}

/// Give `qty` grams of a material back out of home storage, by the freight door: tonnes no backpack could carry
/// (docs/design/ore-to-parts.md rung 5). Materials only, for home storage does not say which of its hammers is meant. The caller
/// takes it out of the containers (engine::stock_piles::give_to_the_stores).
pub fn give_back_from_home(home: &HomeStore, items: &ItemRegistry, id: &str, qty: u32) -> Result<String, String> {
    if !humanity_core::amount::in_grams(id) {
        return Err(words::t("ship_stores.materials_only").to_string());
    }
    enough(items, id, home.count(id), qty)?;
    home.take(id, qty);
    Ok(given(items, id, qty))
}

fn enough(items: &ItemRegistry, id: &str, have: u32, qty: u32) -> Result<(), String> {
    if have < qty {
        return Err(words::tf("ship_stores.only_have", &[("n", &amount(id, have)), ("item", &name(items, id))]));
    }
    Ok(())
}

fn given(items: &ItemRegistry, id: &str, qty: u32) -> String {
    words::tf("ship_stores.given", &[("n", &amount(id, qty)), ("item", &name(items, id))])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(rel: &str) -> std::path::PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(rel)
    }
    fn items() -> ItemRegistry {
        ItemRegistry::from_csv(&std::fs::read(data("items.csv")).unwrap()).unwrap()
    }
    fn shipped() -> Stores {
        Stores::load(&data("")).expect("data/ship/stores.ron")
    }

    /// Every item on a shelf is a real one, and stands on one shelf only.
    #[test]
    fn the_stores_keep_real_items_each_on_one_shelf() {
        let (stores, items) = (shipped(), items());
        let strange: Vec<&str> = stores.items().filter(|id| !items.items.contains_key(*id)).collect();
        assert!(strange.is_empty(), "not in data/items.csv: {strange:?}");
        let mut seen = std::collections::HashSet::new();
        let twice: Vec<&str> = stores.items().filter(|id| !seen.insert(*id)).collect();
        assert!(twice.is_empty(), "on two shelves: {twice:?}");
        assert!(seen.len() > 200, "{} kinds of thing", seen.len());
    }

    /// THERE IS NO MONEY IN THE GAME: the file has no word for one, so nobody writes a price back into it unnoticed.
    #[test]
    fn nothing_in_the_stores_has_a_price() {
        let text = std::fs::read_to_string(data(FILE)).unwrap().to_lowercase();
        for word in ["base_value", "price:", "credits:", "cost:"] {
            assert!(!text.contains(word), "data/{FILE} says {word}");
        }
    }

    #[test]
    fn what_is_taken_is_carried_and_what_is_given_back_is_gone() {
        let (stores, items) = (shipped(), items());
        let mut inv = Inventory::new(36);
        let said = take(&mut inv, &stores, &items, "bandage_0", 3, None).expect("the stores keep bandages");
        assert!(said.contains('3'), "{said}");
        assert_eq!(inv.count_item("bandage_0"), 3);
        give_back(&mut inv, &items, "bandage_0", 2, 0).expect("two of them go back");
        assert_eq!(inv.count_item("bandage_0"), 1);
        assert!(give_back(&mut inv, &items, "bandage_0", 2, 0).is_err(), "nobody gives back what they do not have");
        assert_eq!(inv.count_item("bandage_0"), 1);
        assert!(take(&mut inv, &stores, &items, "no_such_thing_0", 1, None).is_err());
    }

    /// What the pack cannot take goes home by the freight door; away from home nothing is taken, and nothing is lost.
    #[test]
    fn what_a_pack_cannot_take_goes_home_by_the_freight_door() {
        let (stores, items) = (shipped(), items());
        // A pack is limited by its room, not its slots: this one has room for two bandages and a half.
        let mut inv = Inventory::new(1);
        inv.volume_capacity_l = items.volume_for("bandage_0") * 2.5;
        assert!(take(&mut inv, &stores, &items, "bandage_0", 5, None).is_err(), "no home to send it to");
        assert_eq!((inv.count_item("bandage_0"), inv.volume_current_l), (0, 0.0), "and none of it stays behind");
        let door = Mutex::new(Vec::new());
        take(&mut inv, &stores, &items, "bandage_0", 5, Some(&door)).expect("the rest goes home");
        assert_eq!(inv.count_item("bandage_0"), 2, "what fits is carried");
        assert_eq!(*door.lock().unwrap(), vec![("bandage_0".to_string(), 3)]);
    }
}

//! PARCELS (2027-01-01, docs/design/ship-stores.md, docs/design/ship-network.md step 1d): what the ship's stores and your home send each other by
//! the cart that stops at the shelf outside your pod every half hour. In the full game what you take from the stores at home comes with
//! the next cart (the operator, 2026-12-31: "Yes, all three"); in Simplified, and at a counter in town, you have it at once.
//!
//! By the clock, as the carts are: a parcel is a moment. When that has come, the home's storage takes it in through the freight door,
//! whether anybody is there or not. The moments are `humanity_ship::ways::carts`'; engine/parcels.rs puts the two together.

use std::sync::Mutex;

use humanity_core::hot_reload::data_store::DataStore;
use serde::{Deserialize, Serialize};

use crate::inventory::ItemRegistry;
use crate::stores::Stores;
use crate::words;

/// DataStore key of the home's [`Parcels`] (`Mutex`), saved with it.
pub const KEY: &str = "parcels";

/// How long a crate that came or went is remembered, seconds: long enough to walk after it to the cargo hall and watch.
const SEEN_S: f64 = 6.0 * 3600.0;

/// Settings > Gameplay > Deliveries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    AtOnce,
    ByCart,
}

impl Delivery {
    pub fn from_level(level: &str) -> Option<Delivery> {
        match level {
            "at_once" => Some(Delivery::AtOnce),
            "by_cart" => Some(Delivery::ByCart),
            _ => None,
        }
    }
}

/// Something on its way to the home.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Parcel {
    pub item: String,
    pub qty: u32,
    /// When the cart hands it over, Unix seconds.
    pub at_s: f64,
}

/// The home's parcels.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Parcels {
    pub coming: Vec<Parcel>,
    /// The crates they come and go in: when the cart hands one over at the home's shelf, and whether it comes to the home.
    pub crates: Vec<(f64, bool)>,
}

impl Parcels {
    fn crate_at(&mut self, at_s: f64, comes: bool) {
        if !self.crates.contains(&(at_s, comes)) {
            self.crates.push((at_s, comes));
        }
    }

    /// What has come by `now_s`, out of the list and into the home; and crates nobody follows any more are forgotten.
    pub fn arrived(&mut self, now_s: f64) -> Vec<(String, u32)> {
        self.crates.retain(|(at, _)| now_s < at + SEEN_S);
        let (came, coming) = std::mem::take(&mut self.coming).into_iter().partition(|p: &Parcel| p.at_s <= now_s);
        self.coming = coming;
        came.into_iter().map(|p| (p.item, p.qty)).collect()
    }
}

pub fn register(data: &mut DataStore) {
    data.insert(KEY, Mutex::new(Parcels::default()));
}

/// Do something with the home's parcels; None where there are none (a test's world).
pub fn with<T>(data: &DataStore, what: impl FnOnce(&mut Parcels) -> T) -> Option<T> {
    data.get::<Mutex<Parcels>>(KEY).and_then(|m| m.lock().ok()).map(|mut p| what(&mut p))
}

/// Have `qty` of `id` come with the cart that hands it over at `at_s`. Says what happened.
pub fn order(data: &DataStore, stores: &Stores, items: &ItemRegistry, id: &str, qty: u32, now_s: f64, at_s: f64) -> Result<String, String> {
    let item = items.items.get(id).filter(|_| stores.keep(id)).map(|i| i.name.as_str());
    let item = item.ok_or_else(|| words::tf("ship_stores.not_kept", &[("item", &id)]))?;
    with(data, |p| {
        p.crate_at(at_s, true);
        match p.coming.iter_mut().find(|c| c.item == id && c.at_s == at_s) {
            Some(c) => c.qty = c.qty.saturating_add(qty),
            None => p.coming.push(Parcel { item: id.to_string(), qty, at_s }),
        }
    })
    .ok_or_else(|| words::tf("ship_stores.not_kept", &[("item", &item)]))?;
    let n = humanity_core::amount::amount(id, qty);
    Ok(words::tf("ship_stores.comes", &[("n", &n), ("item", &item), ("time", &minutes(at_s - now_s))]))
}

/// What was given back stands in a crate on the home's shelf until the cart takes it along at `at_s`.
pub fn send(data: &DataStore, at_s: f64) {
    with(data, |p| p.crate_at(at_s, false));
}

/// "12 min", and never none of them.
pub fn minutes(s: f64) -> String {
    words::tf("ship_stores.minutes", &[("n", &((s / 60.0).ceil().max(1.0) as u32))])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> (DataStore, Stores, ItemRegistry) {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let mut store = DataStore::new();
        register(&mut store);
        (store, Stores::load(&data).expect("stores.ron"), ItemRegistry::from_csv(&std::fs::read(data.join("items.csv")).unwrap()).unwrap())
    }

    /// What is ordered comes once, when the cart has come and not before, and two orders for the same cart share its crate.
    #[test]
    fn parcels_come_with_their_cart_and_only_once() {
        let (data, stores, items) = world();
        let now = 1_798_790_000.0;
        order(&data, &stores, &items, "bread_0", 2, now, now + 600.0).expect("bread");
        order(&data, &stores, &items, "bread_0", 1, now + 5.0, now + 600.0).expect("more bread");
        order(&data, &stores, &items, "rice_0", 1, now + 700.0, now + 2400.0).expect("rice");
        assert!(order(&data, &stores, &items, "no_such_thing", 1, now, now + 600.0).is_err());
        with(&data, |p| {
            assert_eq!((p.coming.len(), p.crates.len()), (2, 2));
            assert!(p.arrived(now + 599.0).is_empty());
            assert_eq!(p.arrived(now + 600.0), [("bread_0".to_string(), 3)]);
            assert!(p.arrived(now + 601.0).is_empty(), "it came twice");
            // Back after a week: the rice is there, and nobody looks for the crates any more.
            assert_eq!(p.arrived(now + 604_800.0), [("rice_0".to_string(), 1)]);
            assert_eq!(*p, Parcels::default());
        });
    }

    #[test]
    fn parcels_going_back_share_a_crate() {
        let (data, ..) = world();
        send(&data, 500.0);
        send(&data, 500.0);
        send(&data, 2300.0);
        assert_eq!(with(&data, |p| p.crates.clone()), Some(vec![(500.0, false), (2300.0, false)]));
    }
}

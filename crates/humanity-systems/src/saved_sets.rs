//! SAVED SETS (2026-12-31, docs/design/top-menu-and-game-pages.md section 13): what somebody wears and holds, kept under a name, to
//! be put on again with one press. The operator, 2026-12-29: "I guess armory is part of avatar".
//!
//! A set names things and holds none: it is put on out of the backpack, one thing after another, by the same rules as one thing is
//! (`giving::put_on`). What is not in the backpack stays off and is named; what the set says nothing of stays as it is.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::giving::{put_on, NotOn, HANDS};
use crate::inventory::{Inventory, ItemRegistry};
use humanity_core::ecs::components::Outfit;

/// The most sets somebody keeps, and the longest name.
pub const MOST: usize = 24;
pub const NAME_LONG: usize = 40;

/// One set, as config.json keeps it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SavedSet {
    pub name: String,
    /// What is in each slot, by the item's id.
    pub wears: BTreeMap<String, String>,
}

impl SavedSet {
    /// What `outfit` has on now, but for what is borrowed and what is no thing of `is_gear` (the look's own clothes). None when that
    /// is nothing, or the name is.
    pub fn of(name: &str, outfit: &Outfit, is_gear: impl Fn(&str) -> bool) -> Option<Self> {
        let name: String = name.trim().chars().take(NAME_LONG).collect();
        let own = outfit.equipped.iter().filter(|(slot, id)| !outfit.borrowed.contains_key(*slot) && is_gear(id));
        let wears: BTreeMap<String, String> = own.map(|(slot, id)| (slot.clone(), id.clone())).collect();
        (!name.is_empty() && !wears.is_empty()).then_some(Self { name, wears })
    }

    /// Everything in it, in the order it is put on: clothes, then the right hand, then the left, since a thing for two hands goes in
    /// the right and takes the left.
    fn in_order(&self) -> Vec<(&str, &str)> {
        let mut all: Vec<(&str, &str)> = self.wears.iter().map(|(slot, id)| (slot.as_str(), id.as_str())).collect();
        all.sort_by_key(|(slot, _)| HANDS.iter().position(|h| h == slot).map_or(0, |i| i + 1));
        all
    }

    /// Is all of it on?
    pub fn is_on(&self, outfit: &Outfit) -> bool {
        self.wears.iter().all(|(slot, id)| outfit.equipped.get(slot) == Some(id))
    }
}

/// Keep `set` among `sets`, in place of the one of its name; false when there are as many as can be.
pub fn keep(sets: &mut Vec<SavedSet>, set: SavedSet) -> bool {
    if let Some(old) = sets.iter_mut().find(|s| s.name.to_lowercase() == set.name.to_lowercase()) {
        *old = set;
        return true;
    }
    let room = sets.len() < MOST;
    if room {
        sets.push(set);
    }
    room
}

/// Put `set` on out of `pack`. `goes_to`: the slot an item goes to and the other hand it needs, or why it cannot go on (the game's
/// own rule, engine/lending.rs). What stayed off, by id.
pub fn wear<'a>(
    set: &SavedSet,
    pack: &mut Inventory,
    outfit: &mut Outfit,
    goes_to: impl Fn(&Outfit, &str) -> Option<(&'a str, Option<&'static str>)>,
    items: Option<&ItemRegistry>,
) -> Vec<(String, Option<NotOn>)> {
    let mut off = Vec::new();
    for (slot, id) in set.in_order() {
        if outfit.equipped.get(slot).is_some_and(|on| on == id) {
            continue;
        }
        let why = match goes_to(outfit, id) {
            Some((to, other)) => put_on(pack, outfit, id, to, other, items).err().map(Some),
            None => Some(None),
        };
        off.extend(why.map(|why| (id.to_string(), why)));
    }
    off
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack(ids: &[&str]) -> Inventory {
        let mut pack = Inventory::new(20);
        for id in ids {
            assert_eq!(pack.add_item(id, 1, 1), 0, "{id} goes into the backpack");
        }
        pack
    }

    fn outfit(on: &[(&str, &str)]) -> Outfit {
        let mut o = Outfit::default();
        on.iter().for_each(|(slot, id)| o.put_on(slot, id.to_string(), 0, 0));
        o
    }

    /// An axe takes both hands, as the game's rule has it.
    fn rule(o: &Outfit, id: &str) -> Option<(&'static str, Option<&'static str>)> {
        match id {
            "axe" => Some(("grip_r", Some("grip_l"))),
            "sword" => Some(("grip_r", None)),
            "shield" => (o.equipped.get("grip_r").map(String::as_str) != Some("axe")).then_some(("grip_l", None)),
            "helmet" | "hat" => Some(("head", None)),
            _ => None,
        }
    }

    #[test]
    fn a_set_is_what_is_on_but_for_what_is_borrowed_or_only_a_look() {
        let mut o = outfit(&[("head", "helmet"), ("chest", "blue_shirt"), ("grip_r", "sword"), ("grip_l", "shield")]);
        o.borrowed.insert("grip_l".into(), Default::default());
        let set = SavedSet::of("  Guard  ", &o, |id| id != "blue_shirt").expect("a set");
        assert_eq!(set.name, "Guard");
        assert_eq!(set.wears.iter().map(|(s, i)| (s.as_str(), i.as_str())).collect::<Vec<_>>(), [("grip_r", "sword"), ("head", "helmet")]);
        assert_eq!(SavedSet::of(" ", &o, |_| true), None, "no name");
        assert_eq!(SavedSet::of("Nothing", &Outfit::default(), |_| true), None, "nothing on");
    }

    /// From an axe in both hands to a sword and a shield: the right hand changes first, or the shield would be refused. What was on
    /// goes back into the backpack, and what the set has nothing for stays.
    #[test]
    fn a_set_goes_on_and_what_was_on_goes_into_the_backpack() {
        let set = SavedSet::of("Guard", &outfit(&[("grip_r", "sword"), ("grip_l", "shield"), ("head", "helmet")]), |_| true).unwrap();
        let (mut p, mut o) = (pack(&["sword", "shield", "helmet"]), outfit(&[("grip_r", "axe"), ("head", "hat"), ("feet", "boots")]));
        assert!(!set.is_on(&o));
        assert!(wear(&set, &mut p, &mut o, rule, None).is_empty());
        assert!(set.is_on(&o));
        assert_eq!(o.equipped.get("feet").map(String::as_str), Some("boots"), "the set says nothing of the feet");
        assert_eq!(["axe", "hat", "sword", "shield", "helmet"].map(|id| p.count_item(id)), [1, 1, 0, 0, 0]);
        assert!(wear(&set, &mut p, &mut o, rule, None).is_empty(), "on already: nothing moves");
        assert_eq!(p.count_item("axe"), 1);
    }

    #[test]
    fn what_is_not_there_is_named_and_the_rest_goes_on() {
        let set = SavedSet { name: "Guard".into(), wears: [("head", "helmet"), ("grip_r", "sword"), ("chest", "gone_from_the_game")].map(|(a, b)| (a.to_string(), b.to_string())).into() };
        let (mut p, mut o) = (pack(&["sword"]), Outfit::default());
        assert_eq!(wear(&set, &mut p, &mut o, rule, None), [("gone_from_the_game".to_string(), None), ("helmet".to_string(), Some(NotOn::NotThere))]);
        assert_eq!(o.equipped.get("grip_r").map(String::as_str), Some("sword"));
    }

    #[test]
    fn a_name_is_kept_once_and_there_is_an_end_to_them() {
        let of = |name: &str, id: &str| SavedSet { name: name.into(), wears: [("head".to_string(), id.to_string())].into() };
        let mut sets = vec![of("Guard", "hat")];
        assert!(keep(&mut sets, of("guard", "helmet")));
        assert_eq!(sets, [of("guard", "helmet")], "in the place of the one of its name");
        (1..MOST).for_each(|i| assert!(keep(&mut sets, of(&i.to_string(), "hat"))));
        assert!(!keep(&mut sets, of("one more", "hat")) && sets.len() == MOST);
    }
}

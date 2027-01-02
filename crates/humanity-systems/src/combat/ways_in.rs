//! WAYS IN (2027-01-02; docs/design/combat-on-two-rings.md, piece B3): every street of the back
//! ring has several ways in (street, tram tunnel, below, lifts); the other side closes and opens
//! them. A street is never without a way in. The numbers are `data/combat/ways_in.ron`.
//!
//! This is not `data/attacks/ways_in.ron`, the doors an attack on the ship tries.
//! Nothing here hurts a person: Peaceful stays as it is today.

use serde::Deserialize;

use super::hold::Holds;

/// data/combat/ways_in.ron
pub const FILE: &str = "combat/ways_in.ron";
/// The data store's name for the rows in play.
pub const KEY: &str = "combat_ways_in";

/// Who closes and opens a way: people or aliens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    People,
    Aliens,
}

/// One kind of way in, a row of ways_in.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kind {
    pub id: String,
    pub count: u16,
}

/// The numbers of ways_in.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaysIn {
    pub ring: u8,
    pub streets: u16,
    pub least_open: u16,
    pub several: u16,
    pub kinds: Vec<Kind>,
}

/// Which ways of each street stand open. Index 0 is street 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// open[street][kind] is how many of that kind still stand open.
    pub streets: Vec<Vec<u16>>,
}

impl WaysIn {
    pub fn from_ron(bytes: &[u8]) -> Result<WaysIn, String> {
        let w: WaysIn = ron::from_str(std::str::from_utf8(bytes).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        w.check()?;
        Ok(w)
    }

    pub fn load(data_dir: &std::path::Path) -> Result<WaysIn, String> {
        humanity_core::embedded_data::load_data_or_embedded(data_dir, FILE, WaysIn::from_ron)
    }

    fn check(&self) -> Result<(), String> {
        if self.ring != 2 {
            return Err("ways_in.ron: ring is 2, the back ring".into());
        }
        if self.streets == 0 {
            return Err("ways_in.ron: streets is at least one".into());
        }
        if self.least_open == 0 {
            return Err("ways_in.ron: least_open is at least one, so a street is never without a way in".into());
        }
        if self.several < 2 {
            return Err("ways_in.ron: several is at least two".into());
        }
        if self.kinds.is_empty() {
            return Err("ways_in.ron: kinds has at least one row".into());
        }
        let mut seen = std::collections::BTreeSet::new();
        let mut total = 0u16;
        for kind in &self.kinds {
            if kind.id.is_empty() {
                return Err("ways_in.ron: a kind has an id".into());
            }
            if !seen.insert(kind.id.as_str()) {
                return Err(format!("ways_in.ron: kind {} is listed twice", kind.id));
            }
            if kind.count == 0 {
                return Err(format!("ways_in.ron: kind {} has a count of at least one", kind.id));
            }
            total = total.saturating_add(kind.count);
        }
        if total < self.several {
            return Err("ways_in.ron: the kinds together are at least several".into());
        }
        if total < self.least_open {
            return Err("ways_in.ron: the kinds together are at least least_open".into());
        }
        Ok(())
    }

    fn kind_index(&self, id: &str) -> Option<usize> {
        self.kinds.iter().position(|k| k.id == id)
    }
}

/// How many ways this street has when every one stands open.
pub fn ways_of(rules: &WaysIn, street: u16) -> u16 {
    if street == 0 || street > rules.streets {
        return 0;
    }
    rules.kinds.iter().map(|k| k.count).sum()
}

/// The ways of this street that stand open now.
pub fn open_count(open: &Open, street: u16) -> u16 {
    let Some(row) = street.checked_sub(1).and_then(|i| open.streets.get(i as usize)) else {
        return 0;
    };
    row.iter().copied().sum()
}

/// Every way of every street open.
pub fn start(rules: &WaysIn) -> Open {
    let row: Vec<u16> = rules.kinds.iter().map(|k| k.count).collect();
    Open { streets: vec![row; rules.streets as usize] }
}

/// Who holds the street decides the other side. Neither: both sides may act.
pub fn other_side(who: Holds) -> Option<Side> {
    match who {
        Holds::People => Some(Side::Aliens),
        Holds::Aliens => Some(Side::People),
        Holds::Neither => None,
    }
}

fn may_act(who: Holds, by: Side) -> bool {
    match other_side(who) {
        Some(other) => other == by,
        None => true,
    }
}

fn street_row<'a>(rules: &WaysIn, open: &'a mut Open, street: u16) -> Result<&'a mut Vec<u16>, String> {
    if street == 0 || street > rules.streets {
        return Err(format!("street {street} is not a street of the ring"));
    }
    open.streets
        .get_mut((street - 1) as usize)
        .ok_or_else(|| format!("street {street} is not in play"))
}

/// The other side closes one way of this kind. Refused when it would leave fewer than least_open.
/// Ring 1: nobody closes a way.
pub fn close(rules: &WaysIn, open: &mut Open, ring: u8, street: u16, kind: &str, by: Side, who: Holds) -> Result<(), String> {
    if ring != rules.ring {
        return Err("ring 1: nobody closes a way".into());
    }
    if !may_act(who, by) {
        return Err("the holder does not close a way".into());
    }
    let i = rules.kind_index(kind).ok_or_else(|| format!("no way of kind {kind}"))?;
    if open_count(open, street) <= rules.least_open {
        return Err(format!("street {street}: the last way stays open"));
    }
    let row = street_row(rules, open, street)?;
    let slot = row.get_mut(i).ok_or_else(|| format!("street {street} has no {kind}"))?;
    if *slot == 0 {
        return Err(format!("street {street}: {kind} is already closed"));
    }
    *slot -= 1;
    Ok(())
}

/// The other side opens one closed way of this kind. Ring 1: nobody opens a way of the fight.
pub fn open_way(rules: &WaysIn, open: &mut Open, ring: u8, street: u16, kind: &str, by: Side, who: Holds) -> Result<(), String> {
    if ring != rules.ring {
        return Err("ring 1: nobody opens a way of the fight".into());
    }
    if !may_act(who, by) {
        return Err("the holder does not open a way".into());
    }
    let i = rules.kind_index(kind).ok_or_else(|| format!("no way of kind {kind}"))?;
    let full = rules.kinds[i].count;
    let row = street_row(rules, open, street)?;
    let slot = row.get_mut(i).ok_or_else(|| format!("street {street} has no {kind}"))?;
    if *slot >= full {
        return Err(format!("street {street}: {kind} already stands open"));
    }
    *slot += 1;
    Ok(())
}

#[cfg(test)]
#[path = "ways_in_tests.rs"]
mod tests;

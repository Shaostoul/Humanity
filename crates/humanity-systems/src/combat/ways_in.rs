//! WAYS IN (2027-01-02; docs/design/combat-on-two-rings.md, piece B3): every street of the back
//! ring has several ways in (street, tram tunnel, below, lifts); the other side closes and opens
//! them. A street is never without a way in from outside. The numbers are `data/combat/ways_in.ron`.
//!
//! A passage to the neighbour is a way, and not a way in from outside. The passage between two
//! streets is one thing with two ends: closing it closes it for both.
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
    /// True for tram, below and lift: a way in from outside. False for a passage to the neighbour.
    pub from_outside: bool,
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
    /// open[street][kind] is how many of that kind still stand open. The street kind is kept
    /// in step with `passages`.
    pub streets: Vec<Vec<u16>>,
    /// passages[i] is the passage between street i+1 and the next street; the last is 37 and 1.
    pub passages: Vec<bool>,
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
        if self.streets < 2 {
            return Err("ways_in.ron: streets is at least two, so a ring has neighbours".into());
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
        let mut outside = 0u16;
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
            if kind.id == "street" {
                if kind.from_outside {
                    return Err("ways_in.ron: a passage to the neighbour is not a way in from outside".into());
                }
                if kind.count != 2 {
                    return Err("ways_in.ron: street count is 2, the two neighbours on the ring".into());
                }
            }
            total = total.saturating_add(kind.count);
            if kind.from_outside {
                outside = outside.saturating_add(kind.count);
            }
        }
        if total < self.several {
            return Err("ways_in.ron: the kinds together are at least several".into());
        }
        if outside < self.least_open {
            return Err("ways_in.ron: the ways from outside are at least least_open".into());
        }
        Ok(())
    }

    fn kind_index(&self, id: &str) -> Option<usize> {
        self.kinds.iter().position(|k| k.id == id)
    }

    fn street_kind(&self) -> Option<usize> {
        self.kind_index("street")
    }
}

/// How many ways this street has when every one stands open.
pub fn ways_of(rules: &WaysIn, street: u16) -> u16 {
    if street == 0 || street > rules.streets {
        return 0;
    }
    rules.kinds.iter().map(|k| k.count).sum()
}

/// The ways of this street that stand open now, passages included.
pub fn open_count(open: &Open, street: u16) -> u16 {
    let Some(row) = street.checked_sub(1).and_then(|i| open.streets.get(i as usize)) else {
        return 0;
    };
    row.iter().copied().sum()
}

/// Ways of this street that come from outside, not from the neighbour.
pub fn open_from_outside(rules: &WaysIn, open: &Open, street: u16) -> u16 {
    let Some(row) = street.checked_sub(1).and_then(|i| open.streets.get(i as usize)) else {
        return 0;
    };
    rules.kinds.iter().enumerate().filter(|(_, k)| k.from_outside).map(|(i, _)| row.get(i).copied().unwrap_or(0)).sum()
}

/// Every way of every street open.
pub fn start(rules: &WaysIn) -> Open {
    let row: Vec<u16> = rules.kinds.iter().map(|k| k.count).collect();
    Open {
        streets: vec![row; rules.streets as usize],
        passages: vec![true; rules.streets as usize],
    }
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

fn next_street(rules: &WaysIn, street: u16) -> u16 {
    if street == rules.streets { 1 } else { street + 1 }
}

/// The passage index between two neighbouring streets, or None if they are not neighbours.
fn passage_index(rules: &WaysIn, a: u16, b: u16) -> Option<usize> {
    if a == 0 || b == 0 || a > rules.streets || b > rules.streets || a == b {
        return None;
    }
    if next_street(rules, a) == b {
        Some((a - 1) as usize)
    } else if next_street(rules, b) == a {
        Some((b - 1) as usize)
    } else {
        None
    }
}

fn set_street_passages(rules: &WaysIn, open: &mut Open, street: u16) {
    let Some(kind) = rules.street_kind() else { return };
    let prev = if street == 1 { rules.streets } else { street - 1 };
    let next = next_street(rules, street);
    let mut n = 0u16;
    if passage_index(rules, street, prev).and_then(|i| open.passages.get(i).copied()).unwrap_or(false) {
        n += 1;
    }
    if passage_index(rules, street, next).and_then(|i| open.passages.get(i).copied()).unwrap_or(false) {
        n += 1;
    }
    if let Some(row) = open.streets.get_mut((street - 1) as usize) {
        if let Some(slot) = row.get_mut(kind) {
            *slot = n;
        }
    }
}

/// The other side closes one way of this kind from outside. Refused when it would leave fewer
/// than least_open ways from outside. A passage is closed with [`close_passage`].
/// Ring 1: nobody closes a way.
pub fn close(rules: &WaysIn, open: &mut Open, ring: u8, street: u16, kind: &str, by: Side, who: Holds) -> Result<(), String> {
    if ring != rules.ring {
        return Err("ring 1: nobody closes a way".into());
    }
    if !may_act(who, by) {
        return Err("the holder does not close a way".into());
    }
    let i = rules.kind_index(kind).ok_or_else(|| format!("no way of kind {kind}"))?;
    if !rules.kinds[i].from_outside {
        return Err("a passage to the neighbour is closed as a passage".into());
    }
    if open_from_outside(rules, open, street) <= rules.least_open {
        return Err(format!("street {street}: the last way from outside stays open"));
    }
    let row = street_row(rules, open, street)?;
    let slot = row.get_mut(i).ok_or_else(|| format!("street {street} has no {kind}"))?;
    if *slot == 0 {
        return Err(format!("street {street}: {kind} is already closed"));
    }
    *slot -= 1;
    Ok(())
}

/// The other side opens one closed way of this kind from outside. Ring 1: nobody opens a way of the fight.
pub fn open_way(rules: &WaysIn, open: &mut Open, ring: u8, street: u16, kind: &str, by: Side, who: Holds) -> Result<(), String> {
    if ring != rules.ring {
        return Err("ring 1: nobody opens a way of the fight".into());
    }
    if !may_act(who, by) {
        return Err("the holder does not open a way".into());
    }
    let i = rules.kind_index(kind).ok_or_else(|| format!("no way of kind {kind}"))?;
    if !rules.kinds[i].from_outside {
        return Err("a passage to the neighbour is opened as a passage".into());
    }
    let full = rules.kinds[i].count;
    let row = street_row(rules, open, street)?;
    let slot = row.get_mut(i).ok_or_else(|| format!("street {street} has no {kind}"))?;
    if *slot >= full {
        return Err(format!("street {street}: {kind} already stands open"));
    }
    *slot += 1;
    Ok(())
}

/// Close the passage between this street and a neighbour. Both ends close together.
pub fn close_passage(rules: &WaysIn, open: &mut Open, ring: u8, street: u16, neighbour: u16, by: Side, who: Holds) -> Result<(), String> {
    if ring != rules.ring {
        return Err("ring 1: nobody closes a way".into());
    }
    if !may_act(who, by) {
        return Err("the holder does not close a way".into());
    }
    let i = passage_index(rules, street, neighbour).ok_or_else(|| format!("street {street} and street {neighbour} are not neighbours"))?;
    let open_now = *open.passages.get(i).ok_or_else(|| "that passage is not on the ring".to_string())?;
    if !open_now {
        return Err(format!("the passage between street {street} and street {neighbour} is already closed"));
    }
    open.passages[i] = false;
    set_street_passages(rules, open, street);
    set_street_passages(rules, open, neighbour);
    Ok(())
}

/// Open the passage between this street and a neighbour. Both ends open together.
pub fn open_passage(rules: &WaysIn, open: &mut Open, ring: u8, street: u16, neighbour: u16, by: Side, who: Holds) -> Result<(), String> {
    if ring != rules.ring {
        return Err("ring 1: nobody opens a way of the fight".into());
    }
    if !may_act(who, by) {
        return Err("the holder does not open a way".into());
    }
    let i = passage_index(rules, street, neighbour).ok_or_else(|| format!("street {street} and street {neighbour} are not neighbours"))?;
    let open_now = *open.passages.get(i).ok_or_else(|| "that passage is not on the ring".to_string())?;
    if open_now {
        return Err(format!("the passage between street {street} and street {neighbour} already stands open"));
    }
    open.passages[i] = true;
    set_street_passages(rules, open, street);
    set_street_passages(rules, open, neighbour);
    Ok(())
}

#[cfg(test)]
#[path = "ways_in_tests.rs"]
mod tests;

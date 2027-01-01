//! WHETHER THE WAYS FIT TOGETHER (docs/design/ship-network.md section 2.5): what `Ways::load` asks of the three files before
//! a ship is made from them, so somebody who edits one hears what is wrong with it, in words.

use super::kinds::{Kind, KINDS_FILE};
use super::lay::{At, RING_FILE};
use super::meets::{Meet, MEETS_FILE};
use super::{Ways, AVENUE, STREET, TOWN_AVENUE, TRAM};

impl Ways {
    pub(super) fn check(&self) -> Result<(), String> {
        // Every row lays a kind there is, and the kinds the ring cannot do without are laid.
        for l in &self.ring.lay {
            if self.kinds.get(&l.kind).is_none() {
                return Err(format!("{RING_FILE}: lays '{}', which {KINDS_FILE} has no kind of", l.kind));
            }
        }
        for id in [STREET, TOWN_AVENUE, AVENUE] {
            if self.laid(id).is_none() {
                return Err(format!("{RING_FILE}: lays no '{id}', and no home is reached without it"));
            }
        }
        if let Some((l, k)) = self.laid(TRAM) {
            if k.tram.is_none() {
                return Err(format!("{KINDS_FILE}: {TRAM}: `tram` must say how its cars run"));
            }
            if !matches!(l.at, At::EveryBlock { .. }) {
                return Err(format!("{RING_FILE}: {TRAM} lies under every so many blocks (EveryBlock): its stops stand in the towns beside them"));
            }
        }
        // Where two of them cross, a rule says what happens, and it can.
        let laid: Vec<(At, &Kind)> = self.ring.lay.iter().filter_map(|l| Some((l.at, self.kinds.get(&l.kind)?))).collect();
        for (i, (at_a, a)) in laid.iter().enumerate() {
            for (at_b, b) in &laid[..i] {
                if at_a.goes_round() == at_b.goes_round() {
                    continue;
                }
                let both = format!("{} and {} cross", b.id, a.id);
                match self.meets.of(a, b) {
                    None => return Err(format!("{MEETS_FILE}: {both}, and no row says what happens there")),
                    Some(Meet::Level | Meet::Clock) if a.level != b.level => return Err(format!("{MEETS_FILE}: {both} on two levels: they can only be Apart")),
                    Some(Meet::Apart) if a.level == b.level => return Err(format!("{MEETS_FILE}: {both} on one level: they cannot be Apart")),
                    Some(Meet::Level) if a.goes_first == b.goes_first => return Err(format!("{KINDS_FILE}: {both} on one floor and both have `goes_first` {}: one must go first", a.goes_first)),
                    Some(_) => {}
                }
            }
        }
        Ok(())
    }
}

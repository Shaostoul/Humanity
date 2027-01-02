//! A PLACE HELD OR LOST (2027-01-01; docs/design/combat-on-two-rings.md, piece B2): who holds a
//! street and a town, by how many stand there and for how long. It goes back slowly when nobody
//! does, and never so far that few people have nothing to do. The numbers are `data/combat/hold.ron`.
//!
//! Hold of a street is 0 (lost) to 1 (held). Tests drive it with made-up crowds, hour by hour.
//! Nothing here hurts a person: Peaceful stays as it is today.

use serde::Deserialize;

/// data/combat/hold.ron
pub const FILE: &str = "combat/hold.ron";
/// The data store's name for the rows in play.
pub const KEY: &str = "combat_hold";

/// Who holds a street or a town.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holds {
    People,
    Aliens,
    /// Neither: the hold sits between lost and held.
    Neither,
}

/// How many stand on a street. Made-up crowds in the tests; later, bodies on that street.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crowd {
    pub people: u32,
    pub aliens: u32,
}

/// The numbers of hold.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hold {
    pub start_ring1: f64,
    pub start_ring2: f64,
    pub held_at: f64,
    pub lost_at: f64,
    pub take_per_person_hour: f64,
    pub most_count: u32,
    pub lose_per_alien_hour: f64,
    pub back_per_hour: f64,
    pub floor: f64,
    pub few: u32,
    pub town_held_share: f64,
    pub streets: u16,
    pub towns: u8,
    pub first_ring: u8,
    pub first_town: u8,
}

/// One hour of a street: the hold after that hour, and who holds it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hour {
    pub hour: u32,
    pub hold: f64,
    pub who: Holds,
}

impl Hold {
    pub fn from_ron(bytes: &[u8]) -> Result<Hold, String> {
        let h: Hold = ron::from_str(std::str::from_utf8(bytes).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        h.check()?;
        Ok(h)
    }

    pub fn load(data_dir: &std::path::Path) -> Result<Hold, String> {
        humanity_core::embedded_data::load_data_or_embedded(data_dir, FILE, Hold::from_ron)
    }

    fn check(&self) -> Result<(), String> {
        let unit = |n: f64, name: &str| {
            if n.is_finite() && (0.0..=1.0).contains(&n) {
                Ok(())
            } else {
                Err(format!("hold.ron: {name} is from 0 to 1"))
            }
        };
        unit(self.start_ring1, "start_ring1")?;
        unit(self.start_ring2, "start_ring2")?;
        unit(self.held_at, "held_at")?;
        unit(self.lost_at, "lost_at")?;
        unit(self.floor, "floor")?;
        unit(self.town_held_share, "town_held_share")?;
        if self.lost_at >= self.held_at {
            return Err("hold.ron: lost_at is below held_at".into());
        }
        if self.floor > self.lost_at {
            return Err("hold.ron: floor is at or below lost_at, so going back can lose the street".into());
        }
        if !(self.take_per_person_hour.is_finite() && self.take_per_person_hour > 0.0) {
            return Err("hold.ron: take_per_person_hour is a rate".into());
        }
        if self.most_count == 0 {
            return Err("hold.ron: most_count is at least one person".into());
        }
        if self.most_count < self.few {
            return Err("hold.ron: most_count is at least few, so a few still count in full".into());
        }
        if !(self.lose_per_alien_hour.is_finite() && self.lose_per_alien_hour > 0.0) {
            return Err("hold.ron: lose_per_alien_hour is a rate".into());
        }
        if !(self.back_per_hour.is_finite() && self.back_per_hour > 0.0) {
            return Err("hold.ron: back_per_hour is a rate".into());
        }
        if self.few == 0 {
            return Err("hold.ron: few is at least one person".into());
        }
        if self.streets == 0 || self.towns == 0 {
            return Err("hold.ron: streets and towns are at least one".into());
        }
        if self.first_ring != 1 && self.first_ring != 2 {
            return Err("hold.ron: first_ring is 1 or 2".into());
        }
        if self.first_town == 0 || self.first_town > self.towns {
            return Err("hold.ron: first_town is a town of the ring".into());
        }
        Ok(())
    }

    /// The hold a street of this ring starts at.
    pub fn start(&self, ring: u8) -> f64 {
        if ring == 2 { self.start_ring2 } else { self.start_ring1 }
    }
}

/// Who holds a street at this hold.
pub fn who(rules: &Hold, hold: f64) -> Holds {
    if hold >= rules.held_at {
        Holds::People
    } else if hold <= rules.lost_at {
        Holds::Aliens
    } else {
        Holds::Neither
    }
}

/// The hold after `hours` with this crowd standing there, on this ring.
pub fn after_hours(rules: &Hold, ring: u8, hold: f64, crowd: Crowd, hours: f64) -> f64 {
    if !(hours.is_finite() && hours > 0.0) {
        return hold.clamp(0.0, 1.0);
    }
    let mut next = hold;
    if crowd.people > crowd.aliens {
        let extra = (crowd.people - crowd.aliens).min(rules.most_count) as f64;
        next += rules.take_per_person_hour * extra * hours;
    } else if crowd.aliens > crowd.people {
        let extra = (crowd.aliens - crowd.people).min(rules.most_count) as f64;
        next -= rules.lose_per_alien_hour * extra * hours;
    } else if crowd.people == 0 {
        // Nobody stands there: it goes back toward the ring's own start, and never past
        // the floor. Ring 1 starts held, so an empty street stays held. Ring 2 falls to
        // the floor once people have raised it; a street still at the start stays there.
        let start = rules.start(ring);
        if start >= rules.held_at {
            if next < start {
                next = (next + rules.back_per_hour * hours).min(start);
            } else {
                next = start;
            }
        } else if next > rules.floor {
            next = (next - rules.back_per_hour * hours).max(rules.floor);
        }
    }
    next.clamp(0.0, 1.0)
}

/// The hold and who holds it after each whole hour, from hour 1 through `hours`.
pub fn hour_by_hour(rules: &Hold, ring: u8, hold: f64, crowd: Crowd, hours: u32) -> Vec<Hour> {
    let mut now = hold;
    let mut out = Vec::with_capacity(hours as usize);
    for hour in 1..=hours {
        now = after_hours(rules, ring, now, crowd, 1.0);
        out.push(Hour { hour, hold: now, who: who(rules, now) });
    }
    out
}

/// Who holds a town, from the hold of each of its streets.
pub fn town_who(rules: &Hold, streets: &[f64]) -> Holds {
    if streets.is_empty() {
        return Holds::Neither;
    }
    let need = streets_to_hold(rules) as usize;
    let held = streets.iter().filter(|&&h| who(rules, h) == Holds::People).count();
    let lost = streets.iter().filter(|&&h| who(rules, h) == Holds::Aliens).count();
    if held >= need {
        Holds::People
    } else if lost >= need {
        Holds::Aliens
    } else {
        Holds::Neither
    }
}

/// Streets a town needs held, from the share and the street count.
pub fn streets_to_hold(rules: &Hold) -> u16 {
    let n = (f64::from(rules.streets) * rules.town_held_share).ceil() as u16;
    n.max(1).min(rules.streets)
}

#[cfg(test)]
#[path = "hold_tests.rs"]
mod tests;

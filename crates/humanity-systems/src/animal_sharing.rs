//! Which farm animals may share a house or a field (2026-12-22; docs/design/ship-animals.md section 2, rung 1).
//!
//! data/livestock/sharing.ron says it, a row for every pair, and a pair it does not name is kept apart. The
//! herd put in a home (data/entities/livestock.ron, `spawn_herd`) obeys it: of two kinds that may not share
//! a place the first keeps it, and the person is told why the second was left out. The worms it names are
//! what the ring's pasture walks away from (`ship_herds`).

use humanity_core::hot_reload::data_store::DataStore;
use serde::Deserialize;

use crate::livestock::{HerdPlace, LivestockPlacement};
use crate::words;

pub const SHARING_FILE: &str = "livestock/sharing.ron";
/// DataStore key of the table (`Sharing`), put there with the registries.
pub const DATA_KEY: &str = "animal_sharing";

/// Whether two kinds may share; the file's top says what each means.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum May {
    Yes,
    If,
    NoGain,
    No,
    Never,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pair {
    pub a: String,
    pub b: String,
    pub building: May,
    pub together: May,
    pub in_turn: May,
    /// The reason's key under `animals.share.`.
    pub why: String,
}

/// Kinds that share worms: how long they may stay on a piece of ground, and how long it then rests from them.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Worms {
    pub kinds: Vec<String>,
    pub stay_days: f64,
    pub rest_days: f64,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sharing {
    pub pairs: Vec<Pair>,
    pub worms: Vec<Worms>,
}

impl Sharing {
    pub fn parse(text: &str) -> Result<Self, String> {
        let d: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        for (i, p) in d.pairs.iter().enumerate() {
            if p.a == p.b || d.pairs[..i].iter().any(|q| q.is(&p.a, &p.b)) {
                return Err(format!("{} and {}: a pair is two kinds, and has one row", p.a, p.b));
            }
        }
        if let Some(w) = d.worms.iter().find(|w| !(w.stay_days > 0.0 && w.rest_days >= 0.0)) {
            return Err(format!("worms of {:?}: stay_days must be above 0 and rest_days not below", w.kinds));
        }
        Ok(d)
    }

    pub fn pair(&self, a: &str, b: &str) -> Option<&Pair> {
        self.pairs.iter().find(|p| p.is(a, b))
    }

    /// Why `a` and `b` may not both be kept at `place`, as the key of the reason; None when they may. A room
    /// is a house, with one air; anything else is open ground.
    pub fn apart(&self, a: &str, b: &str, place: &HerdPlace) -> Option<String> {
        if a == b {
            return None;
        }
        let Some(p) = self.pair(a, b) else { return Some("animals.share.not_written".to_string()) };
        let may = match place {
            HerdPlace::Room(_) => p.building,
            HerdPlace::Machine(_) => p.together,
        };
        (may == May::No).then(|| format!("animals.share.{}", p.why))
    }

    /// The first of `earlier` rows whose animals `row`'s may not join, and why.
    pub fn in_the_way<'a>(&self, row: &LivestockPlacement, earlier: impl IntoIterator<Item = &'a LivestockPlacement>) -> Option<(&'a LivestockPlacement, String)> {
        earlier.into_iter().filter(|e| e.at == row.at && e.count > 0).find_map(|e| Some((e, self.apart(&row.creature, &e.creature, &row.at)?)))
    }
}

impl Pair {
    fn is(&self, a: &str, b: &str) -> bool {
        (self.a == a && self.b == b) || (self.a == b && self.b == a)
    }
}

/// What a person is told when `newcomer` was left out for `other`, both by their names.
pub fn left_out(newcomer: &str, other: &str, why: &str) -> String {
    words::tf("animals.share.left_out", &[("newcomer", &newcomer), ("other", &other), ("why", &words::t_dyn(why))])
}

/// Tell them, where anybody is listening.
pub fn say_left_out(data: &DataStore, newcomer: &str, other: &str, why: &str) {
    if let Some(Ok(mut n)) = data.get::<std::sync::Mutex<Vec<String>>>(crate::notices::WORLD).map(|m| m.lock()) {
        n.push(left_out(newcomer, other, why));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> Sharing {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(SHARING_FILE);
        Sharing::parse(&std::fs::read_to_string(path).expect(SHARING_FILE)).expect(SHARING_FILE)
    }

    fn row(creature: &str, at: HerdPlace) -> LivestockPlacement {
        LivestockPlacement { creature: creature.to_string(), count: 2, at, spread: 1.0, tint: (1.0, 1.0, 1.0) }
    }

    fn coop() -> HerdPlace {
        HerdPlace::Room("room-coop".into())
    }

    fn field() -> HerdPlace {
        HerdPlace::Machine("tuber_field_1".into())
    }

    /// EVERY PAIR OF THE ELEVEN KINDS HAS A ROW, 55 of them, each with a reason in words, and every kind but
    /// the turkey is one of the game's animals.
    #[test]
    fn every_pair_is_written_and_says_why() {
        let s = shipped();
        let kinds: std::collections::BTreeSet<&str> = s.pairs.iter().flat_map(|p| [p.a.as_str(), p.b.as_str()]).collect();
        assert_eq!((s.pairs.len(), kinds.len()), (55, 11), "{kinds:?}");
        for (i, a) in kinds.iter().enumerate() {
            for b in kinds.iter().skip(i + 1) {
                assert!(s.pair(a, b).is_some() && s.pair(b, a) == s.pair(a, b), "{a} and {b}");
            }
        }
        for p in &s.pairs {
            assert!(words::known(&format!("animals.share.{}", p.why)).is_some(), "{} and {}: no words for '{}'", p.a, p.b, p.why);
        }
        let creatures = std::fs::read(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/creatures.csv")).unwrap();
        let game = crate::livestock::CreatureRegistry::from_csv(&creatures).expect("creatures.csv");
        let missing: Vec<&&str> = kinds.iter().filter(|k| game.get(k).is_none()).collect();
        assert_eq!(missing, [&"turkey"]);
        assert!(s.worms.iter().flat_map(|w| &w.kinds).all(|k| kinds.contains(k.as_str())));
    }

    /// The operator's question, answered by the table: chickens and turkeys never, in no way; pigs with no
    /// other land animal; sheep, goats, cows and horses together on grass, and each in a house of its own
    /// but the sheep and goats.
    #[test]
    fn the_answers_the_plan_gives() {
        let s = shipped();
        let p = s.pair("turkey", "chicken").unwrap();
        assert_eq!((p.building, p.together, p.in_turn), (May::No, May::No, May::No));
        for other in ["sheep", "goat", "cow", "horse", "chicken", "duck", "turkey", "rabbit"] {
            assert!(s.apart("pig", other, &coop()).is_some() && s.apart("pig", other, &field()).is_some(), "a pig with {other}");
        }
        let grazers = ["sheep", "goat", "cow", "horse"];
        for (i, a) in grazers.iter().enumerate() {
            for b in &grazers[i + 1..] {
                assert_eq!(s.apart(a, b, &field()), None, "{a} and {b} on grass");
                assert_eq!(s.apart(a, b, &coop()).is_none(), (*a, *b) == ("sheep", "goat"), "{a} and {b} in one house");
            }
        }
    }

    /// A PAIR NOBODY WROTE IS KEPT APART, everywhere; two of one kind never are. Seen red 2026-12-22 with a
    /// missing row read as a yes: "left: None, right: Some("animals.share.not_written")".
    #[test]
    fn an_unwritten_pair_is_kept_apart() {
        let s = shipped();
        for place in [coop(), field()] {
            assert_eq!(s.apart("sheep", "their_beast", &place).as_deref(), Some("animals.share.not_written"));
            assert_eq!(s.apart("their_beast", "their_beast", &place), None);
        }
        let turkeys = row("turkey", coop());
        let (hens, goats) = (row("chicken", coop()), row("goat", field()));
        let (other, why) = s.in_the_way(&turkeys, [&goats, &hens]).expect("hens live there");
        assert_eq!((other.creature.as_str(), why.as_str()), ("chicken", "animals.share.blackhead"));
        assert!(s.in_the_way(&row("turkey", HerdPlace::Room("room-barn".into())), [&goats, &hens]).is_none(), "in a house of their own they may");
        let said = left_out("Turkey", "chicken", &why);
        assert!(said.contains("Turkey") && said.contains("blackhead") && !said.contains("{{"), "{said}");
    }

    /// One row a pair, whichever way round, and no pair of one kind with itself.
    #[test]
    fn a_pair_written_twice_is_refused() {
        let r = |a: &str, b: &str| format!("(a: \"{a}\", b: \"{b}\", building: No, together: If, in_turn: Yes, why: \"x\"),");
        let file = |rows: String| Sharing::parse(&format!("(pairs: [{rows}], worms: [])"));
        assert!(file(r("a", "b")).is_ok());
        assert!(file(r("a", "b") + &r("b", "a")).is_err() && file(r("a", "a")).is_err());
    }
}

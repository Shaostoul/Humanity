//! The gene vault: how each kind of life in the game is kept asleep, and what it needs to live again
//! (2026-12-22; docs/design/gene-vault.md, rung 2).
//!
//! data/ship/gene_vault.ron says it by groups; which kinds are inside comes from the game's own plants
//! and creatures, so every one has an answer, a modder's too. Nothing here runs each tick, and nothing is
//! sent: what a vault has lost or given back is the later rungs'.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

pub const VAULT_FILE: &str = "ship/gene_vault.ron";
/// DataStore key of the table (`GeneVault`), put there with the registries.
pub const DATA_KEY: &str = "gene_vault";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum Store {
    Seeds,
    Cells,
}

/// What must be there for a sample to live again; the file's top says what each means.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Need {
    Ground,
    Medium,
    Laboratory,
    Food,
    Mother,
    HostHen,
    EggsOfItsKind,
}

/// Whether real people do it today.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Today {
    Routine,
    Some,
    Few,
    NotYet,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Way {
    pub id: String,
    pub store: Store,
    pub needs: Vec<Need>,
    pub today: Today,
}

/// Which way each kind of one file is kept.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sorting {
    pub otherwise: String,
    pub ways: BTreeMap<String, Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NotAlive {
    pub types: Vec<String>,
    pub ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeneVault {
    pub each_ring: u32,
    pub each_disc: u32,
    pub named_kinds: u64,
    pub kinds_at_start: u64,
    /// How cold each is, C.
    pub stores: BTreeMap<Store, f64>,
    pub ways: Vec<Way>,
    pub plants: Sorting,
    pub creatures: Sorting,
    pub not_of_earth: Vec<String>,
    pub not_alive: NotAlive,
}

/// Where a kind stands with the vault.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kept<'a> {
    /// Asleep in the vault, this way.
    Asleep(&'a Way),
    /// Not Earth's: kept apart, in a store of its own.
    NotOfEarth,
    /// Nothing to keep.
    NotAlive,
}

impl GeneVault {
    pub fn parse(text: &str) -> Result<Self, String> {
        let d: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if d.kinds_at_start > d.named_kinds || d.each_ring + d.each_disc == 0 {
            return Err("there must be a vault, holding at the start no more kinds than have a name".into());
        }
        for w in &d.ways {
            if w.needs.is_empty() || !d.stores.contains_key(&w.store) || d.ways.iter().filter(|x| x.id == w.id).count() > 1 {
                return Err(format!("way '{}': it needs an id of its own, one of the stores, and something to live again by", w.id));
            }
        }
        for s in [&d.plants, &d.creatures] {
            if let Some(id) = s.ways.keys().chain([&s.otherwise]).find(|id| d.way(id).is_none()) {
                return Err(format!("'{id}' is not one of the ways"));
            }
            let mut seen = std::collections::BTreeSet::new();
            if let Some(kind) = s.ways.values().flatten().find(|k| !seen.insert(k.as_str())) {
                return Err(format!("'{kind}' is kept two ways"));
            }
        }
        Ok(d)
    }

    pub fn load(data_dir: &Path) -> Result<Self, String> {
        humanity_core::embedded_data::load_text_or_embedded(data_dir, VAULT_FILE, Self::parse)
    }

    fn way(&self, id: &str) -> Option<&Way> {
        self.ways.iter().find(|w| w.id == id)
    }

    /// How a plant of data/plants.csv is kept, by its id and its `type`.
    pub fn plant(&self, id: &str, kind: &str) -> Kept<'_> {
        self.kept(&self.plants, id, kind)
    }

    /// How a creature of data/creatures.csv is kept, by its id and its `type`.
    pub fn creature(&self, id: &str, kind: &str) -> Kept<'_> {
        self.kept(&self.creatures, id, kind)
    }

    fn kept(&self, sorting: &Sorting, id: &str, kind: &str) -> Kept<'_> {
        if self.not_of_earth.iter().any(|t| t == kind) {
            return Kept::NotOfEarth;
        }
        if self.not_alive.types.iter().any(|t| t == kind) || self.not_alive.ids.iter().any(|i| i == id) {
            return Kept::NotAlive;
        }
        let way = sorting.ways.iter().find(|(_, kinds)| kinds.iter().any(|k| k == id)).map_or(&sorting.otherwise, |(way, _)| way);
        // `parse` has seen that every way a kind can be kept has a row.
        self.way(way).map_or(Kept::NotAlive, Kept::Asleep)
    }

    /// The vaults on a ship of `rings` rings and `discs` discs.
    pub fn vaults(&self, rings: u32, discs: u32) -> u32 {
        self.each_ring * rings + self.each_disc * discs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data_dir() -> std::path::PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    fn text() -> String {
        std::fs::read_to_string(data_dir().join(VAULT_FILE)).expect(VAULT_FILE)
    }

    /// (id, type) of every row of a CSV in data/.
    fn rows(file: &str) -> Vec<(String, String)> {
        let text = std::fs::read_to_string(data_dir().join(file)).expect(file);
        let lines: Vec<&str> = text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).collect();
        let head: Vec<&str> = lines[0].split(',').collect();
        let col = |name: &str| head.iter().position(|h| *h == name).unwrap_or_else(|| panic!("{file} has no {name}"));
        let (id, kind) = (col("id"), col("type"));
        lines[1..]
            .iter()
            .map(|l| {
                let c: Vec<&str> = l.split(',').collect();
                (c[id].to_string(), c[kind].to_string())
            })
            .collect()
    }

    /// EVERY PLANT AND ANIMAL IN THE GAME HAS AN ANSWER, and every id the vault names is one of the game's.
    /// Each animal of Earth is named, so none is left to the `otherwise` row by forgetting it. Seen red
    /// 2026-12-22 with the bee taken out of its row: "the
    /// vault does not say how 'bee' is kept".
    #[test]
    fn every_kind_in_the_game_has_an_answer() {
        let v = GeneVault::parse(&text()).expect(VAULT_FILE);
        let (plants, creatures) = (rows("plants.csv"), rows("creatures.csv"));
        assert!(plants.len() > 150 && creatures.len() > 80, "{} and {}", plants.len(), creatures.len());
        for (what, sorting, rows) in [("plants.csv", &v.plants, &plants), ("creatures.csv", &v.creatures, &creatures)] {
            for id in sorting.ways.values().flatten() {
                assert!(rows.iter().any(|(r, _)| r == id), "{what} has no '{id}'");
            }
        }
        let named = |id: &str| v.creatures.ways.values().flatten().any(|k| k == id);
        let mut asleep = 0;
        for (id, kind) in &creatures {
            match v.creature(id, kind) {
                Kept::Asleep(_) => {
                    asleep += 1;
                    assert!(named(id), "the vault does not say how '{id}' is kept");
                }
                Kept::NotOfEarth => assert!(!named(id) && kind != "animal", "{id}"),
                Kept::NotAlive => assert!(kind == "mineral" || id == "fallen_log", "{id}"),
            }
        }
        let grown = plants.iter().filter(|(id, kind)| matches!(v.plant(id, kind), Kept::Asleep(_))).count();
        println!("{grown} of {} plants and {asleep} of {} creatures asleep in the vault", plants.len(), creatures.len());
        assert_eq!(plants.len() - grown, plants.iter().filter(|(_, kind)| kind == "alien").count());
    }

    /// The table of the plan's section 2: a seed needs ground, a sheep a mother, a hen another hen, a salmon
    /// eggs; no reptile has been brought back; nothing alien is in with Earth's; five vaults in all.
    #[test]
    fn the_answers_are_the_plans() {
        let v = GeneVault::parse(&text()).unwrap();
        let needs = |k: Kept| match k {
            Kept::Asleep(w) => (w.store, w.needs.clone(), w.today),
            other => panic!("{other:?}"),
        };
        assert_eq!(needs(v.plant("wheat", "grain")), (Store::Seeds, vec![Need::Ground], Today::Routine));
        assert_eq!(needs(v.plant("mango", "fruit")).0, Store::Cells, "its seed dies when dried");
        assert_eq!(needs(v.creature("sheep", "animal")).1, [Need::Mother]);
        assert_eq!(needs(v.creature("chicken", "animal")).1, [Need::HostHen]);
        assert_eq!(needs(v.creature("salmon", "animal")).1, [Need::EggsOfItsKind]);
        assert_eq!(needs(v.creature("sea_turtle", "animal")).2, Today::NotYet);
        assert_eq!((v.creature("hive_drone", "alien"), v.plant("plasma_vine", "alien")), (Kept::NotOfEarth, Kept::NotOfEarth));
        assert_eq!(needs(v.creature("a_modders_newt", "animal")).2, Today::NotYet, "an animal nobody has sorted has a place too");
        assert_eq!((v.vaults(2, 1), v.kinds_at_start), (5, 100_000));
    }

    /// A file that would leave a kind without an answer is refused.
    #[test]
    fn a_bad_vault_file_is_refused() {
        let shipped = text();
        for (was, now) in [
            ("otherwise: \"dry_seed\"", "otherwise: \"wishes\""),
            ("\"garlic\",", "\"garlic\", \"oak\","),
            ("kinds_at_start: 100000", "kinds_at_start: 9000000"),
            ("(id: \"mammal\", store: Cells, needs: [Mother]", "(id: \"mammal\", store: Cells, needs: []"),
        ] {
            assert!(shipped.contains(was) && GeneVault::parse(&shipped.replacen(was, now, 1)).is_err(), "{now} read");
        }
    }
}

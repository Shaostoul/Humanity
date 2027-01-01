//! Everything in the shared world, by its number: its PEOPLE, and apart from them its THINGS (the crew, the food stores, what
//! stands in its rooms).
//!
//! WHY APART (2027-01-01, docs/design/flood-defense.md section 26). They were one list. On a ship with its usual 200 or so things that is
//! no matter, but with 3,200 people aboard whoever looked for one of the crew, or for one person by their key, went past all the others, and the world
//! stood still meanwhile: its clock does so twenty times a second. A ship has homes for 32,010. So the things are a list of their
//! own, which does not grow with who is aboard, and a person is found by their key at once.

use std::collections::hash_map::{self, HashMap};
use std::iter::Chain;
use std::ops::Index;

use super::game_state::GameEntity;
use crate::relay::by_key::ByKey;

/// What a person's entry says it is.
pub const PLAYER: &str = "player";

#[derive(Debug, Default)]
pub struct Entities {
    people: HashMap<u64, GameEntity>,
    things: HashMap<u64, GameEntity>,
    /// Each person's number, by their key.
    by_key: ByKey<String, u64>,
}

impl Entities {
    /// Everybody in the world.
    pub fn people(&self) -> &HashMap<u64, GameEntity> {
        &self.people
    }

    /// All that is no person: what there is however many people are aboard.
    pub fn things(&self) -> &HashMap<u64, GameEntity> {
        &self.things
    }

    /// The number of the person with `key`.
    pub fn person(&self, key: &str) -> Option<u64> {
        self.by_key.get(key).copied()
    }

    pub fn get(&self, id: &u64) -> Option<&GameEntity> {
        self.things.get(id).or_else(|| self.people.get(id))
    }

    /// To change it. (What it is, and a person's key, stay as they were put in.)
    pub fn get_mut(&mut self, id: &u64) -> Option<&mut GameEntity> {
        match self.things.get_mut(id) {
            Some(thing) => Some(thing),
            None => self.people.get_mut(id),
        }
    }

    pub fn contains_key(&self, id: &u64) -> bool {
        self.get(id).is_some()
    }

    pub fn insert(&mut self, id: u64, e: GameEntity) -> Option<GameEntity> {
        let was = self.remove(&id);
        if e.entity_type == PLAYER {
            if let Some(key) = &e.owner {
                self.by_key.insert(key.clone(), id);
            }
            self.people.insert(id, e);
        } else {
            self.things.insert(id, e);
        }
        was
    }

    pub fn remove(&mut self, id: &u64) -> Option<GameEntity> {
        let person = self.people.remove(id);
        if let Some(key) = person.as_ref().and_then(|e| e.owner.as_ref()).filter(|key| self.by_key.get(*key) == Some(id)) {
            self.by_key.remove(key);
        }
        person.or_else(|| self.things.remove(id))
    }

    pub fn len(&self) -> usize {
        self.things.len() + self.people.len()
    }

    pub fn iter(&self) -> Chain<hash_map::Iter<'_, u64, GameEntity>, hash_map::Iter<'_, u64, GameEntity>> {
        self.things.iter().chain(self.people.iter())
    }

    pub fn values(&self) -> impl Iterator<Item = &GameEntity> {
        self.iter().map(|(_, e)| e)
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&u64, &mut GameEntity)> {
        self.things.iter_mut().chain(self.people.iter_mut())
    }

    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut GameEntity> {
        self.iter_mut().map(|(_, e)| e)
    }
}

impl Index<&u64> for Entities {
    type Output = GameEntity;
    fn index(&self, id: &u64) -> &GameEntity {
        self.get(id).expect("an entity of this world")
    }
}

impl<'a> IntoIterator for &'a Entities {
    type Item = (&'a u64, &'a GameEntity);
    type IntoIter = Chain<hash_map::Iter<'a, u64, GameEntity>, hash_map::Iter<'a, u64, GameEntity>>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::super::game_state::GameWorld;
    use super::*;

    fn one(kind: &str, owner: Option<&str>) -> GameEntity {
        GameEntity { entity_type: kind.into(), position: [0.0; 3], rotation: [0.0, 0.0, 0.0, 1.0], owner: owner.map(String::from), components: serde_json::json!({}), last_update: 0.0 }
    }

    /// Seen red 2027-01-01 with an old figure's going taking the key of the new one along: nobody was found in place of 4.
    #[test]
    fn a_person_is_found_by_their_key_until_they_leave() {
        let mut all = Entities::default();
        all.insert(1, one("locker", Some("ada")));
        all.insert(2, one(PLAYER, Some("ada")));
        all.insert(3, one(PLAYER, Some("ben")));
        assert_eq!((all.person("ada"), all.person("ben"), all.person("eve")), (Some(2), Some(3), None), "what somebody owns is not them");
        assert_eq!((all.people().len(), all.things().len(), all.len(), all.iter().count()), (2, 1, 3, 3));
        // In again under a new number before the old figure went: the old one's going does not lose them.
        all.insert(4, one(PLAYER, Some("ada")));
        assert!(all.remove(&2).is_some());
        assert_eq!(all.person("ada"), Some(4));
        assert!(all.remove(&4).is_some());
        assert_eq!((all.person("ada"), all.get(&4).is_some(), all.contains_key(&1)), (None, false, true));
    }

    /// THE WORLD'S CLOCK DOES NOT GROW WITH WHO IS ABOARD (2027-01-01): a tick goes past the things, and nobody's place is asked
    /// for. Three thousand people made it forty times as long.
    ///
    /// Seen red 2027-01-01 with one look past everybody put back: twenty ticks took 1.3 ms with 10 people and 6.1 with 6,000.
    #[test]
    fn a_tick_looks_at_nobody() {
        let took = |people: usize| {
            let mut world = GameWorld::new();
            for i in 0..people {
                world.spawn_player(&format!("key{i}"), [1.0, 1.0, 1.0]);
            }
            world.tick(0.05);
            let most = |_| {
                let t = std::time::Instant::now();
                for _ in 0..20 {
                    world.tick(0.05);
                }
                t.elapsed()
            };
            (0..5).map(most).min().unwrap()
        };
        let (few, many) = (took(10), took(6_000));
        assert!(many < few * 4, "twenty ticks took {few:?} with 10 people and {many:?} with 6,000");
    }
}

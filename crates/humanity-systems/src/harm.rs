//! PEACEFUL OR COMBAT: what a blow does (2026-12-23; docs/design/game-modes.md, "Peaceful and Combat").
//! The operator, that day: "Players can't kill players while in peaceful mode. Combat mode will be more like
//! Helldivers 2 where accidents and friendly fire happens. Technically we could even allow players to shoot, just
//! make everything immortal in peaceful mode. Things can visually break but, not actual air leakage or explosive
//! decompression happens."
//!
//! WHAT ALWAYS HOLDS IN PEACEFUL
//!   - No blow of a fight takes any health or leaves a wound. A person feels it, and it is counted (`Part::taken` in
//!     attacks.rs): as many as would have killed them, and they rest for a while, left alone by everybody.
//!   - An attacker does not die either. One that has had enough goes back where it came from.
//!   - What is broken mends by itself, and the ship keeps its air.
//!
//! IN COMBAT a blow is a blow. What dying costs is the Death setting's.
//!
//! In both, hunger, cold, illness, a long fall and the wild animals of a planet are no part of this: each has a
//! setting of its own (data/gameplay/levels.json). In a server's shared world the server says which it is.

use humanity_core::ecs::components::Controllable;
use humanity_core::hot_reload::data_store::DataStore;

use crate::attacks::Attacker;
use crate::combat::damage::DamageEvent;

/// The gameplay setting's id, here and in a server's rules.
pub const SETTING: &str = "harm";
/// The data store's name for the one in play.
pub const KEY: &str = "harm";
/// What an attacker still has of its health when it has had enough.
pub(crate) const SPENT: f32 = 0.01;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Harm {
    #[default]
    Peaceful,
    Combat,
}

impl Harm {
    pub fn from_level(id: &str) -> Option<Harm> {
        match id {
            "peaceful" => Some(Harm::Peaceful),
            "combat" => Some(Harm::Combat),
            _ => None,
        }
    }

    /// The one in play. Where nobody has said, nobody is hurt.
    pub fn from_store(data: &DataStore) -> Harm {
        data.get::<Harm>(KEY).copied().unwrap_or_default()
    }
}

/// Is `event` a blow of a fight on a person: an attacker's, or another person's?
pub(crate) fn on_a_person(world: &hecs::World, struck: hecs::Entity, event: &DamageEvent) -> bool {
    let attacker = || event.by.and_then(hecs::Entity::from_bits).is_some_and(|by| world.get::<&Attacker>(by).is_ok());
    world.get::<&Controllable>(struck).is_ok() && (event.source_is_player || attacker())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attacks::Person;
    use crate::combat::{damage::DamageType, CombatSystem};
    use humanity_core::ecs::components::{Creature, Dead, Health, StatusEffects, Transform};
    use humanity_core::ecs::systems::System;
    use std::sync::Mutex;

    /// PEACEFUL KEEPS PEOPLE FROM A FIGHT AND FROM NOTHING ELSE: an attacker's bite and another person's blow take no
    /// health and leave no wound, where in Combat both do; the cold and a wolf hurt in either. An attacker that has
    /// taken all it can is alive in Peaceful and dead in Combat, and a wolf dies in both.
    ///
    /// RED 2026-12-23 with each of: a bite counts in peaceful; another person can kill in peaceful; peaceful keeps the cold off
    /// too; an attacker dies in peaceful; it is peaceful in combat.
    #[test]
    fn peaceful_keeps_people_from_a_fight_and_from_nothing_else() {
        for (harm, by_a_fight, wounds) in [(Harm::Peaceful, 100.0, 1), (Harm::Combat, 70.0, 2)] {
            let mut data = DataStore::new();
            data.insert(KEY, harm);
            data.insert("damage_events", Mutex::new(Vec::<(u64, DamageEvent)>::new()));
            let mut world = hecs::World::new();
            let creature = |id: &str| Creature { def_id: id.into(), anchor: glam::Vec3::ZERO, range: 9.0, phase: 0.0, speed: 2.0, tint: [1.0; 3], body_side: 0.8 };
            let attacker = world.spawn((Transform::default(), creature("hive_drone"), Attacker, Health { current: 45.0, max: 45.0 }));
            let wolf = world.spawn((Transform::default(), creature("canis_lupus"), Health { current: 45.0, max: 45.0 }));
            let ada = world.spawn((Controllable, Person(1), Transform::default(), Health { current: 100.0, max: 100.0 }, StatusEffects::default()));
            let mut combat = CombatSystem::new();
            let mut struck = |world: &mut hecs::World, who: hecs::Entity, amount: f32, damage_type: DamageType, by: Option<hecs::Entity>| {
                let source_is_player = by.is_some_and(|b| world.get::<&Controllable>(b).is_ok());
                let event = DamageEvent { source_name: None, damage_type, amount, source_is_player, by: by.map(|e| e.to_bits().get()), with: None };
                data.get::<Mutex<Vec<(u64, DamageEvent)>>>("damage_events").unwrap().lock().unwrap().push((who.to_bits().get(), event));
                combat.tick(world, 0.05, &data);
                world.get::<&Health>(who).unwrap().current
            };
            let mut wounded = 0;
            for (by, left) in [(attacker, by_a_fight), (wolf, 70.0)] {
                let ben = world.spawn((Controllable, Person(2), Transform::default(), Health { current: 100.0, max: 100.0 }, StatusEffects::default()));
                assert_eq!(struck(&mut world, ben, 30.0, DamageType::Kinetic, Some(by)), left, "{harm:?}");
                wounded += usize::from(world.get::<&crate::wounds::Injuries>(ben).is_ok());
            }
            assert_eq!(wounded, wounds, "{harm:?}: how many were wounded");
            let ben = world.spawn((Controllable, Person(2), Transform::default(), Health { current: 100.0, max: 100.0 }));
            assert_eq!(struck(&mut world, ben, 30.0, DamageType::Kinetic, Some(ada)), by_a_fight, "{harm:?}: another person's blow");
            assert_eq!(struck(&mut world, ada, 30.0, DamageType::Thermal, None), 70.0, "{harm:?}: the cold");
            let left = struck(&mut world, attacker, 500.0, DamageType::Kinetic, Some(ada));
            assert_eq!((left, world.get::<&Dead>(attacker).is_ok()), if harm == Harm::Peaceful { (SPENT, false) } else { (0.0, true) }, "{harm:?}: an attacker");
            struck(&mut world, wolf, 500.0, DamageType::Kinetic, Some(ada));
            assert!(world.get::<&Dead>(wolf).is_ok(), "{harm:?}: a wolf");
        }
    }
}

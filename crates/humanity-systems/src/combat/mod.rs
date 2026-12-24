//! Combat system — damage processing, hit detection, death, status effects.
//!
//! Handles DamageEvents queued by other systems (spells, weapons, environment).
//! Applies armor/resistance, tracks status effects, processes death.
//!
//! Registered live in v0.760 (combat arc increment 1). Hits arrive through
//! the `damage_events` DataStore channel (entity bits + event, the same
//! Mutex-channel shape every cross-system request uses); deaths roll the
//! entity's LootTable and push the drops onto `loot_drops`, which lib.rs's
//! frame bridge settles into the killer's pack. Dead CREATURES despawn after
//! a short decay so the pasture does not fill with corpses; a dead PLAYER is
//! never despawned (the respawn flow owns that Dead marker).

pub mod damage;
pub mod effects;

use rand::RngExt;

use humanity_core::ecs::components::{Armor, Creature, Dead, Health, LootTable, OtherPerson, Transform, EYE_HEIGHT_M};
use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;
use crate::words;
use damage::{DamageEvent, DamageType, With};
use effects::StatusEffect;
use crate::ai::{Fights, Leaves};
use crate::species::Shape;
use crate::attack_seen::Theirs;
use crate::harm::{self, Harm};
use crate::hit_feel::{self, Hit, What};

/// The share of a blow stopped from which on a person is told so, and the share more let through.
const MUCH_STOPPED: f32 = 0.3;
const GOES_DEEP: f32 = -0.1;
/// Game-seconds a dead creature lingers before despawning.
const CREATURE_DECAY_S: f32 = 20.0;

/// Convert a DamageType enum into the lowercase string key used in Armor.resistance.
fn damage_type_key(t: &DamageType) -> &'static str {
    match t {
        DamageType::Kinetic   => "kinetic",
        DamageType::Thermal   => "thermal",
        DamageType::Energy    => "energy",
        DamageType::Chemical  => "chemical",
        DamageType::Radiation => "radiation",
    }
}

/// The creature the player faces, which E tends, F swings at and an ability is cast at: the nearest
/// living one 0.3 to 4 m from their eye and within about 37 degrees of straight ahead, with nothing
/// between that a hand does not pass (`blocked`, asked of the point aimed at). A wall or a shut door
/// hides a creature from the offer and from the hit alike (BUG-667).
pub fn faced_creature(world: &hecs::World, eye: glam::Vec3, forward: glam::Vec3, blocked: impl Fn(glam::Vec3) -> bool) -> Option<hecs::Entity> {
    let mut best: Option<(hecs::Entity, f32)> = None;
    for (e, (c, tf, dead, shape)) in world.query::<(hecs::Entity, (&Creature, &Transform, Option<&Dead>, Option<&Shape>))>().iter() {
        if dead.is_some() {
            continue; // corpses are not collect/attack targets
        }
        let at = tf.position + glam::Vec3::Y * (c.body_side * shape.unwrap_or(&Shape::ANIMAL).middle());
        let to = at - eye;
        let dist = to.length();
        // Wider cone than machines: animals are small and moving.
        if !(0.3..=4.0).contains(&dist) || (to / dist).dot(forward) < 0.8 {
            continue;
        }
        if best.is_none_or(|b| dist < b.1) && !blocked(at) {
            best = Some((e, dist));
        }
    }
    best.map(|b| b.0)
}

/// How near the middle of what somebody aims at another person has to stand to be in the way of it, metres.
const IN_THE_WAY_M: f32 = 0.4;

/// The other person a swing or an ability goes for instead of `creature`, the one the player faces (docs/design/game-modes.md,
/// section 7): the nearest by the same reach. With a creature in reach they have to stand in front of it, in the
/// way, so a friend beside it is not struck. `hidden` are those who are not drawn, because this person has blocked them.
pub fn faced_person(world: &hecs::World, eye: glam::Vec3, forward: glam::Vec3, creature: Option<hecs::Entity>, hidden: impl Fn(hecs::Entity) -> bool, blocked: impl Fn(glam::Vec3) -> bool) -> Option<hecs::Entity> {
    let flat = |v: glam::Vec3| glam::vec2(v.x, v.z);
    let (line, far) = (flat(forward).normalize_or_zero(), creature.and_then(|e| world.get::<&Transform>(e).ok()).map(|t| flat(t.position - eye).length()));
    let mut q = world.query::<(hecs::Entity, &OtherPerson, &Transform)>();
    let reached = q.iter().filter_map(|(e, _, t)| {
        // Their chest, under their eyes.
        let at = t.position - glam::Vec3::Y * 0.4;
        let (to, dist) = (at - eye, at.distance(eye));
        let first = far.is_none_or(|far| flat(to).length() < far && flat(to).perp_dot(line).abs() < IN_THE_WAY_M);
        ((0.3..=4.0).contains(&dist) && to.dot(forward) >= 0.8 * dist && first && !hidden(e)).then_some((e, dist, at))
    });
    let mut all: Vec<_> = reached.collect();
    all.sort_by(|a, b| a.1.total_cmp(&b.1));
    all.into_iter().find(|(.., at)| !blocked(*at)).map(|(e, ..)| e)
}

/// Where the feet of `e` are. Another person's place is where their eyes are, a creature's where it stands.
pub(crate) fn feet_of(world: &hecs::World, e: hecs::Entity) -> Option<glam::Vec3> {
    let at = world.get::<&Transform>(e).ok()?.position;
    Some(if world.get::<&OtherPerson>(e).is_ok() { at - glam::Vec3::Y * EYE_HEIGHT_M as f32 } else { at })
}

/// Can `e` be struck: a living creature, or another person, whose health is their own game's to know?
pub(crate) fn can_be_struck(world: &hecs::World, e: hecs::Entity) -> bool {
    world.contains(e) && world.get::<&Dead>(e).is_err() && (world.get::<&Health>(e).is_ok() || world.get::<&OtherPerson>(e).is_ok())
}

/// How far past a weapon's or an ability's own reach a target still counts, metres: about half its
/// body, since both are measured from feet to feet.
pub(crate) const TARGET_BODY_M: f32 = 0.5;

/// What bare hands do, and how long a person takes from one swing to the next, seconds
/// (engine/frame_settles.rs; an attack is sized by them, attacks.rs).
pub const UNARMED_DAMAGE: f32 = 3.0;
pub const SWING_S: f32 = 0.8;
/// How far bare hands reach, and anything that is said to reach less, metres.
const BARE_REACH_M: f32 = 1.5;

/// What somebody strikes with: a row of data/equipment.csv, or bare hands.
#[derive(Debug, Clone, PartialEq)]
pub struct Weapon {
    pub id: Option<String>,
    /// The skill a strike with it trains (data/equipment.csv `skill`, "unarmed" for bare hands).
    pub skill: String,
    pub damage: f32,
    pub range: f32,
}

impl Weapon {
    /// `id` in somebody's hand. What is no weapon (gloves, a lamp) is as good as bare hands.
    pub fn held(gear: Option<&crate::economy::EquipmentRegistry>, id: Option<&str>) -> Weapon {
        let row = id.and_then(|id| Some((id, gear?.get(id).filter(|d| d.damage > 0.0)?)));
        let named = |s: &str| if s.is_empty() { "unarmed".to_string() } else { s.to_string() };
        match row {
            Some((id, d)) => Weapon { id: Some(id.to_string()), skill: named(&d.skill), damage: d.damage, range: d.range_m.max(BARE_REACH_M) },
            None => Weapon { id: None, skill: named(""), damage: UNARMED_DAMAGE, range: BARE_REACH_M },
        }
    }
}

/// One player melee swing at a target (v0.765): validates the target is a
/// living creature within the weapon's reach of `feet`, the player's own, queues the kinetic hit on
/// the damage_events channel, and returns the honest status line. Pure over
/// world + channel so lib.rs's F-key bridge and the tests share one rule. A landed strike is
/// practice (skills rung 1, docs/design/skills.md section 7: technique, not kills): it trains
/// the weapon's own skill. `name` is what the line calls the weapon.
pub fn player_swing(world: &mut hecs::World, data: &DataStore, target: hecs::Entity, feet: glam::Vec3, weapon: &Weapon, name: &str) -> String {
    let Some(target_pos) = feet_of(world, target).filter(|_| can_be_struck(world, target)) else {
        return words::t("hud.nothing_in_reach").to_string();
    };
    if (target_pos - feet).length() > weapon.range + TARGET_BODY_M {
        hit_feel::push(data, Hit::new(What::Missed, feet));
        return words::t("combat.out_of_reach").to_string();
    }
    let target_name = world
        .get::<&humanity_core::ecs::components::Name>(target)
        .map(|n| n.0.clone())
        .unwrap_or_else(|_| words::t("combat.the_target").to_string());
    let with = weapon.id.clone().map(With::Item);
    let stopped = stops(world, data, target, DamageType::Kinetic, with.as_ref(), true);
    if let Some(chan) = data.get::<std::sync::Mutex<Vec<(u64, DamageEvent)>>>("damage_events") {
        if let Ok(mut q) = chan.lock() {
            q.push((
                target.to_bits().into(),
                DamageEvent {
                    damage_type: DamageType::Kinetic,
                    amount: weapon.damage,
                    source_name: None,
                    source_is_player: true,
                    by: None,
                    with,
                },
            ));
        }
    }
    crate::skills::practice_with(data, "landed_strike", &weapon.skill, None);
    if world.get::<&crate::ai::Raider>(target).is_ok() {
        return words::tf("combat.marks_out", &[("target", &target_name)]);
    }
    if world.get::<&OtherPerson>(target).is_ok() && Harm::from_store(data) == Harm::Peaceful {
        return words::tf("combat.harmless", &[("with", &name), ("target", &target_name)]);
    }
    // What got through its skin, and whether this was the thing to hit it with.
    let says = match stopped {
        s if s >= MUCH_STOPPED => "combat.hits_little",
        s if s <= GOES_DEEP => "combat.hits_deep",
        _ => "combat.hits",
    };
    words::tf(says, &[("with", &name), ("target", &target_name), ("damage", &format!("{:.0}", weapon.damage * (1.0 - stopped)))])
}

/// The share of a blow that `e`'s armour or skin stops, below 0 where it lets more through: what it does about the
/// skill the weapon goes with (`blades`, `impact_weapons`: a species' skin tells them apart, data/species/parts/skin.ron),
/// or else about the kind of damage. A person's blow with nothing is their bare hands.
pub fn stops(world: &hecs::World, data: &DataStore, e: hecs::Entity, kind: DamageType, with: Option<&With>, a_person: bool) -> f32 {
    let Ok(armour) = world.get::<&Armor>(e) else { return 0.0 };
    let held = |id: Option<&str>| Some(Weapon::held(data.get("equipment_registry"), id).skill);
    let skill = match with {
        _ if kind != DamageType::Kinetic => None,
        Some(With::Ability(_)) => None,
        Some(With::Item(id)) => held(Some(id)),
        None => a_person.then(|| held(None)).flatten(),
    };
    let of = |key: &str| armour.resistance.get(key).copied();
    let by_skill = skill.and_then(|s| of(&s));
    by_skill.or_else(|| of(damage_type_key(&kind))).unwrap_or(0.0).clamp(-1.0, 1.0)
}

/// Where the blow came from: the one who dealt it, or the player at this computer.
fn struck_from(world: &hecs::World, data: &DataStore, event: &DamageEvent) -> Option<glam::Vec3> {
    match event.by {
        Some(by) => world.get::<&Transform>(hecs::Entity::from_bits(by)?).ok().map(|t| t.position),
        None if event.source_is_player => data.get::<glam::Vec3>(crate::ai::PLAYER_FEET_KEY).copied(),
        None => None,
    }
}

/// The player gave a blow or took one, of `share` of full health: say so for the picture, the bodies and
/// the ear (hit_feel.rs). What an ability does otherwise is its own to show.
fn felt(world: &hecs::World, data: &DataStore, struck: hecs::Entity, event: &DamageEvent, share: f32) {
    let mine = world.get::<&humanity_core::ecs::components::Controllable>(struck).is_ok();
    if event.damage_type != DamageType::Kinetic && !(mine && event.source_is_player) {
        return;
    }
    let what = match (mine, event.source_is_player) {
        (true, _) => What::Taken,
        (false, true) => What::Given,
        // A blow of the ship's watch, or one on them (attack_watch.rs).
        (false, false) if [event.by.and_then(hecs::Entity::from_bits), Some(struck)].into_iter().flatten().any(|e| world.get::<&crate::attack_watch::OnWatch>(e).is_ok()) => What::Others,
        (false, false) => return,
    };
    let at = if mine { hit_feel::player_at(world, data, struck) } else { feet_of(world, struck).unwrap_or_default() };
    hit_feel::push(data, Hit { from: struck_from(world, data, event), share, struck: Some(struck), by: event.by.and_then(hecs::Entity::from_bits), ..Hit::new(what, at) });
}

/// Combat system: processes damage events, status effects, and death.
pub struct CombatSystem {
    /// Pending damage events to process this frame.
    pub pending_damage: Vec<(hecs::Entity, DamageEvent)>,
    /// Active status effects per entity.
    pub active_effects: std::collections::HashMap<u64, Vec<StatusEffect>>,
    /// The loot a death drops, drawn from the run's seed when it set one (BUG-333, `sim_seed::Stream`).
    draws: crate::sim_seed::Stream,
}

impl CombatSystem {
    pub fn new() -> Self {
        Self {
            pending_damage: Vec::new(),
            active_effects: std::collections::HashMap::new(),
            draws: crate::sim_seed::Stream::new(crate::sim_seed::COMBAT),
        }
    }

    /// Queue a damage event to be processed next tick.
    pub fn deal_damage(&mut self, target: hecs::Entity, event: DamageEvent) {
        self.pending_damage.push((target, event));
    }

    /// Apply a status effect to an entity.
    pub fn apply_effect(&mut self, entity: hecs::Entity, effect: StatusEffect) {
        let key = entity.to_bits().into();
        self.active_effects.entry(key).or_default().push(effect);
    }
}

impl System for CombatSystem {
    fn name(&self) -> &str {
        "combat"
    }

    fn tick(&mut self, world: &mut hecs::World, dt: f32, data: &DataStore) {
        // ── Drain the damage_events channel (v0.760) ── the GUI bridge and
        // other systems queue hits here as (entity bits, event).
        if let Some(chan) = data.get::<std::sync::Mutex<Vec<(u64, DamageEvent)>>>("damage_events") {
            if let Ok(mut incoming) = chan.lock() {
                for (bits, event) in incoming.drain(..) {
                    if let Some(entity) = hecs::Entity::from_bits(bits) {
                        self.pending_damage.push((entity, event));
                    }
                }
            }
        }

        // ── Process pending damage events ──
        let death_mode = crate::death_pack::DeathMode::from_store(data);
        let peaceful = Harm::from_store(data) == Harm::Peaceful;
        let events: Vec<_> = self.pending_damage.drain(..).collect();
        let mut deaths_to_handle: Vec<(hecs::Entity, Option<String>, bool, DamageType)> =
            Vec::new();

        for (entity, event) in events {
            // Skip if already dead.
            if world.get::<&Dead>(entity).is_ok() { continue; }
            // What hurts a server's attacker is the server's to say: here the blow is felt, and asked for.
            if let Some(theirs) = world.get::<&Theirs>(entity).ok().map(|t| t.0) {
                if event.source_is_player {
                    let most = world.get::<&Health>(entity).map_or(1.0, |h| h.max.max(1.0));
                    let share = if world.get::<&crate::ai::Raider>(entity).is_ok() { crate::ai::PRACTICE_SHARE } else { event.amount / most };
                    felt(world, data, entity, &event, share);
                    crate::attacks::with(data, |a| a.strikes.push((theirs, event.with.clone())));
                }
                continue;
            }
            // So is what hurts another person.
            if let Some(whom) = world.get::<&OtherPerson>(entity).ok().map(|p| p.0) {
                if event.source_is_player {
                    felt(world, data, entity, &event, event.amount / crate::people_blows::WHOLE);
                    crate::attacks::with(data, |a| a.at_people.push((whom, event.with.clone())));
                }
                continue;
            }
            // Whoever is out of it strikes nobody. Where there are many, a blow says whose it is.
            let out = event.source_is_player && match event.by.and_then(hecs::Entity::from_bits) {
                Some(by) => world.get::<&crate::ai::OutOfIt>(by).is_ok(),
                None => world.query::<&crate::ai::OutOfIt>().iter().next().is_some(),
            };
            let attacker = world.get::<&crate::attacks::Attacker>(entity).is_ok();
            // Nor is somebody playing an attacker in a drill hurt: it is only noted.
            if let Ok(mut r) = world.get::<&mut crate::ai::Raider>(entity) {
                r.struck |= event.source_is_player && !out;
                felt(world, data, entity, &event, crate::ai::PRACTICE_SHARE);
                continue;
            }

            crate::attack_watch::struck(world, data, entity, &event);

            // Apply armor mitigation: damage *= (1.0 - resistance).
            let resistance = stops(world, data, entity, event.damage_type, event.with.as_ref(), event.source_is_player);
            let mitigated = event.amount * (1.0 - resistance);

            let most = world.get::<&Health>(entity).map_or(0.0, |h| h.max);
            // In Peaceful a blow of a fight on a person is felt and counted, and takes nothing.
            if peaceful && harm::on_a_person(world, entity, &event) {
                let share = mitigated / most.max(1.0);
                felt(world, data, entity, &event, share);
                if let Some(who) = crate::attacks::who_is(world, entity).filter(|_| !event.source_is_player) {
                    crate::attacks::with(data, |a| a.part_mut(who).taken += share);
                }
                continue;
            }
            if attacker && out {
                felt(world, data, entity, &event, 0.0);
                continue;
            }

            // A creature's blow on a body (the player: anything the food
            // system keeps, with status effects) leaves a wound as well as
            // the health it takes now: a bite, bleeding and a bite wound
            // (first-hour audit S8, systems::wounds, data/medical/wounds.ron).
            let wounds = !event.source_is_player
                && event.damage_type == DamageType::Kinetic
                && mitigated > 0.0
                && world.get::<&humanity_core::ecs::components::StatusEffects>(entity).is_ok();
            if wounds {
                let by = event.by.and_then(hecs::Entity::from_bits).and_then(|by| world.get::<&Fights>(by).ok().map(|f| f.strikes.leaves));
                match by.unwrap_or(Leaves::Bite) {
                    Leaves::Bite => crate::wounds::injure(world, entity, crate::wounds::Injury::Bite),
                    Leaves::Cut => crate::wounds::injure(world, entity, crate::wounds::Injury::Cut),
                    Leaves::Nothing => {}
                }
            }
            // So does another person's blow with a thing (people_blows.rs).
            let person = world.get::<&humanity_core::ecs::components::Controllable>(entity).is_ok();
            if person && event.source_is_player && mitigated > 0.0 && matches!(event.with, Some(damage::With::Item(_))) {
                crate::wounds::injure(world, entity, crate::wounds::Injury::Cut);
            }

            // Death Off (2026-11-11): a blow leaves the player at the floor, never dead. In Peaceful an attacker
            // that has had enough is not dead either: it goes home (attacks.rs).
            let floor = if world.get::<&humanity_core::ecs::components::Controllable>(entity).is_ok() {
                death_mode.health_floor()
            } else if peaceful && attacker {
                harm::SPENT
            } else {
                0.0
            };
            if most > 0.0 && mitigated > 0.0 {
                felt(world, data, entity, &event, mitigated / most);
            }
            if let Ok(mut health) = world.get::<&mut Health>(entity) {
                health.current = (health.current - mitigated).max(floor);
                if health.current <= 0.0 {
                    log::info!(
                        "Entity {:?} killed by {:.1} {:?} damage ({:.0}% mitigated by armor)",
                        entity, mitigated, event.damage_type, resistance * 100.0
                    );
                    deaths_to_handle.push((
                        entity,
                        event.source_name.clone(),
                        event.source_is_player,
                        event.damage_type,
                    ));
                    if world.get::<&Creature>(entity).is_ok() {
                        let at = world.get::<&Transform>(entity).map_or(glam::Vec3::ZERO, |t| t.position);
                        hit_feel::push(data, Hit { from: struck_from(world, data, &event), struck: Some(entity), ..Hit::new(What::Died, at) });
                    }
                }
            }
        }

        // ── Trigger death: insert Dead, roll loot into the loot_drops channel ──
        let rng = self.draws.rng(data);
        for (entity, source_name, source_is_player, _killing_type) in deaths_to_handle {
            let is_player = world.get::<&humanity_core::ecs::components::Controllable>(entity).is_ok();
            let cause = match &source_name {
                // Another person has a name, not a kind.
                Some(n) if source_is_player => format!("struck down by {n}"),
                Some(n) => format!("killed by a {n}"),
                None => "killed in combat".to_string(),
            };
            // Insert Dead marker (no-op if already present). A player's carries
            // the cause, which the save keeps with the body (first-hour audit S1).
            let _ = world.insert_one(
                entity,
                Dead { cause: if is_player { cause.clone() } else { String::new() }, ..Default::default() },
            );

            // A dead PLAYER publishes its cause for the death screen (the
            // same slot FoodSystem's environmental deaths use). (v0.761)
            if is_player {
                if let Some(slot) =
                    data.get::<std::sync::Mutex<Option<String>>>("player_death")
                {
                    if let Ok(mut s) = slot.lock() {
                        if s.is_none() {
                            *s = Some(cause);
                        }
                    }
                }
                continue; // players drop no loot
            }

            // Skills rung 1 (2026-11-14, docs/design/skills.md section 7): combat skills train from
            // technique (a landed strike trains the weapon's own skill, src/engine/frame_settles.rs),
            // never from kills, because a count teaches nothing. A kill trains only hunting, and only
            // of a wild animal (was: every kinetic kill trained one melee skill, the rest ranged).
            if source_is_player && is_hunted_animal(world, data, entity) {
                crate::skills::practice(data, "hunt_kill", None);
            }

            // Roll loot if the entity has a LootTable: per entry, chance
            // gates the drop, count rolls uniformly in min..=max.
            let drops: Vec<(String, u32)> = world.get::<&LootTable>(entity)
                .map(|table| {
                    table.entries.iter()
                        .filter_map(|(item, chance, min, max)| {
                            if rng.random::<f32>() < *chance {
                                let count = if max > min {
                                    rng.random_range(*min..=*max)
                                } else {
                                    *min
                                };
                                (count > 0).then(|| (item.clone(), count))
                            } else {
                                None
                            }
                        })
                        .collect()
                })
                .unwrap_or_default();

            if !drops.is_empty() {
                if let Ok(mut dead) = world.get::<&mut Dead>(entity) {
                    dead.looted = true;
                }
                let position = world.get::<&Transform>(entity).ok().map(|t| t.position);
                log::info!("Loot dropped from {:?} at {:?}: {:?}", entity, position, drops);
                // Deliver to the killer's pack ONLY when the player landed
                // the killing blow - a wolf's kill is the wolf's dinner, not
                // your loot. (v0.761)
                if source_is_player {
                    if let Some(chan) =
                        data.get::<std::sync::Mutex<Vec<(String, u32)>>>("loot_drops")
                    {
                        if let Ok(mut out) = chan.lock() {
                            out.extend(drops);
                        }
                    }
                }
            }
        }

        // ── Age Dead components (consumers can use this for respawn timers / cleanup) ──
        for dead in world.query_mut::<&mut Dead>() {
            dead.since += dt;
        }

        // ── Despawn decayed creature corpses ── ONLY entities with a
        // Creature component; a dead player is the respawn flow's business.
        let decayed: Vec<hecs::Entity> = world
            .query::<(hecs::Entity, (&Dead, &Creature))>()
            .iter()
            .filter(|(_, (d, _))| d.since > CREATURE_DECAY_S)
            .map(|(e, _)| e)
            .collect();
        for e in decayed {
            let _ = world.despawn(e);
        }

        // ── Tick status effects ──
        let mut expired_keys = Vec::new();
        for (entity_bits, effects) in self.active_effects.iter_mut() {
            effects.retain_mut(|effect| {
                let expired = effect.tick(dt);
                if expired {
                    log::debug!("Effect '{}' expired on entity {}", effect.name, entity_bits);
                }
                !expired
            });
            if effects.is_empty() {
                expired_keys.push(*entity_bits);
            }
        }
        for key in expired_keys {
            self.active_effects.remove(&key);
        }
    }
}

/// A kill that is hunting (skills rung 1): a wild animal (creatures.csv `type` animal, hostility
/// passive or neutral), never one of the player's own herd (a `HerdSlot`) or a hostile creature.
fn is_hunted_animal(world: &hecs::World, data: &DataStore, entity: hecs::Entity) -> bool {
    if world.get::<&crate::livestock::HerdSlot>(entity).is_ok() {
        return false;
    }
    let Ok(c) = world.get::<&Creature>(entity) else { return false };
    data.get::<crate::livestock::CreatureRegistry>("creature_registry")
        .and_then(|r| r.get(&c.def_id))
        .map_or(false, |d| d.kind == "animal" && matches!(d.hostility.as_str(), "passive" | "neutral"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    fn store_with_channels() -> DataStore {
        let mut data = DataStore::new();
        data.insert(
            "damage_events",
            std::sync::Mutex::new(Vec::<(u64, DamageEvent)>::new()),
        );
        data.insert(
            "loot_drops",
            std::sync::Mutex::new(Vec::<(String, u32)>::new()),
        );
        data.insert(
            "xp_grants",
            std::sync::Mutex::new(Vec::<crate::skills::SkillXPEvent>::new()),
        );
        data
    }

    fn axe() -> Weapon {
        Weapon { id: Some("axe".into()), skill: "impact_weapons".into(), damage: 14.0, range: 2.2 }
    }

    fn spawn_hen(world: &mut hecs::World) -> hecs::Entity {
        world.spawn((
            Creature {
                def_id: "chicken".into(),
                anchor: Vec3::ZERO,
                range: 2.0,
                phase: 0.0,
                speed: 0.5,
                tint: [1.0, 1.0, 1.0],
                body_side: 0.15,
            },
            Transform::default(),
            Health { current: 15.0, max: 15.0 },
            LootTable {
                // Certain drops so the test is deterministic.
                entries: vec![
                    ("raw_poultry_0".into(), 1.0, 2, 2),
                    ("feather_0".into(), 0.0, 1, 3), // never drops
                ],
            },
        ))
    }

    /// THE kill loop: a channel-queued hit damages through to death, the
    /// Dead marker lands, certain loot reaches the loot_drops channel, and
    /// zero-chance entries never do.
    #[test]
    fn channel_hit_kills_and_drops_loot() {
        let mut world = hecs::World::new();
        let data = store_with_channels();
        let hen = spawn_hen(&mut world);

        let push_hit = |amount: f32| {
            data.get::<std::sync::Mutex<Vec<(u64, DamageEvent)>>>("damage_events")
                .unwrap()
                .lock()
                .unwrap()
                .push((hen.to_bits().into(), DamageEvent {
                    damage_type: DamageType::Thermal,
                    amount,
                    source_name: None,
                    source_is_player: true,
                    by: None,
                    with: None,
                }));
        };

        let mut sys = CombatSystem::new();
        push_hit(10.0);
        sys.tick(&mut world, 0.016, &data);
        assert_eq!(world.get::<&Health>(hen).unwrap().current, 5.0);
        assert!(world.get::<&Dead>(hen).is_err(), "still alive at 5 hp");

        push_hit(10.0);
        sys.tick(&mut world, 0.016, &data);
        assert!(world.get::<&Dead>(hen).is_ok(), "dead at 0 hp");
        let drops = data
            .get::<std::sync::Mutex<Vec<(String, u32)>>>("loot_drops")
            .unwrap()
            .lock()
            .unwrap()
            .clone();
        assert_eq!(drops, vec![("raw_poultry_0".to_string(), 2)]);
        // The player's thermal killing blow trained ranged (v0.762).
        let grants = data
            .get::<std::sync::Mutex<Vec<crate::skills::SkillXPEvent>>>("xp_grants")
            .unwrap()
            .lock()
            .unwrap()
            .iter()
            .map(|g| (g.skill_id.clone(), g.amount))
            .collect::<Vec<_>>();
        // Skills rung 1 (skills.md section 7): a kill is not practice. Technique trains the weapon's
        // skill (player_swing) and a kill trains only hunting, of a wild animal; this target is
        // neither (was: every non-kinetic kill trained ranged).
        assert!(grants.is_empty(), "a kill teaches nothing by itself: {grants:?}");

        // Overkill on a corpse: no double death, no double loot.
        push_hit(50.0);
        sys.tick(&mut world, 0.016, &data);
        let drops = data
            .get::<std::sync::Mutex<Vec<(String, u32)>>>("loot_drops")
            .unwrap()
            .lock()
            .unwrap()
            .clone();
        assert_eq!(drops.len(), 1, "corpses do not drop twice");
    }

    /// Armor mitigation scales the hit, and dead CREATURES despawn after the
    /// decay window while a dead non-creature (the player) never does.
    #[test]
    fn armor_mitigates_and_corpses_decay() {
        let mut world = hecs::World::new();
        let data = store_with_channels();
        let hen = spawn_hen(&mut world);
        let mut resistance = std::collections::HashMap::new();
        resistance.insert("thermal".to_string(), 0.5f32);
        world.insert_one(hen, Armor { resistance }).unwrap();

        // A "player": Health + Dead, no Creature.
        let player = world.spawn((Health { current: 0.0, max: 100.0 }, Dead::default()));

        let mut sys = CombatSystem::new();
        data.get::<std::sync::Mutex<Vec<(u64, DamageEvent)>>>("damage_events")
            .unwrap()
            .lock()
            .unwrap()
            .push((hen.to_bits().into(), DamageEvent {
                damage_type: DamageType::Thermal,
                amount: 10.0,
                source_name: None,
                source_is_player: true,
                by: None,
                with: None,
            }));
        sys.tick(&mut world, 0.016, &data);
        assert_eq!(
            world.get::<&Health>(hen).unwrap().current,
            10.0,
            "50% thermal armor halves the 10 hit"
        );

        // Kill it, then age past the decay window: the hen despawns, the
        // dead player does not.
        data.get::<std::sync::Mutex<Vec<(u64, DamageEvent)>>>("damage_events")
            .unwrap()
            .lock()
            .unwrap()
            .push((hen.to_bits().into(), DamageEvent {
                damage_type: DamageType::Kinetic,
                amount: 100.0,
                source_name: None,
                source_is_player: true,
                by: None,
                with: None,
            }));
        sys.tick(&mut world, 0.016, &data);
        assert!(world.get::<&Dead>(hen).is_ok());
        sys.tick(&mut world, CREATURE_DECAY_S + 1.0, &data);
        sys.tick(&mut world, 0.016, &data);
        assert!(!world.contains(hen), "creature corpse decayed away");
        assert!(world.contains(player), "a dead player is never despawned");
    }

    /// The melee swing (v0.765): in-range hits queue kinetic damage with the
    /// weapon's number; out-of-range and dead targets refuse without a hit.
    #[test]
    fn player_swing_hits_in_range_and_refuses_otherwise() {
        use glam::Vec3;

        let mut world = hecs::World::new();
        let data = store_with_channels();
        let hen = spawn_hen(&mut world);
        // Hen sits at origin (spawn_hen default Transform).

        // In axe range (2.2 + 0.5 tolerance) from 2m away: hit for 14.
        let msg = player_swing(&mut world, &data, hen, Vec3::new(2.0, 0.0, 0.0), &axe(), "Axe");
        assert!(msg.contains("hits") && msg.contains("14"), "got: {msg}");
        let queued = data
            .get::<std::sync::Mutex<Vec<(u64, DamageEvent)>>>("damage_events")
            .unwrap()
            .lock()
            .unwrap()
            .clone();
        assert_eq!(queued.len(), 1);
        assert_eq!(queued[0].1.amount, 14.0);
        assert!(queued[0].1.source_is_player);

        // Too far: refused, nothing queued.
        let msg = player_swing(&mut world, &data, hen, Vec3::new(9.0, 0.0, 0.0), &axe(), "Axe");
        assert!(msg.contains("Out of reach"), "got: {msg}");
        let n = data
            .get::<std::sync::Mutex<Vec<(u64, DamageEvent)>>>("damage_events")
            .unwrap()
            .lock()
            .unwrap()
            .len();
        assert_eq!(n, 1, "no hit queued out of range");

        // Dead target: refused.
        world.insert_one(hen, Dead::default()).unwrap();
        let msg = player_swing(&mut world, &data, hen, Vec3::new(1.0, 0.0, 0.0), &axe(), "Axe");
        assert!(msg.contains("Nothing in reach"), "got: {msg}");
    }

    /// A creature behind a shut door is not offered and so not hit (BUG-667), a nearer one past it
    /// does not hide one you can reach, and a low fence is reached over. RED with `blocked` never
    /// asked: the hen behind the door was the one faced.
    #[test]
    fn a_creature_behind_a_wall_is_not_the_one_you_face() {
        use humanity_ship::sight::ReachBlockers;
        use humanity_ship::wall_collision::WallSegment;

        let mut world = hecs::World::new();
        let (near, far) = (spawn_hen(&mut world), spawn_hen(&mut world));
        world.get::<&mut Transform>(near).unwrap().position = Vec3::new(0.0, 0.0, -1.2);
        world.get::<&mut Transform>(far).unwrap().position = Vec3::new(1.2, 0.0, -1.6);
        let eye = Vec3::new(0.0, 1.7, 0.0);
        let forward = Vec3::new(0.3, -1.0, -1.0).normalize();
        // Across the way to the near one only, 0.6 m off.
        let across = |y1: f32| [WallSegment { y0: 0.0, y1, ..WallSegment::at_every_height((-0.5, -0.6), (0.35, -0.6), 0.05) }];
        let faced = |walls: &[WallSegment]| {
            let here = ReachBlockers { walls, ..Default::default() };
            faced_creature(&world, eye, forward, |at| here.blocked(eye, at))
        };
        assert_eq!(faced(&[]), Some(near), "with nothing between, the nearest");
        assert_eq!(faced(&across(2.1)), Some(far), "behind a door it is out of reach, and the other is not");
        assert_eq!(faced(&across(0.6)), Some(near), "over a fence 0.6 m high it is in reach");
    }

    /// A combat death of the PLAYER publishes its cause to the same
    /// player_death slot environmental deaths use ("killed by a Wolf"),
    /// drops no loot, and a non-player kill delivers no pack loot. (v0.761)
    #[test]
    fn player_combat_death_records_cause_and_wolf_kills_grant_no_loot() {
        let mut world = hecs::World::new();
        let mut data = store_with_channels();
        data.insert(
            "player_death",
            std::sync::Mutex::new(Option::<String>::None),
        );

        let player = world.spawn((
            humanity_core::ecs::components::Controllable,
            Health { current: 8.0, max: 100.0 },
        ));
        let hen = spawn_hen(&mut world);

        let mut sys = CombatSystem::new();
        // A wolf bite kills the player.
        data.get::<std::sync::Mutex<Vec<(u64, DamageEvent)>>>("damage_events")
            .unwrap()
            .lock()
            .unwrap()
            .push((player.to_bits().into(), DamageEvent {
                damage_type: DamageType::Kinetic,
                amount: 10.0,
                source_name: Some("Wolf".to_string()),
                source_is_player: false,
                by: None,
                with: None,
            }));
        // The wolf also kills the hen: no loot for the player's pack.
        data.get::<std::sync::Mutex<Vec<(u64, DamageEvent)>>>("damage_events")
            .unwrap()
            .lock()
            .unwrap()
            .push((hen.to_bits().into(), DamageEvent {
                damage_type: DamageType::Kinetic,
                amount: 100.0,
                source_name: Some("Wolf".to_string()),
                source_is_player: false,
                by: None,
                with: None,
            }));
        sys.tick(&mut world, 0.016, &data);

        assert!(world.get::<&Dead>(player).is_ok(), "player died");
        let cause = data
            .get::<std::sync::Mutex<Option<String>>>("player_death")
            .unwrap()
            .lock()
            .unwrap()
            .clone();
        assert_eq!(cause.as_deref(), Some("killed by a Wolf"));

        assert!(world.get::<&Dead>(hen).is_ok(), "hen died to the wolf");
        let drops = data
            .get::<std::sync::Mutex<Vec<(String, u32)>>>("loot_drops")
            .unwrap()
            .lock()
            .unwrap()
            .clone();
        assert!(drops.is_empty(), "a wolf's kill is not the player's loot");
    }
}

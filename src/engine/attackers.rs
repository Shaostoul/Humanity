//! A SERVER'S ATTACKERS, HERE (alien invasions rung 5c, 2026-12-23; docs/design/alien-invasions.md, section 10).
//! Ten times a second the server says where those near this person are (`humanity_systems::attack_seen`). Here each
//! has a creature in this game's world, which is drawn, heard and struck like any other, but is moved by nothing
//! except what the server says of it. It is drawn a moment late, by the server's clock, with the same buffer other
//! people are (`net::sync::SnapshotBuffer`), so it goes smoothly and is never drawn anywhere it was not:
//! `NetSyncSystem` puts it there every frame.
//!
//! `take` is called for each picture as it is read (engine/attack_events.rs), before the words that came after it: the
//! last one to fall may be in the picture, and the end of it all in the next word. Tested with a server and
//! several games in src/engine/attack_events_tests.rs.

use glam::{Quat, Vec3};
use hecs::World;
use humanity_core::ecs::components::{Dead, Health};
use humanity_core::hot_reload::data_store::DataStore;
use humanity_systems::ai::PRACTICE_SHARE;
use humanity_systems::attack_guns::{self, Guns};
use humanity_systems::attack_seen::{self, doing, Seen, Theirs};
use humanity_systems::attacks::{self, AttackGround, Body, BodyIs, Runs, Sound, Ways};
use humanity_systems::combat::damage::{DamageEvent, DamageType};
use humanity_systems::hit_feel::{self, Hit, What};

use crate::net::sync::{SnapshotBuffer, INTERP_DELAY_S};

/// The server's word of where they are, which arrived at `now_s` of this game's own clock.
pub(crate) fn take(world: &mut World, data: &DataStore, seen: &Seen, now_s: f64) {
    let Some(ground) = data.get::<AttackGround>(AttackGround::KEY).filter(|g| g.runs == Runs::Told) else { return };
    attacks::with(data, |a| {
        // The word that one is under way comes another way, and may be a step behind.
        let Some(now) = &mut a.now else { return };
        let Some(way) = data.get::<Ways>(attacks::WAYS_KEY).and_then(|w| w.get(&now.way)) else { return };
        let Some(origin) = ground.places.get(&way.zone).copied() else { return };
        attack_seen::guns(&mut now.guns, &seen.guns, |id| {
            let gun = data.get::<Guns>(attack_guns::KEY).and_then(|g| g.get(id));
            a.sounds.extend(gun.map(|g| (Sound::Shot, origin + Vec3::new(g.at.0, g.at.1, g.at.2))));
        });
        // Out of the attack while they are gone through, since the attack says what each of them is.
        let mut bodies = std::mem::take(&mut now.bodies);
        let mut there = vec![false; bodies.len()];
        for s in &seen.bodies {
            let i = s.index as usize;
            let Some(b) = bodies.get_mut(i) else { continue };
            there[i] = true;
            let (at, turned) = (origin + s.at, Quat::from_rotation_y(s.facing));
            let ahead = turned * Vec3::Z;
            let down = s.doing & doing::DOWN != 0;
            let had = b.entity.filter(|e| world.contains(*e));
            // It has fallen here already, or fell before this person was near enough to see it.
            if b.is == BodyIs::Down || (down && had.is_none()) {
                b.is = BodyIs::Down;
                continue;
            }
            let sent_s = f64::from(seen.at_ms) / 1000.0;
            let e = match had {
                Some(e) => {
                    if let Ok(mut buffer) = world.get::<&mut SnapshotBuffer>(e) {
                        buffer.push(at, turned, ahead * s.speed, now_s, sent_s);
                    }
                    e
                }
                None => {
                    // Of a kind nobody here knows: their files are older, or its species has not come yet.
                    let Some(e) = attacks::enter(world, data, now, i, at) else { continue };
                    let _ = world.insert(e, (Theirs(i), SnapshotBuffer::new(at, turned, ahead * s.speed, now_s, sent_s)));
                    *b = Body { entity: Some(e), ..Body::new(BodyIs::Here) };
                    e
                }
            };
            b.at = at.to_array();
            if let Ok(mut h) = world.get::<&mut Health>(e) {
                h.current = s.health * h.max;
                b.health = h.current;
            }
            if let Ok(mut about) = world.get::<&mut humanity_systems::ai::AboutTo>(e) {
                *about = attack_seen::about_to(s.doing);
            }
            let from = Some(at);
            if s.doing & doing::AT_DOOR != 0 {
                if let Some(door) = ground.at(way, way.door) {
                    hit_feel::push(data, Hit { from, by: Some(e), ..Hit::new(What::DoorHit, door) });
                }
            }
            if s.doing & doing::STRIKES != 0 {
                hit_feel::push(data, Hit { from, by: Some(e), share: PRACTICE_SHARE, ..Hit::new(What::Others, at + ahead) });
            }
            // Whoever struck it stood before it, near enough.
            if s.doing & doing::STRUCK != 0 {
                hit_feel::push(data, Hit { from: Some(at + ahead), struck: Some(e), share: PRACTICE_SHARE, ..Hit::new(What::Others, at) });
            }
            if down {
                b.is = BodyIs::Down;
                falls(world, data, e, s.doing & doing::BY_YOU != 0);
            }
        }
        if seen.whole {
            for (b, _) in bodies.iter_mut().zip(there).filter(|(b, there)| b.is == BodyIs::Here && !there) {
                b.is = BodyIs::Gone;
            }
        }
        now.bodies = bodies;
    });
}

/// The server says it is dead. From here on it is this game's own, which has it fall, lie there and be gone after a
/// while as any creature does, and gives what it carried to whoever brought it down.
fn falls(world: &mut World, data: &DataStore, e: hecs::Entity, by_you: bool) {
    let _ = world.remove::<(Theirs, SnapshotBuffer)>(e);
    if let Ok(mut h) = world.get::<&mut Health>(e) {
        h.current = 0.0;
    }
    // Of nothing: the blow itself has been felt.
    let last = DamageEvent { damage_type: DamageType::Kinetic, amount: 0.0, source_name: None, source_is_player: by_you, by: None, with: None };
    if let Some(Ok(mut all)) = data.get::<std::sync::Mutex<Vec<(u64, DamageEvent)>>>("damage_events").map(|m| m.lock()) {
        all.push((e.to_bits().into(), last));
    }
}

/// Which of the server's moments the one at place `body` is drawn at, in the milliseconds of its clock; None for one
/// that is not here.
pub(crate) fn drawn_at_ms(world: &World, body: usize, now_s: f64) -> Option<u32> {
    let mut q = world.query::<(&Theirs, &SnapshotBuffer, Option<&Dead>)>();
    let found = q.iter().find(|(t, _, dead)| t.0 == body && dead.is_none()).map(|(_, b, _)| b.moment(now_s - INTERP_DELAY_S));
    found.map(|s| (s * 1000.0).max(0.0) as u32)
}

//! WHERE CREATURES MAY WALK (alien invasions rung 1, 2026-12-22; docs/design/alien-invasions.md,
//! section 10): once a frame, before the systems tick, what stands in a body's way aboard is put
//! into the data store for the creature behaviour to read (`humanity_systems::ai::CreatureGround`).
//!
//! It is what the player's own walk meets (`frame_collide_drive.rs`), so a creature and the player
//! are stopped by the same things: the ship's walls, the doors shut at this moment, the lifts'
//! landing doors and the ladder gates, the built pieces and the furniture; and the floors of each
//! storey a creature stands on, or that the stairs near them lead to. An automatic door opens for people and for the home's animals, never
//! for a hostile creature (`doors::animals_a_door_opens_for`), so to an attacker a shut door is a
//! wall until somebody opens it.
//!
//! Only while a creature that moves by the behaviour system (`AIBehavior`, and not a server's attacker) is in the world, or something grows
//! there (engine/attack_growth.rs), and only
//! aboard: off the ship there is no ground and a creature goes straight, as it always did (a planet
//! has no walls but the pieces built on it, which rung 1 leaves out).

use crate::engine::state::EngineState;
use glam::Vec3;
use humanity_core::ecs::components::{AIBehavior, Transform};
use humanity_ship::crowd_nav::{floor::floor_rects_near, ship_climbs, Climb, CrowdParams};
use humanity_ship::sight::ship_slabs;
use humanity_ship::wall_collision::{WallSegment, EYE_HEIGHT_M};
use humanity_systems::ai::{near, CreatureGround, NEAR_M, PLAYER_FEET_KEY};

/// The walking numbers of creatures in the data store (data/crowd/creatures.ron, engine/registries.rs).
pub(crate) const PARAMS_KEY: &str = "creature_walk";

/// Where the player's feet are, in the home's metres: under the camera, which is the player on foot,
/// or under where they left their body while the build editor or the character showroom has the
/// camera. Never the player entity's Transform, which walking does not move (BUG-664).
pub(crate) fn player_feet(state: &EngineState) -> Vec3 {
    let build = &state.gui_state.build;
    let eye = if build.showroom_active {
        state.showroom_return_pos
    } else if build.construction_active {
        state.construction_return_pos
    } else {
        state.camera.position
    };
    crate::engine::ipc::camera_home_position(eye, state.home_frame()) - Vec3::Y * state.controller.eye_height()
}

/// Put this frame's ground into the data store, or take it out when no creature needs it. Where the
/// player stands goes in every frame.
pub(crate) fn refresh(state: &mut EngineState) {
    let player = player_feet(state);
    state.data_store.insert(PLAYER_FEET_KEY, player);
    let world = &state.game_world.world;
    let creatures: Vec<Vec3> = world.query::<(&AIBehavior, &Transform)>().without::<&humanity_systems::attack_seen::Theirs>().iter().map(|(_, t)| t.position).collect();
    // What grows spreads round the same walls.
    let growing = crate::engine::attack_growth::places(state);
    let sent_to: Vec<Vec3> = world.query::<&humanity_systems::ai::Errand>().iter().map(|e| e.to).collect();
    if creatures.is_empty() && growing.is_empty() || !crate::engine::crowd_walk::can_walk_here(state) {
        if state.data_store.contains(CreatureGround::KEY) {
            state.data_store.remove(CreatureGround::KEY);
        }
        return;
    }
    crate::engine::crowd_walk::refresh_furniture(state);

    let world = &state.game_world.world;
    // A player none of them can notice adds no walls: an attack may be a street away from them.
    let player_near = Some(&player).filter(|p| creatures.iter().any(|c| c.distance(**p) < NEAR_M));
    let all_near = near(creatures.iter().chain(&growing).chain(&sent_to).chain(player_near).copied());
    let near = |w: &WallSegment| all_near(w.a, w.b);
    let ship = state.gui_state.build.ship_structure.as_ref();
    let mut walls: Vec<WallSegment> = state.wall_colliders.iter().chain(&state.shut_doors).filter(|w| near(w)).copied().collect();
    walls.extend(crate::engine::footing::shut_gates(ship, &state.elevator_state, false).into_iter().filter(|w| near(w)));

    // Each storey a creature stands on, something grows on, or the stairs near them lead to: its floors, and the built
    // pieces a body there meets.
    let zone_near = |z: &humanity_ship::ship_structure::ShipZone| all_near((z.origin.0, z.origin.2), (z.origin.0 + z.body.width, z.origin.2 + z.body.depth));
    let mut climbs: Vec<Climb> = ship.map(|s| ship_climbs(s, zone_near)).unwrap_or_default();
    climbs.retain(|k| all_near((k.low.x, k.low.z), (k.high.x, k.high.z)));
    let blueprints = state.data_store.get::<humanity_systems::construction::BlueprintRegistry>("blueprint_registry");
    let mut floors: Vec<(f32, Vec<_>)> = Vec::new();
    let ends: Vec<Vec3> = climbs.iter().flat_map(|k| [k.low, k.high]).collect();
    for c in ends.iter().chain(&creatures).chain(&growing) {
        if floors.iter().any(|(y, _)| (y - c.y).abs() < 0.1) {
            continue;
        }
        floors.push((c.y, ship.map(|s| floor_rects_near(s, c.y, &all_near)).unwrap_or_default()));
        let eye = *c + Vec3::Y * EYE_HEIGHT_M;
        walls.extend(crate::engine::build_place::built_piece_segments(world, blueprints, None, eye, EYE_HEIGHT_M).into_iter().filter(|w| near(w)));
    }
    let ground = CreatureGround {
        walls,
        furniture: state.animation.walk.furniture().to_vec(),
        floors,
        climbs,
        slabs: ship.map(|s| ship_slabs(s).filter(|b| all_near((b.min.x, b.min.z), (b.max.x, b.max.z))).collect()).unwrap_or_default(),
        params: state.data_store.get::<CrowdParams>(PARAMS_KEY).copied().unwrap_or_default(),
        player_run_mps: Some(state.controller.speed * state.controller.sprint_factor),
    };
    state.data_store.insert(CreatureGround::KEY, ground);
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_core::ecs::components::{Controllable, Creature, Faction, Health};
    use humanity_ship::wall_collision::sight_blocked;

    /// The attacker in the world and where its feet are.
    fn attacker(state: &EngineState) -> (hecs::Entity, Vec3) {
        let world = &state.game_world.world;
        let mut found = world.query::<(hecs::Entity, &Creature, &Faction, &Transform)>();
        let (e, _, _, t) = found.iter().next().expect("the attacker is in the world");
        (e, t.position)
    }

    fn player_health(state: &EngineState) -> f32 {
        state.game_world.world.query::<(&Controllable, &Health)>().iter().next().expect("the player").1.current
    }

    /// ONE ATTACKER AT THE SHIPPED HOME'S FRONT DOOR (alien invasions rung 1): the engine with no
    /// window, the real homestead, its real doors and the frame's own step. A creature spawned as an
    /// attacker in the garden, the player inside by themselves: for 20 s every door between them is
    /// shut and it never gets in nor bites. Then the player walks out through the front door, which
    /// opens for them, and it is on them. At no step does it pass a wall or a door that is shut.
    ///
    /// The hens go first: they open their own doors, and an attacker may well come in behind one.
    ///
    /// RED, 2026-12-22, the first time it ran, with a creature reading the player entity's Transform:
    /// it stood at the wall by the shut place the player had appeared at, 1.5 m from the player who
    /// had walked out past it, 1.7 m up in the air, and never bit (BUG-664).
    #[test]
    fn an_attacker_stays_outside_the_home_until_a_door_opens() {
        let data = std::path::PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data");
        let mut s = crate::engine::sim_verbs::Session::boot(&data).expect("the homestead entered with no GPU");
        let say = |s: &mut crate::engine::sim_verbs::Session, verbs: &str| {
            let (r, _) = s.handle(&format!("{{\"do\":\"verbs\",\"verbs\":{verbs}}}"));
            assert_eq!(r["ok"], true, "{r}");
        };
        // In the garden, 6 m from the front door (data/homes/homestead.ron: x 31 to 32, z 34.05),
        // facing away from the house, with the attacker 4 m further on; then inside the living room.
        say(&mut s, r#"{"spawn_creature":"0"}"#);
        s.step_for(0.1);
        say(&mut s, r#"{"walk":"1","cam":"31.5,1.7,28.0,0,0"}"#);
        s.step_for(0.1);
        say(&mut s, r#"{"spawn_creature":"hive_drone,4,attacker"}"#);
        s.step_for(0.02);
        say(&mut s, r#"{"walk":"1","cam":"30.4,1.7,37.0,0,0"}"#);

        let mut last = attacker(&s.state).1;
        assert!((last.z - 24.0).abs() < 1.0 && last.y.abs() < 0.05, "it starts in the garden, on the ground, at {last:?}");
        let health = player_health(&s.state);
        // One step of the world: where the attacker got to, having passed nothing shut on the way.
        let mut watched = |s: &mut crate::engine::sim_verbs::Session| {
            let eye = last.y + EYE_HEIGHT_M;
            let shut: Vec<[f32; 4]> = s.state.wall_colliders.iter().chain(&s.state.shut_doors).filter(|w| w.stops_body(eye)).map(|w| [w.a.0, w.a.1, w.b.0, w.b.1]).collect();
            s.step_for(1.0 / 60.0);
            let now = attacker(&s.state).1;
            assert!(!sight_blocked((last.x, last.z), (now.x, now.z), &shut), "it passed a wall or a shut door between {last:?} and {now:?}");
            last = now;
            now
        };
        let mut at = Vec3::ZERO;
        for _ in 0..20 * 60 {
            at = watched(&mut s);
            assert!(at.z < 34.05, "it got into the house with the doors shut, at {at:?}");
        }
        assert!(at.z > 32.0, "it came up to the house and waits there, not at {at:?}");
        assert_eq!(player_health(&s.state), health, "nobody was bitten through the wall");

        // The player walks out by the front door.
        say(&mut s, r#"{"walk":"1","cam":"31.5,1.7,36.0,0,0"}"#);
        say(&mut s, r#"{"hold":"forward","hold_s":"0.8"}"#);
        let (mut bitten, mut attacked) = (false, 0);
        for _ in 0..10 * 60 {
            watched(&mut s);
            bitten |= player_health(&s.state) < health;
            let (e, _) = attacker(&s.state);
            attacked += (s.state.game_world.world.get::<&AIBehavior>(e).unwrap().state == "attacking") as u32;
        }
        let eye = s.state.camera.position;
        assert!(eye.z < 34.0, "the player walked out: the eye is at {eye:?}");
        let (e, at) = attacker(&s.state);
        let doing = s.state.game_world.world.get::<&AIBehavior>(e).unwrap().state.clone();
        assert!(bitten, "it had the player in reach and never bit: it is {doing} at {at:?} ({attacked} steps attacking), the player at {eye:?}");
        s.finish();
    }

    /// WHAT CANNOT BITE YOU THROUGH THE DOOR, YOU CANNOT HIT THROUGH IT (BUG-667): the attacker waits
    /// outside the shipped home's shut front door, the player stands 0.6 m behind it and swings. The
    /// game offers nothing and nothing is hit; beside it in the garden the same swing lands.
    #[test]
    fn you_do_not_hit_an_attacker_through_the_shut_front_door() {
        let data = std::path::PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data");
        let mut s = crate::engine::sim_verbs::Session::boot(&data).expect("the homestead entered with no GPU");
        let say = |s: &mut crate::engine::sim_verbs::Session, verbs: &str| {
            let (r, _) = s.handle(&format!("{{\"do\":\"verbs\",\"verbs\":{verbs}}}"));
            assert_eq!(r["ok"], true, "{r}");
        };
        say(&mut s, r#"{"spawn_creature":"0"}"#);
        s.step_for(0.1);
        say(&mut s, r#"{"walk":"1","cam":"31.5,1.7,28.0,0,0"}"#);
        s.step_for(0.1);
        say(&mut s, r#"{"spawn_creature":"hive_drone,4,attacker"}"#);
        s.step_for(0.02);
        say(&mut s, r#"{"walk":"1","cam":"31.5,1.7,34.65,0,-0.75"}"#);
        s.step_for(6.0);
        let (e, at) = attacker(&s.state);
        let its_health = |s: &crate::engine::sim_verbs::Session| s.state.game_world.world.get::<&Health>(e).unwrap().current;
        let whole = its_health(&s);
        assert!(at.z < 34.05 && at.distance(Vec3::new(31.5, 0.0, 34.65)) < 2.0, "the test means nothing unless it stands just outside: {at:?}");
        assert_eq!(s.state.targeted_livestock, None, "the game offers a creature through the shut door");
        assert_eq!(s.state.gui_state.world_people.livestock_prompt, "");
        s.state.gui_state.acting.pending_swing = true;
        s.step_for(1.0);
        assert_eq!(its_health(&s), whole, "it was hit through the shut door");

        say(&mut s, &format!(r#"{{"walk":"1","cam":"{},1.7,{},3.1416,-0.9"}}"#, at.x, at.z - 1.2));
        s.step_for(0.1);
        assert_eq!(s.state.targeted_livestock, Some(e), "beside it in the garden it is the one you face, at {:?}", attacker(&s.state).1);
        s.state.gui_state.acting.pending_swing = true;
        s.step_for(0.1);
        assert!(its_health(&s) < whole, "the swing lands: {}", s.state.gui_state.acting.ability_status);
        s.finish();
    }

    /// data/crowd/creatures.ron parses whole: a misspelt number would otherwise fall back to the
    /// defaults with only a log line to say so.
    #[test]
    fn the_creatures_walking_rules_in_data_parse() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/crowd/creatures.ron");
        let p = humanity_systems::ai::walk_from_ron(&std::fs::read(&path).expect("data/crowd/creatures.ron is there")).expect("it parses");
        assert!(p.accel > 0.0 && p.turn_rate > 0.0 && p.arrive_m > 0.0 && p.tau > 0.0, "the rules make sense: {p:?}");
        assert!(p.arrive_m < 0.4, "an attacker must come nearer than its bite reaches before it counts as there: {}", p.arrive_m);
    }
}

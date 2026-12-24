//! What a creature notices people by (docs/design/alien-invasions.md, section 10, rung 6c).
//!
//! An attacker at work in an open yard, looking along +z, and one person who walks a line past it. It usually notices somebody
//! from 8 m. A person can run at 4 m/s there, so 1.4 is a walk and 0.7 a creep.

use super::*;
use crate::ai::{make_attacker, AISystem, Errand, Fights, Leaves, Strikes, PLAYER_FEET_KEY};
use humanity_core::ecs::components::{AIBehavior, Controllable, Creature, Health, Transform, Velocity};
use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;
use humanity_ship::crowd_nav::{CrowdParams, FloorRect};
use humanity_ship::wall_collision::WallSegment;

const DT: f32 = 1.0 / 30.0;

fn eyes() -> Sense {
    Sense { wide_deg: 130.0, ..Sense::default() }
}

fn ears() -> Sense {
    Sense { by_ear: true, still: 0.15, running: 2.5, ..Sense::default() }
}

fn feels() -> Sense {
    Sense { through_walls: true, still: 0.0, running: 2.0, ..Sense::default() }
}

struct Yard {
    world: hecs::World,
    data: DataStore,
    ai: AISystem,
    it: hecs::Entity,
}

impl Yard {
    /// One with this sense at work in the middle; with a wall 2 m to its right, along the yard.
    fn new(sense: Sense, walled: bool, past_walls: bool) -> Yard {
        let mut data = DataStore::new();
        let wall = WallSegment { y0: 0.0, y1: 3.0, ..WallSegment::at_every_height((2.0, -30.0), (2.0, 30.0), 0.05) };
        data.insert(
            CreatureGround::KEY,
            CreatureGround {
                walls: if walled { vec![wall] } else { vec![] },
                floors: vec![(0.0, vec![FloorRect { min: (-30.0, -30.0), max: (30.0, 30.0) }])],
                params: CrowdParams::default(),
                player_run_mps: Some(4.0),
                ..Default::default()
            },
        );
        let mut world = hecs::World::new();
        world.spawn((Controllable, Transform::default(), Health { current: 100.0, max: 100.0 }));
        let it = world.spawn((
            Transform::default(),
            Health { current: 50.0, max: 50.0 },
            Velocity::default(),
            Creature { def_id: "x".into(), anchor: Vec3::ZERO, range: 0.0, phase: 0.0, speed: 1.0, tint: [1.0; 3], body_side: 0.5 },
            Fights { speed_mps: 3.0, gathers: 6.0, turns: 4.0, strikes: Strikes { blow: 1.0, door: 1.0, every_s: 1.0, leaves: Leaves::Nothing }, sense },
            Errand { to: Vec3::ZERO, facing: Vec3::Z, near_m: 1.0, notice_m: 8.0, past_walls, deafened: false, leaves: false, within: None },
        ));
        make_attacker(&mut world, it);
        Yard { world, data, ai: AISystem::new(), it }
    }

    /// The person walks from `from` at `v` for `s` seconds: does it go for them at any moment of it?
    fn goes_for(&mut self, from: Vec3, v: Vec3, s: f32) -> bool {
        (0..(s / DT) as usize).any(|i| {
            self.data.insert(PLAYER_FEET_KEY, from + v * (i as f32 * DT));
            self.ai.tick(&mut self.world, DT, &self.data);
            self.after_them()
        })
    }

    /// They stand at `at` for `s` seconds, whatever it does.
    fn stand(&mut self, at: Vec3, s: f32) {
        self.data.insert(PLAYER_FEET_KEY, at);
        for _ in 0..(s / DT) as usize {
            self.ai.tick(&mut self.world, DT, &self.data);
        }
    }

    fn after_them(&self) -> bool {
        self.world.get::<&AIBehavior>(self.it).unwrap().target.is_some()
    }
}

fn notices(sense: Sense, from: Vec3, v: Vec3) -> bool {
    Yard::new(sense, false, true).goes_for(from, v, 2.0)
}

/// EACH SENSE CAN BE HIDDEN FROM IN ITS OWN WAY, and in no other: eyes from behind, ears by standing still or creeping, and one that
/// feels the ground only by standing still.
///
/// RED 2026-12-23 with eyes that see behind them.
#[test]
fn each_sense_is_hidden_from_in_its_own_way() {
    let (ahead, behind) = (Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -5.0));
    let (still, creeps, walks, runs) = (Vec3::ZERO, Vec3::X * 0.7, Vec3::X * 1.4, Vec3::X * 4.0);
    assert!(notices(eyes(), ahead, still) && !notices(eyes(), behind, runs), "eyes see what is in front, however still");
    assert!(notices(ears(), behind, walks) && !notices(ears(), ahead, still) && !notices(ears(), ahead, creeps), "ears hear steps");
    assert!(notices(feels(), behind, walks) && !notices(feels(), Vec3::Z * 2.0, still), "it feels steps");
    // From further off than usual, somebody who runs.
    let far = Vec3::new(-4.0, 0.0, -14.0);
    assert!(notices(ears(), far, runs) && !notices(ears(), far, walks) && !notices(eyes(), -far, runs));
}

/// A WALL HIDES SOMEBODY FROM ALL BUT ONE THAT FEELS THE GROUND, and not from that one either, unless it is at a door that is the
/// only way to them: then it stays at the door.
///
/// RED 2026-12-23 with every sense going through walls: one with eyes saw through it.
#[test]
fn a_wall_hides_from_all_but_one_that_feels_the_ground() {
    let past = |sense, walled, past_walls| Yard::new(sense, walled, past_walls).goes_for(Vec3::new(3.0, 0.0, 5.0), Vec3::NEG_Z * 1.4, 2.0);
    for sense in [eyes(), ears()] {
        assert!(past(sense, false, true) && !past(sense, true, true), "{sense:?}");
    }
    assert!(past(feels(), true, true) && !past(feels(), true, false));
}

/// WHERE IT IS LOUD, NOBODY'S STEPS ARE HEARD. One that sees them, or feels them, is not misled.
///
/// RED 2026-12-23 with the noise drowning out all but the steps: ears heard somebody run past.
#[test]
fn loud_noise_drowns_out_steps() {
    let runs_past = |sense| {
        let mut y = Yard::new(sense, false, true);
        y.world.get::<&mut Errand>(y.it).unwrap().deafened = true;
        y.goes_for(Vec3::new(-4.0, 0.0, 5.0), Vec3::X * 4.0, 2.0)
    };
    assert!(!runs_past(ears()) && runs_past(eyes()) && runs_past(feels()));
}

/// WHOEVER STRIKES ONE IS NOTICED, from behind too. And one that has lost somebody goes on after them for a few seconds, and then
/// goes back to what it came for.
///
/// RED 2026-12-23 twice: with a blow not telling it who struck, and with it never giving anybody up.
#[test]
fn whoever_strikes_one_is_noticed_and_it_forgets_in_time() {
    let mut y = Yard::new(eyes(), false, true);
    let behind = Vec3::new(0.0, 0.0, -1.5);
    assert!(!y.goes_for(behind, Vec3::ZERO, 1.0), "it does not know they are there");
    y.world.get::<&mut Health>(y.it).unwrap().current -= 5.0;
    assert!(y.goes_for(behind, Vec3::ZERO, DT * 1.5), "it was struck");
    // They are gone, too far off for anything.
    let gone = Vec3::new(0.0, 0.0, -25.0);
    y.stand(gone, KEPT_S * 0.7);
    assert!(y.after_them(), "it looks for them");
    y.stand(gone, KEPT_S * 0.5);
    assert!(!y.after_them(), "it has given them up");
}

/// A sense that is no sense is refused.
#[test]
fn a_sense_that_is_none_is_refused() {
    let bad = [Sense { wide_deg: 0.0, ..eyes() }, Sense { wide_deg: 400.0, ..eyes() }, Sense { still: -1.0, ..ears() }, Sense { running: f32::NAN, ..ears() }];
    assert!(bad.iter().all(Sense::wrong) && ![eyes(), ears(), feels(), Sense::default()].iter().any(Sense::wrong));
}

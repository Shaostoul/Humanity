//! What the eyes did (engine/doings.rs): all the way round, and up at the sky from a seat.

use super::*;
use std::f32::consts::{PI, TAU};

const RULE: Rule = Rule { sides: 4, sky_up_deg: 20.0, sky_for_s: 5.0 };
const DT: f32 = 1.0 / 30.0;

fn eyes(yaw: f32, up_deg: f32, sits: bool) -> Option<Looks> {
    Some(Looks { yaw, up: up_deg.to_radians(), sits })
}

/// Turn from `from` to `to`, in small steps; how often they have looked all round by then.
fn turn(d: &mut Doings, from: f32, to: f32) -> usize {
    (0..=90).flat_map(|n| d.step(&RULE, eyes(from + (to - from) * n as f32 / 90.0, 0.0, false), DT)).filter(|a| *a == ACT_LOOK).count()
}

#[test]
fn looking_round_is_looking_to_every_side() {
    for start in [0.0, 1.0, -2.5, 40.0] {
        let mut d = Doings::default();
        assert_eq!(turn(&mut d, start, start), 0, "standing still from {start}");
        assert_eq!(turn(&mut d, start, start + PI * 0.9), 0, "half round and back");
        assert_eq!(turn(&mut d, start + PI * 0.9, start), 0);
        assert_eq!(turn(&mut d, start, start - PI * 0.9), 1, "and the other half: all of it was seen, either way about");
    }
    // Once round is once, and round again is again.
    let mut d = Doings::default();
    assert_eq!((turn(&mut d, 0.0, TAU * 0.99), turn(&mut d, 0.0, TAU * 0.99)), (1, 1));
}

/// A page opened over the world ends a look begun: what they saw before it does not count with what they see after.
#[test]
fn a_page_over_the_world_ends_a_look() {
    let mut d = Doings::default();
    turn(&mut d, 0.0, PI * 0.9);
    assert!(d.step(&RULE, None, DT).is_empty());
    assert_eq!(turn(&mut d, 0.0, -PI * 0.9), 0);
}

/// Seconds of looking as `l` says; how often the sky was watched.
fn watch(d: &mut Doings, l: Option<Looks>, s: f32) -> usize {
    (0..(s / DT).round() as u32).flat_map(|_| d.step(&RULE, l, DT)).filter(|a| *a == ACT_SKY).count()
}

#[test]
fn the_sky_is_watched_from_a_seat_for_a_while() {
    let up = eyes(0.3, 35.0, true);
    let mut d = Doings::default();
    // Looking ahead first: a look up counts only once the eyes were down.
    assert_eq!(watch(&mut d, eyes(0.3, 5.0, true), 20.0), 0, "sat down, looking ahead");
    assert_eq!(watch(&mut d, eyes(0.3, 35.0, false), 20.0), 0, "standing");
    assert_eq!(watch(&mut d, up, 4.5), 0, "not long enough");
    assert_eq!(watch(&mut d, eyes(0.3, 5.0, true), 0.1), 0);
    assert_eq!(watch(&mut d, up, 4.5), 0, "begun again after looking away");
    assert_eq!(watch(&mut d, up, 30.0), 1, "told once, however long they stay");
    watch(&mut d, None, 0.1);
    assert_eq!(watch(&mut d, up, 6.0), 1, "and again another time");
}

/// The shipped file reads, can be edited, and says what is wrong with a line that cannot be.
#[test]
fn the_rule_is_a_file() {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(DOINGS_FILE);
    let text = std::fs::read_to_string(path).expect("data/world/doings.ron");
    let shipped = Rule::parse(&text).expect("it reads");
    assert!(shipped.sides >= 3 && shipped.sky_for_s > 0.0, "a glance is no look round: {shipped:?}");
    for (was, wrong, says) in [("sides: 4", "sides: 1", "sides is 2 to 32"), ("sky_up_deg: 20.0", "sky_up_deg: 95.0", "0 to 80")] {
        assert!(text.contains(was), "the file has {was:?}");
        let why = Rule::parse(&text.replace(was, wrong)).unwrap_err();
        assert!(why.contains(says) && why.contains(DOINGS_FILE), "{why}");
    }
    // Every act the game tells of is one the quests know.
    for act in [ACT_LOOK, ACT_SKY] {
        assert!(humanity_systems::quests::ACTS.contains(&act));
    }
}

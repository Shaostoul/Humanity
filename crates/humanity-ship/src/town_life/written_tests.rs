//! The rounds written out point by point (`town_life::written`), on the ship the game ships: nobody on one meets anybody, walks
//! through anything or sits down beside a seat. Its readers are the planner's (tests.rs), shown something wrong there first.

use super::*;
use crate::town_life::written::{people_on, At, Leg};

/// How far their walk goes round once, seconds, looked at every half second.
fn once_round(day: &TownDay, r: Rhythm, mut see: impl FnMut(f64, &[(Here, Option<At>)])) {
    // Noon of the third day, when rounds begin; an hour and a half is more than three times the longest.
    let noon = 60.0 * 3600.0 / r.rate;
    for k in 0..(90 * 60 * 2) {
        let t = noon + f64::from(k) * 0.5;
        if r.rate > 1.0 && !within(day.elsewhere.hours, r.hour(t)) {
            break;
        }
        see(t, &people_on(day, r, t));
    }
}

/// Nobody comes nearer to another than two people pass, however fast the clock runs; there is always somebody up there by
/// day (with a clock no faster than 20 times life: a round takes nine minutes at least, which is half a day at 72) and nobody at night; and two computers that ask at the same moment have the same people.
#[test]
fn nobody_on_a_round_written_out_meets_another() {
    let day = day();
    assert!(day.elsewhere.rounds.len() > 3, "the town hall's roof has its people");
    for rate in [1.0, 5.0, 20.0, 72.0, 120.0] {
        let (mut bad, mut most, mut empty) = (Vec::new(), 0, 0);
        once_round(&day, rhythm(rate), |t, people| {
            let here: Vec<Here> = people.iter().map(|p| p.0).collect();
            bad.extend(too_near(&here, t, day.apart_m));
            let up = here.iter().filter(|h| h.feet.y > 3.0).count();
            (most, empty) = (most.max(up), empty + usize::from(up == 0));
            for (i, h) in here.iter().enumerate() {
                assert!(here[i + 1..].iter().all(|o| o.id != h.id), "{} is there twice at {t}", h.id);
            }
        });
        assert!(bad.is_empty(), "with the clock at {rate}: {} times, the first: {}", bad.len(), bad[0]);
        assert!(rate > 20.0 || (most >= 3 && empty == 0), "with the clock at {rate}: {most} on the roof at the most, and nobody for {} s", empty / 2);
    }
    assert!(people_on(&day, rhythm(1.0), 48.0 * 3600.0 + 2.0 * 3600.0).is_empty(), "nobody at two in the morning");
    let (a, b) = (people_on(&day, rhythm(1.0), 216_123.4), people_on(&TownDay::parse(&text(FILE)).expect("reads"), rhythm(1.0), 216_123.4));
    assert_eq!(a, b);
}

/// They walk through no wall, board or bench, never jump, and are on the floor, the stair or the soil.
#[test]
fn a_round_written_out_goes_round_what_stands_there() {
    let (day, w) = (day(), world());
    let (mut bad, mut jumps) = (Vec::new(), Vec::new());
    let mut before: HashMap<u32, Here> = HashMap::new();
    once_round(&day, rhythm(1.0), |t, people| {
        let here: Vec<Here> = people.iter().map(|p| p.0).collect();
        bad.extend(in_a_wall(w, &here, t));
        jumps.extend(here.iter().filter_map(|h| Some((h, before.get(&h.id)?.feet.distance(h.feet)))).filter(|(_, m)| *m > 1.0).map(|(h, m)| format!("{} went {m:.2} m in half a second, to {:?}", h.id, h.feet)));
        before = here.iter().map(|h| (h.id, *h)).collect();
    });
    assert!(bad.is_empty(), "{} times, the first: {}", bad.len(), bad[0]);
    assert!(jumps.is_empty(), "{jumps:?}");
}

/// Whoever sits down stands before a seat of the ship's, looking the way it looks; whoever tends a bush stands on the soil.
/// (Where a seat is on its bench: data/characters/interactions.ron, held to it by engine/town_life_tests.rs.)
#[test]
fn every_stop_of_a_round_written_out_is_at_something() {
    let (day, w) = (day(), world());
    let mut seats = 0;
    for r in &day.elsewhere.rounds {
        let mut at = Vec3::ZERO;
        for leg in &r.way {
            match leg {
                Leg::To(x, y, z) => at = Vec3::new(*x, *y, *z),
                Leg::Tend { .. } => assert!((at.y - 3.86).abs() < 0.01, "{}: tends a bush at {at:?}, off the soil", r.id),
                Leg::Sit { look, .. } => {
                    let here = at + w.corner;
                    let near = w.pieces.iter().filter(|(id, f)| id.contains("bench") && f.stops_body(here.y)).map(|(id, f)| (f.distance(here.x, here.z), id)).min_by(|a, b| a.0.total_cmp(&b.0));
                    let (off, id) = near.expect("a bench on the roof");
                    assert!((0.2..0.6).contains(&off), "{}: sits down {off:.2} m from {id} at {at:?}", r.id);
                    // A step toward what they look at is a step away from the bench.
                    let ahead = here + Vec3::new(look.0 - at.x, 0.0, look.1 - at.z).normalize_or_zero() * 0.3;
                    let f = &w.pieces.iter().find(|(p, _)| p == id).expect("that bench").1;
                    assert!(f.distance(ahead.x, ahead.z) > off + 0.25, "{}: sits on {id} the wrong way round", r.id);
                    seats += 1;
                }
                Leg::Stand { .. } => {}
            }
        }
    }
    assert!(seats >= 2, "somebody sits: {seats}");
}

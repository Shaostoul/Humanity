//! Tests of a home's pools and spouts (engine/home_water.rs).

use super::*;
use crate::renderer::moving_water::fountain::Fountains;
use humanity_ship::wall_collision::SegmentKind;

const PULL: f32 = 9.80665;

fn made() -> Made {
    Fountains::parse(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/water/fountains.ron"))).expect("the shipped file reads").made
}

/// A square bowl: `half` metres to its inside, its rim 10 cm wide and `high`, the floor round it `down` under its bottom.
fn bowl(half: f32, high: f32, down: f32) -> Arc<Basin> {
    Arc::new(Basin::round((0.0, 0.0), 3.0, 0.02, move |x, z| {
        let far = x.abs().max(z.abs());
        if far < half { 0.0 } else if far < half + 0.1 { high } else { -down }
    }))
}

fn up(height: f32) -> Vec3 {
    Vec3::Y * (2.0 * PULL * height).sqrt()
}

/// A jet in a pool belongs to that pool; one beside it stands on its own, on the floor where it lands.
#[test]
fn a_spout_goes_into_the_pool_it_lands_in() {
    let pool = (1, Vec3::new(5.0, 0.0, 5.0), 0.3, bowl(1.5, 0.45, 0.0));
    let spouts = [
        (10, Vec3::new(5.0, 0.35, 5.0), up(1.2), 0.012, true),
        // From beside it, over the rim into it.
        (11, Vec3::new(5.0, 0.0, 2.5), Vec3::new(0.0, 4.0, 3.0), 0.012, true),
        (12, Vec3::new(9.0, 0.5, 5.0), Vec3::new(2.0, 0.0, 0.0), 0.012, true),
    ];
    let (all, flights) = stand(vec![pool], &spouts, Fall::plain(PULL), &made(), |_| 0.0);
    let of = |id: u64| all.iter().find(|f| f.0 == id).unwrap_or_else(|| panic!("no fountain {id}"));
    assert_eq!(all.len(), 2);
    assert_eq!(of(1).2.spouts.len(), 2);
    assert_eq!(of(1).2.spouts[1].at, (0.0, 0.0, -2.5), "as the pool has it");
    // Half a metre down: 0.319 s, and 64 cm on.
    let alone = of(12);
    assert!(alone.2.pool.is_none() && alone.1.distance(Vec3::new(9.639, 0.0, 5.0)) < 2.0e-3, "it lands at {}", alone.1);
    let flew = flights.iter().find(|f| f.0 == 12).expect("its flight is told").1;
    assert!((flew - 0.3193).abs() < 1.0e-3, "{flew} s");
}

/// In the ring a jet does not come down where it went up: a tall one in a narrow pool misses it.
#[test]
fn the_rings_turn_carries_a_tall_jet_out_of_a_narrow_pool() {
    let jet = [(10, Vec3::new(0.0, 0.05, 0.0), up(5.0), 0.012, true)];
    let ring = Fall { turn: Vec3::NEG_X * (PULL / 2286.0).sqrt(), pull: PULL };
    let into = |half: f32, fall: Fall| {
        let (all, _) = stand(vec![(1, Vec3::ZERO, 0.05, bowl(half, 0.1, 0.0))], &jet, fall, &made(), |_| 0.0);
        all.iter().find(|f| f.0 == 1).expect("the pool stands").2.spouts.len()
    };
    assert_eq!((into(0.6, Fall::plain(PULL)), into(0.6, ring), into(1.2, ring)), (1, 0, 1));
}

/// A bowl that is full and gets more runs over at its rim into the pool below, and gives on all that it gets.
#[test]
fn a_full_bowl_runs_over_into_the_one_below() {
    let above = |level: f32| (1, Vec3::new(0.0, 1.0, 0.0), level, bowl(0.4, 0.2, 1.0));
    let below = || (2, Vec3::ZERO, 0.3, bowl(1.5, 0.45, 0.0));
    let jet = |on: bool| [(10, Vec3::new(0.0, 1.21, 0.0), up(0.6), 0.02, on)];
    let run = |level: f32, on: bool| {
        let (all, _) = stand(vec![below(), above(level)], &jet(on), Fall::plain(PULL), &made(), |_| 0.0);
        let mut n = [0, 0];
        let mut litres = [0.0, 0.0];
        for (id, _, s) in &all {
            assert!(s.pool.is_some(), "nothing goes past both: {id}");
            n[*id as usize - 1] = s.spouts.len();
            litres[*id as usize - 1] = s.spouts.iter().map(|s| std::f32::consts::FRAC_PI_4 * s.wide_m * s.wide_m * s.speed_m_s * 1000.0).sum();
        }
        (n, litres)
    };
    let (n, litres) = run(0.2, true);
    assert!(n[0] == 1 && n[1] >= 2, "{n:?}");
    assert!((litres[1] / litres[0] - 1.0).abs() < 0.02, "{} litres a second come and {} go on", litres[0], litres[1]);
    assert_eq!(run(0.15, true).0, [1, 0], "it is not full");
    assert_eq!(run(0.2, false).0, [1, 0], "nothing runs into it");
}

/// Asked to stand higher than its rim it stands at the rim, and no pool stands on an open floor.
#[test]
fn a_pool_stands_as_high_as_something_holds_it() {
    let pools = vec![(1, Vec3::ZERO, 0.9, bowl(1.0, 0.45, 0.0)), (2, Vec3::X * 20.0, 0.2, Arc::new(Basin::round((0.0, 0.0), 2.0, 0.02, |_, _| 0.0)))];
    let (all, _) = stand(pools, &[], Fall::plain(PULL), &made(), |_| 0.0);
    assert_eq!(all.len(), 1);
    let level = all[0].2.pool.as_ref().expect("a pool").level_m;
    assert!((level - 0.45).abs() < 1.0e-3, "{level}");
}

/// What the panel says is in the zone's own metres, wherever the zone stands in the home.
#[test]
fn the_panel_is_told_in_the_zones_own_metres() {
    let p = PlacedPool { at: (3.0, 0.1, 4.0), level: 0.4, round_m: None };
    let origin = Vec3::new(100.0, 7.0, 50.0);
    let told = told_of(3, &p, origin, (&bowl(1.0, 0.45, 0.0), put_at(origin, &p))).expect("it is told");
    assert_eq!((told.nth, told.walled_in), (3, false));
    assert!((told.stands.expect("it holds water") - 0.4).abs() < 1.0e-4);
    // 2 by 2 metres, 30 cm deep.
    assert!((told.deep_m - 0.3).abs() < 1.0e-4 && (told.litres - 1200.0).abs() < 40.0, "{told:?}");
    let (high, at) = told.brim.expect("it has a rim");
    assert!((high - 0.55).abs() < 1.0e-4 && (at.y - 0.55).abs() < 1.0e-4, "{told:?}");
    assert!((at.x - 3.0).abs().max((at.z - 4.0).abs()) < 1.2, "{told:?}");
}

/// A pane of glass is nothing from straight above, but a wall all the same: as high as it stands where that is under the
/// ceiling, else to the top.
#[test]
fn a_wall_holds_water_though_it_is_thin() {
    let wall = |y1: f32| WallSegment { a: (0.0, 1.0), b: (4.0, 1.0), half_thickness: 0.05, y0: 0.0, y1, kind: SegmentKind::Wall };
    assert_eq!(walled(&[wall(0.6), wall(0.4)], 2.0, 1.04, 0.1), Some(0.6));
    assert_eq!(walled(&[wall(0.6)], 2.0, 1.06, 0.1), None);
    assert_eq!(walled(&[wall(0.6)], 4.1, 1.0, 0.1), None, "past its end");
    assert_eq!(walled(&[wall(0.6)], 2.0, 1.0, 0.7), None, "over it");
}

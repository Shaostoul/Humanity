//! The guard guns (alien invasions rung 4a; docs/design/alien-invasions.md, section 10): what one can see and
//! hit, that it goes round the short way, and the shipped file. That it stops a wave with power and none
//! without is `attacks_tests.rs`, where there is an attack to stop.

use super::*;

const FAR: f32 = 1e-4;

/// WHERE IT POINTS: (yaw, pitch) of a look along +z is nothing, towards +x is a quarter turn, and down is
/// below level. And it goes round the short way.
/// RED 2026-12-23 with the way round not shortened: "-3 to 3: 6".
#[test]
fn it_turns_the_short_way_round() {
    let quarter = std::f32::consts::FRAC_PI_2;
    let near = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < FAR && (a.1 - b.1).abs() < FAR;
    assert!(near(toward(Vec3::ZERO, Vec3::Z), (0.0, 0.0)) && near(toward(Vec3::ZERO, Vec3::X), (quarter, 0.0)));
    assert!(near(toward(Vec3::Y, Vec3::Z), (0.0, -quarter * 0.5)));
    for (from, to, by) in [(0.1, 0.4, 0.3), (3.0, -3.0, std::f32::consts::TAU - 6.0), (-3.0, 3.0, 6.0 - std::f32::consts::TAU), (7.0, 7.0 - std::f32::consts::TAU, 0.0)] {
        assert!((round(from, to) - by).abs() < FAR, "{from} to {to}: {}", round(from, to));
    }
}

/// THE FURTHER OFF AND THE SMALLER, THE FEWER ROUNDS HIT. All of them near by, and never none.
/// RED 2026-12-23 with the share not squared: "0.34935564".
#[test]
fn what_is_far_and_small_is_hit_less() {
    let share = |side, far| hit_share(side, far, 0.5);
    // A hive drone is 0.25 m across.
    assert_eq!(share(0.25, 9.0), 1.0, "at the goods door");
    assert!((share(0.25, 41.0) - 0.122).abs() < 0.01, "{}", share(0.25, 41.0));
    assert!(share(1.0, 41.0) == 1.0 && share(0.1, 50.0) > 0.0);
    assert_eq!(hit_share(0.25, 41.0, 0.0), 1.0, "one that never spreads");
}

/// THE SHIPPED FILE: every gun guards a way there is, hangs where it can see it, and has words and
/// machines. A row that could never fire is refused, and says which it is.
/// RED 2026-12-23 with the words of its name misspelt: "yard: no words
/// attack.gun.yrad".
#[test]
fn the_shipped_guns_name_what_there_is() {
    let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let read = |f: &str| std::fs::read_to_string(root.join(f)).unwrap();
    let text = read(FILE);
    let guns = Guns::from_ron(text.as_bytes()).expect("the shipped guns read");
    let ways = crate::attacks::Ways::from_ron(read(crate::attacks::WAYS_FILE).as_bytes()).unwrap();
    let ship = read("machines/ship.ron");
    let words: serde_json::Value = serde_json::from_str(&read("i18n/en.json")).unwrap();
    assert!(!guns.guns.is_empty());
    for g in &guns.guns {
        let way = ways.get(&g.way).unwrap_or_else(|| panic!("{}: there is no way in {}", g.id, g.way));
        assert!(ship.contains(&format!("id: \"{}\"", g.machine)), "{}: data/machines/ship.ron has no {}", g.id, g.machine);
        assert!(words.pointer(&format!("/{}", g.name.replace('.', "/"))).is_some_and(|w| w.is_string()), "{}: no words {}", g.id, g.name);
        let at = Vec3::new(g.at.0, g.at.1, g.at.2);
        let rest = toward(at, Vec3::new(g.rests_on.0, g.rests_on.1, g.rests_on.2)).0;
        for (what, p) in [("where they come out", way.from), ("where they break it", way.outside)] {
            let to = Vec3::new(p.0, 0.2, p.1);
            assert!(at.distance(to) <= g.reach_m || what == "where they come out", "{}: {what} is {} m off", g.id, at.distance(to));
            assert!(round(rest, toward(at, to).0).abs() <= g.arc_deg.to_radians(), "{}: it cannot turn to {what}", g.id);
        }
        // Whoever works it is at the cabinet and not also at the door.
        let far = |a: (f32, f32), b: (f32, f32)| Vec3::new(a.0 - b.0, 0.0, a.1 - b.1).length();
        assert!(far(g.stand, g.cabinet) < 1.5 && far(g.stand, way.inside) > 3.0, "{}: {} and {}", g.id, far(g.stand, g.cabinet), far(g.stand, way.inside));
    }
    for (from, to) in [("rounds: 3", "rounds: 0"), ("turn_deg_s: 60.0", "turn_deg_s: 0.0"), ("every_s: 2.0", "every_s: 0.2")] {
        assert!(text.contains(from));
        assert!(Guns::from_ron(text.replace(from, to).as_bytes()).unwrap_err().starts_with("yard: "), "{to}");
    }
}

/// THE YARD GUN CALLS combat::shot: the ball, the body and the spread are the same maths.
///
/// RED 2027-01-01 with the yard gun's own met/meets: this test still passed, then with ball_along
/// always missing it failed: "a ball on the line is met".
#[test]
fn the_yard_gun_and_a_shot_agree_on_the_ball_the_body_and_the_spread() {
    let from = Vec3::new(0.0, 1.4, 0.0);
    let dir = Vec3::Z;
    assert!(met(from, dir, Vec3::new(0.0, 1.4, 8.0), 0.25).is_some(), "a ball on the line is met");
    assert_eq!(met(from, dir, Vec3::new(0.0, 1.4, 8.0), 0.25), ball_along(from, dir, Vec3::new(0.0, 1.4, 8.0), 0.25));
    let feet = Vec3::new(0.0, 0.0, 8.0);
    assert_eq!(meets(from, dir, feet, PERSON_M.0, PERSON_M.1), body_along(from, dir, feet, PERSON_M.0, PERSON_M.1));
    let a = spread_from_draws(dir, 2.0, 0.25, 0.5);
    let b = spread_from_draws(dir, 2.0, 0.25, 0.5);
    assert_eq!(a, b, "the same draws, the same spread");
    assert_ne!(a, dir, "spread moves the line");
}

/// LOOKED AFTER, THE SHIPPED GUN LASTS AS ITS FILE SAYS: by itself it is empty before it is too hot, and held on by
/// hand it is too hot first; and it jams after about as many rounds as it should.
/// RED 2026-12-23 with a round that does not warm it: "left: (Empty, Empty)".
#[test]
fn by_itself_it_is_empty_first_and_by_hand_it_is_too_hot_first() {
    let file = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(FILE);
    let guns = Guns::from_ron(&std::fs::read(file).unwrap()).unwrap();
    for gun in &guns.guns {
        let stops = |every_s: f32| {
            let mut g = GunNow { jams_in: Some(u32::MAX), powered: true, ..switched_on(gun) };
            while !g.stuck() {
                g.cool(gun, Fighting::Realistic, every_s / gun.rounds as f32);
                g.wear(gun, || 0.5);
            }
            GunIs::of(Some(&g))
        };
        assert_eq!((stops(gun.every_s), stops(gun.hand_every_s)), (GunIs::Empty, GunIs::Hot), "{}", gun.id);
        for (roll, share) in [(0.0, 0.5), (0.5, 1.0), (1.0, 1.5)] {
            let (mut g, mut n) = (switched_on(gun), 0);
            while !g.jammed {
                (g.left, g.heat) = (gun.holds, 0.0);
                g.wear(gun, || roll);
                n += 1;
            }
            assert_eq!(n, (gun.jams_after as f32 * share).round() as u32, "{}", gun.id);
        }
    }
}

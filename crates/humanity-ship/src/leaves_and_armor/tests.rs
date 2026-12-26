//! The leaves, the armor, the still ring, the look and the lamps against the sums that sized them
//! (docs/reference/research/2026-12-23-mothership-family/cup.js, still-ring.js and outside-lamps.js, 2026-12-26).

use std::path::Path;

use glam::DVec3;

use super::*;

fn data() -> &'static Path {
    Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"))
}

fn shipped() -> LeavesAndArmor {
    let (it, wrong) = LeavesAndArmor::load(data());
    assert!(wrong.is_empty(), "{wrong:?}");
    it
}

fn near(what: &str, got: DVec3, want: [f64; 3]) {
    let off = got.distance(DVec3::from_array(want));
    assert!(off < 0.05, "{what}: {got} is {off} m from {want:?}");
}

/// cup.js counts x from the bow drum's front end: the bow's still ring stands 40 m ahead of it, the stern's 5,460 m aft.
const BOW: f64 = -40.0;
const STERN: f64 = 5460.0;

#[test]
fn a_leaf_stands_where_the_sums_have_it_in_every_position() {
    let f = shipped().flower;
    let turn = |id: &str| f.turn_deg(f.position(id).unwrap());
    near("the end of a gold leaf, cupped", f.point(0, 0, f.crowns[0].long_m, 0.0, turn("cup")), [694.410 - STERN, 15515.911, 1870.898]);
    near("a gold leaf's edge, cupped", f.point(0, 2, 5000.0, 0.7, turn("cup")), [4602.898 - STERN, 2546.322, 6980.290]);
    near("a violet leaf's edge, straight out", f.point(1, 5, 3000.0, -0.9, turn("out")), [6269.045 - STERN, -4447.876, 3126.003]);
    near("a rose leaf's edge, back", f.point(2, 12, 6000.0, 1.0, turn("back")), [7570.011 - STERN, 7983.980, 367.952]);
    for (crown, wide) in [(0, [44.0, 2057.469, 2843.891, 3019.610]), (1, [44.0, 2028.815, 2451.141, 2203.436]), (2, [44.0, 1726.308, 1696.605, 915.107])] {
        for (along, want) in [1000.0, 3000.0, 5000.0, 7000.0].into_iter().zip(wide) {
            assert!((f.wide_m(crown, along) - want).abs() < 0.05, "crown {crown} at {along}: {} for {want}", f.wide_m(crown, along));
        }
    }
}

/// The lines the shader is given make the same leaf as `point`, from its foot to its end, and are as many as were asked for.
#[test]
fn the_lines_across_a_leaf_are_its_shape() {
    let f = shipped().flower;
    for crown in 0..f.crowns.len() {
        let rows: Vec<_> = f.rows(crown, -31.0, 64).collect();
        assert_eq!((rows.len(), rows[0].along), (65, 0.0));
        assert!((rows[64].along - f.crowns[crown].long_m).abs() < 1.0e-6 && rows.windows(2).all(|w| w[1].along > w[0].along));
        for row in &rows {
            for across in [-1.0, -0.4, 0.0, 0.7] {
                let (x, r, side) = row.place(across);
                assert!((round(x, r, side, f.theta(crown, 5)) - f.point(crown, 5, row.along, across, -31.0)).length() < 1.0e-6);
            }
        }
    }
}

#[test]
fn the_leaves_go_from_one_position_to_the_next_without_a_jump() {
    let f = shipped().flower;
    assert_eq!((f.turn_deg(0.0), f.turn_deg(1.0), f.turn_deg(2.0)), (0.0, -22.0, -54.0));
    assert_eq!((f.turn_deg(0.5), f.turn_deg(1.5), f.turn_deg(9.0)), (-11.0, -38.0, -54.0));
    assert_eq!((f.position(&f.arrives), f.position(&f.every_day)), (Some(1.0), Some(2.0)));
    assert!((f.hours(1.0, 2.0) - 1.8).abs() < 1e-9 && (f.hours(2.0, 0.0) - 3.3).abs() < 1e-9 && (f.hours(0.5, 1.0) - 0.75).abs() < 1e-9);
    // A smaller ship has the same leaves in its own measure.
    assert_eq!((f.scale(64), f.scale(16)), (1.0, 0.25));
}

#[test]
fn a_petal_stands_where_the_sums_have_it_open_shut_and_between() {
    let a = shipped().armor;
    near("an outer petal's point, open", a.point(0, 0, 1.0, 0.0, 0.0, 0.0), [-1361.236 - BOW, 4692.310, 386.412]);
    near("a middle petal's side, open", a.point(1, 4, 0.5, 0.6, 0.0, 0.0), [-884.618 - BOW, -2159.042, 2612.640]);
    near("an inner petal's side, shut", a.point(2, 7, 0.7, -0.8, 1.0, 0.0), [-1002.372 - BOW, -774.650, -216.646]);
    near("an outer petal's side, on its way", a.point(0, 3, 0.4, 0.5, 0.6, 0.0), [-1117.136 - BOW, -144.243, 2712.082]);
    // Shut, every point comes as near to the middle line as the file says.
    for row in 0..a.rows.len() {
        let p = a.point(row, 0, 1.0, 0.0, 1.0, 0.0);
        assert!((p.y.hypot(p.z) - a.point_m).abs() < 0.01, "row {row}: {p}");
    }
    // The inner row is the first to go and the outer one the last to come to rest.
    assert!(a.stage(2, 0.1) > 0.0 && a.stage(0, 0.1) == 0.0 && a.stage(2, 0.8) == 1.0 && a.stage(0, 0.8) < 1.0);
}

#[test]
fn a_skin_is_whole_and_faces_one_way() {
    let it = shipped();
    for (what, s) in [("leaf", it.flower.skin(0, 3, -54.0, 24, 8)), ("petal", it.armor.skin(1, 6, 0.0, 0.0, 24, 8))] {
        assert_eq!((s.at.len(), s.out.len(), s.indices().len()), (25 * 9, 25 * 9, 24 * 8 * 6), "{what}");
        assert!(s.indices().iter().all(|i| (*i as usize) < s.at.len()), "{what}");
        assert!(s.at.iter().chain(&s.out).all(|v| v.is_finite()), "{what}");
        assert!(s.out.iter().all(|n| (n.length() - 1.0).abs() < 1e-6), "{what}: a corner without a way out");
        assert!(s.out.chunks(9).all(|row| row.windows(2).all(|n| n[0].dot(n[1]) > 0.0)), "{what}: two neighbours face opposite ways");
    }
}

#[test]
fn our_ship_can_be_built_and_a_wrong_one_is_told_why() {
    let r = shipped().ring;
    assert_eq!(r.wrong_with(&r.ours), Vec::<String>::new());
    let (inner, outer) = r.edges_m(2322.389);
    assert!((inner - 2300.0).abs() < 0.01 && (outer - 2348.389).abs() < 0.01, "{inner} {outer}");
    assert!((r.speed(16), r.speed(24)) == (Some(2.0), None));
    let told = |change: &dyn Fn(&mut ShipList), word: &str| {
        let mut s = r.ours.clone();
        change(&mut s);
        let wrong = r.wrong_with(&s);
        assert!(wrong.iter().any(|w| w.contains(word)), "\"{word}\" is not in {wrong:?}");
    };
    told(&|s| s.blocks = 40, "no size");
    told(&|s| s.inside = vec![64], "smaller");
    told(&|s| s.inside = vec![32, 48], "smaller");
    told(&|s| _ = s.bow_to_stern.remove(0), "begins with a still ring");
    told(&|s| _ = s.bow_to_stern.remove(2), "missing behind a drum");
    told(&|s| s.bow_to_stern[1] = Piece::Drum { turns: Turns::Right }, "as many drums");
    told(&|s| s.bow_to_stern.truncate(4), "open at the stern");
    told(&|s| s.bow_to_stern.push(Piece::Disc), "behind a disc");
    told(&|s| s.bow_to_stern[2] = Piece::StillRing { carries: Carries::ArmorLotus }, "at the bow");
    told(&|s| s.bow_to_stern[4] = Piece::StillRing { carries: Carries::GreatWheels }, "both sides");
    let mut nested = r.ours.clone();
    nested.inside = vec![48, 32, 16];
    assert_eq!(r.wrong_with(&nested), Vec::<String>::new());
}

#[test]
fn the_colors_mix_and_the_glow_never_flashes() {
    let l = shipped().look;
    for (crown, want) in [[0.976, 0.524, 0.116], [0.425, 0.175, 0.877], [0.909, 0.203, 0.268]].into_iter().enumerate() {
        let got = l.from_afar(crown);
        assert!(got.iter().zip(want).all(|(a, b): (&f32, f32)| (a - b).abs() < 0.01), "crown {crown}: {got:?} for {want:?}");
    }
    // At one place: never dark, and never faster than a sixth of its light in a tenth of a second.
    let light: Vec<f64> = (0..400).map(|i| l.wave(4000.0, 2.0, f64::from(i) * 0.1)).collect();
    assert!(light.iter().all(|v| (l.waves.least..=1.0).contains(v)), "{light:?}");
    assert!(light.windows(2).all(|w| (w[1] - w[0]).abs() < 0.03), "{light:?}");
    assert_eq!((l.glow_cd_m2(0.0), l.glow_cd_m2(1.0)), (10.0, 500.0));
}

#[test]
fn the_lamps_are_as_many_as_the_sums_have() {
    let it = shipped();
    let ship = ShipEdges {
        blocks: 64,
        floor_r: 2322.389,
        hull_r: 2342.389,
        drums: vec![(0.0, 2670.0), (2750.0, 5420.0)],
        spine: Some((40.0, 5470.0, 150.0)),
        disc: Some((5500.0, 5560.0, 2377.4)),
    };
    let lamps = it.lamps.lamps(&ship, &it, 2.0, 0.0);
    let n = |f: &dyn Fn(&Lamp) -> bool| lamps.iter().filter(|l| f(l)).count();
    assert_eq!(n(&|l| matches!(l.hangs, Hangs::Drum(_))), 2040);
    assert_eq!((n(&|l| matches!(l.hangs, Hangs::Leaf(..)) && l.cd < 200.0), n(&|l| matches!(l.hangs, Hangs::Leaf(..)) && l.cd == 200.0)), (780, 39));
    assert_eq!(n(&|l| matches!(l.hangs, Hangs::Petal(..))), 39);
    assert_eq!(n(&|l| l.hangs == Hangs::Still && [BOW, 2710.0, STERN].contains(&l.at.x)), 885);
    assert_eq!(n(&|l| (l.at.y.hypot(l.at.z) - 153.0).abs() < 0.01), 440);
    // What moves is amber, and nothing that stands still is.
    assert!(lamps.iter().all(|l| (l.kind == LampKind::Amber) == (l.hangs != Hangs::Still)));
    near("the lamp on the first gold leaf's end", lamps.iter().find(|l| l.hangs == Hangs::Leaf(0, 0) && l.cd == 200.0).unwrap().at, [694.410, 15515.911, 1870.898]);
}

/// A slip in one of the files, or none there at all, leaves the shipped one in its place and says so; the others stay as they are.
#[test]
fn a_file_that_does_not_read_is_told_and_takes_nothing_away() {
    let want = shipped();
    for file in FILES {
        let dir = humanity_core::test_temp::dir("leaves_and_armor");
        std::fs::create_dir_all(dir.join("ship")).unwrap();
        for f in FILES {
            let slip = if f == file { "\n@" } else { "" };
            std::fs::write(dir.join(f), std::fs::read_to_string(data().join(f)).unwrap() + slip).unwrap();
        }
        let (it, wrong) = LeavesAndArmor::load(&dir);
        assert!(it == want, "{file}: with a slip in it something else came out");
        assert!(wrong.len() == 1 && wrong[0].starts_with(file), "{file}: {wrong:?}");
        std::fs::remove_file(dir.join(file)).unwrap();
        assert_eq!(LeavesAndArmor::load(&dir).1.len(), 1, "{file}: gone, and nobody is told");
    }
}

/// What a person may get wrong in Notepad is refused with words.
#[test]
fn numbers_that_cannot_be_are_refused() {
    let refuse = |file: &(&str, &str), from: &str, to: &str, read: &dyn Fn(&str) -> Result<(), String>| {
        assert!(file.1.contains(from), "{from} is not in {}", file.0);
        let e = read(&file.1.replacen(from, to, 1)).expect_err(to);
        assert!(e.starts_with(file.0) && e.len() > file.0.len() + 10, "{e}");
    };
    let flower = |t: &str| Flower::from_ron("ship/flower.ron", t).map(drop);
    refuse(&FLOWER, "every_day: \"cup\"", "every_day: \"cop\"", &flower);
    refuse(&FLOWER, "leaves: 13,", "leaves: 0,", &flower);
    refuse(&FLOWER, "long_m: 14280.37", "long_m: 900.0", &flower);
    let armor = |t: &str| ArmorLotus::from_ron("ship/armor_lotus.ron", t).map(drop);
    refuse(&ARMOR, "later: 0.12", "later: 0.6", &armor);
    let ring = |t: &str| StillRing::from_ron("ship/still_ring.ron", t).map(drop);
    refuse(&RING, "Drum(turns: Left)", "Drum(turns: Right)", &ring);
    let look = |t: &str| OutsideLook::from_ron("ship/outside_look.ron", t).map(drop);
    refuse(&LOOK, "every_s: 16.0", "every_s: 0.2", &look);
    let lamps = |t: &str| OutsideLamps::from_ron("ship/outside_lamps.ron", t).map(drop);
    refuse(&LAMPS, "every_m: 50.0", "every_m: 0.5", &lamps);
}

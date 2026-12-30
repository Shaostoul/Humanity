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
    near("the end of a large leaf, cupped", f.point(0, 0, f.crowns[0].long_m, 0.0, turn("cup")), [694.410 - STERN, 15605.264, 1881.672]);
    near("a large leaf's edge, cupped", f.point(0, 2, 5000.0, 0.7, turn("cup")), [4602.898 - STERN, 2588.213, 7059.946]);
    near("a medium leaf's edge, straight out", f.point(1, 5, 3000.0, -0.9, turn("out")), [6269.045 - STERN, -4529.155, 3164.653]);
    near("a small leaf's edge, back", f.point(2, 12, 6000.0, 1.0, turn("back")), [7570.011 - STERN, 8073.904, 364.253]);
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
        let rows: Vec<_> = f.rows(crown, f.whole(crown, -31.0), 64).collect();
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

/// The opening is the one of opening.js: the keels slide straight back past the disc, their ends first, and then the crown that
/// ends farthest toward the bow swings first.
#[test]
fn the_leaves_open_as_the_sums_have_it() {
    let f = shipped().flower;
    let cup = f.position("cup").unwrap();
    let same = |open: f64, want: [[f64; 3]; 3]| {
        for (got, want) in f.opened(open, cup).iter().zip(want) {
            assert!((got.turn_deg - want[0]).abs() < 0.001 && (got.out_m - want[1]).abs() < 0.01 && (got.film - want[2]).abs() < 0.0001, "at {open}: {got:?} for {want:?}");
        }
    };
    same(0.0, [[36.0, 1048.0, 0.0], [44.0, 1011.0, 0.0], [52.0, 1011.0, 0.0]]);
    same(0.65, [[29.333, 14280.37, 0.0], [12.169, 11013.236, 0.0367], [-15.960, 8261.384, 0.6505]]);
    same(1.0, [[-54.0, 14280.37, 1.0], [-54.0, 11013.236, 1.0], [-54.0, 8261.384, 1.0]]);
    let at = |open: f64, crown: usize, leaf: usize, from_foot: f64, across: f64| {
        let (x, r, side) = f.row(crown, from_foot, &f.opened(open, cup)[crown]).place(across);
        round(x, r, side, f.theta(crown, leaf))
    };
    near("a medium leaf's edge on its way", at(0.8, 1, 3, 4000.0, 0.8), [5366.209 - STERN, -1939.950, 6309.056]);
    near("a large leaf's edge, half unfolded", at(0.8, 0, 2, 5000.0, -0.6), [8146.061 - STERN, 3467.520, 5815.100]);
    // Folded film, straight back beside the others, and the leaf's own end is the first of it to come out.
    near("a gold keel's side, half out", at(0.2, 0, 6, 3000.0, -1.0), [8465.469 - STERN, -2790.063, 377.395]);
    let end = f.opened(0.2, cup)[0].out_m;
    assert!((f.row(0, end, &f.opened(0.2, cup)[0]).along - f.crowns[0].long_m).abs() < 1.0e-6);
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
    for (crown, want) in [[0.294, 0.166, 0.664], [0.152, 0.388, 0.368], [0.794, 0.322, 0.078]].into_iter().enumerate() {
        let got = l.from_afar(crown);
        assert!(got.iter().zip(want).all(|(a, b): (&f32, f32)| (a - b).abs() < 0.01), "crown {crown}: {got:?} for {want:?}");
    }
    // What the leaves throw on the ship: of bare film amber, and where there are more cells darker; a butterfly's as it mixes from afar.
    assert_eq!((l.wears.petals, l.wears.hull), (PetalsWear::Natural, HullWear::Natural), "the look chosen on 2026-12-27");
    let flower = shipped().flower;
    for crown in 0..3 {
        let out = flower.drawn_out(crown, flower.along_at(crown, flower.film.cells_to_m));
        assert!((out - flower.film.cells_to_m).abs() < 0.01, "crown {crown}: the cells end {out} m out");
    }
    let thrown: Vec<[f32; 3]> = (0..3).map(|c| l.thrown(c, flower.cells_share(c) as f32)).collect();
    assert!(thrown.iter().all(|t| t[0] > t[1] && t[1] > t[2]) && thrown[2][0] < thrown[0][0], "{thrown:?}");
    let mut wing = l.clone();
    wing.wears.petals = PetalsWear::Butterfly;
    let (blue, green) = (wing.thrown(0, 0.4), wing.thrown(1, 0.4));
    assert!(blue[2] > 2.0 * blue[1] && green[1] > green[0] && wing.goes_straight_on() == 0.5 && l.goes_straight_on() > 0.6, "{blue:?} {green:?}");
    // At one place: never dark, and never faster than a sixth of its light in a tenth of a second.
    let light: Vec<f64> = (0..400).map(|i| l.wave(4000.0, 2.0, f64::from(i) * 0.1)).collect();
    assert!(light.iter().all(|v| (l.waves.least..=1.0).contains(v)), "{light:?}");
    assert!(light.windows(2).all(|w| (w[1] - w[0]).abs() < 0.03), "{light:?}");
    assert_eq!((l.glow_cd_m2(0.0), l.glow_cd_m2(1.0)), (10.0, 3000.0));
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
    let all = it.lamps.lamps(&ship, &it, &it.flower.opened(1.0, 2.0), 0.0);
    let (lamps, own): (Vec<Lamp>, Vec<Lamp>) = all.into_iter().partition(|l| l.kind.shows_the_way());
    let n = |f: &dyn Fn(&Lamp) -> bool| lamps.iter().filter(|l| f(l)).count();
    assert_eq!(n(&|l| matches!(l.hangs, Hangs::Drum(_))), 1176);
    assert_eq!((n(&|l| matches!(l.hangs, Hangs::Leaf(..)) && l.cd < 200.0), n(&|l| matches!(l.hangs, Hangs::Leaf(..)) && l.cd == 200.0)), (780, 39));
    assert_eq!(n(&|l| matches!(l.hangs, Hangs::Petal(..))), 39);
    assert_eq!(n(&|l| l.hangs == Hangs::Still && [BOW, 2710.0, STERN].contains(&l.at.x)), 885);
    assert_eq!(n(&|l| (l.at.y.hypot(l.at.z) - 153.0).abs() < 0.01), 440);
    // The docks: 8 piers' two edges with 14 green ones each, and the plate's 16 rows with 9; and 4 red ones round each of the 8 engines.
    assert_eq!((n(&|l| l.kind == LampKind::Green), n(&|l| l.kind == LampKind::Red)), (8 * 2 * 14 + 16 * 9, 32));
    assert!(lamps.iter().filter(|l| [LampKind::Green, LampKind::Red].contains(&l.kind)).all(|l| l.at.x > 5560.0 && l.at.y.hypot(l.at.z) < 2377.4));
    // What moves is amber, and nothing that stands still is.
    assert!(lamps.iter().all(|l| (l.kind == LampKind::Amber) == (l.hangs != Hangs::Still)));
    near("the lamp on the first large leaf's end", lamps.iter().find(|l| l.hangs == Hangs::Leaf(0, 0) && l.cd == 200.0).unwrap().at, [694.410, 15605.264, 1881.674]);

    // Her own lights: who looks ahead with the numbers upright (their "up" is +z) has the red one at the left hand, -y, the green one at the
    // right, one of each on what stands still; a white one behind the disc; and a flash on every leaf's end.
    let of = |kind: LampKind| own.iter().filter(move |l| l.kind == kind).collect::<Vec<_>>();
    for (kind, side) in [(LampKind::Port, -1.0), (LampKind::Starboard, 1.0)] {
        let two = of(kind);
        assert_eq!((two.len(), two.iter().filter(|l| l.hangs == Hangs::Still).count()), (2, 1), "{kind:?}");
        assert!(two.iter().all(|l| l.at.y * side > 0.95 * l.at.y.hypot(l.at.z)), "{kind:?}: {two:?}");
        let ends = two.iter().map(|l| l.at.y * side).fold(0.0, f64::max);
        assert!(ends > 14_000.0, "{kind:?} stands only {ends} m out");
    }
    let stern = of(LampKind::Stern);
    assert!(stern.len() == 1 && stern[0].at == glam::DVec3::X * 5710.0, "{stern:?}");
    assert_eq!((of(LampKind::Flash).len(), own.len()), (39, 44));
}

/// Over the whole ship no more than one flash begins in any second, all through the hour after which the clock starts again.
#[test]
fn the_ship_flashes_once_a_second_at_most() {
    let it = shipped();
    let beat = it.lamps.look(LampKind::Flash).beat.expect("the flash has a beat");
    let mut begins: Vec<f64> = (0..it.flower.crowns.len())
        .flat_map(|row| (0..).map(move |n| beat.starts_s(Hangs::Leaf(row, 0)) + f64::from(n) * beat.every_s).take_while(|t| *t < 2.0 * Beat::CLOCK_S))
        .collect();
    begins.sort_by(f64::total_cmp);
    begins.dedup();
    assert!(begins.len() as f64 >= 2.0 * Beat::CLOCK_S / beat.every_s);
    assert!(begins.windows(2).all(|w| w[1] - w[0] >= 1.0 - 1.0e-9), "two flashes within a second");
    // A flash of 0.2 seconds has to be twice as bright as the eye takes it for (14 CFR 25.1401 (e)).
    assert!((beat.brighter() - 2.0).abs() < 1.0e-9);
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

/// The still rings' cuts are closed, each face begins where the last one ended, and a ring stands only where there is room for it.
#[test]
fn the_still_rings_are_closed_and_stand_between_the_drums() {
    let it = shipped();
    let ship = |gap: f64| ShipEdges { blocks: 64, floor_r: 2322.389, hull_r: 2342.389, drums: vec![(0.0, 2670.0), (2670.0 + gap, 5340.0 + gap)], spine: None, disc: None };
    let hoops = it.hoops(&ship(80.0));
    let still: Vec<_> = hoops.iter().filter(|h| h.drum.is_none()).collect();
    assert_eq!((still.len(), hoops.len()), (40, 62));
    let mut rings = 0;
    let mut first = still[0].from;
    for (h, next) in still.iter().zip(still.iter().skip(1).map(Some).chain([None])) {
        if next.is_none_or(|n| n.from != h.to) {
            assert_eq!(h.to, first, "a ring's cut does not close");
            rings += 1;
            first = next.map_or(first, |n| n.from);
        }
    }
    assert_eq!(rings, 3);
    // A drum's plate runs in the slot and touches neither its walls nor its floor.
    let slot = |of: Kind| hoops.iter().filter(move |h| h.kind == of && h.from.0.max(h.to.0) < 0.0).map(|h| h.from).chain([]).collect::<Vec<_>>();
    let (walls, plate) = (slot(Kind::RingSlot), slot(Kind::DrumEnd));
    let edge = |of: &[(f64, f64)], big: bool| of.iter().map(|p| p.0).fold(if big { f64::MIN } else { f64::MAX }, |a, b| if big { a.max(b) } else { a.min(b) });
    assert!(edge(&plate, false) > edge(&walls, false) + 0.2, "{plate:?} in {walls:?}");
    // Nearer to each other than a ring is wide: none between them.
    assert_eq!(it.hoops(&ship(30.0)).iter().filter(|h| h.drum.is_none()).count(), 24);
    // Every post stands on its ring, and its axle is where the leaf's foot is.
    let bars = it.bars(&ship(80.0), 0.0);
    let foot = it.flower.point(0, 0, 0.0, 0.0, 0.0) + DVec3::X * 5460.0;
    assert!(bars.iter().any(|b| b.kind == Kind::Axle && ((b.a + b.b) / 2.0).distance(foot) < 1.0), "no axle at {foot}");
    assert!(bars.iter().filter(|b| b.kind == Kind::Leg).all(|b| b.a.y.hypot(b.a.z) > 2340.0));
}

/// THE RAMS SHUT THE ARMOR: on the way from open to shut every ram grows shorter, never to less than its housing, its rod never leaves the
/// housing, and it never pulls in a line with the axle, where it could turn nothing.
#[test]
fn the_armors_rams_reach_from_open_to_shut() {
    let it = shipped();
    let edges = ShipEdges { blocks: 64, floor_r: 2322.389, hull_r: 2342.389, drums: vec![(0.0, 2670.0), (2750.0, 5420.0)], spine: None, disc: None };
    let inner = it.ring.edges_m(edges.floor_r).0;
    let (scale, begins) = (it.armor.scale(edges.blocks), it.look.natural.armor.begins_m);
    for (n, row) in it.armor.rows.iter().enumerate() {
        let (from, axle) = (it.ram_foot(n, scale, inner), (-row.ahead_m * scale, row.out_m * scale));
        let long = |shut: f64| {
            let l = it.armor.line(n, begins / row.long_m, shut);
            let to = (l.x * scale, l.r * scale);
            let (ram, arm) = ((to.0 - from.0, to.1 - from.1), (axle.0 - from.0, axle.1 - from.1));
            let long = ram.0.hypot(ram.1);
            (long, (ram.0 * arm.1 - ram.1 * arm.0) / long)
        };
        let shut = long(1.0).0;
        let mut before = f64::INFINITY;
        for step in 0..=40 {
            let (now, lever) = long(f64::from(step) / 40.0);
            assert!(now <= before + 1.0e-6, "row {n}: the ram grows at {step}");
            assert!(now < 1.95 * (shut - 14.0), "row {n}: {now} m long, its housing {}", shut - 14.0);
            assert!(lever.abs() > 8.0, "row {n}: at {step} it pulls {lever} m from the axle");
            before = now;
        }
    }
    let of = |shut: f64, kind: Kind| it.bars(&edges, shut).iter().filter(|b| b.kind == kind).map(|b| b.a.distance(b.b)).fold(0.0, f64::max);
    assert_eq!(it.bars(&edges, 0.0).iter().filter(|b| b.kind == Kind::Rod).count(), 78);
    assert!(of(0.0, Kind::Rod) > 60.0 && of(1.0, Kind::Rod) < 20.0, "a rod is out {} m open and {} shut", of(0.0, Kind::Rod), of(1.0, Kind::Rod));
}

#[test]
fn the_letters_of_a_name_are_strokes() {
    let it = shipped().letters;
    let (strokes, letters) = it.line("Hi 7");
    assert_eq!(letters.len(), 4);
    assert_eq!((letters[2].1, letters.iter().map(|l| l.1 as usize).sum::<usize>()), (0, strokes.len()), "a space has none");
    for c in ('A'..='Z').chain('0'..='9') {
        assert!(it.line(&c.to_string()).1[0].1 > 0, "no {c}");
    }
}

/// What a person may get wrong in Notepad is refused with words.
#[test]
fn numbers_that_cannot_be_are_refused() {
    let refuse = |file: &str, from: &str, to: &str, read: &dyn Fn(&str) -> Result<(), String>| {
        let shipped = humanity_core::embedded_data::get_embedded(file).unwrap();
        assert!(shipped.contains(from), "{from} is not in {file}");
        let e = read(&shipped.replacen(from, to, 1)).expect_err(to);
        assert!(e.starts_with(file) && e.len() > file.len() + 10, "{e}");
    };
    let flower = |t: &str| Flower::from_ron("ship/flower.ron", t).map(drop);
    refuse(FLOWER, "every_day: \"cup\"", "every_day: \"cop\"", &flower);
    refuse(FLOWER, "leaves: 13,", "leaves: 0,", &flower);
    refuse(FLOWER, "long_m: 14280.37", "long_m: 900.0", &flower);
    let armor = |t: &str| ArmorLotus::from_ron("ship/armor_lotus.ron", t).map(drop);
    refuse(ARMOR, "later: 0.12", "later: 0.6", &armor);
    let ring = |t: &str| StillRing::from_ron("ship/still_ring.ron", t).map(drop);
    refuse(RING, "Drum(turns: Left)", "Drum(turns: Right)", &ring);
    let look = |t: &str| OutsideLook::from_ron("ship/outside_look.ron", t).map(drop);
    refuse(LOOK, "every_s: 16.0", "every_s: 0.2", &look);
    refuse(LOOK, "along: 3,", "along: 0,", &look);
    refuse(LOOK, "haze: 0.30", "haze: 1.30", &look);
    refuse(LOOK, "tape_m: 20.0", "tape_m: 1.0", &look);
    refuse(LOOK, "rough: (0.17, 0.42)", "rough: (0.0, 0.42)", &look);
    let letters = |t: &str| Letters::from_ron("ship/letters.ron", t).map(drop);
    refuse(LETTERS, "broad: 0.13", "broad: 0.0", &letters);
    let lamps = |t: &str| OutsideLamps::from_ron("ship/outside_lamps.ron", t).map(drop);
    refuse(LAMPS, "every_m: 50.0", "every_m: 0.5", &lamps);
    refuse(LAMPS, "rows_apart_s: 1.0", "rows_apart_s: 0.25", &lamps);
    refuse(LAMPS, "every_s: 3.0", "every_s: 2.5", &lamps);
    refuse(LAMPS, "Some((112.5, 247.5))", "Some((247.5, 112.5))", &lamps);
}

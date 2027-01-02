//! The checks on the goods lift (goods.rs), on the shipped files and the shipped ship.

use super::*;
use crate::crowd_nav::Footprint;
use crate::machines::MachineHome;
use crate::ways::sets::Sets;

const DEEP: f32 = -18.0;

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn shipped() -> (Things, Goods) {
    let things = Things::load(&data_dir()).expect("things.ron reads");
    let goods = Goods::load(&data_dir(), &things).unwrap_or_else(|e| panic!("{e}"));
    (things, goods)
}

/// A TURN FITS IN ITS TIME, and nothing leaps: the mover, the platform and every pallet are where they were a twentieth of a second ago,
/// but for a pallet that changes hands, which is then at the same place.
#[test]
fn goods_go_evenly_and_in_time() {
    let (_, g) = shipped();
    let (busy, may) = g.busy_s(DEEP);
    assert!(busy < may, "a turn takes {busy:.0} s of {may:.0}");
    assert!(busy > 60.0, "a turn takes only {busy:.0} s");
    let step = 0.05;
    let n = g.stands_at.len() as f64;
    let mut was = g.at(-3.0 * g.every_s, DEEP);
    let (mut set, mut taken) = (0, 0);
    for i in 1..=((n + 1.0) * g.every_s / step) as i64 {
        let now = -3.0 * g.every_s + i as f64 * step;
        let m = g.at(now, DEEP);
        let fastest = (g.mover.speed_m_s.max(g.lift.speed_m_s) * step) as f32 * 1.05 + 1e-3;
        // (In the store nobody sees it turn round.)
        assert!(m.mover.distance(was.mover) <= fastest, "at {now}: the mover leaps from {} to {}", was.mover, m.mover);
        assert!((m.platform_y - was.platform_y).abs() <= fastest, "at {now}: the lift leaps");
        for (now_one, before) in [(&m, &was), (&was, &m)] {
            for (look, at) in &now_one.stands {
                let there = before.stands.iter().any(|s| s.1.distance(*at) < 0.001);
                let handed = before.carries.as_ref().is_some_and(|c| c.1.distance(*at) < 0.02);
                assert!(there || handed, "at {now}: {look} at {at} comes from nowhere");
            }
        }
        set += usize::from(m.stands.len() > was.stands.len());
        taken += usize::from(m.stands.len() < was.stands.len());
        was = m;
    }
    assert_eq!((set, taken), (g.stands_at.len() + 1, g.stands_at.len() + 1), "one comes and one goes, each turn");
}

/// NOBODY FALLS INTO IT AND NOBODY IS SHUT IN: a door is open only where the platform is, and the mover goes through no door that is not.
#[test]
fn goods_doors_open_only_where_the_platform_is() {
    let (_, g) = shipped();
    let shaft = Vec3::new(g.shaft_at.0, 0.0, g.shaft_at.1);
    let front = g.shaft_at.1 + g.door_at.1;
    for i in 0..(2.0 * g.every_s / 0.1) as i64 {
        let now = i as f64 * 0.1;
        let m = g.at(now, DEEP);
        assert!(m.doors.0 == 0.0 || m.platform_y == DEEP, "at {now}: the lower door is open and the lift at {}", m.platform_y);
        assert!(m.doors.1 == 0.0 || m.platform_y == 0.0, "at {now}: the yard's door is open and the lift at {}", m.platform_y);
        let in_the_door = (m.mover.x - shaft.x).abs() < 0.01 && m.mover.z + g.mover.half_m.1 > front && m.mover.z - g.mover.half_m.1 < front;
        if in_the_door {
            let open = if m.mover.y < -1.0 { m.doors.0 } else { m.doors.1 };
            assert_eq!(open, 1.0, "at {now}: the mover is in a door that is not open");
        }
        if m.platform_y != DEEP && m.platform_y != 0.0 {
            assert!((m.mover.y - m.platform_y).abs() < 0.001 && m.mover.distance(shaft + Vec3::Y * m.platform_y) < 0.001, "at {now}: the lift goes without the mover");
        }
    }
    // What is said of the next one is true.
    for now in [0.0, 20.0, 100.0, 200.0, 1234.5] {
        let s = g.next_up_s(now, DEEP);
        assert!(s <= g.every_s && g.at(now + s + 0.01, DEEP).doors.1 > 0.99, "at {now}: in {s} s");
        assert!(g.at(now + s - 0.5, DEEP).doors.1 < 1.0, "at {now}: it was open before {s} s");
    }
}

/// A box told from the corner of the cell: what it is, and from where to where.
type Fills = (String, Vec3, Vec3);

/// Every place the mover goes to with a pallet on it, and where it stands for good.
fn of_the_lift(things: &Things, g: &Goods, deep: Option<f32>) -> Vec<Fills> {
    let mut out: Vec<Fills> = Vec::new();
    for (id, at) in g.stays(deep) {
        let all = things.of(id).expect("a thing").bounds();
        // (What lies on the floor and what is over a head is in nobody's way.)
        let boxes = all.into_iter().filter(|(lo, hi)| lo.y < 1.9 && hi.y > 0.05);
        let (lo, hi) = boxes.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).expect("something solid");
        out.push((id.to_string(), lo + at, hi + at));
    }
    for i in 0..(g.stands_at.len() as f64 * g.every_s / 0.2) as i64 {
        let m = g.at(i as f64 * 0.2, DEEP);
        if (m.mover.y < -1.0) == deep.is_some() {
            let half = Vec3::new(g.mover.half_m.0, 0.0, g.mover.half_m.1);
            out.push(("the mover".into(), m.mover - half, m.mover + half + Vec3::Y * 1.5));
        }
    }
    out
}

fn meet(a: &Fills, b: &Fills) -> bool {
    (a.2.min(b.2) - a.1.max(b.1)).min_element() > 0.01
}

/// THE YARD HAS ROOM FOR IT: it stands clear of everything in the mall's yard and out of its doors, on ground that is the yard's, and the
/// way through between the lift and the stands stays 1.9 m wide. The barracks' stair keeps its ground.
#[test]
fn goods_stand_clear_in_the_yard() {
    let (things, g) = shipped();
    let home = MachineHome::load_ship(&data_dir()).expect("the ship's machines read");
    let ship = crate::ring_plots::world_ship(&data_dir()).expect("the world ship reads");
    let low = ship.lowest.clone().expect("its lowest floor");
    let corner = g.near(&low, Vec3::new(212.0, 0.0, 20.0), 30.0).expect("one under the first mall");
    let mall = ship.zones.iter().find(|z| z.id == "mall").expect("the mall");
    let (own, yard) = (of_the_lift(&things, &g, None), Vec3::from(mall.origin));
    // The yard, from the shops' stores to the street (data/ship/shared_places.ron, `service-yard`), in the mall's own metres.
    let (from, to) = (62.0, 68.0);
    for f in &own {
        let (lo, hi) = (f.1 + corner - yard, f.2 + corner - yard);
        assert!(lo.x > from - 0.001 && hi.x < to && lo.z > 0.0 && hi.z < 29.0, "{} from {lo} to {hi} leaves the yard, or takes the stair's ground", f.0);
        // In front of each door of the shops' stores, 1.2 m wide, nothing stands for good.
        for door in [3.0_f32, 9.0, 15.0] {
            assert!(f.0 == "the mover" || hi.z < door - 0.65 || lo.z > door + 0.65, "{} stands before a store's door", f.0);
        }
    }
    let stays: Vec<&Fills> = own.iter().filter(|f| f.0 != "the mover").collect();
    let (lift, stand) = (stays[0].2.x, stays[1..].iter().map(|f| f.1.x).fold(f32::MAX, f32::min));
    assert!(stand - lift > 1.9, "only {:.2} m between the lift and the stands", stand - lift);
    let machines: Vec<Fills> = home
        .placements(&Default::default(), Some(&ship.zone_rects()))
        .iter()
        .map(|p| (p.id.clone(), Footprint::of_placed(p)))
        .map(|(id, f)| (id, f.bounds(), f))
        .map(|(id, (x0, z0, x1, z1), f)| (id, Vec3::new(x0, f.y0, z0) - corner, Vec3::new(x1, f.y1, z1) - corner))
        .filter(|f| f.2.cmpgt(Vec3::new(16.0, -1.0, 0.0)).all() && f.1.cmplt(Vec3::new(26.0, 4.0, 55.0)).all())
        .collect();
    assert!(machines.len() >= 8, "only {} machines in the yard", machines.len());
    for f in &own {
        assert!(machines.iter().all(|m| !meet(f, m)), "{} at {} stands in {:?}", f.0, f.1, machines.iter().find(|m| meet(f, m)));
    }
    for (n, a) in stays.iter().enumerate() {
        assert!(stays[n + 1..].iter().all(|b| !meet(a, b)), "{} at {} stands in another", a.0, a.1);
    }
}

/// THE HALL HAS ROOM FOR IT: what fills that cell leaves the lift and the mover's way to the store free, and the mover waits inside it.
#[test]
fn goods_way_in_the_hall_is_free() {
    let (things, g) = shipped();
    let sets = Sets::load(&data_dir(), &things).expect("sets.ron reads");
    let y = &g.stand[0];
    let set = sets.stand.iter().find(|s| (s.hall, s.plate) == (y.hall, y.plate)).and_then(|s| sets.of(&s.set)).expect("a set in its hall");
    let down = Vec3::Y * DEEP;
    let store = set.things().into_iter().find(|t| t.0 == "goods_store").expect("its store").1;
    assert!((g.store_at.0 - store.x).abs() < 0.01 && g.store_at.1 - g.mover.half_m.1 > store.z - 3.9, "the mover waits before the curtain");
    let own = of_the_lift(&things, &g, Some(DEEP));
    // (Into the store itself it goes.)
    for (id, at, turned) in set.things().into_iter().filter(|t| t.0 != "goods_store" && t.0 != "workshop_floor") {
        for (lo, hi) in things.of(id).expect("a thing").bounds() {
            let (lo, hi) = super::super::things::turn(lo, hi, turned);
            let one = (id.to_string(), lo + at + down, hi + at + down);
            assert!(own.iter().all(|f| !meet(f, &one)), "the {id} at {at} stands in the lift or in the mover's way");
        }
    }
}

/// A WRONG FILE SAYS WHAT IS WRONG.
#[test]
fn goods_a_wrong_file_is_named() {
    let (things, _) = shipped();
    let text = std::fs::read_to_string(data_dir().join(GOODS_FILE)).expect("it reads");
    for (was, is, says) in [("\"goods_door\"", "\"no such thing\"", "no such thing"), ("(hall: 20,", "(hall: 0,", "counted from 1"), ("empty: \"pallet_empty\"", "empty: \"nothing\"", "nothing")] {
        assert!(text.contains(was), "{was}");
        let why = Goods::from_ron(&text.replace(was, is), &things).expect_err("a wrong file");
        assert!(why.contains(GOODS_FILE) && why.contains(says), "{why}");
    }
}

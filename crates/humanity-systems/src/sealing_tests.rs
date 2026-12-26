//! Holes held to docs/design/ship-life-support.md 13.2 and 13.3, and to the raids' own table in
//! alien-invasions.md 13.5.

use super::*;

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn hull(parts: &str) -> Hull {
    Hull::of(&HullData::parse(&format!("(fleet: false, parts: [{parts}])")).expect("it parses")).expect("a hull")
}

const NOW: Now = Now { day: 0.0, clock_speed: 1.0 };

fn with_hull(id: &str, h: Hull) -> Sealing {
    let mut s = Sealing::default();
    s.put(id, h);
    s
}

impl Air {
    fn plus(self, of: Air, times: f64) -> Air {
        Air { o2_kpa: self.o2_kpa + of.o2_kpa * times, co2_kpa: self.co2_kpa + of.co2_kpa * times, rest_kpa: self.rest_kpa + of.rest_kpa * times }
    }
}

fn air(s: &Sealing, hull: &str, part: &str) -> Air {
    let h = s.hull(hull).expect("the hull");
    h.air_of(h.part(part).unwrap_or_else(|| panic!("no part {part}")))
}

fn kpa(s: &Sealing, hull: &str, part: &str) -> f64 {
    air(s, hull, part).pressure_kpa()
}

fn at_rest(s: &Sealing, hull: &str) -> bool {
    s.hull(hull).expect("the hull").parts.iter().all(|p| p.still)
}

/// Real seconds until a shut room of `m3` with a hole of `m2` to space is down to `to_kpa`.
fn seconds_to(m3: f64, m2: f64, to_kpa: f64) -> f64 {
    let mut s = with_hull("wreck", hull(&format!("(id: \"room\", size: M3({m3:?}))")));
    s.open("wreck", "room", SPACE, m2, (Cause::Attack, Maker::Person), NOW).expect("a hole");
    let step = 0.00001 * m3 / m2;
    let mut t = 0.0;
    while kpa(&s, "wreck", "room") > to_kpa {
        s.step(step);
        t += step;
    }
    t
}

/// THE TABLE OF 13.2 COMES OUT OF THE CODE: every space and hole it lists, to 70 kPa, and the invasion
/// plan's three spaces (13.5 there) to 30% of normal. Seen red 2026-12-22 with the old rule, a twentieth of the
/// air a second whatever the hole and the room: "2089000000 m3 with 0.01 m2 open: 2089000.0 s to
/// 70 kPa, not 650086560.0".
#[test]
fn a_shut_room_empties_as_the_plan_says() {
    let (minute, hour, day) = (60.0, 3600.0, 86400.0);
    let ring = [(0.01, 20.6 * 365.25 * day), (1.0, 75.1 * day), (16.0, 4.7 * day), (100.0, 18.0 * hour)];
    let hall = [(0.01, 37.0 * day), (1.0, 8.9 * hour), (16.0, 33.2 * minute), (100.0, 5.3 * minute)];
    let block = [(0.01, 14.1 * hour), (1.0, 8.4 * minute), (16.0, 31.6), (100.0, 5.1)];
    let hangar = [(0.01, 3.4 * hour), (1.0, 2.03 * minute), (16.0, 7.6), (100.0, 1.22)];
    for (m3, holes) in [(2.089e9, ring), (10.27e6, hall), (163_020.0, block), (39_325.0, hangar)] {
        for (m2, want) in holes {
            let s = seconds_to(m3, m2, 70.0);
            assert!((s / want - 1.0).abs() < 0.03, "{m3} m3 with {m2} m2 open: {s:.1} s to 70 kPa, not {want:.1}");
            assert!((s / (0.0031 * m3 / m2) - 1.0).abs() < 0.01, "13.2's short sum: {s}");
        }
    }
    let raids = [(50.0, 0.01, 50.0), (50.0, 2.0, 0.25), (1000.0, 0.01, 17.0 * minute), (1000.0, 2.0, 5.0), (50_000.0, 0.01, 14.0 * hour), (50_000.0, 2.0, 4.2 * minute), (50_000.0, 12.0, 42.0)];
    for (m3, m2, want) in raids {
        let s = seconds_to(m3, m2, 0.3 * f64::from(SEA_LEVEL_KPA));
        assert!((s / want - 1.0).abs() < 0.1, "{m3} m3 with {m2} m2 open: {s:.2} s, not {want:.2}");
    }
}

/// THE FLOW'S OWN SHAPE: 119 m a second through a hole to nothing, all of it until the far side has 53%,
/// and none between two that are even; the wind near a hole is 13.3's.
#[test]
fn the_flow_is_the_pressures() {
    assert!((out_m3_s_m2() - 119.2).abs() < 0.3, "{}", out_m3_s_m2());
    assert_eq!((flow_share(0.0), flow_share(0.5), flow_share(1.0)), (1.0, 1.0, 0.0));
    let shares: Vec<f64> = (53..=100).map(|r| flow_share(f64::from(r) / 100.0)).collect();
    assert!(shares.windows(2).all(|w| w[0] > w[1]) && shares[0] > 0.999, "{shares:?}");
    for (m2, metres) in [(1.0, 1.125), (16.0, 4.5), (100.0, 11.25)] {
        assert!((wind_m_s(m2, metres) - 15.0).abs() < 0.1, "{m2} m2: {} m/s at {metres} m", wind_m_s(m2, metres));
    }
    assert_eq!(wind_m_s(4.0, 0.01), out_m3_s_m2(), "never faster than in the hole");
}

fn ship() -> Hull {
    Hull::of_ship(&data_dir()).expect("the ship's parts")
}

/// The ship's parts as the plan counts them: a hall under each street of each ring and a strip between
/// each two, a hall's flaps 118 m2 and with its ramps 187 (13.3).
#[test]
fn the_ships_halls_are_the_plans() {
    let h = ship();
    let of = |name: &str| h.part_ids().filter(|id| id.starts_with(name)).count();
    assert_eq!((of("ring-"), of("hall-1-"), of("hall-2-")), (2, 37, 37), "{:?}", h.part_ids().collect::<Vec<_>>());
    assert_eq!(of("strip-1-"), 36);
    let mid = h.part("hall-1-18").expect("the 18th hall");
    let volume = h.parts[mid].m3;
    assert!((volume / 10.48e6 - 1.0).abs() < 0.01, "{volume} m3");
    let m2 = |flaps: bool| h.openings.iter().filter(|o| o.from == mid && matches!(o.kind, Kind::Flap { .. }) == flaps).map(|o| o.m2).sum::<f64>();
    assert!((m2(true) - 118.0).abs() < 3.0 && (m2(true) + m2(false) - 187.0).abs() < 5.0, "{} and {}", m2(true), m2(false));
}

/// A HOLED HALL IS FED BY ITS RING (13.3): with 16 m2 open to space a hall settles within 5 kPa of the
/// ring, and the people in it breathe; with 100 m2, a craft through the hull, about 7 kPa under.
/// No other part feels it. Mended, it fills again. The same hall with nothing to feed it is down to 70 kPa
/// in the 33 minutes of 13.2. Seen red 2026-12-22 with the flaps and ramps left out: "1 m2 open in
/// hall-1-18: 8.083051478058408 kPa under the ring". And before that by a real fault, the ring's pull shared out among
/// all the parts it feeds, which filled a hall too slowly: "1.0189265630334177 kPa under the ring".
#[test]
fn a_holed_hall_stays_near_its_rings_air() {
    let full = f64::from(SEA_LEVEL_KPA);
    let after = |part: &str, m2: f64| {
        let mut s = with_hull(SHIP, ship());
        let id = s.open(SHIP, part, SPACE, m2, (Cause::Attack, Maker::Attacker), NOW).expect("a hole");
        for _ in 0..1800 {
            s.step(4.0);
        }
        (s, id)
    };
    for (part, m2, most) in [("hall-1-18", 1.0, 0.1), ("hall-1-18", 16.0, 5.0), ("hall-1-18", 54.0, 5.0), ("hall-1-18", 100.0, 7.5), ("strip-1-18", 16.0, 5.0)] {
        let (mut s, id) = after(part, m2);
        let under = full - kpa(&s, SHIP, part);
        println!("{m2} m2 open in {part}: {under:.2} kPa under the ring after two hours");
        assert!(under > 0.0 && under < most, "{m2} m2 open in {part}: {under} kPa under the ring");
        let a = air(&s, SHIP, part);
        assert!((a.o2_kpa / a.pressure_kpa() - 0.2095).abs() < 1.0e-6, "the same air, a little less of it: {a:?}");
        for other in s.hull(SHIP).unwrap().part_ids().filter(|p| *p != part) {
            assert!((kpa(&s, SHIP, other) - full).abs() < 1.0e-6, "{other} feels a hole in {part}");
        }
        assert!(s.mend(id, 1.0) && !s.mend(id, 2.0), "mended once");
        for _ in 0..1800 {
            s.step(4.0);
        }
        let left = full - kpa(&s, SHIP, part);
        assert!(left.abs() < 1.0e-6 && at_rest(&s, SHIP), "{part} mended, and {left} kPa under");
    }
    let mut alone = ship();
    alone.openings.clear();
    let mut s = with_hull(SHIP, alone);
    s.open(SHIP, "hall-1-18", SPACE, 16.0, (Cause::Debris, Maker::Nobody), NOW).unwrap();
    let mut t = 0.0_f64;
    while kpa(&s, SHIP, "hall-1-18") > 70.0 {
        s.step(1.0);
        t += 1.0;
    }
    assert!((t / 60.0 - 33.9).abs() < 0.5, "unfed, {} min to 70 kPa", t / 60.0);
}

/// WHAT A HOLED HALL DRAWS FROM ITS RING, worked out in one go, is what the hall comes to when it is let run: the
/// ring's own loss goes by it. Seen red 2026-12-22 with the flaps left out of the sum: "100 m2 in
/// hall-2-5: 0.9368835290958248 of its ring's when run, 0.6614788588172509 by the sum". And the first time it ran, by
/// a real fault in the run: "16 m2 in strip-1-9: 0.9719537718388136 of its ring's when run, 0.9761298663503499".
#[test]
fn a_settled_halls_pressure_is_the_one_it_comes_to() {
    let full = f64::from(SEA_LEVEL_KPA);
    for (part, m2) in [("hall-2-5", 1.0), ("hall-2-5", 16.0), ("hall-2-5", 100.0), ("strip-1-9", 16.0), ("strip-1-9", 200.0)] {
        let mut s = with_hull(SHIP, ship());
        s.open(SHIP, part, SPACE, m2, (Cause::Debris, Maker::Nobody), NOW).unwrap();
        for _ in 0..3600 {
            s.step(4.0);
        }
        let (ran, sum) = (kpa(&s, SHIP, part) / full, s.hull(SHIP).unwrap().share_left(part, m2, full));
        assert!((ran - sum).abs() < 0.002, "{m2} m2 in {part}: {ran} of its ring's when run, {sum} by the sum");
    }
    let h = ship();
    assert_eq!((h.share_left("ring-1", 16.0, full), h.ring_of("hall-2-5"), h.ring_of("nowhere")), (1.0, Some(1), None));
    let mut shut = ship();
    shut.openings.clear();
    assert!(shut.share_left("hall-2-5", 1.0, full) < 1.0e-9, "nothing feeds it, so it draws nothing");
}

/// ROOMS AND DOORS, as a derelict has them: a shut door keeps one room's air when the next is holed; opened,
/// both go; one that no longer works stays as it is. Two rooms of different air joined up end even, and hold
/// between them just what they held. Seen red 2026-12-22 with what arrives counted at the far room's own air: two
/// rooms' oxygen of 2,122.8 became 3,655.2 (kPa times m3).
#[test]
fn doors_keep_rooms_apart_and_no_air_is_made_or_lost() {
    let rooms = |state: &str| {
        hull(&format!(
            "(id: \"lock\", size: M3(50.0), openings: [(to: \"hall\", area_m2: 2.0, kind: Door(open: 0, state: {state}))]), (id: \"hall\", size: M3(1000.0))"
        ))
    };
    let mut s = with_hull("wreck", rooms("Works"));
    s.open("wreck", "lock", SPACE, 2.0, (Cause::Attack, Maker::Person), NOW).unwrap();
    for _ in 0..600 {
        s.step(1.0 / 60.0);
    }
    assert!(kpa(&s, "wreck", "lock") < 0.01 && kpa(&s, "wreck", "hall") > 101.0, "the shut door holds");
    assert!(s.set_door("wreck", "hall", "lock", 1.0));
    for _ in 0..3600 {
        s.step(1.0 / 60.0);
    }
    assert!(kpa(&s, "wreck", "hall") < 0.1, "{} kPa left behind the open door", kpa(&s, "wreck", "hall"));
    for state in ["Stuck", "Welded", "Broken"] {
        let mut s = with_hull("wreck", rooms(state));
        assert!(!s.set_door("wreck", "lock", "hall", 1.0) && s.door("wreck", "lock", "hall").unwrap().0 == 0.0, "a door that is {state} moved");
        assert!(s.door_becomes("wreck", ("lock", "hall"), 0.2, DoorState::Works, Maker::Person) && s.set_door("wreck", "lock", "hall", 0.5));
        assert_eq!(s.door("wreck", "hall", "lock"), Some((0.5, DoorState::Works)));
    }

    // A room of their air, thick and with no oxygen, let into one of ours; at a frame a step and at a minute.
    for step in [1.0 / 60.0, 60.0] {
        let mut s = with_hull(
            "wreck",
            hull("(id: \"theirs\", size: M3(400.0), air: Some((o2_kpa: 0.0, co2_kpa: 90.0, rest_kpa: 110.0)), openings: [(to: \"ours\", area_m2: 0.5, kind: Open)]), (id: \"ours\", size: M3(100.0))"),
        );
        let total = |s: &Sealing| Air::NONE.plus(air(s, "wreck", "theirs"), 400.0).plus(air(s, "wreck", "ours"), 100.0);
        let before = total(&s);
        for _ in 0..(600.0 / step) as u32 {
            s.step(step);
        }
        let now = total(&s);
        for (was, is) in [(before.o2_kpa, now.o2_kpa), (before.co2_kpa, now.co2_kpa), (before.rest_kpa, now.rest_kpa)] {
            assert!((is / was - 1.0).abs() < 1.0e-9, "{before:?} became {now:?} at {step} s a step");
        }
        let (theirs, ours) = (kpa(&s, "wreck", "theirs"), kpa(&s, "wreck", "ours"));
        assert!((theirs - ours).abs() < 0.05 && (theirs - 180.265).abs() < 0.05, "{theirs} and {ours}");
        let mix = air(&s, "wreck", "ours");
        assert!((mix.o2_kpa - 21.228).abs() < 0.1 && mix.co2_kpa > 30.0, "their air came in over ours: {mix:?}");
        assert!(at_rest(&s, "wreck"), "even, so nothing moves");
    }
}

/// HOWEVER LONG A STEP IS, THE AIR GOES AS FAST: two rooms joined by an open door and one of them holed hold
/// the same after the same time at 240, 60 and 30 steps a second and at one step of all of it, and a hall or a
/// strip, fed by its ring as fast as it leaks, settles alike at 2 seconds a step and at ten minutes. Seen red 2026-12-22 with slices of a tenth of the
/// emptying room's own time and at most 64: "1 m2 at 0.016666666666666666 s a step: (32.114857739650695,
/// 29.817218910081586), not (30.999251029284217, 29.425173101287246)".
/// And by a real fault, each way held to a share of the difference it could even out: "1 m2 in hall-1-18:
/// [101.3199953397941, 101.29692637348415, 101.2612245467829] kPa" at 0.5, 4 and 600 seconds a step.
#[test]
fn the_air_goes_as_fast_whatever_the_step() {
    let after = |m2: f64, seconds: f64, step: f64| {
        let mut s = with_hull("wreck", hull("(id: \"lock\", size: M3(50.0), openings: [(to: \"hall\", area_m2: 2.0, kind: Door(open: 1, state: Works))]), (id: \"hall\", size: M3(1000.0))"));
        s.open("wreck", "lock", SPACE, m2, (Cause::Attack, Maker::Person), NOW).unwrap();
        for _ in 0..(seconds / step).round() as u32 {
            s.step(step);
        }
        (kpa(&s, "wreck", "hall"), kpa(&s, "wreck", "lock"))
    };
    // To 30% of normal in about 11.2 and 6.5 seconds.
    for (m2, seconds) in [(1.0, 11.0), (2.0, 6.5)] {
        let fine = after(m2, seconds, 1.0 / 960.0);
        println!("{m2} m2 for {seconds} s: {fine:?} kPa in the hall and the lock");
        assert!((0.27..0.33).contains(&(fine.0 / f64::from(SEA_LEVEL_KPA))), "{m2} m2: {fine:?}");
        for step in [1.0 / 240.0, 1.0 / 60.0, 1.0 / 30.0, 0.25, 0.5, seconds] {
            let got = after(m2, seconds, step);
            assert!((got.0 / fine.0 - 1.0).abs() < 0.01 && (got.1 / fine.1 - 1.0).abs() < 0.02, "{m2} m2 at {step} s a step: {got:?}, not {fine:?}");
        }
    }
    // Fed from the ring as fast as it leaks, a hall or a strip settles where it does at any step.
    let settled = |part: &str, m2: f64, step: f64| {
        let mut s = with_hull(SHIP, ship());
        s.open(SHIP, part, SPACE, m2, (Cause::Attack, Maker::Attacker), NOW).unwrap();
        for _ in 0..(7200.0 / step) as u32 {
            s.step(step);
        }
        kpa(&s, SHIP, part)
    };
    for (part, m2) in [("hall-1-18", 1.0), ("hall-1-18", 16.0), ("hall-1-18", 100.0), ("strip-1-18", 1.0), ("strip-1-18", 16.0), ("strip-1-18", 100.0)] {
        let at = [2.0, 600.0].map(|step| settled(part, m2, step));
        println!("{m2} m2 in {part}, at 2 and 600 s a step: {at:.3?} kPa");
        assert!((at[0] - at[1]).abs() < 0.01, "{m2} m2 in {part}: {at:?} kPa");
    }
}

/// A HALL WITH NO HOLE KEEPS ITS RING'S AIR while another has one: the ring's gases change with the hours, and
/// only the holed hall, and any it opens to, are on their own. Seen red 2026-12-22 with every part of a holed
/// hull on its own: "hall-1-1, with no hole in it", its carbon dioxide 0.043 kPa and the ring's 0.091.
#[test]
fn only_the_holed_hall_leaves_its_rings_air() {
    let mut s = with_hull(SHIP, ship());
    let id = s.open(SHIP, "hall-1-18", SPACE, 1.0, (Cause::Attack, Maker::Attacker), NOW).unwrap();
    s.step(1.0);
    let evening = Air::at(f64::from(SEA_LEVEL_KPA), 20.9, 900.0);
    let h = s.hulls.get_mut(SHIP).unwrap();
    let ring = h.part("ring-1").unwrap();
    h.parts[ring].air = evening;
    s.step(1.0);
    for part in ["hall-1-1", "strip-1-18"] {
        assert_eq!(air(&s, SHIP, part), evening, "{part}, with no hole in it");
    }
    assert!(air(&s, SHIP, "hall-2-18") != evening, "the other ring's air is its own");
    let holed = air(&s, SHIP, "hall-1-18");
    assert!(holed.co2_kpa < 0.7 * evening.co2_kpa, "a second of the ring's air in ten million m3: {holed:?}");
    // One between two halls puts both on their own.
    s.mend(id, 1.0);
    s.open(SHIP, "hall-1-3", "strip-1-3", 1.0, (Cause::Debris, Maker::Nobody), NOW).unwrap();
    s.step(1.0);
    let own = |s: &Sealing, part: &str| s.hull(SHIP).unwrap().parts.iter().any(|p| p.id == part && !p.still);
    assert!(own(&s, "hall-1-3") && own(&s, "strip-1-3") && !own(&s, "hall-1-4"));
}

/// NOBODY OF THE FLEET HOLES A FLEET SHIP: the one way a hole is made refuses it, whoever asks, and makes one
/// for the same person aboard a derelict. An attacker's, or one nobody made, is made on either. Seen red 2026-12-22
/// with only an attack refused: "left: Ok(1), right: Err(OurOwn)" for debris.
#[test]
fn the_fleet_does_not_hole_its_own() {
    let mut s = with_hull(SHIP, ship());
    s.put("wreck", hull("(id: \"room\", size: M3(50.0))"));
    for cause in [Cause::Attack, Cause::Debris, Cause::Accident] {
        assert_eq!(s.open(SHIP, "hall-1-1", SPACE, 1.0, (cause, Maker::Person), NOW), Err(NoHole::OurOwn), "{cause:?}");
    }
    assert_eq!(s.open("wreck", "room", SPACE, 1.0, (Cause::Attack, Maker::Person), NOW), Ok(1));
    for (i, made) in [(Cause::Attack, Maker::Attacker), (Cause::Debris, Maker::Nobody), (Cause::Accident, Maker::Nobody)].into_iter().enumerate() {
        assert_eq!(s.open(SHIP, "hall-1-1", SPACE, 1.0, made, NOW), Ok(2 + i as u32));
    }
    for (hull, part, to, m2, why) in [
        (SHIP, "hall-9-1", SPACE, 1.0, NoHole::NoSuchPart),
        ("nowhere", "room", SPACE, 1.0, NoHole::NoSuchPart),
        ("wreck", SPACE, "room", 1.0, NoHole::NoSuchPart),
        ("wreck", "room", "room", 1.0, NoHole::NoSuchPart),
        ("wreck", "room", SPACE, 0.0, NoHole::NoSize),
        ("wreck", "room", SPACE, f64::NAN, NoHole::NoSize),
    ] {
        assert_eq!(s.open(hull, part, to, m2, (Cause::Attack, Maker::Attacker), NOW), Err(why), "{m2} m2 from '{part}' to '{to}' of {hull}");
    }
    // Nor does one break a way out of it.
    let lock = |fleet: bool| Hull::of(&HullData::parse(&format!("(fleet: {fleet}, parts: [(id: \"lock\", size: M3(50), openings: [(to: \"\", area_m2: 2, kind: Door(open: 0, state: Works))])])")).unwrap()).unwrap();
    for (fleet, by, breaks) in [(true, Maker::Person, false), (true, Maker::Attacker, true), (false, Maker::Person, true)] {
        s.put("craft", lock(fleet));
        assert_eq!(s.door_becomes("craft", (SPACE, "lock"), 1.0, DoorState::Broken, by), breaks, "{by:?}, one of the fleet's: {fleet}");
        // Shutting one that stands open, or freeing it, is no way out.
        assert!(s.door_becomes("craft", (SPACE, "lock"), if breaks { 0.3 } else { 0.0 }, DoorState::Works, by));
        s.take_away("craft");
    }
    s.take_away("wreck");
    assert!(s.hull("wreck").is_none() && s.holes.len() == 3, "its holes go with it");
}

/// THROUGH THE GAME'S OWN SYSTEM: a hall holed has its own air where a person stands in it, and nothing here
/// speaks for the street over it. And A FILE SAVED WHILE THE GAME RUNS KEEPS THE HOLE and the hall as it is: the
/// registries are read into a fresh store, whose every entry replaces the game's. Seen red 2026-12-22 with
/// the holes put in the store where the parts are read: "left: Some(BreathedAir { .. pressure_kpa: 101.325 ..
/// right: Some(BreathedAir { .. pressure_kpa: 94.9533".
#[test]
fn a_hole_stays_while_the_ships_files_are_read_again() {
    // As the game does it: what lasts, once at boot; what is read, with the registries, each time.
    let read = || {
        let mut fresh = DataStore::new();
        let hull = ship();
        assert_eq!(hull.below(), 2 * (37 + 36));
        fresh.insert(SHIP_KEY, hull);
        fresh
    };
    let mut data = DataStore::new();
    register(&mut data);
    assert_eq!(air_below(&data, glam::DVec3::ZERO), None, "no ship is read yet");
    data.absorb(read());
    let (below, above) = with(&data, |s| {
        let h = s.hull(SHIP).unwrap();
        let b = h.bands.iter().find(|b| h.parts[b.part].id == "hall-1-18").unwrap();
        let at = |out: f64| h.floor.unwrap().to_plane(glam::DVec3::new((b.along.0 + b.along.1) / 2.0, -out, 0.0)).1;
        (at((b.out.0 + b.out.1) / 2.0), at(b.out.0 - 10.0))
    })
    .unwrap();
    let whole = air_below(&data, below).expect("the hall's air");
    assert!((whole.pressure_kpa - SEA_LEVEL_KPA).abs() < 0.01 && (whole.o2_pct - 20.95).abs() < 0.01, "{whole:?}");
    assert_eq!(air_below(&data, above), None, "the street over it");
    with(&data, |s| s.open(SHIP, "hall-1-18", SPACE, 100.0, (Cause::Attack, Maker::Attacker), NOW)).unwrap().unwrap();
    let mut world = hecs::World::new();
    for _ in 0..600 {
        SealingSystem.tick(&mut world, 1.0, &data);
    }
    let hall = air_below(&data, below).expect("the hall's air");
    assert!((90.0..97.0).contains(&hall.pressure_kpa) && (hall.o2_pct - 20.95).abs() < 0.01, "{hall:?}");
    assert_eq!(part_air(&data, SHIP, "hall-1-18"), Some(hall));
    data.absorb(read());
    assert_eq!(air_below(&data, below), Some(hall), "the hall, its file read again");
    assert_eq!(with(&data, |s| s.holes.len()), Some(1), "and the hole in it");
    SealingSystem.tick(&mut world, 1.0, &data);
    let on = air_below(&data, below).unwrap();
    assert!((on.pressure_kpa - hall.pressure_kpa).abs() < 0.1, "a second later: {on:?}");
}

/// What a tick costs with one hole open in the ship, printed, and held loosely for a busy computer.
#[test]
fn one_hole_costs_little() {
    let mut s = with_hull(SHIP, ship());
    s.open(SHIP, "hall-1-18", SPACE, 16.0, (Cause::Attack, Maker::Attacker), NOW).unwrap();
    let start = std::time::Instant::now();
    for _ in 0..1000 {
        s.step(1.0 / 60.0);
    }
    let us = start.elapsed().as_secs_f64() * 1000.0;
    println!("one hole in the ship: {us:.0} microseconds a tick, unoptimised");
    assert!(us < 5000.0, "{us} microseconds a tick");
}

/// A DOOR HALF OPEN lets through what one of half its size does, a hull that STANDS IN AIR goes no lower than that air
/// and takes it in, and THE WIND in a corridor is what goes through it over its narrowest place. Seen red 2026-12-22
/// with every door that is not shut letting through whole: "39.88390430928441, 56.10476902558082 and
/// 39.88390430928441 kPa"; with nothing outside any hull: 0 kPa "in a room holed to air of 61"; and with a room's own
/// size for the narrowest place: "0.5958884956979433 m/s"; and by three faults, a wind of 29.8 m/s in an emptied
/// corridor, none in one that fills, and 466 m/s where air goes out into space at 119.
#[test]
fn doors_part_open_air_outside_and_the_wind_in_a_corridor() {
    let behind = |m2: f64, open: f64| {
        let door = format!("[(to: \"hall\", area_m2: {m2:?}, kind: Door(open: {open:?}, state: Works))]");
        let mut s = with_hull("wreck", hull(&format!("(id: \"lock\", size: M3(50.0), openings: {door}), (id: \"hall\", size: M3(1000.0))")));
        s.open("wreck", "lock", SPACE, 2.0, (Cause::Attack, Maker::Attacker), NOW).unwrap();
        s.step(5.0);
        kpa(&s, "wreck", "hall")
    };
    assert!((behind(2.0, 0.5) - behind(1.0, 1.0)).abs() < 1.0e-9 && behind(2.0, 0.5) > behind(2.0, 1.0) + 5.0, "{}, {} and {} kPa", behind(2.0, 0.5), behind(1.0, 1.0), behind(2.0, 1.0));

    let file = "(fleet: true, outside: (o2_kpa: 0.0, co2_kpa: 60.0, rest_kpa: 1.0), parts: [(id: \"room\", size: M3(50.0))])";
    let mut s = with_hull("base", Hull::of(&HullData::parse(file).unwrap()).unwrap());
    s.open("base", "room", SPACE, 0.5, (Cause::Attack, Maker::Attacker), NOW).unwrap();
    s.step(600.0);
    assert!((kpa(&s, "base", "room") - 61.0).abs() < 0.01, "{} kPa in a room holed to air of 61", kpa(&s, "base", "room"));

    // A holed corridor fed wide from a great hall: what leaves the hole, 119 m3 a second of good air, over 4 m2.
    let rooms = "(id: \"corridor\", size: M3(200.0), narrowest_m2: Some(4.0), openings: [(to: \"hall\", area_m2: 12.0, kind: Open)]), (id: \"hall\", size: M3(1000000.0))";
    let mut s = with_hull("wreck", hull(rooms));
    assert_eq!((s.wind_in("wreck", "corridor"), s.wind_in("wreck", "hall")), (Some(0.0), None));
    s.open("wreck", "corridor", SPACE, 1.0, (Cause::Debris, Maker::Nobody), NOW).unwrap();
    s.step(10.0);
    let wind = s.wind_in("wreck", "corridor").unwrap();
    assert!((wind - out_m3_s_m2() / 4.0).abs() < 0.2, "{wind} m/s");
    s.mend(1, 1.0);
    for _ in 0..60 {
        s.step(60.0);
    }
    assert_eq!(s.wind_in("wreck", "corridor"), Some(0.0), "the hole is patched and the wind blows on");
    // Emptied to space the wind has nothing left to blow with, and coming in it blows as well as going out.
    let mut s = with_hull("wreck", hull("(id: \"corridor\", size: M3(200.0), narrowest_m2: Some(4.0))"));
    s.open("wreck", "corridor", SPACE, 1.0, (Cause::Debris, Maker::Nobody), NOW).unwrap();
    s.step(600.0);
    assert_eq!(s.wind_in("wreck", "corridor"), Some(0.0), "{} kPa left", kpa(&s, "wreck", "corridor"));
    let mut s = with_hull("wreck", hull(&rooms.replace("M3(200.0)", "M3(200.0), air: Some((o2_kpa: 0, co2_kpa: 0, rest_kpa: 0))")));
    s.step(0.1);
    assert_eq!(s.wind_in("wreck", "corridor"), Some(out_m3_s_m2()), "no faster than air goes out into space");
}

/// A HULL READ AGAIN stands in the air its file now says, and its doors stay as they were left, but for one whose row
/// was changed: that is as the file has it. Seen red 2026-12-22 with
/// a room at rest left so: "60.99999999989713 kPa in the porch, 0 outside"; and with the doors taken from the file:
/// "left: Some((0.0, Works)), right: Some((0.0, Welded))".
#[test]
fn a_hull_read_again_keeps_its_doors_and_takes_its_new_outside() {
    let base = |outside: f64| {
        let file = format!("(fleet: false, outside: (o2_kpa: 0, co2_kpa: 0, rest_kpa: {outside:?}), parts: [(id: \"porch\", size: M3(50), openings: [(to: \"\", area_m2: 1, kind: Open), (to: \"room\", area_m2: 2, kind: Door(open: 0, state: Works))]), (id: \"room\", size: M3(50))])");
        Hull::of(&HullData::parse(&file).unwrap()).unwrap()
    };
    let mut s = with_hull("base", base(61.0));
    assert!(s.door_becomes("base", ("room", "porch"), 0.0, DoorState::Welded, Maker::Person));
    s.step(3600.0);
    assert!((kpa(&s, "base", "porch") - 61.0).abs() < 0.01 && at_rest(&s, "base"));
    for outside in [0.0, 200.0] {
        s.put("base", base(outside));
        s.step(3600.0);
        assert!((kpa(&s, "base", "porch") - outside).abs() < 0.01, "{} kPa in the porch, {outside} outside", kpa(&s, "base", "porch"));
        assert_eq!(s.door("base", "porch", "room"), Some((0.0, DoorState::Welded)));
        assert!((kpa(&s, "base", "room") - f64::from(SEA_LEVEL_KPA)).abs() < 1.0e-9);
    }
    let mut edited = base(200.0);
    for o in edited.openings.iter_mut().filter(|o| matches!(o.kind, Kind::Door { .. })) {
        o.kind = Kind::Door { open: 0.5, state: DoorState::Works };
        o.filed = o.kind;
    }
    s.put("base", edited);
    assert_eq!(s.door("base", "porch", "room"), Some((0.5, DoorState::Works)));
}

/// A SLOW LEAK GOES ON to the end, and ONE LONG STEP comes to what many short ones do: a door left open a crack empties
/// a great hall as a hole of the same size does, and a corridor swept through a thousand times in an hour holds no
/// more than what feeds it. Seen red 2026-12-22 with a part at rest once its pressure changed by less than 0.0001 kPa a
/// second: "after 1,000 hours 83.56946009967756 kPa behind the door, 1.400894478078855 behind the hole"; and with what
/// comes in counted whole where what goes out was held to what was there: "5 m3 fed by a hall: (2014.7228929581934,
/// 94.46415510249585) kPa in one step of an hour".
#[test]
fn a_slow_leak_goes_on_and_a_long_step_makes_no_air() {
    let hall = |kind: &str| hull(&format!("(id: \"hall\", size: M3(1000000.0), openings: [(to: \"\", area_m2: 2.0, kind: {kind})])"));
    let mut door = with_hull("wreck", hall("Door(open: 0.005, state: Stuck)"));
    let mut hole = with_hull("wreck", hall("Door(open: 0, state: Works)"));
    hole.open("wreck", "hall", SPACE, 0.01, (Cause::Debris, Maker::Nobody), NOW).unwrap();
    for _ in 0..1000 {
        door.step(3600.0);
        hole.step(3600.0);
    }
    let (a, b) = (kpa(&door, "wreck", "hall"), kpa(&hole, "wreck", "hall"));
    assert!((a - b).abs() < 0.1 && a < 3.0, "after 1,000 hours {a} kPa behind the door, {b} behind the hole");

    for m3 in [5.0, 200.0] {
        let rooms = format!("(id: \"corridor\", size: M3({m3:?}), openings: [(to: \"hall\", area_m2: 12.0, kind: Open)]), (id: \"hall\", size: M3(1000000.0))");
        let after = |step: f64| {
            let mut s = with_hull("wreck", hull(&rooms));
            s.open("wreck", "corridor", SPACE, 1.0, (Cause::Debris, Maker::Nobody), NOW).unwrap();
            (0..(3600.0 / step) as u32).for_each(|_| s.step(step));
            (kpa(&s, "wreck", "corridor"), kpa(&s, "wreck", "hall"))
        };
        let (long, short) = (after(3600.0), after(20.0));
        // How the gases are mixed on the way goes a little by the step; how much air there is does not.
        assert!((long.0 - short.0).abs() < 0.2 && (long.1 - short.1).abs() < 0.2, "{m3} m3 fed by a hall: {long:?} kPa in one step of an hour, {short:?} in steps of 20 seconds");
    }
}

/// NO PART EVER HOLDS LESS THAN NO AIR, checked at every slice in every debug build: four rooms with a flap between two
/// of them, in one step of an hour, whose first slice emptied one past nothing. Seen red 2026-12-22 with that room
/// still giving: "less than no air in d: Air { o2_kpa: -0.0, co2_kpa: -0.0, rest_kpa: -1.3973232130518196 }".
#[test]
fn no_room_holds_less_than_nothing() {
    let room = |id: &str, m3: f64, kpa: f64, ways: &str| format!("(id: \"{id}\", size: M3({m3:?}), air: Some((o2_kpa: 0, co2_kpa: 0, rest_kpa: {kpa:?})), openings: [{ways}]),");
    let rooms = room("a", 6.0, 7.42, "(to: \"b\", area_m2: 5.7, kind: Open)")
        + &room("b", 5471.0, 0.462, "")
        + &room("c", 28.0, 0.152, "(to: \"a\", area_m2: 3, kind: Flap(opens_at_kpa: 2, wide_at_kpa: 3)), (to: \"d\", area_m2: 4.6, kind: Open)")
        + &room("d", 9.0, 2.17, "");
    let mut s = with_hull("wreck", hull(&rooms));
    s.open("wreck", "b", SPACE, 5.5, (Cause::Debris, Maker::Nobody), NOW).unwrap();
    s.step(3600.0);
    for part in ["a", "b", "c", "d"] {
        assert!((0.0..3.0).contains(&kpa(&s, "wreck", part)), "{} kPa in {part}", kpa(&s, "wreck", part));
    }
}

/// A STATION OF A HUNDRED ROOMS: every one opens off one corridor by a door, and the corridor is holed. They empty
/// together, the last as fast as the first, and nothing is lost but what the hole let out. Prints what a tick costs,
/// held loosely for a busy computer. Seen red 2026-12-22 with each room worked out as if the corridor held
/// nothing: "97.66221849433396, 99.90980732665042 and 99.90980732665042 kPa".
#[test]
fn a_station_of_a_hundred_rooms_is_quick() {
    let rooms: String = (0..100).map(|i| format!("(id: \"room-{i}\", size: M3(60.0), openings: [(to: \"corridor\", area_m2: 2.0, kind: Door(open: 1, state: Works))]),")).collect();
    let mut s = with_hull("station", hull(&format!("(id: \"corridor\", size: M3(900.0)), {rooms}")));
    s.open("station", "corridor", SPACE, 1.0, (Cause::Debris, Maker::Nobody), NOW).unwrap();
    let start = std::time::Instant::now();
    for _ in 0..60 {
        s.step(1.0 / 60.0);
    }
    let ms = start.elapsed().as_secs_f64() * 1000.0 / 60.0;
    println!("a hundred rooms and a corridor: {ms:.2} ms a tick, unoptimised");
    let (hall, near, far) = (kpa(&s, "station", "corridor"), kpa(&s, "station", "room-0"), kpa(&s, "station", "room-99"));
    let left = (hall * 900.0 + (0..100).map(|i| kpa(&s, "station", &format!("room-{i}")) * 60.0).sum::<f64>()) / 6900.0 / f64::from(SEA_LEVEL_KPA);
    // One second of 119 m3 a second out of 6,900.
    // Through a door of 2 m2 a room keeps up with the corridor to a few pascals.
    assert!((near - far).abs() < 1.0e-9 && (0.0..0.05).contains(&(near - hall)) && (left - 0.983).abs() < 0.001, "{hall}, {near} and {far} kPa, {left} of the air left");
    assert!(ms < 500.0, "{ms} ms a tick");
}

/// A file that would give nonsense is refused, with a word about why.
#[test]
fn a_bad_parts_file_is_refused() {
    let shipped = std::fs::read_to_string(data_dir().join(PARTS_FILE)).expect(PARTS_FILE);
    assert!(HullData::parse(&shipped).is_ok_and(|d| d.fleet && d.parts.len() == 2));
    for (was, now) in [("area_m2: 22.85", "area_m2: 0.0"), ("wide_at_kpa: 3.0", "wide_at_kpa: 2.0"), ("id: \"strip\"", "id: \"hall\""), ("id: \"strip\"", "id: \"ring\"")] {
        assert!(shipped.contains(was) && HullData::parse(&shipped.replace(was, now)).is_err(), "{now} read");
    }
    for bad in ["size: M3(0)", "size: M3(5), narrowest_m2: Some(0)", "size: M3(5), air: Some((o2_kpa: -1, co2_kpa: 0, rest_kpa: 0))", "size: M3(5), openings: [(to: \"\", area_m2: 1, kind: Door(open: 2, state: Works))]"] {
        assert!(HullData::parse(&format!("(fleet: false, parts: [(id: \"a\", {bad})])")).is_err(), "{bad} read");
    }
    let lost = HullData::parse("(fleet: false, parts: [(id: \"a\", size: M3(1.0), openings: [(to: \"b\", area_m2: 1.0, kind: Open)])])").unwrap();
    assert!(Hull::of(&lost).unwrap_err().contains("opens to 'b'"));
    // One that reads well and could not be the ship's: said, and the one built in used.
    for (was, now, why) in [
        ("to: \"ring\"", "to: \"strip\"", "part 'hall' opens to 'strip'"),
        ("to: \"ring\"", "to: \"\"", "part 'hall' opens to ''"),
        ("kind: Open),", "kind: Door(open: 0, state: Works)),", "have no doors to their ring yet"),
        ("fleet: true,", "fleet: true, outside: (o2_kpa: 20, co2_kpa: 0, rest_kpa: 80),", "leave its outside out"),
    ] {
        let edited = crate::crossing_tests::EditedShip::new(PARTS_FILE, was, now);
        let (hull, report) = humanity_core::embedded_data::reporting(|| Hull::of_ship(&edited.0));
        assert!(hull.is_ok_and(|h| h == ship()));
        let said = report.refused.iter().find(|(file, _)| file == PARTS_FILE).map(|(_, why)| why.as_str());
        assert!(said.is_some_and(|s| s.contains(why)), "{said:?}");
    }
}

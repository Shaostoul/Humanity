//! The refuge held to docs/design/ship-life-support.md 13.4, 13.5 and 13.9, through the game's own system, in the
//! shipped home's own refuge.

use super::*;
use crate::ship_air::{ShipAirModel, MODEL_KEY};
use humanity_ship::ship_structure::ShipStructure;

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The refuge of the home as it ships, where it stands in the ship.
fn room() -> Room {
    let ship = ShipStructure::load_and_assemble_shipped(&data_dir(), None).expect("the ship");
    ship.air_spaces().refuge.expect("the home's pod has a refuge")
}

/// A game with the ship, its air and the refuge in it, and a clock to set.
struct Game {
    data: DataStore,
    world: hecs::World,
    room: Room,
    day: f64,
}

impl Game {
    fn new() -> Self {
        let mut data = DataStore::new();
        crate::ship_air::register(&mut data);
        register(&mut data);
        data.insert(MODEL_KEY, ShipAirModel::load(&data_dir()).expect("the ship's air"));
        data.insert(SHIP_KEY, Hull::of_ship(&data_dir()).expect("the ship's parts"));
        data.insert("player_notices", Mutex::new(Vec::<String>::new()));
        let mut game = Self { data, world: hecs::World::new(), room: room(), day: 2.0 };
        game.people(0);
        game.run(0.1, 0.0);
        game
    }

    fn people(&mut self, n: u32) {
        here(&self.data, Some(self.room), n, Some(self.middle()));
    }

    fn middle(&self) -> glam::DVec3 {
        ((self.room.room.0 + self.room.room.1) * 0.5).as_dvec3()
    }

    /// `seconds` pass, in steps of a tenth or, for a long time, a sixtieth of it, and `days` on the game's clock.
    fn run(&mut self, seconds: f64, days: f64) {
        let steps = (seconds / 0.1).ceil().clamp(1.0, 600.0);
        for _ in 0..steps as usize {
            self.day += days / steps;
            let mut g = crate::time::GameTime::default();
            g.set_elapsed(self.day * g.seconds_per_day());
            self.data.insert("game_time", Mutex::new(g));
            crate::ship_air::ShipAirSystem.tick(&mut self.world, 0.1, &self.data);
            SealingSystem.tick(&mut self.world, (seconds / steps) as f32, &self.data);
        }
    }

    fn reading(&self) -> Reading {
        reading(&self.data).expect("the refuge is in the ship")
    }

    fn hand(&self, from_inside: bool) -> Hand {
        hand(&self.data, from_inside, false).expect("it has a door")
    }

    /// A hole in the strip the refuge stands in, big enough that its flaps cannot feed it.
    fn hole(&self, m2: f64) -> String {
        with(&self.data, |s| {
            let h = s.hull(SHIP).unwrap();
            let under = h.openings[s.refuge.as_ref().unwrap().ways.expect("it is in the ship").0].to;
            let part = h.parts[under].id.clone();
            s.open(SHIP, &part, SPACE, m2, (Cause::Attack, Maker::Attacker), Now { day: self.day, clock_speed: 1.0 }).expect("a hole");
            part
        })
        .unwrap()
    }

    fn said(&self) -> Vec<String> {
        std::mem::take(&mut *self.data.get::<Mutex<Vec<String>>>("player_notices").unwrap().lock().unwrap())
    }
}

/// SHUT, IT KEEPS ITS AIR. The home's own refuge, where it stands: 25 m3 in the works strip under the home. A hole
/// takes the strip's air and none of the refuge's; its door does not open against what is left between them; open, it
/// has the strip's air, and what a person there breathes is its own. Seen red 2026-12-23 with the room not looked for
/// where a person stands: "a person in it breathes BreathedAir { .. pressure_kpa: 6.00034 ..", and with a door that opens
/// against any difference: "left: (OpenDoor, OpenDoor), right: (LetAirOut, OpenValve)".
#[test]
fn shut_it_keeps_its_air_while_the_ship_loses_its_own() {
    let mut game = Game::new();
    assert!((25.0..26.0).contains(&game.room.m3) && (game.room.door_m2 - 1.8).abs() < 0.01, "{:?}", game.room);
    assert_eq!(game.hand(true), Hand::OpenDoor, "nothing wrong: it opens");
    let part = game.hole(2000.0);
    assert!(part.starts_with("strip-1-"), "it stands in {part}");
    game.run(300.0, 0.0);
    let r = game.reading();
    println!("{part} with 2,000 m2 open for five minutes: {:.1} kPa, the refuge {:.1}", r.outside.pressure_kpa(), r.inside.pressure_kpa());
    assert!(r.outside.pressure_kpa() < 40.0 && (r.inside.pressure_kpa() - SEA_LEVEL_KPA as f64).abs() < 0.1, "{r:?}");
    assert_eq!((game.hand(true), game.hand(false)), (Hand::LetAirOut, Hand::OpenValve));
    let inside = air_below(&game.data, game.middle()).expect("its air");
    assert!((inside.pressure_kpa - SEA_LEVEL_KPA).abs() < 0.1, "a person in it breathes {inside:?}");
    door_stands(&game.data, 1.0);
    game.run(30.0, 0.0);
    let r = game.reading();
    assert!(r.more_inside_kpa().abs() < 0.5, "with its door open: {r:?}");
}

/// THE VALVE EVENS IT, AND THEN THE DOOR OPENS (13.5, rules 2 and 7), in the minutes the file says; shut again half
/// way, it keeps what is left. Seen red 2026-12-23 with that same door: "left: OpenDoor, right: ShutValve".
#[test]
fn the_valve_evens_it_and_then_the_door_opens() {
    let mut game = Game::new();
    game.hole(300.0);
    game.run(300.0, 0.0);
    let start = game.reading().more_inside_kpa();
    assert!(start > 3.0, "{start} kPa between them");
    turn_valve(&game.data, true);
    game.run(5.0, 0.0);
    assert_eq!(game.hand(true), Hand::ShutValve);
    turn_valve(&game.data, false);
    let half = game.reading();
    game.run(60.0, 0.0);
    let later = game.reading();
    assert!((later.inside.pressure_kpa() - half.inside.pressure_kpa()).abs() < 1.0e-6 && later.more_inside_kpa() > 0.25, "{half:?} then {later:?}");
    turn_valve(&game.data, true);
    let mut seconds = 0.0;
    while game.hand(true) != Hand::OpenDoor {
        game.run(1.0, 0.0);
        seconds += 1.0;
        assert!(seconds < 180.0, "still {:.2} kPa after three minutes", game.reading().more_inside_kpa());
    }
    println!("{start:.1} kPa evened by the valve in {seconds} s more");
}

/// ONE PERSON HAS 42 HOURS before its air reaches 3% carbon dioxide, and its canisters and oxygen keep it good for two
/// for a week and more (13.4). Then it goes bad. Seen red 2026-12-23 with the canisters and the bottle doing nothing:
/// "Reading { inside: Air { o2_kpa: 0.0, co2_kpa: 24.12.. ".
#[test]
fn it_keeps_two_people_a_week() {
    let bare = || {
        let mut game = Game::new();
        let mut d = numbers(&game.data).clone();
        (d.canisters_kg, d.bottle_kg) = (0.0, 0.0);
        game.data.insert(DATA_KEY, d);
        game.people(1);
        game
    };
    let share = |r: &Reading| 100.0 * r.inside.co2_kpa / r.inside.pressure_kpa();
    let mut alone = bare();
    let mut hours = 0.0;
    while share(&alone.reading()) < 3.0 {
        alone.run(0.1, 0.5 / 24.0);
        hours += 0.5;
    }
    assert!((40.0..45.0).contains(&hours), "3% after {hours} h");
    let mut two = Game::new();
    two.people(2);
    two.run(60.0, 7.0);
    let week = two.reading();
    println!("two people, a week: {week:?}");
    assert!(week.inside.co2_kpa < 0.31 && week.inside.o2_kpa > 19.9, "{week:?}");
    two.run(60.0, 3.0);
    let ten = two.reading();
    assert!(ten.canisters_kg == 0.0 && ten.bottle_kg == 0.0 && ten.inside.co2_kpa > 1.0, "after ten days: {ten:?}");
}

/// SHUT IN WITH THIN AIR, the bottle brings the oxygen back in minutes. With nobody in it nothing is used, and the crew
/// fill it up again a day after it is over, not while a hole is open. Seen red 2026-12-23 with the bottle doing nothing:
/// "Reading { inside: Air { o2_kpa: 1.2570854533761908 .. bottle_kg: 10.0 }".
#[test]
fn the_bottle_makes_thin_air_good_and_is_filled_again() {
    let mut game = Game::new();
    door_stands(&game.data, 1.0);
    game.hole(2000.0);
    game.run(300.0, 0.0);
    door_stands(&game.data, 0.0);
    game.run(60.0, 0.0);
    let thin = game.reading();
    assert!(thin.inside.o2_kpa < 9.0 && thin.bottle_kg == 10.0, "nobody in it: {thin:?}");
    game.people(1);
    game.run(300.0, 0.0);
    let good = game.reading();
    println!("five minutes after: {good:?}");
    assert!(good.inside.o2_kpa > 19.9 && (2.0..8.0).contains(&good.bottle_kg), "{good:?}");
    game.people(0);
    game.run(1.0, 2.0);
    assert_eq!(game.reading().bottle_kg, good.bottle_kg, "a hole is open, so nobody brings a new one");
    with(&game.data, |s| s.mend(1, game.day));
    game.run(1.0, 0.1);
    assert_eq!(game.reading().bottle_kg, 10.0, "two days since it was used, and the hole is patched");
}

/// THE SAVE KEEPS ITS AIR and what is used up, and so does a home put away for a while; ANOTHER HOME'S refuge starts full
/// of good air; and its numbers' file refuses a number that cannot be one. Seen red 2026-12-23 with nothing saved:
/// ".. canisters_kg: 6.144430320537524, bottle_kg: 3.9007875163223202 } came back .. canisters_kg: 13.8, bottle_kg: 10.0 }",
/// and with the last home's handed to whichever comes next: "another home's: Reading { .. bottle_kg: 3.9007875163223202 }".
#[test]
fn the_save_keeps_it() {
    let mut game = Game::new();
    game.people(2);
    game.run(60.0, 5.0);
    let kept = for_save(&game.data);
    let text = ron::to_string(&kept).expect("it saves");
    let mut later = Game::new();
    restore(&later.data, &ron::from_str(&text).expect("it loads"));
    later.day = game.day;
    later.people(2);
    later.run(0.1, 0.0);
    let (was, is) = (game.reading(), later.reading());
    assert!((was.canisters_kg - is.canisters_kg).abs() < 1.0e-9 && (was.inside.co2_kpa - is.inside.co2_kpa).abs() < 1.0e-6, "{was:?} came back {is:?}");
    assert!(was.canisters_kg < 7.0, "{was:?}");
    let before = for_save(&later.data);
    here(&later.data, None, 0, None);
    later.run(0.1, 0.0);
    assert_eq!((reading(&later.data), for_save(&later.data)), (None, before), "put away");
    later.people(0);
    later.run(0.1, 0.0);
    assert_eq!((later.reading().canisters_kg, for_save(&later.data)), (is.canisters_kg, before), "and back");
    // To another home by way of none, as a guest who is given a plot goes, and home again.
    here(&later.data, None, 0, None);
    later.room.m3 += 0.5;
    later.people(0);
    later.run(0.1, 0.0);
    let moved = later.reading();
    assert!(moved.bottle_kg == 10.0 && moved.inside == Air::good(), "another home's: {moved:?}");
    later.room = game.room;
    later.people(0);
    later.run(0.1, 0.0);
    assert_eq!(for_save(&later.data), before, "the first home's again");
    let text = std::fs::read_to_string(data_dir().join(REFUGE_FILE)).unwrap();
    assert!(RefugeData::parse(&text).is_ok());
    let wrong = text.replace("valve_m2: 0.005", "valve_m2: 0.0");
    assert!(wrong != text && RefugeData::parse(&wrong).unwrap_err().contains("above 0"));
}

/// A PERSON IS TOLD, once each: that the place they stand in has a hole, with where their refuge is; that their ring
/// has, when it is under another place; and that it is patched. Seen red 2026-12-23 with nothing said: "left: []".
#[test]
fn a_person_is_told_of_a_hole() {
    let mut game = Game::new();
    assert_eq!(game.said(), Vec::<String>::new(), "nothing wrong");
    let place = crate::words::t("sealing.refuge_at");
    with(&game.data, |s| s.open(SHIP, "hall-2-3", SPACE, 16.0, (Cause::Attack, Maker::Attacker), Now { day: 2.0, clock_speed: 1.0 })).unwrap().unwrap();
    game.run(1.0, 0.0);
    assert_eq!(game.said(), Vec::<String>::new(), "a hole under the other ring is not theirs");
    with(&game.data, |s| s.open(SHIP, "hall-1-3", SPACE, 16.0, (Cause::Attack, Maker::Attacker), Now { day: 2.0, clock_speed: 1.0 })).unwrap().unwrap();
    game.run(1.0, 0.0);
    assert_eq!(game.said(), [format!("{} {place}", crate::words::t("sealing.hole_ring"))]);
    // In the strip itself, beside the refuge.
    let beside = game.middle() - glam::DVec3::Z * f64::from(game.room.room.1.z - game.room.room.0.z);
    here(&game.data, Some(game.room), 0, Some(beside));
    game.hole(16.0);
    game.run(1.0, 0.0);
    assert_eq!(game.said(), [format!("{} {place}", crate::words::t("sealing.hole_here"))]);
    with(&game.data, |s| (1..=3).for_each(|id| assert!(s.mend(id, 2.0))));
    game.run(1.0, 0.0);
    assert_eq!(game.said(), [crate::words::t("sealing.hole_patched")]);
}

//! What bad air does to a person, held to docs/design/ship-life-support.md 12.6: every line reached
//! and every line left again, in both modes.

use super::*;
use crate::food::FoodSystem;
use crate::status_effects::StatusEffectRegistry;
use crate::time::GameTime;
use humanity_core::ecs::components::{lung_o2_kpa, Health, Vitals, LUNG_VAPOUR_KPA, SEA_LEVEL_KPA};
use std::sync::Mutex;

/// Good air: the carbon dioxide (ppm) and the oxygen in the lungs (kPa) of the defaults.
const GOOD: (f32, f32) = (420.0, 19.9);

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn shipped() -> BadAirData {
    BadAirData::load(&data_dir()).expect("data/medical/bad_air.ron")
}

/// A person in some air, with the systems the game runs on them, in one of the two modes.
struct Body {
    world: hecs::World,
    data: DataStore,
    air: BadAirSystem,
    food: FoodSystem,
    who: hecs::Entity,
}

impl Body {
    fn new(realistic: bool) -> Self {
        let mut data = DataStore::new();
        crate::notices::register(&mut data);
        crate::life_support::register(&mut data);
        crate::life_support::publish(&data, realistic);
        data.insert("player_notices", Mutex::new(Vec::<String>::new()));
        // The body's needs held still, so days in one air change only what the air does.
        data.insert("vitals_drain_scale", Mutex::new(0.0_f32));
        data.insert("game_time", Mutex::new(GameTime::default()));
        data.insert(DATA_KEY, shipped());
        let csv = std::fs::read(data_dir().join("status_effects.csv")).expect("status_effects.csv");
        data.insert("status_effect_registry", StatusEffectRegistry::from_csv(&csv).expect("status_effects.csv"));
        let mut world = hecs::World::new();
        let who = world.spawn((Vitals::default(), StatusEffects::default(), Controllable));
        let mut body = Self { world, data, air: BadAirSystem::default(), food: FoodSystem::new(&data_dir()), who };
        body.breathe(GOOD, 0.0);
        body
    }

    /// `hours` in air at sea level's pressure of (carbon dioxide ppm, oxygen in the lungs kPa), a minute a
    /// step, the clock at its real speed.
    fn breathe(&mut self, (co2_ppm, o2_kpa): (f32, f32), hours: f64) {
        let o2_pct = o2_kpa / (SEA_LEVEL_KPA - LUNG_VAPOUR_KPA) * 100.0;
        self.data.insert("environment_context", EnvironmentContext { co2_ppm, o2_pct, ..Default::default() });
        let step_s: f32 = if hours > 0.0 { 60.0 } else { 0.0 };
        for _ in 0..((hours * 60.0).round() as u32).max(1) {
            {
                let mut clock = self.data.get::<Mutex<GameTime>>("game_time").unwrap().lock().unwrap();
                clock.time_scale = 1.0;
                clock.elapsed_seconds += f64::from(step_s);
            }
            self.air.tick(&mut self.world, step_s, &self.data);
            self.food.tick(&mut self.world, step_s, &self.data);
        }
    }

    fn has(&self, effect: &str) -> bool {
        self.world.get::<&StatusEffects>(self.who).unwrap().has(effect)
    }

    fn told(&self) -> Vec<String> {
        std::mem::take(&mut *self.data.get::<Mutex<Vec<String>>>("player_notices").unwrap().lock().unwrap())
    }
}

/// Air just past a line, and the same air just short of it.
fn either_side(line: &Line) -> ((f32, f32), (f32, f32)) {
    match (line.co2_above_ppm, line.o2_below_kpa) {
        (Some(v), None) => ((v as f32 * 1.05, GOOD.1), (v as f32 * 0.95, GOOD.1)),
        (None, Some(v)) => ((GOOD.0, v as f32 * 0.98), (GOOD.0, v as f32 * 1.02)),
        both => panic!("{}: one line each, not {both:?}", line.effect),
    }
}

/// THE LINES OF THE DESIGN'S 12.6, the oxygen's by its own pressure since 13.9's rung 1, and every effect
/// has its row and its words. Seen red 2026-12-22 with the short breath's line written 19.0.
#[test]
fn the_shipped_lines_are_the_designs() {
    let d = shipped();
    let lines: Vec<_> = d.lines.iter().map(|l| (l.effect.as_str(), l.co2_above_ppm, l.o2_below_kpa)).collect();
    assert_eq!(
        lines,
        [
            ("air_headache", Some(3700.0), None),
            ("air_tiredness", Some(5900.0), None),
            ("short_of_breath", None, Some(15.7)),
            ("thin_air", None, Some(13.9)),
        ]
    );
    let effects = StatusEffectRegistry::from_csv(&std::fs::read(data_dir().join("status_effects.csv")).unwrap()).unwrap();
    // The words file itself: the server build has no word lookup.
    let en: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(data_dir().join("i18n/en.json")).unwrap()).unwrap();
    for line in &d.lines {
        assert!(effects.get(&line.effect).is_some(), "{} has no row in status_effects.csv", line.effect);
        for what in ["on", "warn", "off"] {
            assert!(en["bad_air"][&line.effect][what].is_string(), "bad_air.{}.{what} has no words", line.effect);
        }
    }
    // A file that would divide by nothing, or whose rows run the wrong way, is refused.
    let text = std::fs::read_to_string(data_dir().join(BAD_AIR_FILE)).unwrap();
    for (was, now) in [("co2_follow_h: 24.0", "co2_follow_h: 0.0"), ("(1.12, 5.0)", "(1.12, 0.0)"), ("(0.0, 5.0)", "(9.0, 5.0)"), ("enough_kpa: 10.0", "enough_kpa: 9.0")] {
        assert!(text.contains(was) && BadAirData::parse(&text.replace(was, now)).is_err(), "{now} read");
    }
}

/// EACH LINE IS REACHED, SLOWLY, AND LEFT AGAIN IN GOOD AIR, in the realistic mode: nothing on
/// walking in, nothing ever in air just short of the line, the effect after a few of the times the
/// body takes to follow, once said, and gone in good air, once said. Seen red 2026-12-22 with what was
/// told never noted: "air_headache: told once, left: 3135, right: 1".
#[test]
fn each_line_is_reached_and_left_again() {
    let d = shipped();
    for line in &d.lines {
        let (past, short) = either_side(line);
        let follow_h = if line.co2_above_ppm.is_some() { d.co2_follow_h } else { d.o2_follow_h };
        let mut body = Body::new(true);
        body.breathe(short, 5.0 * follow_h);
        assert!(!body.has(&line.effect), "{} short of its line", line.effect);
        body.breathe(GOOD, 5.0 * follow_h);
        body.told();
        body.breathe(past, 0.1 * follow_h);
        assert!(!body.has(&line.effect), "{} at once", line.effect);
        body.breathe(past, 5.0 * follow_h);
        assert!(body.has(&line.effect), "{} never came", line.effect);
        let on = crate::words::t_dyn(&format!("bad_air.{}.on", line.effect));
        assert_eq!(body.told().iter().filter(|m| **m == on).count(), 1, "{}: told once", line.effect);
        body.breathe(GOOD, 5.0 * follow_h);
        assert!(!body.has(&line.effect), "{} never went", line.effect);
        let off = crate::words::t_dyn(&format!("bad_air.{}.off", line.effect));
        assert_eq!(body.told().iter().filter(|m| **m == off).count(), 1, "{}: told once that it is over", line.effect);
    }
}

/// THE OTHER MODE ONLY WARNS: the same air for as long says so once, and puts nothing on the body.
/// Seen red 2026-12-22 with the effects given in both modes: "air_headache on the body".
#[test]
fn station_supplied_only_warns() {
    let d = shipped();
    for line in &d.lines {
        let (past, _) = either_side(line);
        let mut body = Body::new(false);
        body.breathe(past, 5.0 * d.co2_follow_h);
        assert!(!body.has(&line.effect), "{} on the body", line.effect);
        let warn = crate::words::t_dyn(&format!("bad_air.{}.warn", line.effect));
        assert_eq!(body.told().iter().filter(|m| **m == warn).count(), 1, "{}: warned once", line.effect);
    }
}

/// WHAT THEY COST, through the systems the game runs: a tired body spends a quarter more energy, and
/// a short breath slows walking (`frame_move_setup` reads the same multiplier). Seen red 2026-12-22 with
/// the food system deaf to the extra energy: "8.823532 and 8.823532".
#[test]
fn stuffy_air_tires_and_thin_air_slows() {
    let spent = |co2_ppm: f32| {
        let mut body = Body::new(true);
        body.breathe((co2_ppm, GOOD.1), 5.0 * 24.0);
        body.world.get::<&mut Vitals>(body.who).unwrap().energy = 90.0;
        *body.data.get::<Mutex<f32>>("vitals_drain_scale").unwrap().lock().unwrap() = 1.0;
        body.breathe((co2_ppm, GOOD.1), 2.0);
        let left = body.world.get::<&Vitals>(body.who).unwrap().energy;
        90.0 - left
    };
    let (good, stuffy) = (spent(GOOD.0), spent(8000.0));
    println!("two hours awake: {good:.3} energy in good air, {stuffy:.3} at 8,000 ppm");
    assert!((stuffy / good - 1.25).abs() < 0.01, "{good} and {stuffy}");

    let mut body = Body::new(true);
    body.breathe((GOOD.0, 13.0), 5.0);
    let effects = body.world.get::<&StatusEffects>(body.who).unwrap().active.iter().map(|a| a.id.clone()).collect::<Vec<_>>();
    let speed = body.data.get::<StatusEffectRegistry>("status_effect_registry").unwrap().net_stat_multiplier(effects.iter().map(String::as_str), "speed");
    assert!(speed < 0.7, "{speed} with {effects:?}");
}

/// A NIGHT ASLEEP AND MANY FRAMES AGREE, and a dead body forgets the air it was in. Seen red 2026-12-22
/// with the body following in straight lines: 2280 ppm in one step, 2002 in many.
#[test]
fn the_step_does_not_matter_and_a_new_life_starts_clean() {
    let d = shipped();
    let start = Followed { co2_ppm: 420.0, o2_kpa: 19.9 };
    let once = start.after(&d, 6000.0, 17.0, 8.0);
    let many = (0..480).fold(start, |b, _| b.after(&d, 6000.0, 17.0, 1.0 / 60.0));
    assert!((once.co2_ppm - many.co2_ppm).abs() < 1e-6 && (once.o2_kpa - many.o2_kpa).abs() < 1e-9, "{once:?} and {many:?}");

    let mut body = Body::new(true);
    body.breathe((8000.0, GOOD.1), 5.0 * 24.0);
    assert!(body.has("air_headache"));
    body.world.insert_one(body.who, Dead::default()).unwrap();
    body.breathe(GOOD, 1.0 / 60.0);
    body.world.remove_one::<Dead>(body.who).unwrap();
    body.breathe(GOOD, 1.0 / 60.0);
    assert!(!body.has("air_headache"), "the new body has the old one's headache");
}

/// THE SAME AIR, LESS OF IT (docs/design/ship-life-support.md 13.2): ordinary air at the three pressures of
/// the table there gives a person the times written beside them, by the table of data/medical/bad_air.ron.
/// Seen red 2026-12-22 with the pressure left out of what reaches the lungs, as the old rule had it: 21% is 21% at
/// any pressure, and "50.6 kPa gives None s of clear thinking".
#[test]
fn a_holed_room_gives_the_times_of_the_plan() {
    let n = shipped().no_oxygen;
    let clear = |kpa: f32| n.clear_s(f64::from(lung_o2_kpa(20.95, kpa)), true);
    assert_eq!((clear(SEA_LEVEL_KPA), clear(70.0)), (None, None), "no danger at 3,000 m");
    for (kpa, least, most) in [(50.6, 600.0, 900.0), (42.8, 299.0, 330.0), (37.6, 90.0, 210.0), (30.1, 30.0, 60.0), (18.8, 7.0, 10.0), (0.0, 5.0, 5.0)] {
        let s = clear(kpa);
        assert!(s.is_some_and(|s| (least - 0.01..=most + 0.01).contains(&s)), "{kpa} kPa gives {s:?} s of clear thinking");
    }
    // Thinner air never gives longer.
    let falling: Vec<f64> = (0..=100).filter_map(|i| n.clear_s(f64::from(i) / 10.0, true)).collect();
    assert!(falling.len() == 100 && falling.windows(2).all(|w| w[0] <= w[1]), "{falling:?}");
}

/// THROUGH THE GAME'S OWN SYSTEM, IN BOTH MODES: the Oxygen meter reaches the end of clear thinking when the
/// table says; the simplified mode gives four times as long, which in a vacuum is the 20 s and 40 s
/// the game has always given; on a mountain of 7,000 m the meter settles and nobody dies; at 9,000 m,
/// and in a vacuum, they do; and good air brings it back. A quarter of a second a step.
/// Seen red 2026-12-22 with the settling taken out: "37.6 kPa: (Some(150.5), Some(300.75), 0.0)".
#[test]
fn the_oxygen_meter_runs_down_as_the_air_thins() {
    // A person in ordinary air at this pressure: seconds to the end of clear thinking and to suffocating
    // (None within the time given), and the meter then. Whoever is alive after it is well again in ten seconds.
    let spend = |realistic: bool, pressure_kpa: f32, seconds: f64| {
        let mut b = Body::new(realistic);
        b.world.insert_one(b.who, Health::default()).unwrap();
        b.data.insert("environment_context", EnvironmentContext { pressure_kpa, ..Default::default() });
        let (mut unclear, mut out) = (None, None);
        for i in 1..=(seconds * 4.0) as u32 {
            b.food.tick(&mut b.world, 0.25, &b.data);
            let at = Some(f64::from(i) * 0.25);
            unclear = unclear.or(at.filter(|_| b.has("hypoxia")));
            out = out.or(at.filter(|_| b.has("suffocation")));
        }
        b.data.insert("environment_context", EnvironmentContext::default());
        let left = b.world.get::<&Vitals>(b.who).unwrap().oxygen;
        b.food.tick(&mut b.world, 10.0, &b.data);
        assert!(out.is_some() || b.world.get::<&Vitals>(b.who).unwrap().oxygen == 100.0, "ten seconds of good air");
        (unclear, out, left)
    };
    let near = |s: Option<f64>, want: f64| s.is_some_and(|s| (s - want).abs() <= 0.5);
    let (vacuum, simple) = (spend(true, 0.0, 60.0), spend(false, 0.0, 60.0));
    assert!(near(vacuum.0, 5.0) && near(vacuum.1, 10.0), "a vacuum, realistic: {vacuum:?}");
    assert!(near(simple.0, 20.0) && near(simple.1, 40.0), "a vacuum, simplified: {simple:?}");
    let holed = spend(true, 37.6, 400.0);
    assert!(near(holed.0, 150.0) && holed.1.is_none(), "37.6 kPa: {holed:?}");
    for (realistic, seconds) in [(true, 1200.0), (false, 4800.0)] {
        // 41.1 kPa is 7,000 m, 30.8 is 9,000.
        let (unclear, out, left) = spend(realistic, 41.1, seconds);
        assert!(unclear.is_some() && out.is_none(), "7,000 m, realistic {realistic}: {out:?} s to suffocate");
        assert_eq!(left, 25.0, "7,000 m, realistic {realistic}");
        let high = spend(realistic, 30.8, seconds);
        assert!(high.1.is_some() && high.2 == 0.0, "9,000 m, realistic {realistic}: {high:?}");
        assert_eq!(spend(realistic, 70.0, 600.0), (None, None, 100.0), "3,000 m, realistic {realistic}");
    }
}

//! The ship's air, held to docs/design/ship-life-support.md section 12: its carbon adds up, it is
//! steady with nothing wrong, and each failure takes as long as the design says.

use super::*;
use humanity_core::embedded_data::SHIP_AIR_RON;

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn model() -> ShipAirModel {
    ShipAirModel::load(&data_dir()).expect("the world ship has rings with homes and air")
}

/// A ring run for `days` from settled air with `working` in force, and the day each line of
/// carbon dioxide is first passed at a day's end.
struct Run {
    m: ShipAirModel,
    air: RingAir,
    day: f64,
}

impl Run {
    fn new(working: Working) -> Self {
        let m = model();
        let mut air = m.settled();
        // A week of the ring as it is, so the day's swing is under way when something fails.
        m.step(&mut air, 0.0, 7.0);
        air.working = working;
        Run { m, air, day: 0.0 }
    }

    /// On to day `day` after the failure.
    fn to(&mut self, day: f64) -> &mut Self {
        self.m.step(&mut self.air, 7.0 + self.day, 7.0 + day);
        self.day = day;
        self
    }

    fn ppm(&self) -> f64 {
        self.m.co2_ppm(&self.air)
    }

    /// The day `reached` first holds, looked for every `every` days up to `last`.
    fn day_when(&mut self, every: f64, last: f64, reached: impl Fn(&Self) -> bool) -> Option<f64> {
        while self.day < last {
            let next = self.day + every;
            self.to(next);
            if reached(self) {
                return Some(self.day);
            }
        }
        None
    }
}

fn dark() -> Working {
    Working { lights: 0.0, ..Working::default() }
}

#[test]
fn the_shipped_file_parses_and_a_bad_one_says_why() {
    let d = ShipAirData::parse(SHIP_AIR_RON).expect("the shipped file parses");
    assert_eq!(d.plants.len(), 3);
    let bad = ShipAirData::parse(&SHIP_AIR_RON.replace("burned: 0.625", "burned: 6.25")).unwrap_err();
    assert!(bad.contains("grass_and_trees") && bad.contains("share"), "{bad}");
    assert!(ShipAirData::parse(&SHIP_AIR_RON.replace("rot_years: 15.0", "rot_years: 0.0")).is_err());
}

/// The ring is the generator's: the design's table 12.2, less the homes that gave way to the pasture belt, the town centres and the rows kept free.
#[test]
fn a_ring_holds_the_air_the_generator_gives_it() {
    let m = model();
    assert_eq!((m.rings, m.size.homes), (2, 16_005.0));
    assert!((m.size.volume_m3 / 2.122e9 - 1.0).abs() < 0.01, "{:.4e} m3", m.size.volume_m3);
    assert!((m.m3_per_home() / 131_877.0 - 1.0).abs() < 0.01, "{:.0} m3 a home", m.m3_per_home());
}

/// air.ron's garden areas are the garden plans': each house design with each home garden by their
/// weights in the homestead's recipe, with the home's share of the parks and commons by the generator's shared cells. Only ground
/// that grows is counted: the straw in the hens' run (2026-12-22) takes up no carbon dioxide. Seen red
/// with it counted: "air.ron has 1348 m2 of grass and trees a home, the plans 1388.2".
#[test]
fn the_planted_areas_are_the_garden_plans() {
    use humanity_ship::gardens::GardenPlan;
    let dir = data_dir();
    const BED_M2: f64 = 2.0; // data/machines/catalog.ron "grow_bed", 2 x 1 m
    // Whether a look of data/ship/looks.ron laid as a garden's ground is green.
    let grows = |look: &str| match look {
        "soil_on_steel_deck" | "mown_lawn" | "meadow" | "flower_bed" | "garden_border" | "under_a_tree" => true,
        "straw_and_earth" | "greenhouse_floor" | "paving" | "garden_path" | "path_edge" => false,
        other => panic!("a garden's ground is {other}, and this test does not know whether it grows"),
    };
    // (beds, ground) of a plot of `kind` with house `design` and garden `plan`, m2. The beds are the
    // open garden's, the greenhouses' being air.ron's own row; the ground is every look laid over the
    // design's floor that grows.
    let areas = |kind: &str, design: &str, plan: &str| -> (f64, f64) {
        let zones = &humanity_ship::ship_structure::HomeDesign::built_in_ref(design).unwrap_or_else(|| panic!("no design {design}")).body.zones;
        let (mut beds, mut ground) = (0.0, 0.0);
        for (id, p) in GardenPlan::for_plot(&dir, kind, design, Some(plan)) {
            assert!(p.beds.iter().all(|b| b.machine == "grow_bed"), "{id} has a bed this test does not know the size of");
            let room = zones.iter().find(|z| z.id == p.zone).unwrap_or_else(|| panic!("{design} has no {}", p.zone));
            if room.room_type.as_deref() != Some("hydroponics") {
                beds += p.beds.iter().map(|b| f64::from(b.rows * b.cols)).sum::<f64>() * BED_M2;
            }
            ground += p.ground_on(zones).iter().filter(|(g, _)| grows(&g.look)).map(|(g, _)| { let r = g.rect(); f64::from((r.2 - r.0) * (r.3 - r.1)) }).sum::<f64>();
        }
        (beds, ground)
    };
    let recipe = humanity_ship::home_variety::Recipe::load(&dir, "homestead").expect("the homestead's recipe");
    // Each option of a choice with the share of the homes dealt it.
    let dealt = |choice: &str| -> Vec<(String, f64)> {
        let options = &recipe.choices.iter().find(|c| c.choice == choice).unwrap_or_else(|| panic!("a {choice} choice")).options;
        let total: f64 = options.iter().map(|o| f64::from(o.weight)).sum();
        options.iter().map(|o| (o.pick.clone(), f64::from(o.weight) / total)).collect()
    };
    let (mut beds, mut ground) = (0.0, 0.0);
    for (design, homes) in dealt("design") {
        for (garden, of_them) in dealt("garden") {
            let (b, g) = areas("homestead", &design, &garden);
            beds += b * homes * of_them;
            ground += g * homes * of_them;
        }
    }
    let data = humanity_ship::ship_gen::GenData::load(&dir).expect("the generator's data");
    let m = model();
    let order = &data.orders.iter().find(|(id, _)| id == "steel_ship").expect("the steel ship's order").1;
    let f = humanity_ship::ship_gen::generate("steel_ship", order, &data.rules, &data.bow).figures;
    let grid = humanity_ship::ship_gen::sizing::RingGrid::new(&data.rules, f.radius_m, f.length_m);
    for (design, plan) in [("commons", "commons_green"), ("park", "park_orchard")] {
        let cell = data.rules.shared_cells.iter().position(|c| c.design.as_deref() == Some(design)).unwrap_or_else(|| panic!("no {design} cell"));
        let share = grid.how_many(&data.rules, cell) as f64 / m.size.homes;
        let (b, g) = areas(design, design, plan);
        beds += b * share;
        ground += g * share;
    }
    let row = |id: &str| m.data.plants.iter().find(|p| p.id == id).unwrap_or_else(|| panic!("no {id} row")).m2_per_home;
    assert!((row("garden_beds") / beds - 1.0).abs() < 0.02, "air.ron has {} m2 of beds a home, the plans {beds:.1}", row("garden_beds"));
    assert!(
        (row("grass_and_trees") / (ground - beds) - 1.0).abs() < 0.02,
        "air.ron has {} m2 of grass and trees a home, the plans {:.1}",
        row("grass_and_trees"),
        ground - beds
    );
}

/// THE HERDS' GRASS IS IN THE AIR'S SUMS (2026-12-23). The homes that gave way to it took their gardens with them,
/// so without it a ring would have lost the work of 4% of its grass and said nothing. Its size is the ship generator's,
/// 504 plots, and it does what as much of the homes' grass does, no more.
#[test]
fn the_pasture_catches_what_its_grass_does() {
    let m = model();
    assert_eq!(m.size.pasture_m2, 504.0 * 34.0 * 55.0);
    let without = ShipAirModel { size: RingSize { pasture_m2: 0.0, ..m.size }, ..m.clone() };
    let day = |m: &ShipAirModel| -> f64 { m.data.plants.iter().map(|p| m.kg(m.catch_g_m3_day(p, 400.0))).sum() };
    let more = day(&m) - day(&without);
    println!("a ring's plants catch {:.0} kg a day, the pasture {more:.0} of it", day(&m));
    assert!((more - 942_480.0 * 0.0244).abs() < 1.0, "{more} kg a day");
    let water = |m: &ShipAirModel| {
        let mut air = m.settled();
        m.step(&mut air, 0.0, 1.0);
        m.kg(air.yesterday.water_in)
    };
    let more = water(&m) - water(&without);
    assert!((more / (942_480.0 * 2.34) - 1.0).abs() < 1e-6, "{more} kg of water a day");
    let bad = ShipAirData::parse(&SHIP_AIR_RON.replace("pasture: \"grass_and_trees\"", "pasture: \"hay\"")).unwrap_err();
    assert!(bad.contains("'hay'"), "{bad}");
}

/// Nothing is made or lost: the carbon in the air, the plants, the soil and the scrubbers' store
/// adds up to what it was, and the oxygen answers the carbon gram for gram, through a year with the
/// lights, the plants and the scrubbers failing and coming back.
#[test]
fn the_carbon_only_moves() {
    let mut m = model();
    // A herd that gives off methane and a burner that takes some of it, so both are in the sum.
    m.herds.push(Herd { creature: "cow".into(), heads: 5_000.0, co2_g_day: 13_772.0, methane_g_day: 411.0 });
    m.data.methane_burner_air_changes_h = 0.001;
    let mut air = m.settled();
    // Moles: a molecule of oxygen goes with each of carbon dioxide, and one is owed for each of methane.
    let oxygen_with_carbon = |a: &RingAir| a.o2_g_m3 / O2_MOL + (a.co2_g_m3 + a.held) / CO2_MOL - a.ch4_g_m3 / CH4_MOL;
    let (carbon, oxygen) = (air.carbon(), oxygen_with_carbon(&air));
    let mut from = 0.0;
    for (day, working) in [
        (30.0, Working::default()),
        (150.0, dark()),
        (180.0, Working::default()),
        (260.0, Working { plants: BTreeMap::from([("grass_and_trees".to_string(), 0.2)]), scrubbers: 0.0, ..Working::default() }),
        (365.0, Working::default()),
    ] {
        air.working = working;
        m.step(&mut air, from, day);
        from = day;
        assert!((air.carbon() / carbon - 1.0).abs() < 1e-9, "day {day}: {} of {carbon} g/m3", air.carbon());
        assert!((oxygen_with_carbon(&air) / oxygen - 1.0).abs() < 1e-9, "day {day}: oxygen and carbon came apart");
    }
    assert!(air.held > 0.0, "the scrubbers never ran, so their store was not tested");
    assert!(air.ch4_g_m3 > 0.0, "the herd gave off no methane");
}

/// With nothing wrong the ring stays as it started, for a year.
#[test]
fn a_ring_with_nothing_wrong_is_steady() {
    let mut r = Run::new(Working::default());
    r.to(365.0);
    let d = r.air.yesterday;
    assert!(d.co2_low_ppm > 330.0 && d.co2_high_ppm < 470.0, "after a year the day runs {:.0} to {:.0} ppm", d.co2_low_ppm, d.co2_high_ppm);
    assert!((r.m.o2_pct(&r.air) - 20.95).abs() < 0.01, "{:.3}% oxygen", r.m.o2_pct(&r.air));
    assert!(d.humidity_high < 0.6 && d.dew == 0.0, "the day reaches {:.0}% humidity", d.humidity_high * 100.0);
    assert_eq!((d.scrubbed, d.given_back), (0.0, 0.0), "the backup ran with nothing wrong");
}

/// The design's table 12.1, each line within its own words.
#[test]
fn each_failure_takes_as_long_as_the_design_says() {
    let over = |ppm: f64| move |r: &Run| r.ppm() >= ppm;
    // All the light, the scrubbers on.
    let d = Run::new(dark()).day_when(0.1, 30.0, over(1_000.0)).expect("the dark passes 1,000 ppm");
    assert!((3.0..5.5).contains(&d), "all the light: 1,000 ppm on day {d:.1}, the design says about 4");
    let d = Run::new(dark()).day_when(0.5, 100.0, over(3_700.0)).expect("the dark passes 3,700 ppm");
    assert!((32.0..45.0).contains(&d), "all the light: 3,700 ppm on day {d:.1}, the design says about 5 weeks");
    // Half of it.
    let half = || Working { lights: 0.5, ..Working::default() };
    let d = Run::new(half()).day_when(0.5, 60.0, over(1_000.0)).expect("half the light passes 1,000 ppm");
    assert!((10.0..21.0).contains(&d), "half the light: 1,000 ppm on day {d:.1}, the design says about 2 weeks");
    // Every food crop.
    let crops = Working { plants: BTreeMap::from([("garden_beds".to_string(), 0.0), ("greenhouses".to_string(), 0.0)]), ..Working::default() };
    let mut r = Run::new(crops);
    r.to(365.0);
    assert!((800.0..1_000.0).contains(&r.ppm()), "every food crop: {:.0} ppm after a year, the design says it levels off near 900", r.ppm());
    // Oxygen in the dark.
    let d = Run::new(dark()).day_when(1.0, 400.0, |r| r.m.o2_pct(&r.air) <= 19.5).expect("the dark passes 19.5% oxygen");
    assert!((150.0..220.0).contains(&d), "all the light: 19.5% oxygen on day {d:.0}, the design says about 6 months");
}

/// The condensers are the ring's urgent machine: with them stopped the air is full in hours.
#[test]
fn without_the_condensers_the_ring_is_foggy_in_hours() {
    let stopped = || Working { condensers: 0.0, ..Working::default() };
    let foggy = |r: &Run| r.m.humidity(&r.air) >= 0.999;
    // At dawn, then at dusk (`to` first runs the ring to that hour with them on).
    for (hour, hours) in [(6.0, 3.0..6.0), (19.0, 13.0..18.0)] {
        let mut r = Run::new(Working::default());
        r.to(hour / 24.0);
        r.air.working = stopped();
        let from = r.day;
        let d = r.day_when(0.25 / 24.0, 3.0, foggy).expect("it never filled");
        let took = (d - from) * 24.0;
        assert!(hours.contains(&took), "failing at {hour}:00 it took {took:.1} h");
    }
}

/// The scrubbers hold the ring at their line while they can, keep what they catch, and give it
/// back when the air is short.
#[test]
fn the_scrubbers_hold_a_line_and_give_back_what_they_took() {
    let m = model();
    let mut air = m.settled();
    // Thick air over a ring with no plants and nothing rotting: only the scrubbers act.
    air.fresh.values_mut().for_each(|f| *f = 0.0);
    air.rot = 0.0;
    air.working = dark();
    air.co2_g_m3 *= 1_100.0 / 400.0;
    let all = air.carbon();
    m.step(&mut air, 0.0, 60.0);
    assert!((m.co2_ppm(&air) - m.data.scrubbers.on_above_ppm).abs() < 15.0, "held at {:.0} ppm", m.co2_ppm(&air));
    assert!((air.carbon() - all).abs() < 1e-9 * all && air.held > 0.0);
    // Thin air: the store comes back up to the lower line and no further.
    let held = air.held;
    air.co2_g_m3 *= 0.29;
    m.step(&mut air, 60.0, 90.0);
    assert!(air.held < held, "nothing was given back");
    assert!((m.co2_ppm(&air) - m.data.scrubbers.give_back_below_ppm).abs() < 5.0, "given back up to {:.0} ppm", m.co2_ppm(&air));
}

/// A frame at a time and a month at once end in the same air.
#[test]
fn small_steps_and_a_catch_up_agree() {
    let m = model();
    let (mut a, mut b) = (m.settled(), m.settled());
    m.step(&mut a, 0.0, 10.4);
    let n = 5_000;
    for i in 0..n {
        m.step(&mut b, 10.4 * f64::from(i) / f64::from(n), 10.4 * f64::from(i + 1) / f64::from(n));
    }
    let (pa, pb) = (m.co2_ppm(&a), m.co2_ppm(&b));
    assert!((pa / pb - 1.0).abs() < 0.005, "at once {pa:.2} ppm, in small steps {pb:.2}");
    assert!((a.vapour_g_m3 / b.vapour_g_m3 - 1.0).abs() < 0.01, "{} and {}", a.vapour_g_m3, b.vapour_g_m3);
}

/// In the game: the system starts the air, follows the clock, takes a clock set back without
/// running it backward, and the save brings the same air back.
#[test]
fn the_system_follows_the_game_clock_and_the_save_keeps_it() {
    let mut data = DataStore::new();
    register(&mut data);
    data.insert(MODEL_KEY, model());
    let clock = |data: &mut DataStore, days: f64| {
        let mut g = crate::time::GameTime::default();
        g.set_elapsed(days * g.seconds_per_day());
        data.insert("game_time", Mutex::new(g));
    };
    let mut world = hecs::World::new();
    let mut sys = ShipAirSystem;
    clock(&mut data, 3.0);
    sys.tick(&mut world, 0.02, &data);
    let start = for_save(&data);
    assert_eq!((start.rings.len(), start.at_day), (2, 3.0));
    // The dark hours to 06:00 add carbon dioxide, and the lit ones to 18:00 take it out again.
    clock(&mut data, 3.25);
    sys.tick(&mut world, 0.02, &data);
    let dawn = for_save(&data);
    assert!(dawn.rings[0].co2_g_m3 > start.rings[0].co2_g_m3, "the night added nothing to the air");
    clock(&mut data, 3.75);
    sys.tick(&mut world, 0.02, &data);
    let dusk = for_save(&data);
    assert_eq!(dusk.at_day, 3.75);
    assert!(dusk.rings[0].co2_g_m3 < dawn.rings[0].co2_g_m3, "a lit day took nothing out of the air");
    // Inside the same quarter hour nothing is stepped.
    clock(&mut data, 3.75 + 0.24 / 24.0);
    sys.tick(&mut world, 0.02, &data);
    assert_eq!(for_save(&data), dusk);
    // The clock set back.
    clock(&mut data, 1.0);
    sys.tick(&mut world, 0.02, &data);
    let back = for_save(&data);
    assert_eq!((back.at_day, &back.rings), (1.0, &dusk.rings));
    // The save.
    let text = ron::to_string(&dusk).expect("it saves");
    restore(&data, &ron::from_str(&text).expect("it loads"));
    assert_eq!(for_save(&data), dusk);
}

/// Two games on one clock read the same air with nothing sent between them: one there for two
/// months, stepped at whatever moments its frames fell and nudged back a little by each word of the
/// server's clock; one that joins at the end; and one whose own clock stood at the start of its first
/// day until the server's moved it. Seen red 2026-12-22 with every small step back starting the ring
/// over (`NUDGE_BACK_D` 0): "the one who joined: 386.30 and 387.62 ppm".
#[test]
fn two_players_on_one_clock_agree() {
    let m = model();
    let now = 160.6;
    let (mut old, mut new, mut jumped) = (ShipAir::default(), ShipAir::default(), ShipAir::default());
    let mut t = 100.3;
    while t < now {
        m.advance(&mut old, t);
        // A second of the trip at 72 times the clock's speed.
        m.advance(&mut old, t - 72.0 / 86_400.0);
        t += 0.0137;
    }
    m.advance(&mut jumped, 0.31);
    for ship in [&mut old, &mut new, &mut jumped] {
        m.advance(ship, now);
    }
    for (who, other) in [("the one who joined", &new), ("the one whose clock jumped", &jumped)] {
        assert!((old.at_day - other.at_day).abs() < 1e-9, "{who}: day {} and {}", old.at_day, other.at_day);
        for (a, b) in old.rings.iter().zip(&other.rings) {
            let (pa, pb) = (m.co2_ppm(a), m.co2_ppm(b));
            println!("{who}: {pa:.3} and {pb:.3} ppm, {:.4} and {:.4} humidity", m.humidity(a), m.humidity(b));
            assert!((pa - pb).abs() < 0.5, "{who}: {pa:.2} and {pb:.2} ppm");
            assert!((m.humidity(a) - m.humidity(b)).abs() < 0.001, "{who}: {:.4} and {:.4} humidity", m.humidity(a), m.humidity(b));
            assert!((m.o2_pct(a) - m.o2_pct(b)).abs() < 0.001, "{who}: {:.4} and {:.4}% oxygen", m.o2_pct(a), m.o2_pct(b));
        }
    }
}

fn event(kind: &str, began: f64, mended: Option<f64>) -> AirEvent {
    AirEvent { kind: kind.to_string(), ring: HOME_RING, began, mended }
}

/// WHAT CAN FAIL IS THE DATA'S (the design's 12.11): every kind of failure in air.ron takes what it
/// says from the moment it begins, only on its own ring, and gives it back once mended: at once, or
/// a little each day. Seen red 2026-12-22 with a mended crop back at once: "crop_failure half way
/// back: 1".
#[test]
fn every_kind_of_failure_takes_what_it_says_and_gives_it_back() {
    let m = model();
    assert!(m.data.failures.len() >= 5, "{:?}", m.data.failures);
    for kind in &m.data.failures {
        let left = |w: &Working| match &kind.takes {
            Takes::Lamps => w.lights,
            Takes::Condensers => w.condensers,
            Takes::Scrubbers => w.scrubbers,
            Takes::Plants(id) => w.plants.get(id).copied().unwrap_or(1.0),
            Takes::Animals(id) => w.animals.get(id).copied().unwrap_or(1.0),
        };
        let events = [event(&kind.id, 10.0, Some(20.0))];
        let at = |day: f64| left(&m.working_at(&events, HOME_RING, day));
        assert_eq!(at(9.99), 1.0, "{} before it begins", kind.id);
        for day in [10.0, 19.99] {
            assert!((at(day) - (1.0 - kind.lost)).abs() < 1e-9, "{} on day {day}: {}", kind.id, at(day));
        }
        let half = at(20.0 + kind.back_days / 2.0);
        let should = if kind.back_days > 0.0 { 1.0 - kind.lost / 2.0 } else { 1.0 };
        assert!((half - should).abs() < 1e-9, "{} half way back: {half}", kind.id);
        assert_eq!(m.working_at(&events, HOME_RING, 20.0 + kind.back_days), Working::default(), "{} all back", kind.id);
        assert_eq!(m.working_at(&events, HOME_RING + 1, 15.0), Working::default(), "{}: another ring's", kind.id);
    }
    // Of two failures of one thing the worse counts.
    let two = [event("crop_failure", 0.0, Some(0.0)), event("crop_failure", 30.0, None)];
    assert_eq!(m.working_at(&two, HOME_RING, 40.0).plants["garden_beds"], 0.0);
}

/// ONE WHO JOINS LATE AGREES WITH ONE WHO STAYED, through a failure and its mending, and the other
/// ring never knew of it. Seen red 2026-12-22 with the one who joins starting a month back, whatever
/// failed before that: "ring 0: 1049.88 and 455.70 ppm".
#[test]
fn a_failure_is_the_same_for_one_who_stayed_and_one_who_joined() {
    let m = model();
    let (mut stayed, mut joined) = (ShipAir::default(), ShipAir::default());
    let mut now = 100.3;
    while now < 160.0 {
        if now >= 110.4 {
            stayed.set_events(vec![event("lamps_out", 110.4, (now >= 135.2).then_some(135.2))]);
        }
        m.advance(&mut stayed, now);
        now += 0.0137;
    }
    joined.set_events(stayed.events.clone());
    for ship in [&mut stayed, &mut joined] {
        m.advance(ship, 160.0);
    }
    assert_eq!(stayed.at_day, joined.at_day);
    for (i, (a, b)) in stayed.rings.iter().zip(&joined.rings).enumerate() {
        let (pa, pb) = (m.co2_ppm(a), m.co2_ppm(b));
        println!("ring {i}: {pa:.2} and {pb:.2} ppm");
        assert!((pa / pb - 1.0).abs() < 1e-3, "ring {i}: {pa:.2} and {pb:.2} ppm");
        assert!((m.o2_pct(a) - m.o2_pct(b)).abs() < 1e-3, "ring {i}: {:.4} and {:.4}% oxygen", m.o2_pct(a), m.o2_pct(b));
    }
    let (dark, other) = (m.co2_ppm(&stayed.rings[HOME_RING]), m.co2_ppm(&stayed.rings[HOME_RING + 1]));
    assert!(dark > other + 200.0, "25 dark days leave {dark:.0} ppm where the other ring has {other:.0}");
}

/// A CROP FAILURE AND A LOST FLOCK MOVE THE AIR, against the ring where nothing failed: dead beds
/// catch nothing, so the carbon dioxide rises until the new crop is up; dead hens breathe nothing,
/// so it falls. Long after, the event is dropped and the air goes on from where it was. Seen red
/// 2026-12-22 with the crop back at once when mended: "[0.0, 7.8, 2.0]" ppm over the untouched ring.
#[test]
fn a_crop_failure_and_a_lost_flock_move_the_air() {
    let m = model();
    let over = |kind: &str, days: &[f64]| {
        let mut ship = ShipAir::default();
        ship.set_events(vec![event(kind, 40.0, Some(41.0))]);
        let gaps: Vec<f64> = days
            .iter()
            .map(|d| {
                m.advance(&mut ship, 40.0 + d);
                m.co2_ppm(&ship.rings[HOME_RING]) - m.co2_ppm(&ship.rings[HOME_RING + 1])
            })
            .collect();
        println!("{kind}: {gaps:.1?} ppm over the other ring, {days:?} days on");
        (gaps, ship.events.len())
    };
    let (crop, _) = over("crop_failure", &[0.0, 5.0, 20.0]);
    assert!(crop[0].abs() < 0.01 && crop[1] > 5.0 && crop[2] > crop[1], "{crop:.1?}");
    let (flock, _) = over("flock_lost", &[0.0, 30.0, 100.0]);
    assert!(flock[0].abs() < 0.01 && flock[1] < -1.0 && flock[2] < 0.0, "{flock:.1?}");
    // Mended on day 41 and all back 80 days later: a year after that it is gone from the list.
    let (gaps, left) = over("crop_failure", &[1.0 + 80.0 + 364.9, 1.0 + 80.0 + 365.1]);
    assert_eq!(left, 0, "the event is still kept");
    assert!((gaps[0] - gaps[1]).abs() < 0.5, "the air jumped when the event was dropped: {gaps:.2?}");
}

/// WHAT A HOLE COSTS IS AIR (the design's table 13.6), straight out of the ring, and nothing else is made or lost: the
/// carbon that went out is counted, and what stays is mixed as it was. Seen red 2026-12-22 with the hole's own m2
/// left out of the sum: "0.01 m2 for 24 h let out 12364.9 t, the design says 124".
#[test]
fn a_hole_takes_the_tonnes_the_design_says() {
    let mut m = model();
    m.data.spare_air = SpareAir { share_of_ring: 0.0, let_in_t_h: 0.0, made_t_day: 0.0 };
    for (m2, hours, tonnes) in [(0.01, 24.0, 124.0), (1.0, 1.0, 517.0), (1.0, 24.0, 12_400.0), (16.0, 1.0, 8_300.0)] {
        let mut air = m.settled();
        let carbon = air.carbon();
        air.working.hole_m2 = m2;
        m.step(&mut air, 0.0, hours / 24.0);
        let lost = air.missing_kpa / f64::from(SEA_LEVEL_KPA) * m.full_t();
        println!("{m2} m2 for {hours} h: {lost:.0} t");
        assert!((lost / tonnes - 1.0).abs() < 0.02, "{m2} m2 for {hours} h let out {lost:.1} t, the design says {tonnes}");
        assert!((air.carbon() / carbon - 1.0).abs() < 1.0e-9, "carbon came or went");
        let b = m.breathed(&air);
        assert!((b.o2_pct - 20.95).abs() < 0.02, "{}% oxygen of what is left", b.o2_pct);
    }
}

fn hole(id: u32, part: &str, m2: f64, began: f64, mended: Option<f64>, clock_speed: f64) -> Hole {
    Hole { id, hull: sealing::SHIP.into(), part: part.into(), to: sealing::SPACE.into(), m2, cause: sealing::Cause::Debris, by: sealing::Maker::Nobody, began, speeds: vec![(began, clock_speed)], mended }
}

/// THE SPARE AIR MAKES UP FOR A HOLE until it is gone, then the pressure falls for the whole ring and only that ring;
/// mended, the fleet's new air brings it back up. Seen red 2026-12-22 with no spare air let in:
/// "after 6 h: 100.82729075844209 kPa, 0 kPa of spare used".
#[test]
fn the_spare_air_holds_the_ring_until_it_is_gone() {
    let m = model();
    let full = f64::from(SEA_LEVEL_KPA);
    let after = |days: f64, mended: Option<f64>| {
        let mut ship = ShipAir::default();
        ship.set_holes(vec![hole(1, "hall-1-5", 4.0, 50.0, mended, 1.0)]);
        m.advance(&mut ship, 50.0 + days);
        ship
    };
    let at = |ship: &ShipAir, ring: usize| m.pressure_kpa(&ship.rings[ring]);
    // 4 m2 draws nearly 2,000 t an hour, so 25,000 t last about half a day.
    let six_h = after(0.25, None);
    assert!(at(&six_h, 0) > full - 0.001 && six_h.rings[0].spare_used_kpa > 0.3, "after 6 h: {} kPa, {} kPa of spare used", at(&six_h, 0), six_h.rings[0].spare_used_kpa);
    let next = m.status(0, &six_h.rings[0], six_h.at_day).next.expect("the spare will not last");
    assert!(next.line == words::LINE_THIN && (0.1..0.6).contains(&next.days), "{next:?}");
    let five = after(5.0, None);
    println!("a 4 m2 hole in a hall, five days: {:.2} kPa, {:.0} t an hour", at(&five, 0), m.status(0, &five.rings[0], five.at_day).hole.unwrap().lost_t_h);
    assert!((full * 0.90..full * 0.96).contains(&at(&five, 0)), "day 5: {} kPa", at(&five, 0));
    assert_eq!((at(&five, 1), five.rings[1].spare_used_kpa, five.rings[1].lost), (full, 0.0, 0.0), "the other ring lost air");
    let s = m.status(0, &five.rings[0], five.at_day);
    assert_eq!((s.state, s.reason), (words::WATCH, words::HOLE), "thinner than at sea level, and as good as at 620 m");
    // Short of breath at 15.7 kPa of oxygen in the lungs, when the ring is down to 81.2 kPa.
    let next = s.next.expect("what comes if nobody mends it");
    println!("next: {next:?}");
    assert_eq!(next.line, words::LINE_O2_ACT);
    let thin = after(5.0 + f64::from(next.days) + 0.02, None);
    assert!((at(&thin, 0) - 81.2).abs() < 0.3, "{} kPa then", at(&thin, 0));
    assert_eq!(m.status(0, &thin.rings[0], thin.at_day).state, words::ACT);
    let h = s.hole.expect("the card is told of it");
    assert!((f64::from(h.pressure_kpa) - at(&five, 0)).abs() < 0.01 && h.spare_t < 1.0 && (1_500.0..2_068.0).contains(&h.lost_t_h), "{h:?}");
    // Mended on day 5: 7,000 t a day come back.
    let later = after(15.0, Some(55.0));
    let back = (at(&later, 0) - at(&five, 0)) / full * m.full_t();
    assert!((65_000.0..75_000.0).contains(&back), "ten days brought back {back:.0} t");
    let s = m.status(0, &later.rings[0], later.at_day);
    assert_eq!((s.state, s.reason, s.next), (words::WATCH, words::THIN, None), "patched, and short of air");
    assert_eq!(s.co2_ppm, m.breathed(&later.rings[0]).co2_ppm, "the card and the people there count it alike");
    let full_again = after(80.0, Some(55.0));
    assert_eq!((at(&full_again, 0), m.status(0, &full_again.rings[0], full_again.at_day).hole), (full, None));
    assert_eq!(m.status(1, &five.rings[1], five.at_day).hole, None);
}

/// ONE WHO JOINS LATE READS THE SAME PRESSURE AS ONE WHO STAYED, through two holes and their mending; and a clock run
/// 72 times faster loses a 72nd as much in each of its hours. Seen red 2026-12-22 with the clock's speed left out:
/// "an hour at 72 times the speed lost 1.0 times less".
#[test]
fn a_hole_is_the_same_for_one_who_stayed_and_one_who_joined() {
    let m = model();
    let (mut stayed, mut joined) = (ShipAir::default(), ShipAir::default());
    let mut now = 100.3;
    while now < 130.0 {
        if now >= 110.41 {
            let mut holes = vec![hole(1, "hall-1-5", 4.0, 110.41, (now >= 112.27).then_some(112.27), 1.0)];
            if now >= 111.0 {
                holes.push(hole(2, "strip-1-9", 2.0, 111.0, None, 1.0));
            }
            stayed.set_holes(holes);
        }
        m.advance(&mut stayed, now);
        now += 0.0137;
    }
    joined.set_holes(stayed.holes.clone());
    for ship in [&mut stayed, &mut joined] {
        m.advance(ship, 130.0);
    }
    let (a, b) = (m.pressure_kpa(&stayed.rings[0]), m.pressure_kpa(&joined.rings[0]));
    println!("{a:.3} and {b:.3} kPa");
    assert!(a < 95.0 && (a - b).abs() < 0.01, "the one who stayed {a} kPa, the one who joined {b}");
    let lost = |speed: f64| {
        let mut ship = ShipAir::default();
        ship.set_holes(vec![hole(1, "hall-1-5", 16.0, 50.0, None, speed)]);
        m.advance(&mut ship, 50.0 + 1.0 / 24.0);
        ship.rings[0].lost
    };
    let times = lost(1.0) / lost(72.0);
    assert!((times / 72.0 - 1.0).abs() < 0.05, "an hour at 72 times the speed lost {times:.1} times less");
}

/// THE CARD KNOWS AT ONCE (BUG-677). What is holed, patched, failed or mended inside a quarter hour is so from that moment, though
/// the air is worked out on the quarter hours: a hole made ten minutes into one draws its whole size, and patched it
/// draws nothing. Seen red 2026-12-22 with the state taken at the quarter hour's start:
/// "just made: Working { ... hole_m2: 5.325854291518529 }".
#[test]
fn what_happens_inside_a_quarter_hour_is_known_at_once() {
    let m = model();
    let minute = 1.0 / 1440.0;
    let start = 50.0 + 10.0 * minute;
    let mut ship = ShipAir::default();
    m.advance(&mut ship, start);
    ship.set_holes(vec![hole(1, "hall-1-5", 16.0, start, None, 1.0)]);
    assert!(m.advance(&mut ship, start + 0.1 * minute));
    let w = &ship.rings[0].working;
    assert!((15.0..16.0).contains(&w.hole_m2) && w.failed() == Some(words::HOLE), "just made: {w:?}");
    ship.set_holes(vec![hole(1, "hall-1-5", 16.0, start, Some(start + 60.0 * minute), 1.0)]);
    m.advance(&mut ship, start + 60.1 * minute);
    let air = &ship.rings[0];
    assert!(air.working.failed().is_none() && air.spare_used_kpa > 0.2, "just patched: {:?}", air.working);
    let said = |events: Vec<AirEvent>, now: f64| {
        let mut ship = ShipAir::default();
        ship.set_events(events);
        m.advance(&mut ship, now);
        m.status(0, &ship.rings[0], ship.at_day).reason
    };
    let lamps = |mended| vec![AirEvent { kind: "lamps_out".into(), ring: 0, began: start, mended }];
    // The server's clock may be a moment ahead of the game's.
    assert_eq!((said(lamps(None), start - 0.01 * minute), said(lamps(None), start + minute)), (words::LIGHTS, words::LIGHTS));
    assert_eq!(said(lamps(Some(start + 2.0 * minute)), start + 3.0 * minute), words::STEADY);
}

/// A CLOCK MADE FASTER WHILE A HOLE IS OPEN changes nothing about how much a real hour lets out: an hour at real time
/// and then an hour in which the clock runs three days lose what two hours do. Seen red 2026-12-22 with the first
/// speed kept: "two real hours let out 0.6553245655037839 kPa, and with the second at 72 times the speed
/// 21.367048876601544".
#[test]
fn a_faster_clock_lets_no_more_out_in_a_real_hour() {
    let mut m = model();
    m.data.spare_air = SpareAir { share_of_ring: 0.0, let_in_t_h: 0.0, made_t_day: 0.0 };
    let missing = |days: f64, speeds: Vec<(f64, f64)>| {
        let mut ship = ShipAir::default();
        ship.set_holes(vec![Hole { speeds, ..hole(1, "hall-1-5", 16.0, 50.0, None, 1.0) }]);
        m.advance(&mut ship, 50.0 + days);
        ship.rings[0].missing_kpa
    };
    let hour = 1.0 / 24.0;
    let mut h = hole(1, "hall-1-5", 16.0, 50.0, None, 1.0);
    assert!(h.clock_runs(sealing::Now { day: 50.0 + hour, clock_speed: 72.0 }), "news to an open hole");
    let (plain, faster) = (missing(2.0 * hour, vec![(50.0, 1.0)]), missing(73.0 * hour, h.speeds.clone()));
    println!("two real hours: {plain:.4} kPa, and with the second at 72 times the speed {faster:.4}");
    assert!((faster / plain - 1.0).abs() < 0.01, "two real hours let out {plain} kPa, and with the second at 72 times the speed {faster}");
    assert!(!h.clock_runs(sealing::Now { day: 51.0, clock_speed: 72.0 }), "the same speed again");
    h.mended = Some(60.0);
    assert!(!h.clock_runs(sealing::Now { day: 61.0, clock_speed: 1.0 }), "a patched hole lets nothing out at any speed");
}

thread_local! {
    /// How often this test had the holes of a ring, or what is working on it, worked out.
    pub(super) static WORKED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// WHAT IT COSTS one who joins a world holed long ago: all of it worked out at once, both rings. What its holes draw and
/// what still works are worked out when one of them changes or the pressure moves, not again for every quarter hour, so
/// the longest lists a server may send stop the game for a moment and not for a minute (BUG-693). Seen red 2026-12-22 with
/// nothing carried from one quarter hour to the next: "1 holes and 0 failures were worked out 23044 times in 30 days".
#[test]
fn a_long_holed_ring_is_worked_out_quickly() {
    let m = model();
    let hull = m.hull.as_ref().expect("the ship's parts");
    let parts: Vec<&str> = hull.part_ids().filter(|p| !p.starts_with("ring-")).collect();
    let kinds: Vec<&FailureKind> = m.data.failures.iter().collect();
    for (days, holes, failures) in [(30.0, 1, 0), (30.0, 10, 0), (730.0, 1, 1), (730.0, sealing::MOST_HOLES, MOST_EVENTS)] {
        let mut ship = ShipAir::default();
        ship.set_holes((0..holes).map(|i| hole(i as u32 + 1, parts[i % parts.len()], 0.01, 50.0, None, 1.0)).collect());
        ship.set_events((0..failures).map(|i| AirEvent { kind: kinds[i % kinds.len()].id.clone(), ring: i % 2, began: 50.0, mended: None }).collect());
        let start = std::time::Instant::now();
        WORKED.with(|n| n.set(0));
        m.advance(&mut ship, 50.0 + days);
        let (ms, worked) = (start.elapsed().as_secs_f64() * 1000.0, WORKED.with(|n| n.get()));
        println!("{holes} holes and {failures} failures for {days} days: {ms:.0} ms, worked out {worked} times; {:.1} kPa", m.pressure_kpa(&ship.rings[0]));
        assert!(ship.rings.iter().all(|r| r.co2_g_m3.is_finite() && m.pressure_kpa(r) >= 0.0));
        assert!(worked < 2_000, "{holes} holes and {failures} failures were worked out {worked} times in {days} days");
    }
}

/// WORKED OUT IN ONE GO, OR EACH QUARTER HOUR ON ITS OWN, IT IS THE SAME AIR to the last digit: through holes made, patched
/// and told of another clock speed in the middle of a quarter hour, two of them in one hall, and through failures that
/// are mended at once and little by little.
#[test]
fn one_long_catch_up_is_the_same_as_many_short_ones() {
    let m = model();
    let holes = vec![
        Hole { speeds: vec![(50.31, 1.0), (52.007, 24.0), (52.013, 72.0), (54.4, 1.0)], ..hole(1, "hall-1-5", 4.0, 50.31, None, 1.0) },
        hole(2, "hall-1-5", 1.0, 51.2, Some(53.777), 1.0),
        hole(3, "strip-1-9", 16.0, 51.9, Some(55.01), 1.0),
        hole(4, "hall-2-3", 0.25, 52.5, None, 1.0),
    ];
    let failed = |kind: &str, ring: usize, began: f64, mended: Option<f64>| AirEvent { kind: kind.into(), ring, began, mended };
    let events = vec![failed("lamps_out", 0, 50.6, Some(54.123)), failed("crop_failure", 0, 51.05, Some(52.2)), failed("condensers_down", 1, 53.3, None)];
    let start = |holes: &Vec<Hole>| {
        let mut ship = ShipAir::default();
        ship.set_holes(holes.clone());
        ship.set_events(events.clone());
        m.advance(&mut ship, 50.0);
        ship
    };
    let (mut long, mut short) = (start(&holes), start(&holes));
    m.advance(&mut long, 57.0);
    (1..=7 * 96).for_each(|q| assert!(m.advance(&mut short, 50.0 + f64::from(q) / SLICES_A_DAY)));
    assert!(long.rings[0].missing_kpa > 1.0, "nothing went out: {:?}", long.rings[0]);
    assert_eq!(long.rings, short.rings, "in one go, and quarter by quarter");
}

/// A SERVER'S LIST IS TAKEN NO LONGER THAN ONE OF OURS KEEPS, and what cannot be worked with is left out of it. A hole's
/// clock may change any number of times: the last speed is always the one it goes by. Seen red 2026-12-22 with neither
/// list cut short: "left: (1000, 998, 3), right: (64, 256, 3)".
#[test]
fn a_game_takes_no_longer_a_list_than_a_server_keeps() {
    let mut ship = ShipAir::default();
    ship.set_events(vec![AirEvent { kind: "lamps_out".into(), ring: 0, began: 1.0, mended: None }; 1_000]);
    let mut s = sealing::Sealing::default();
    let mut holes: Vec<Hole> = (0..1_000).map(|i| hole(i + 1, "hall-1-5", 1.0, 1.0, None, 1.0)).collect();
    holes[0].m2 = f64::INFINITY;
    holes[1].speeds.clear();
    s.set_ship_holes(holes);
    assert_eq!((ship.events.len(), s.holes.len(), s.holes[0].id), (MOST_EVENTS, sealing::MOST_HOLES, 3));
    let mut h = hole(1, "hall-1-5", 1.0, 1.0, None, 1.0);
    for day in 2..1_000 {
        assert!(h.clock_runs(sealing::Now { day: f64::from(day), clock_speed: f64::from(day) }));
    }
    assert!(h.makes_sense() && h.speeds.len() == sealing::MOST_SPEEDS && h.speeds.last() == Some(&(999.0, 999.0)), "{} speeds", h.speeds.len());
}

/// What the Colony page's card is told: a ring with nothing wrong is good, and what its plants take
/// in is what the rest give back; one in the dark is worth watching at once, says why and when the
/// next line comes, and is harming people when it passes that one. Seen red 2026-12-22 with a failing
/// ring never worth watching: "left: (good, lights), right: (watch, lights)".
#[test]
fn the_status_says_how_the_ring_stands_and_what_comes_next() {
    let r = Run::new(Working::default());
    let s = r.m.status(HOME_RING, &r.air, 7.0);
    assert_eq!((s.ring, s.state, s.reason, s.next), (1, words::GOOD, words::STEADY, None));
    assert!(s.co2_low_ppm > 0.0 && s.co2_low_ppm <= s.co2_ppm && s.co2_ppm <= s.co2_high_ppm + 1.0, "{s:?}");
    let sum = |rows: &[AirFlow]| rows.iter().map(|f| f.kg_day).sum::<f32>();
    let keys = |rows: &[AirFlow]| rows.iter().map(|f| f.key).collect::<Vec<_>>();
    assert_eq!(keys(&s.takes_in), [words::BY_PLANTS]);
    assert_eq!(keys(&s.gives_back), [words::BY_SOIL, words::BY_PEOPLE, words::BY_ANIMALS], "the machines rest");
    let (taken, given) = (sum(&s.takes_in), sum(&s.gives_back));
    assert!((taken / given - 1.0).abs() < 0.05, "{taken:.0} kg taken in and {given:.0} given back");
    // A person a home breathes out about 0.78 kg a day (air.ron).
    let people = s.gives_back.iter().find(|f| f.key == words::BY_PEOPLE).expect("people breathe").kg_day;
    assert!((people / 16_005.0 / 0.78 - 1.0).abs() < 0.05, "{people:.0} kg from 16,005 people");

    let mut r = Run::new(dark());
    let t = std::time::Instant::now();
    let s = r.m.status(HOME_RING, &r.air, 7.0);
    println!("the look ahead: {:.2} ms", t.elapsed().as_secs_f64() * 1e3);
    assert_eq!((s.state, s.reason), (words::WATCH, words::LIGHTS));
    let next = s.next.expect("the dark passes a line");
    assert_eq!(next.line, words::LINE_CO2_WATCH);
    // The look ahead is the balance itself: the ring passes the line on the day it was told.
    r.to(f64::from(next.days) - 0.05);
    assert!(r.ppm() < r.m.data.lines.watch_co2_ppm, "{:.0} ppm before the line's day", r.ppm());
    r.to(f64::from(next.days) + 0.05);
    assert!(r.ppm() >= r.m.data.lines.watch_co2_ppm, "{:.0} ppm on the line's day", r.ppm());
    assert_eq!(r.m.status(HOME_RING, &r.air, 7.0 + r.day).next.map(|n| n.line), Some(words::LINE_CO2_ACT));
    r.to(60.0);
    assert_eq!(r.m.status(HOME_RING, &r.air, 67.0).state, words::ACT);

    // Air past a line with nothing marked as failed (someone's own numbers) still says which.
    let mut r = Run::new(Working::default());
    r.air.vapour_g_m3 *= 1.5;
    let s = r.m.status(HOME_RING, &r.air, 7.0);
    assert_eq!((s.state, s.reason, s.next), (words::WATCH, words::DAMP, None));
}

/// Every key the card can be sent has its words. (Read from the file: the server's build has no
/// `humanity_core::i18n`.) Seen red 2026-12-22 with one key misspelled: "data/i18n/en.json has no
/// ship_air.reason.damp_unwritten".
#[test]
fn every_key_the_status_can_carry_has_words() {
    let text = std::fs::read_to_string(data_dir().join("i18n/en.json")).expect("data/i18n/en.json");
    let all: serde_json::Value = serde_json::from_str(&text).expect("data/i18n/en.json parses");
    for key in words::ALL {
        let word = all.pointer(&format!("/{}", key.replace('.', "/"))).and_then(|v| v.as_str()).unwrap_or("");
        assert!(!word.is_empty(), "data/i18n/en.json has no {key}");
    }
}

/// In the game: no reading before the first step, then one that moves with the air. Seen red
/// 2026-12-22 with nothing published: "the first step reads the air".
#[test]
fn the_status_is_there_once_the_air_is() {
    let mut data = DataStore::new();
    register(&mut data);
    data.insert(MODEL_KEY, model());
    let status = |data: &DataStore| data.get::<Mutex<Option<ShipAirStatus>>>(STATUS_KEY).expect("registered").lock().unwrap().clone();
    let mut world = hecs::World::new();
    ShipAirSystem.tick(&mut world, 0.02, &data);
    assert_eq!(status(&data), None, "a reading with no clock");
    assert_eq!(ring_air(&data, HOME_RING), None, "air to breathe with no clock");
    let mut g = crate::time::GameTime::default();
    g.set_elapsed(3.2 * g.seconds_per_day());
    data.insert("game_time", Mutex::new(g));
    ShipAirSystem.tick(&mut world, 0.02, &data);
    let s = status(&data).expect("the first step reads the air");
    assert_eq!((s.ring, s.state), (1, words::GOOD));
    let a = ring_air(&data, HOME_RING).expect("and it can be breathed");
    assert!(a.o2_pct > 20.0 && a.humidity == s.humidity && a.o2_pct == s.o2_pct, "{a:?} and {s:?}");
    assert_eq!(ring_air(&data, 7), None, "a ring the ship has not got");
}

/// What a step costs, printed, and held to the design's line (12.8) with room for a busy computer
/// and an unoptimised build.
#[test]
fn a_step_is_cheap() {
    let m = model();
    let mut air = m.settled();
    m.step(&mut air, 0.0, 1.0);
    let t = std::time::Instant::now();
    m.step(&mut air, 1.0, 31.0);
    let ms = t.elapsed().as_secs_f64() * 1e3;
    let slices = 30.0 * 96.0;
    println!("a month caught up for one ring: {ms:.2} ms, {:.2} us a slice", ms * 1e3 / slices);
    assert!(ms < 400.0, "a month took {ms:.0} ms");
}

/// The ring's animals are counted by the head: three hens a home, and the pasture belt's herds, a cow's young
/// breathing beside her. What the hens do to the air is what the design says: hardly anything.
#[test]
fn the_ring_counts_its_animals_by_the_head() {
    let m = model();
    let hens = m.herds.iter().find(|h| h.creature == "chicken").expect("hens");
    assert_eq!(hens.heads, 48_015.0);
    assert!((hens.co2_g_day / 112.0 - 1.0).abs() < 0.02, "a hen breathes out {:.1} g a day", hens.co2_g_day);
    let herds: Vec<(&str, f64)> = m.herds.iter().filter(|h| h.creature != "chicken").map(|h| (h.creature.as_str(), h.heads)).collect();
    assert_eq!(herds, [("sheep", 440.0), ("goat", 60.0), ("cow", 40.0)]);
    let all = |of: fn(&Herd) -> f64| m.herds.iter().filter(|h| h.creature != "chicken").map(|h| h.heads * of(h) / 1000.0).sum::<f64>();
    let (co2, methane) = (all(|h| h.co2_g_day), all(|h| h.methane_g_day));
    println!("the herds give off {co2:.0} kg of carbon dioxide and {methane:.1} kg of methane a day");
    let year = m.methane_ppm(&RingAir { ch4_g_m3: methane * 365.0 * 1000.0 / m.size.volume_m3, ..RingAir::default() });
    println!("which is {year:.2} ppm of methane a year");
    assert!((1000.0..1400.0).contains(&co2) && (methane - 35.0).abs() < 0.2 && (year - 9.0).abs() < 0.1, "{co2} and {methane} kg a day, {year} ppm a year");
    // Every hen lost: the air a year later, against the same ring with them.
    let mut with = Run::new(Working::default());
    let mut without = Run::new(Working { animals: BTreeMap::from([("chicken".to_string(), 0.0)]), ..Working::default() });
    with.to(365.0);
    without.to(365.0);
    let less = with.ppm() - without.ppm();
    assert!((3.0..30.0).contains(&less), "without the hens the air holds {less:.1} ppm less");
}

/// A failure of an animal the ring has none of takes nothing, and the ring keeps its air: a person may take the
/// cows off the belt and leave the row that loses them. Seen red 2026-12-22 with such a row refused:
/// "failures row flock_lost takes 'duck', and the ring has none".
#[test]
fn a_failure_of_an_animal_nobody_keeps_leaves_the_air_alone() {
    let edited = crate::crossing_tests::EditedShip::new(SHIP_AIR_FILE, "takes: Animals(\"chicken\")", "takes: Animals(\"duck\")");
    let model = ShipAirModel::load(&edited.0).expect("the ring keeps its air");
    assert!(model.data.failures.iter().any(|f| f.takes == Takes::Animals("duck".into())), "read from the edited file");
}

/// 600 sheep and no other herd, the design's example: their methane builds up by about 4 ppm a year with nothing
/// taking it out, and a burner holds it.
#[test]
fn a_flocks_methane_builds_up_slowly_and_a_burner_holds_it() {
    let mut m = model();
    m.herds.retain(|h| h.creature == "chicken" || h.creature == "sheep");
    let sheep = m.herds.iter_mut().find(|h| h.creature == "sheep").expect("the belt's sheep");
    sheep.heads = 600.0;
    assert!((sheep.methane_g_day - 9_000.0 / 365.0).abs() < 1e-9);
    let mut air = m.settled();
    m.step(&mut air, 0.0, 73.0);
    let a_year = m.methane_ppm(&air) * 5.0;
    assert!((3.0..5.0).contains(&a_year), "{a_year:.2} ppm of methane a year");
    m.data.methane_burner_air_changes_h = 0.01;
    m.step(&mut air, 73.0, 146.0);
    assert!(m.methane_ppm(&air) < 0.1, "the burner left {:.3} ppm", m.methane_ppm(&air));
}

/// The design's tables, printed from the shipped numbers:
/// `node scripts/lib-tests.js --crate humanity-systems print_the_rings_air -- --ignored --nocapture`.
#[test]
#[ignore = "prints the design's tables, checks nothing"]
fn print_the_rings_air() {
    let mut r = Run::new(Working::default());
    r.to(30.0);
    let (d, home) = (r.air.yesterday, r.m.m3_per_home() / 1000.0);
    println!("a ring: {:.4e} m3, {:.0} m3 a home", r.m.size.volume_m3, r.m.m3_per_home());
    println!("a home a day, kg: caught {:.1} burned {:.1} rotted {:.1} people {:.2}; water {:.0} L", d.caught * home, d.burned * home, d.rotted * home, d.people * home, d.water_in * home);
    println!("the day: {:.0} to {:.0} ppm, up to {:.0}% humidity", d.co2_low_ppm, d.co2_high_ppm, d.humidity_high * 100.0);
    let crops = BTreeMap::from([("garden_beds".to_string(), 0.0), ("greenhouses".to_string(), 0.0)]);
    for (name, w) in [
        ("all the light", dark()),
        ("all the light, no scrubbers", Working { scrubbers: 0.0, ..dark() }),
        ("half the light", Working { lights: 0.5, ..Working::default() }),
        ("every food crop", Working { plants: crops, ..Working::default() }),
    ] {
        let mut r = Run::new(w.clone());
        let line = |ppm: f64| Run::new(w.clone()).day_when(0.1, 720.0, |r| r.ppm() >= ppm).map_or("never".to_string(), |d| format!("day {d:.1}"));
        println!("{name}: 1,000 ppm {}, 3,700 {}, 5,000 {}", line(1_000.0), line(3_700.0), line(5_000.0));
        print!("   ");
        for day in [1.0, 7.0, 30.0, 90.0, 180.0, 365.0, 720.0] {
            r.to(day);
            print!(" day {day:.0} {:.0} ppm {:.2}% O2;", r.ppm(), r.m.o2_pct(&r.air));
        }
        println!();
    }
}

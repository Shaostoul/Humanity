//! Where snow lies for weeks, against what has been measured on known mountains.

use super::*;

fn read(file: &str) -> String {
    std::fs::read_to_string(format!("{}/data/{file}", env!("HUMANITY_REPO_ROOT"))).unwrap_or_else(|e| panic!("data/{file}: {e}"))
}

fn rule() -> Rule {
    Rule::from_ron(&read(RULE_FILE)).expect("the shipped rule reads")
}

fn earth() -> Air {
    Air::from_csv(&read(EARTH_FILE)).expect("the shipped table reads")
}

/// Share of a year since the northern winter solstice, on the middle of a month (1 to 12).
fn month(m: u32) -> f64 {
    ((f64::from(m) - 0.5) * 30.44 - 355.0).rem_euclid(365.25) / 365.25
}

struct Here {
    rule: Rule,
    cell: Cell,
}

impl Here {
    fn new(air: &Air, lat: f64, lon: f64) -> Self {
        // The air at the place itself: between the cells round it, as the snow's heights are.
        let mut cell = Cell { lat_deg: lat as f32, ..Cell::default() };
        for (k, share) in round_a_place(lat, lon) {
            for i in 0..3 {
                for j in 0..4 {
                    cell.air[j][i] += air.cells[k].air[j][i] * share;
                }
                cell.rain[i] += air.cells[k].rain[i] * share;
            }
        }
        Self { rule: rule(), cell }
    }

    /// The height above which it lies all year.
    fn all_year_m(&self) -> f32 {
        self.cell.lines(&self.rule).iter().map(|l| l.shows_m).fold(f32::MIN, f32::max)
    }

    fn step(m: u32) -> usize {
        (month(m) * STEPS as f64) as usize % STEPS
    }

    fn deep_m(&self, m: u32, high_m: f64) -> f64 {
        self.cell.year(&self.rule, high_m)[Self::step(m)] / self.rule.settled_kg_m3
    }
}

/// WHERE SNOW OUTLASTS THE SUMMER, against the measured height glaciers live by at seven places from the equator to Svalbard. The World Glacier
/// Monitoring Service's pages (wgms.ch, read 2026-12-26) give South Cascade about 1,900 m, Gulkana 1,770, Storglaciaren 1,450 and Austre
/// Broeggerbreen 300; for the Alps, Cotopaxi and Cho Oyu the encyclopedia's snow lines are 3,000, 5,000 and 6,000.
/// Seen red (run 52096406609) with melting six times as quick and too little more snow with height: "South Cascade Glacier:
/// 3502 m and not 1900".
#[test]
fn it_outlasts_the_summer_where_glaciers_live() {
    let air = earth();
    let mut wrong = Vec::new();
    for (name, lat, lon, measured) in [
        ("South Cascade Glacier", 48.37, -121.06, 1900.0),
        ("Gulkana Glacier", 63.25, -145.42, 1770.0),
        ("Storglaciaren", 67.90, 18.57, 1450.0),
        ("Austre Broeggerbreen", 78.88, 11.83, 300.0),
        ("Weisshorn", 46.10, 7.72, 3000.0),
        ("Cotopaxi", -0.68, -78.44, 5000.0),
        ("Cho Oyu", 28.09, 86.66, 6000.0),
    ] {
        let ours = Here::new(&air, lat, lon).all_year_m();
        println!("{name:22} {measured:6.0} m measured, {ours:6.0} m here");
        if (ours - measured).abs() > 500.0 {
            wrong.push(format!("{name}: {ours:.0} m and not {measured:.0}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
    // The high plains of Tibet and Bolivia are brown in summer: they would be the largest white patches of the Earth, seen from the ship.
    for (name, lat, lon, high) in [("Tibet", 31.0, 88.0, 4900.0), ("Tibet's east", 33.0, 92.0, 5000.0), ("the Altiplano", -19.0, -68.0, 4200.0)] {
        let here = Here::new(&air, lat, lon);
        assert!((1..=12).any(|m| here.deep_m(m, high) == 0.0), "{name} is white all year");
    }
}

/// PARADISE ON MOUNT RAINIER (1,650 m), where it is measured every day: deep from December on, deepest in March or April, over the head of a
/// tall person then, and bare in August. Silverdale, at the sea 100 km from it, is green on a December's day; the Olympics are white well
/// down their sides.
/// Seen red (run 52096406609) with melting six times as quick and too little more snow with height: "December: 0 m".
#[test]
fn rainier_is_white_and_silverdale_green_at_christmas() {
    let air = earth();
    let paradise = Here::new(&air, 46.79, -121.74);
    let deep: Vec<f64> = (1..=12).map(|m| paradise.deep_m(m, 1650.0)).collect();
    println!("Paradise, metres by month: {}", deep.iter().map(|d| format!("{d:.1}")).collect::<Vec<_>>().join(" "));
    assert!((0.6..3.0).contains(&deep[11]), "December: {} m", deep[11]);
    let most = deep.iter().copied().fold(0.0, f64::max);
    assert!((2.5..6.0).contains(&most) && (deep[2] == most || deep[3] == most), "deepest {most} m: {deep:?}");
    assert!(deep[7] < 0.05 && deep[8] < 0.05, "August and September: {deep:?}");
    let silverdale = Here::new(&air, 47.64, -122.69);
    assert!(silverdale.deep_m(12, 0.0) < 0.02, "Silverdale has {} m of snow in December", silverdale.deep_m(12, 0.0));
    let olympics = Here::new(&air, 47.8, -123.7).cell.lines(&rule())[Here::step(12)];
    println!("The Olympics in December: patches from {:.0} m, white from {:.0} m", olympics.shows_m, olympics.covers_m);
    assert!((400.0..1300.0).contains(&olympics.shows_m) && olympics.covers_m < 1700.0, "{olympics:?}");
}

/// WINTER ON THE PLAINS, and none of it where it is mild: Moscow, Yakutsk and Winnipeg lie white in January, and not in July; London, Seattle,
/// Paris, Tokyo and Sydney are green all year, but for a day now and then, which is the weather's (ground_cover.rs).
/// Seen red (run 52096406609) with melting six times as quick and too little more snow with height: "Moscow in January:
/// 0.059463974417184116 m".
#[test]
fn the_cold_plains_are_white_and_the_mild_coasts_are_not() {
    let air = earth();
    for (name, lat, lon, high) in [("Moscow", 55.75, 37.6, 150.0), ("Yakutsk", 62.0, 129.7, 100.0), ("Winnipeg", 49.9, -97.1, 240.0)] {
        let here = Here::new(&air, lat, lon);
        assert!(here.deep_m(1, high) > 0.06, "{name} in January: {} m", here.deep_m(1, high));
        assert_eq!(here.deep_m(7, high), 0.0, "{name} in July");
    }
    for (name, lat, lon) in [("London", 51.5, -0.1), ("Seattle", 47.6, -122.3), ("Paris", 48.9, 2.35), ("Tokyo", 35.7, 139.7), ("Sydney", -33.9, 151.2)] {
        let here = Here::new(&air, lat, lon);
        assert!((1..=12).all(|m| here.deep_m(m, 30.0) < 0.03), "{name}: {:?}", (1..=12).map(|m| here.deep_m(m, 30.0)).collect::<Vec<_>>());
    }
}

/// THE CLIMATE AT THE LINE is the one glaciers have there: Ohmura, Kasser and Funk (1992) found for 70 of them that a year's fall P, in mm,
/// goes with the summer's mean air T as P = 645 + 296 T + 9 T^2. Ours has to lie near that curve at the height its own snow outlasts the summer.
/// Seen red (run 52096406609) with melting six times as quick and too little more snow with height: "the Cascades: 1050 mm
/// and not about 189".
#[test]
fn its_climate_is_the_one_glaciers_have() {
    let air = earth();
    for (name, lat, lon) in [("the Cascades", 48.37, -121.06), ("the Alps", 46.8, 10.8), ("Scandinavia", 67.9, 18.57), ("Alaska", 63.25, -145.42)] {
        let here = Here::new(&air, lat, lon);
        let line = f64::from(here.all_year_m());
        let summer = [6, 7, 8].map(|m| here.cell.air_c(line, TAU * month(m))).iter().sum::<f64>() / 3.0;
        let falls = (0..STEPS).map(|k| here.cell.falls_mm(&here.rule, line, TAU * (k as f64 + 0.5) / STEPS as f64)).sum::<f64>() / STEPS as f64;
        let asks = 645.0 + 296.0 * summer + 9.0 * summer * summer;
        println!("{name}: at {line:.0} m a summer of {summer:.1} C and {falls:.0} mm a year; the curve asks {asks:.0}");
        assert!(falls / asks > 0.5 && falls / asks < 2.0, "{name}: {falls:.0} mm and not about {asks:.0}");
    }
}

/// What the shader is given goes with the day: no jump from one to the next, and the same at the year's two ends.
/// Seen red (run 52096406609) with whole months for days: "day 31: from 1527.9755 to 1389.3732 m".
#[test]
fn the_year_goes_round_without_a_jump() {
    let r = rule();
    let snow = LastingSnow::new(r, &Air { cells: vec![Here::new(&earth(), 46.79, -121.74).cell; 4] });
    let day = 1.0 / 365.25;
    let mut last = snow.now(0.0)[0];
    for k in 1..=366 {
        let now = snow.now(f64::from(k) * day)[0];
        assert!((now.shows_m - last.shows_m).abs() < 90.0, "day {k}: from {} to {} m", last.shows_m, now.shows_m);
        last = now;
    }
    assert_eq!(snow.now(0.25), snow.now(1.25));
}

/// A place between two cells is between them, over the date line too.
#[test]
fn between_the_cells_it_is_between_them() {
    let now: Vec<Lines> = (0..ACROSS * DOWN).map(|k| Lines { shows_m: (k % ACROSS) as f32 * 10.0, covers_m: (k / ACROSS) as f32 * 10.0 }).collect();
    let at = lines_at(&now, 90.0 - 2.5 * 20.5, -180.0 + 2.5 * 30.25);
    assert!((at.shows_m - 302.5).abs() < 0.01 && (at.covers_m - 205.0).abs() < 0.01, "{at:?}");
    let over = lines_at(&now, 0.0, 178.75);
    assert!((over.shows_m - 715.0).abs() < 0.01, "half way from the last cell to the first: {over:?}");
    let q = packed(Lines { shows_m: 812.25, covers_m: 1100.5 });
    assert_eq!(((q & 0xffff) as f32 * 0.25 - 1000.0, (q >> 16) as f32 * 0.25 - 1000.0), (812.25, 1100.5));
}

/// A file with a wrong number says which, in words.
#[test]
fn a_wrong_file_says_what_is_wrong() {
    let rule = read(RULE_FILE);
    let line = rule.lines().find(|l| l.trim_start().starts_with("melt_mm_per_c_day:")).expect("the rule says how fast it melts");
    let e = Rule::from_ron(&rule.replace(line, "melt_mm_per_c_day: 45.0,")).unwrap_err();
    assert!(e.contains("melt_mm_per_c_day is 45"), "{e}");
    let e = Air::from_csv("# a word\n1,2,3\n").unwrap_err();
    assert!(e.contains("line 2: 3 numbers and not 15"), "{e}");
}

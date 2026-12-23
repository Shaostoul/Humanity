//! `data/ship/lamps.ron`: THE LAMPS AT A STOP between two stars, and what goes dim first when there is not
//! power for all of them (docs/design/ship-lamps.md; master plan 1.25 and question 41).
//!
//! WHY SO LITTLE. The day at a stop is the sunline's own day (`sunline`, data/ship/sunline.ron): the same hours,
//! colour and brightness, from straight overhead, so the picture needs nothing new for it. What is new is the
//! choice when reactors are lost, and that is this file: kinds of ground in the order they go dim. `levels` turns the
//! power there is into the light each kind gets. It is a few sums, worked out when the power changes and not
//! every frame, and every computer gets the same answer from the same power, so only the number of
//! reactors running is ever sent.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::sunline::{Level, Light, Sunline};

/// Where the file lives under the data folder.
pub const SHIP_LAMPS_FILE: &str = "ship/lamps.ron";

/// One kind of ground and the lamps over it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ground {
    pub id: String,
    /// Square metres of floor its lamps light, a home; None is all the floor the others leave.
    pub lamps_m2_a_home: Option<f64>,
    /// Its share of the day's light while there is power for it.
    pub day: f64,
    /// The light it keeps when dimmed as far as it goes, lux.
    pub least_lux: f64,
}

/// The lamps: the kinds of ground, the first to go dim first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShipLamps {
    pub ground: Vec<Ground>,
    pub umol_a_joule: f64,
    pub lux_a_umol: f64,
    /// How far either side of straight down a lamp shines, degrees.
    pub beam_deg: f64,
}

impl ShipLamps {
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let path = data_dir.join(SHIP_LAMPS_FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_ron(&text)
    }

    pub fn from_ron(text: &str) -> Result<Self, String> {
        let l: ShipLamps = ron::from_str(text).map_err(|e| format!("{SHIP_LAMPS_FILE}: {e}"))?;
        l.check()?;
        Ok(l)
    }

    fn check(&self) -> Result<(), String> {
        let above = |x: f64| x.is_finite() && x > 0.0;
        if !above(self.umol_a_joule) || !above(self.lux_a_umol) {
            return Err(format!("{SHIP_LAMPS_FILE}: umol_a_joule and lux_a_umol must be above 0"));
        }
        if !above(self.beam_deg) || self.beam_deg > 90.0 {
            return Err(format!("{SHIP_LAMPS_FILE}: beam_deg {} must be above 0 and at most 90", self.beam_deg));
        }
        if self.ground.iter().filter(|g| g.lamps_m2_a_home.is_none()).count() != 1 {
            return Err(format!("{SHIP_LAMPS_FILE}: exactly one kind of ground takes the floor that is left (lamps_m2_a_home: None)"));
        }
        for (i, g) in self.ground.iter().enumerate() {
            if self.ground[..i].iter().any(|o| o.id == g.id) {
                return Err(format!("{SHIP_LAMPS_FILE}: \"{}\" is there twice", g.id));
            }
            let area = g.lamps_m2_a_home.unwrap_or(0.0);
            if !area.is_finite() || area < 0.0 || !(0.0..=1.0).contains(&g.day) || !g.least_lux.is_finite() || g.least_lux < 0.0 {
                return Err(format!("{SHIP_LAMPS_FILE}: \"{}\": its area and least_lux must be 0 or more and its day 0 to 1", g.id));
            }
        }
        Ok(())
    }

    /// Watts of lamp a square metre of floor for this much light.
    pub fn watts_a_m2(&self, lux: f64) -> f64 {
        lux / self.lux_a_umol / self.umol_a_joule
    }

    /// The floor the lamps over kind `i` light, square metres a home, of `floor_m2` a home in all. Kinds that together
    /// ask for more floor than there is share what there is.
    fn area(&self, i: usize, floor_m2: f64) -> f64 {
        let floor = floor_m2.max(0.0);
        let named: f64 = self.ground.iter().filter_map(|g| g.lamps_m2_a_home).sum();
        let fits = if named > floor { floor / named } else { 1.0 };
        self.ground[i].lamps_m2_a_home.map_or((floor - named).max(0.0), |a| a * fits)
    }

    /// The light kind `g` is dimmed to at the most, and what it has with all the power it wants, lux.
    fn span(g: &Ground, day_lux: f64) -> (f64, f64) {
        let least = g.least_lux.min(day_lux);
        (least, (g.day * day_lux).max(least))
    }

    /// Watts a home for the day everywhere, with `floor_m2` of floor a home and a day of `day_lux`.
    pub fn whole_day_watts(&self, floor_m2: f64, day_lux: f64) -> f64 {
        self.ground.iter().enumerate().map(|(i, g)| self.area(i, floor_m2) * self.watts_a_m2(Self::span(g, day_lux).1)).sum()
    }

    /// The light on each kind of ground by day, lux, in the file's order, when `watts` a home are there for the
    /// lamps. Every kind first gets its least; what is left goes to the last line until it has its whole day, then to
    /// the one before it, so the first line is the first to go dim. Too little even for the least dims all alike, and a
    /// power that is no number is no power.
    pub fn levels(&self, watts: f64, floor_m2: f64, day_lux: f64) -> Vec<f64> {
        let watts = watts.max(0.0);
        let spans: Vec<(f64, f64)> = self.ground.iter().map(|g| Self::span(g, day_lux)).collect();
        let cost: Vec<f64> = (0..self.ground.len()).map(|i| self.area(i, floor_m2) * self.watts_a_m2(1.0)).collect();
        let least: f64 = spans.iter().zip(&cost).map(|(s, c)| s.0 * c).sum();
        if watts < least {
            let share = watts / least;
            return spans.iter().map(|s| s.0 * share).collect();
        }
        let mut left = watts - least;
        let mut out = vec![0.0; spans.len()];
        for i in (0..spans.len()).rev() {
            let (low, full) = spans[i];
            let wants = (full - low) * cost[i];
            let gets = left.min(wants);
            // A kind with no ground of its own takes no power; it reads as the next to go dim would.
            out[i] = low + (full - low) * if wants > 0.0 { gets / wants } else if left > 0.0 { 1.0 } else { 0.0 };
            left -= gets;
        }
        out
    }
}

/// The key light's strength and colour for ground at `lux` at `hour`: what the sunline draws at that hour, or less
/// strong where the ground is dimmer. The colour is always the hour's own, so a dimmed street warms toward the evening
/// with everything else and nothing jumps. At evening and night the ground is as dark as everywhere, so nothing
/// shows that it was dimmed.
pub fn light_at(sunline: &Sunline, hour: f32, lux: f64) -> Light {
    let now = sunline.light_at(hour);
    Light { strength: now.strength.min(drawn(sunline, lux)), ..now }
}

/// How strong the sunline's three levels would draw `lux`. Its file says how strong each level is drawn and what lux
/// it stands for; a light between two of them is drawn between them, by the logarithm of its lux, as an eye sees steps
/// of light. Less than the night's is drawn as the night.
fn drawn(sunline: &Sunline, lux: f64) -> f32 {
    let between = |a: Level, b: Level| {
        let (la, lb) = (f64::from(a.lux), f64::from(b.lux));
        a.strength + (b.strength - a.strength) * (crate::det_math::ln(lux / la) / crate::det_math::ln(lb / la)) as f32
    };
    let (night, evening, day) = (sunline.night, sunline.evening, sunline.day);
    if lux >= f64::from(day.lux) {
        day.strength
    } else if lux > f64::from(evening.lux) && evening.lux > 0.0 {
        between(evening, day)
    } else if lux > f64::from(night.lux) && night.lux > 0.0 {
        between(night, evening)
    } else {
        night.strength
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLOOR_M2: f64 = 2249.0;
    const DAY: f64 = 32_000.0;

    fn data_dir() -> std::path::PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    fn text() -> String {
        std::fs::read_to_string(data_dir().join(SHIP_LAMPS_FILE)).expect("data/ship/lamps.ron is there")
    }

    fn shipped() -> ShipLamps {
        ShipLamps::load(&data_dir()).expect("data/ship/lamps.ron parses")
    }

    /// The shipped order, and an ordinary day everywhere while there is power: about 476 kW a home (cooling.js:
    /// 8,116 MW a ring of 17,055 homes). Its day is the sunline's.
    #[test]
    fn the_shipped_lamps_make_an_ordinary_day_everywhere() {
        let l = shipped();
        assert_eq!(l.ground.iter().map(|g| g.id.as_str()).collect::<Vec<_>>(), ["lawns_and_streets", "trees", "beds"]);
        assert_eq!(f64::from(Sunline::load(&data_dir()).unwrap().day.lux), DAY);
        let whole = l.whole_day_watts(FLOOR_M2, DAY);
        assert!((475_000.0..477_000.0).contains(&whole), "{whole} W a home");
        assert!(l.levels(whole, FLOOR_M2, DAY).iter().all(|lux| (lux - DAY).abs() < 1e-3), "power for all of it is the day everywhere");
        assert_eq!(l.levels(whole * 5.0, FLOOR_M2, DAY), [DAY; 3], "more power than it wants makes no brighter day");
        assert!((1.0..10.0).contains(&l.beam_deg), "a narrow beam keeps the view out clear (ship-lamps.md)");
    }

    /// With less and less power the lawns and streets go dim first and all the way, then the trees, then the beds; no
    /// kind ever gets lighter as the power falls, and what the levels take is the power there is.
    #[test]
    fn the_ground_goes_dim_in_the_file_s_order() {
        let l = shipped();
        let whole = l.whole_day_watts(FLOOR_M2, DAY);
        let mut last = vec![DAY; 3];
        for step in (0..=200).rev() {
            let watts = whole * f64::from(step) / 200.0;
            let now = l.levels(watts, FLOOR_M2, DAY);
            for i in 0..3 {
                assert!(now[i] <= last[i] + 1e-6, "{} got lighter with less power", l.ground[i].id);
                if i + 1 < 3 && now[i] > l.ground[i].least_lux + 1e-6 {
                    assert!((now[i + 1] - DAY).abs() < 1e-6, "{} went dim before {} was done", l.ground[i + 1].id, l.ground[i].id);
                }
            }
            let used: f64 = (0..3).map(|i| l.area(i, FLOOR_M2) * l.watts_a_m2(now[i])).sum();
            assert!((used - watts).abs() < 1.0, "{used} W for {watts}");
            last = now;
        }
        assert_eq!(l.levels(0.0, FLOOR_M2, DAY), [0.0; 3], "no power, no light");
    }

    /// Odd input gives a sensible answer and never a bright one: a power that is no number is none; more ground than there
    /// is floor shares the floor; and a kind with no ground is not read as lit when the power is short.
    #[test]
    fn odd_input_never_lights_the_ring() {
        let l = shipped();
        assert_eq!(l.levels(f64::NAN, FLOOR_M2, DAY), [0.0; 3]);
        assert_eq!(l.levels(-5.0, FLOOR_M2, DAY), [0.0; 3]);
        let whole = l.whole_day_watts(FLOOR_M2, DAY);
        let mut wide = shipped();
        wide.ground[2].lamps_m2_a_home = Some(3000.0);
        assert!((wide.whole_day_watts(FLOOR_M2, DAY) - whole).abs() < 1.0, "no more lamps than there is floor");
        assert_eq!(wide.levels(whole * 0.5, FLOOR_M2, DAY)[0], 400.0, "no floor is left for lawns, and none is lit");
        let mut bare = shipped();
        bare.ground[1].lamps_m2_a_home = Some(0.0);
        assert_eq!(bare.levels(whole * 0.1, FLOOR_M2, DAY)[1], 400.0, "no trees, and none lit");
    }

    /// The operator's answer changes the file and no code: another order, or streets that are always dark.
    #[test]
    fn another_answer_is_another_file() {
        let line = "        (id: \"lawns_and_streets\", lamps_m2_a_home: None, day: 1.0, least_lux: 400.0),";
        assert!(text().contains(line), "the line this test moves");
        let last = text().replace(line, "").replace("    ],", &format!("{line}\n    ],"));
        let l = ShipLamps::from_ron(&last).expect("the lawns may stand last");
        let half = l.levels(l.whole_day_watts(FLOOR_M2, DAY) * 0.6, FLOOR_M2, DAY);
        assert_eq!(l.ground[2].id, "lawns_and_streets");
        assert!(half[2] > DAY - 1.0 && half[0] < DAY, "now the trees go dim before the lawns: {half:?}");

        let dark = ShipLamps::from_ron(&text().replace(line, &line.replace("day: 1.0", "day: 0.0125"))).unwrap();
        let whole = dark.whole_day_watts(FLOOR_M2, DAY);
        let got = dark.levels(whole, FLOOR_M2, DAY);
        assert!((got[0] - 400.0).abs() < 1e-3 && (got[2] - DAY).abs() < 1e-3, "dark streets beside bright beds: {got:?}");
        assert!(whole < 0.5 * shipped().whole_day_watts(FLOOR_M2, DAY), "and less than half the power: {whole}");
    }

    /// Dimmed ground is drawn on the sunline's own scale: the day's light at the day's lux, the evening's at the
    /// evening's, between them between; and once it is evening nothing is darker than the evening.
    #[test]
    fn dimmed_ground_is_drawn_on_the_sunline_s_scale() {
        let s = Sunline::load(&data_dir()).unwrap();
        assert!((light_at(&s, 12.0, DAY).strength - s.light_at(12.0).strength).abs() < 1e-6, "the day's light is the day's");
        let room = light_at(&s, 12.0, 400.0).strength;
        assert!(room > s.evening.strength && room < s.day.strength, "a bright room lies between evening and day: {room}");
        assert!(light_at(&s, 12.0, 4_000.0).strength > room);
        for lux in [400.0, 4_000.0, DAY] {
            assert_eq!(light_at(&s, 20.5, lux), s.light_at(20.5), "the evening is the same everywhere");
            assert_eq!(light_at(&s, 0.0, lux), s.light_at(0.0), "and the night");
        }
        assert_eq!(light_at(&s, 12.0, 0.0).strength, s.night.strength, "no light at all is drawn as the night is");
        // Round the clock no light and no colour jumps, dimmed or not: a step of a hundredth of an hour is a small step.
        for lux in [0.0, 400.0, 4_000.0, DAY] {
            for step in 0..2400u16 {
                let (a, b) = (light_at(&s, f32::from(step) / 100.0, lux), light_at(&s, f32::from(step + 1) / 100.0, lux));
                let most = (0..3).map(|c| (a.colour[c] - b.colour[c]).abs()).fold((a.strength - b.strength).abs(), f32::max);
                assert!(most < 0.08, "a jump of {most} at {lux} lux near {} h", f32::from(step) / 100.0);
            }
        }
    }

    /// A file that makes no sense is refused with its reason.
    #[test]
    fn a_broken_file_is_refused() {
        let bad = |from: &str, to: &str| {
            let t = text();
            assert!(t.contains(from), "{from}");
            ShipLamps::from_ron(&t.replace(from, to)).unwrap_err()
        };
        assert!(bad("lamps_m2_a_home: None", "lamps_m2_a_home: Some(1331.0)").contains("floor that is left"));
        assert!(bad("id: \"trees\"", "id: \"beds\"").contains("twice"));
        assert!(bad("umol_a_joule: 2.8", "umol_a_joule: 0.0").contains("above 0"));
        assert!(bad("beam_deg: 4.0", "beam_deg: 120.0").contains("at most 90"));
        assert!(bad("lamps_m2_a_home: Some(370.0), day: 1.0", "lamps_m2_a_home: Some(370.0), day: 1.5").contains("trees"));
    }
}

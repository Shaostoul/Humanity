//! `data/ship/sunline.ron`: THE SUNLINE, the generated ship's own light (master plan 3.2 and 3.13;
//! docs/design/ship-generator.md section 9, rung 3). Every point of a ring's floor is lit from the
//! ring's axis, straight down its own up, on one shared day: bright by day, dim and warm in the
//! evening, dark at night.
//!
//! WHY. A ring's floor faces its axis all the way round, so no one direction can light it: lit by
//! the Sun's one direction, the far side overhead faced away from it and drew black
//! (the fidelity check of 2026-12-19, `roof-floor-up`). This file says what the light is at each
//! hour; the engine (engine/frame_sky_light.rs) turns it on while the camera is inside a ring, and
//! the shader (80-fragment-shared.wgsl `key_light_dir`) points it at each fragment's own up.
//!
//! Each level's `lux` is the light itself, drawn as it is and seen by an eye that adapts
//! (src/renderer/exposure.rs), and what the health rules are checked against. The file's header says
//! where every number comes from.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// Where the file lives under the data folder.
pub const SUNLINE_FILE: &str = "ship/sunline.ron";

/// One level of the light: the day, the evening or the night.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Level {
    /// Linear RGB, the brightest channel 1.
    pub colour: (f32, f32, f32),
    /// How much falls on the floor, lux.
    pub lux: f32,
}

/// How the roof's panes are by day: the light they send on in every direction, as a sky does.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Roof {
    /// What the setting keeps (`AppConfig::ship_roof`).
    pub id: String,
    /// The name a row of somebody's own shows.
    #[serde(default)]
    pub name: Option<String>,
    /// How much of the day's light it is, 0 to `MOST_SKY`.
    pub share: f32,
    /// Linear RGB, the brightest channel 1.
    pub colour: (f32, f32, f32),
}

/// More than this would be a white ceiling.
pub const MOST_SKY: f32 = 0.5;
/// The roof the ship comes with: clear glass.
pub const CLEAR_ROOF: &str = "clear";

/// The sunline's day.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sunline {
    /// Night turns to day, hours on a 24-hour dial.
    pub dawn_h: f32,
    /// Day turns to evening.
    pub dusk_h: f32,
    /// Evening turns to night.
    pub night_h: f32,
    /// How long each change takes, hours, centred on its hour.
    pub ramp_h: f32,
    /// How much of the strip's light goes out along the ship, 0 to 1: 1 shines evenly all round, so a wall that
    /// faces fore or aft gets its share of the day; 0 aims it all straight down at the floors.
    pub along: f32,
    /// Half the lit strip's width, metres: nearer the axis than this nothing gets brighter.
    pub strip_half_m: f32,
    /// What the roof can be like by day, [`CLEAR_ROOF`] among them.
    pub roofs: Vec<Roof>,
    /// THE PANES DARKEN AT NIGHT, as a welder's glass does (master plan 1.19): the most light from outside they let in, in
    /// shares of the ship's own light on its floors at that hour.
    pub panes: f32,
    /// How bright our own outside looks through them: at most as if so many times that light fell on it.
    pub outside: f32,
    pub day: Level,
    pub evening: Level,
    pub night: Level,
}

/// The light at one moment: all that falls on the floor, and how much of it comes from the panes all round overhead
/// (the rest is the key light, straight down).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Light {
    pub lux: f32,
    pub colour: [f32; 3],
    pub sky_lux: f32,
    pub sky_colour: [f32; 3],
}

/// How bright a colour looks (Rec. 709).
fn luminance(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

impl Light {
    /// Its two parts in lux by colour: what comes straight down, and what the panes send from all round. They add up to the whole.
    pub fn parts(&self) -> ([f32; 3], [f32; 3]) {
        let all = self.colour.map(|c| c * self.lux / luminance(self.colour).max(1.0e-6));
        let sky: [f32; 3] = std::array::from_fn(|i| (self.sky_colour[i] * self.sky_lux / luminance(self.sky_colour).max(1.0e-6)).min(all[i]));
        (std::array::from_fn(|i| all[i] - sky[i]), sky)
    }
}

impl Sunline {
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let path = data_dir.join(SUNLINE_FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_ron(&text)
    }

    pub fn from_ron(text: &str) -> Result<Self, String> {
        let s: Sunline = ron::from_str(text).map_err(|e| format!("{SUNLINE_FILE}: {e}"))?;
        s.check()?;
        Ok(s)
    }

    /// What a file must hold to make one day a person can live by: its hours in order round the
    /// dial with room for each change, and the light falling from day to evening to night.
    fn check(&self) -> Result<(), String> {
        let hours = [("dawn_h", self.dawn_h), ("dusk_h", self.dusk_h), ("night_h", self.night_h)];
        for (name, h) in hours {
            if !(0.0..24.0).contains(&h) {
                return Err(format!("{SUNLINE_FILE}: {name} {h} is not an hour of a 24-hour dial (0 up to 24)"));
            }
        }
        if !(self.ramp_h >= 0.0) {
            return Err(format!("{SUNLINE_FILE}: ramp_h {} must be 0 or more", self.ramp_h));
        }
        if !(0.0..=1.0).contains(&self.along) {
            return Err(format!("{SUNLINE_FILE}: along {} must be 0 to 1", self.along));
        }
        if !(self.strip_half_m >= 1.0) {
            return Err(format!("{SUNLINE_FILE}: strip_half_m {} must be 1 or more", self.strip_half_m));
        }
        // Each span (day, evening, night) as the dial turns from its start to the next.
        let spans = [
            ("the day", self.dawn_h, self.dusk_h),
            ("the evening", self.dusk_h, self.night_h),
            ("the night", self.night_h, self.dawn_h),
        ];
        let mut total = 0.0;
        for (name, from, to) in spans {
            let len = (to - from).rem_euclid(24.0);
            if len < self.ramp_h {
                return Err(format!("{SUNLINE_FILE}: {name} lasts {len} h, shorter than a change (ramp_h {})", self.ramp_h));
            }
            total += len;
        }
        if (total - 24.0).abs() > 1e-3 {
            return Err(format!("{SUNLINE_FILE}: dawn_h, dusk_h and night_h must go round the dial in that order"));
        }
        let levels = [("day", self.day), ("evening", self.evening), ("night", self.night)];
        for (name, l) in levels {
            let c = [l.colour.0, l.colour.1, l.colour.2];
            if !(l.lux >= 0.0) || c.iter().any(|v| !(0.0..=1.0).contains(v)) {
                return Err(format!("{SUNLINE_FILE}: the {name}'s lux must be 0 or more and its colour 0 to 1"));
            }
        }
        if !(self.panes > 0.0 && self.outside > 0.0) {
            return Err(format!("{SUNLINE_FILE}: panes {} and outside {} must be above 0", self.panes, self.outside));
        }
        for r in &self.roofs {
            let c = [r.colour.0, r.colour.1, r.colour.2];
            if !(0.0..=MOST_SKY).contains(&r.share) || c.iter().any(|v| !(0.0..=1.0).contains(v)) || luminance(c) < 0.01 {
                return Err(format!("{SUNLINE_FILE}: the {} roof's share must be 0 to {MOST_SKY} and its colour 0 to 1, not black", r.id));
            }
        }
        if !self.roofs.iter().any(|r| r.id == CLEAR_ROOF && r.share == 0.0) {
            return Err(format!("{SUNLINE_FILE}: roofs needs a \"{CLEAR_ROOF}\" one with a share of 0"));
        }
        if !(self.day.lux >= self.evening.lux && self.evening.lux >= self.night.lux) {
            return Err(format!("{SUNLINE_FILE}: the light must fall from the day to the evening to the night"));
        }
        Ok(())
    }

    /// How far the streets' lamps are up at `hour`, 0 to 1: off by day, up over the change to the evening
    /// and down over the dawn's (street_lamps.rs).
    pub fn lamps_at(&self, hour: f32) -> f32 {
        let share = |from: f32| if self.day.lux > from { ((self.day.lux - self.light_at(hour).lux) / (self.day.lux - from)).clamp(0.0, 1.0) } else { 0.0 };
        // Whole from the evening on, whose light the night falls below.
        share(self.evening.lux)
    }

    /// How much the panes let through at `hour` when `lux` falls on them from outside, 0 to 1: all of it by day.
    pub fn panes_at(&self, hour: f32, lux: f32) -> f32 {
        (self.panes * self.light_at(hour).lux / lux.max(1e-6)).min(1.0)
    }

    /// The most light our own petals and hull are seen in from the streets at `hour`, lux: more than the star's by day.
    pub fn outside_at(&self, hour: f32) -> f32 {
        self.outside * self.light_at(hour).lux
    }

    /// The light at `hour` (a 24-hour dial) under a clear roof: each level, eased into the next over `ramp_h` centred
    /// on the hour it changes, colour and lux together.
    pub fn light_at(&self, hour: f32) -> Light {
        self.light_under(CLEAR_ROOF, hour)
    }

    /// The same under the roof of this id; an unknown one is clear.
    pub fn light_under(&self, roof: &str, hour: f32) -> Light {
        let (lux, colour) = self.level_at(hour);
        // The panes clear as the day goes, and are clear in the evening's light.
        let day = if self.day.lux > self.evening.lux { ((lux - self.evening.lux) / (self.day.lux - self.evening.lux)).clamp(0.0, 1.0) } else { 0.0 };
        let (share, c) = self.roofs.iter().find(|r| r.id == roof).map_or((0.0, (1.0, 1.0, 1.0)), |r| (r.share, r.colour));
        Light { lux, colour, sky_lux: share * self.day.lux * day, sky_colour: [c.0, c.1, c.2] }
    }

    /// How much light, and its colour.
    fn level_at(&self, hour: f32) -> (f32, [f32; 3]) {
        let h = hour.rem_euclid(24.0);
        // How far through the change at `at` the hour is: 0 before, 1 after, eased between.
        let through = |at: f32| -> f32 {
            let half = self.ramp_h * 0.5;
            // The signed hours from the change, the short way round the dial.
            let d = (h - at + 36.0).rem_euclid(24.0) - 12.0;
            if half <= 0.0 {
                return if d >= 0.0 { 1.0 } else { 0.0 };
            }
            let t = ((d + half) / (2.0 * half)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let mix = |a: Level, b: Level, t: f32| {
            (
                a.lux + (b.lux - a.lux) * t,
                [
                    a.colour.0 + (b.colour.0 - a.colour.0) * t,
                    a.colour.1 + (b.colour.1 - a.colour.1) * t,
                    a.colour.2 + (b.colour.2 - a.colour.2) * t,
                ],
            )
        };
        // Which span the hour is in, from the midpoints between the changes (so each change's
        // ramp belongs to the spans either side of it).
        let in_span = |from: f32, to: f32| (h - from).rem_euclid(24.0) < (to - from).rem_euclid(24.0);
        let mid = |a: f32, b: f32| (a + (b - a).rem_euclid(24.0) * 0.5).rem_euclid(24.0);
        let (day_mid, evening_mid, night_mid) =
            (mid(self.dawn_h, self.dusk_h), mid(self.dusk_h, self.night_h), mid(self.night_h, self.dawn_h));
        if in_span(night_mid, day_mid) {
            mix(self.night, self.day, through(self.dawn_h))
        } else if in_span(day_mid, evening_mid) {
            mix(self.day, self.evening, through(self.dusk_h))
        } else {
            mix(self.evening, self.night, through(self.night_h))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data_dir() -> std::path::PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// THE STREETS' LAMPS BURN FROM DUSK TO DAWN (2026-12-23): off at noon, whole through the evening and
    /// the night, and halfway as each change is halfway.
    #[test]
    fn sunline_the_lamps_burn_from_dusk_to_dawn() {
        let s = shipped();
        for hour in [12.0, s.dawn_h + s.ramp_h, s.dusk_h - s.ramp_h] {
            assert_eq!(s.lamps_at(hour), 0.0, "off at {hour}");
        }
        for hour in [s.dusk_h + s.ramp_h, s.night_h, 0.0, s.dawn_h - s.ramp_h] {
            assert_eq!(s.lamps_at(hour), 1.0, "whole at {hour}");
        }
        for hour in [s.dusk_h, s.dawn_h] {
            assert!((0.4..0.7).contains(&s.lamps_at(hour)), "halfway at {hour}: {}", s.lamps_at(hour));
        }
    }

    fn shipped() -> Sunline {
        Sunline::load(&data_dir()).expect("data/ship/sunline.ron parses")
    }

    /// The shipped file keeps 3.13's day: 3 hours of evening before an 8-hour night, the day bright
    /// enough for the gardens' 28 mol a day, the evening and the night under their lux limits.
    #[test]
    fn the_shipped_day_keeps_the_health_rules() {
        let s = shipped();
        assert_eq!((s.night_h - s.dusk_h).rem_euclid(24.0), 3.0, "3 hours of evening before bedtime (3.13)");
        assert_eq!((s.dawn_h - s.night_h).rem_euclid(24.0), 8.0, "the sunline's 8-hour night (3.13)");
        assert!(s.evening.lux <= 10.0, "at most 10 lux in the evening (3.13)");
        assert!(s.night.lux <= 1.0, "at most 1 lux at night (3.13)");
        // 28 mol a square metre a day at about 54 lux per umol/s of daylight-white light.
        let day_h = (s.dusk_h - s.dawn_h).rem_euclid(24.0);
        let mol = s.day.lux / 54.0 * day_h * 3600.0 / 1e6;
        assert!((27.0..30.0).contains(&mol), "the day gives the gardens 28 mol a day, not {mol:.1}");
    }

    /// BY DAY A MILKY ROOF IS A SKY, and the floor has no more light for it (2026-12-25): a share of the day's light comes from the
    /// panes, cooler than what comes straight down; in the evening and at night there is none, and its share never jumps. The ship
    /// comes with a clear one, and so is one nobody knows.
    /// Seen red 2026-12-25 with the panes left milky all night: "clear at 19.5", left [19.4, 8.0, 1.9].
    #[test]
    fn sunline_the_panes_are_a_sky_by_day_and_clear_at_night() {
        let s = shipped();
        for clear in [CLEAR_ROOF, "no such roof"] {
            assert_eq!(s.light_under(clear, 12.0).parts().1, [0.0; 3], "{clear}");
        }
        let (down, sky) = s.light_under("pale_sky", 12.0).parts();
        let whole: [f32; 3] = std::array::from_fn(|i| down[i] + sky[i]);
        assert!((luminance(whole) - s.day.lux).abs() < 1.0, "the floor has {} lux at noon", luminance(whole));
        let share = s.roofs.iter().find(|r| r.id == "pale_sky").expect("a pale sky").share;
        assert!((luminance(sky) / s.day.lux - share).abs() < 1.0e-3 && share > 0.02, "the panes send {}", luminance(sky) / s.day.lux);
        assert!(sky[2] / sky[0] > 1.2 * (down[2] / down[0]), "the shade is cooler than the sunlit floor: {sky:?}, {down:?}");
        for hour in [s.dusk_h + s.ramp_h, 20.5, s.night_h, 0.0, s.dawn_h - s.ramp_h] {
            assert_eq!(s.light_under("pale_sky", hour).parts().1, [0.0; 3], "clear at {hour}");
        }
        for m in 0..24 * 60 {
            let l = s.light_under("pale_sky", m as f32 / 60.0);
            assert!(l.sky_lux <= share * l.lux + 1.0 && l.parts().0.iter().all(|v| *v >= 0.0), "minute {m}: {l:?}");
        }
        let good = std::fs::read_to_string(data_dir().join(SUNLINE_FILE)).unwrap();
        assert!(Sunline::from_ron(&good.replace("share: 0.1,", "share: 0.9,")).unwrap_err().contains("roof's share"));
        assert!(Sunline::from_ron(&good.replace("share: 0.0,", "share: 0.1,")).unwrap_err().contains("needs a \"clear\" one"));
    }

    /// A NIGHT STAYS A NIGHT however many ships shine in at the bow (2026-12-26: a hundred thousand of them lit the first streets
    /// with some 60 lux at one in the morning): the panes let in no more than the ship has of its own at that hour, under the
    /// night's 1 lux and the evening's 10 (3.13). By day they are clear, and so they are when it is dark outside.
    /// Seen red 2026-12-26 with panes that stay clear: "at 0: 20 of 20 lux come in beside 0.25"; and with an `outside` of
    /// 60,000: "at one in the morning our petals look lit by 15000 lux".
    #[test]
    fn sunline_the_panes_keep_the_night_dark() {
        let s = shipped();
        for lux in [20.0f32, 150.0, 800.0] {
            for m in 0..24 * 60 {
                let (hour, own) = (m as f32 / 60.0, s.light_at(m as f32 / 60.0).lux);
                let comes = lux * s.panes_at(hour, lux);
                assert!(comes <= lux.min(own * 1.001), "at {hour}: {comes} of {lux} lux come in beside {own}");
            }
            assert_eq!(s.panes_at(12.0, lux), 1.0, "clear at noon");
            let night = s.light_at(1.0).lux + lux * s.panes_at(1.0, lux);
            assert!((0.3..=1.0).contains(&night), "{night} lux at one in the morning");
        }
        assert_eq!(s.panes_at(1.0, 0.0), 1.0, "nothing outside to hold back");
        // Our own petals stand in the star's 130,000 lux all night, and were as bright in the bow as at noon (seen 2026-12-26).
        assert!((5.0..=30.0).contains(&s.outside_at(1.0)), "at one in the morning our petals look lit by {} lux", s.outside_at(1.0));
        assert!(s.outside_at(12.0) > 140_000.0, "and by day by {}", s.outside_at(12.0));
        assert!((0..24 * 60).all(|m| s.outside_at(m as f32 / 60.0) >= s.outside_at(1.0) * 0.999), "never darker than by night");
        let good = std::fs::read_to_string(data_dir().join(SUNLINE_FILE)).unwrap();
        assert!(Sunline::from_ron(&good.replace("panes: 1.0,", "panes: 0.0,")).unwrap_err().contains("above 0"));
    }

    /// Noon is the day, midnight the night, nine in the evening the evening, and every change is
    /// smooth: no step anywhere round the dial bigger than the ramp allows.
    #[test]
    fn the_light_follows_the_dial_without_a_step() {
        let s = shipped();
        let near = |h: f32, l: Level| (s.light_at(h).lux - l.lux).abs() < 1e-2;
        assert!(near(12.0, s.day), "noon is the day");
        assert!(near(0.0, s.night), "midnight is the night");
        assert!(near(20.5, s.evening), "half past eight in the evening is the evening");
        assert!(near(24.0 + 12.0, s.day), "the dial wraps");
        // Halfway through dawn's change, halfway between the night and the day.
        let half = s.light_at(s.dawn_h).lux;
        assert!((half - (s.night.lux + s.day.lux) / 2.0).abs() < 0.1, "dawn's middle is halfway: {half}");
        let mut last = s.light_at(0.0).lux;
        let steps = 24 * 60;
        let worst_ramp = (s.day.lux - s.evening.lux).max(s.day.lux - s.night.lux);
        // An eased ramp is steepest at its middle, 1.5 times the straight line's slope.
        let allowed = worst_ramp * 1.5 / (s.ramp_h * 60.0) + 0.1;
        for m in 1..=steps {
            let now = s.light_at(m as f32 / 60.0).lux;
            assert!((now - last).abs() <= allowed, "a step of {} at minute {m}", (now - last).abs());
            last = now;
        }
    }

    /// A file that breaks the day is refused with its reason: hours out of order, a change longer
    /// than its span, the evening brighter than the day.
    #[test]
    fn a_broken_day_is_refused() {
        let good = std::fs::read_to_string(data_dir().join(SUNLINE_FILE)).unwrap();
        let out_of_order = good.replace("dusk_h: 19.0", "dusk_h: 23.0").replace("night_h: 22.0", "night_h: 20.0");
        assert!(Sunline::from_ron(&out_of_order).unwrap_err().contains("in that order"));
        let long_ramp = good.replace("ramp_h: 0.5", "ramp_h: 4.0");
        assert!(Sunline::from_ron(&long_ramp).unwrap_err().contains("shorter than a change"));
        let bright_evening = good.replace("lux: 10.0", "lux: 40000.0");
        assert!(Sunline::from_ron(&bright_evening).unwrap_err().contains("must fall"));
    }
}

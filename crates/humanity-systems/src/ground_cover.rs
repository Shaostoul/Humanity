//! WHAT RAIN AND SNOW LEAVE ON THE GROUND (2026-12-22, docs/design/open-sky.md): how wet it is and how much
//! snow lies on it where the player stands on a planet, for the picture alone (the shader half:
//! assets/shaders/pbr/84-ground-cover.wgsl). Rain fills a film and then the hollows, the rest runs off;
//! the air and the Sun dry it; snow lies until the air is over freezing, and melts into the film.
//! The numbers are data: data/weather/ground_cover.ron.
//!
//! DRYING is Penman's equation for open water in Shuttleworth's metric form (Handbook of Hydrology, 1993,
//! chapter 4), with the vapour pressure of FAO Irrigation and Drainage Paper 56: about 0.5 mm an hour in
//! full sun at 20 C, a tenth of that by night.

use crate::precipitation::Falling;
use humanity_core::det_math;
use serde::Deserialize;

/// data/weather/ground_cover.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CoverTuning {
    pub rain_mm_h: f32,
    pub snow_mm_h: f32,
    pub film_mm: f32,
    pub hollows_mm: f32,
    pub snow_kg_m3: f32,
    pub melt_mm_per_c_day: f32,
    pub sun_share: f32,
}

impl CoverTuning {
    /// Held to what the sums can use: a zero or a stray minus in the file never divides or runs backwards.
    pub fn from_ron(text: &str) -> Result<Self, String> {
        let mut t: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        for v in [&mut t.rain_mm_h, &mut t.snow_mm_h, &mut t.melt_mm_per_c_day] {
            *v = if v.is_finite() { v.clamp(0.0, 1000.0) } else { 0.0 };
        }
        t.film_mm = if t.film_mm.is_finite() { t.film_mm.clamp(0.01, 100.0) } else { 0.4 };
        t.hollows_mm = if t.hollows_mm.is_finite() { t.hollows_mm.max(t.film_mm + 0.01) } else { t.film_mm + 2.0 };
        t.snow_kg_m3 = if t.snow_kg_m3.is_finite() { t.snow_kg_m3.clamp(20.0, 900.0) } else { 100.0 };
        t.sun_share = if t.sun_share.is_finite() { t.sun_share.clamp(0.0, 1.0) } else { 0.6 };
        Ok(t)
    }
}

/// The air over the ground, and the Sun's heat on it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drying {
    pub temp_c: f32,
    /// 0 to 1.
    pub humidity: f32,
    pub pressure_kpa: f32,
    pub wind_mps: f32,
    pub sun_w_m2: f32,
}

/// What lies on open level ground, mm of water each.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GroundCover {
    pub water_mm: f32,
    pub snow_mm: f32,
}

impl GroundCover {
    /// What someone who arrives here now finds: ground that has been under this weather for a while.
    pub fn found(t: &CoverTuning, falling: Falling) -> Self {
        Self {
            water_mm: if falling.rain > 0.0 { t.film_mm + (t.hollows_mm - t.film_mm) * falling.rain.min(1.0) } else { 0.0 },
            snow_mm: if falling.is_snow() { t.snow_mm_h * 6.0 * falling.snow.min(1.0) } else { 0.0 },
        }
    }

    /// `hours` later, in steps short enough that a fast clock lands where a slow one does.
    pub fn after(mut self, t: &CoverTuning, falling: Falling, air: Drying, hours: f32) -> Self {
        let hours = if hours.is_finite() { hours.clamp(0.0, 240.0) } else { 0.0 };
        let steps = ((hours / 0.1).ceil() as u32).max(1);
        let h = hours / steps as f32;
        for _ in 0..steps {
            self.snow_mm += t.snow_mm_h * falling.snow * h;
            let melts = (t.melt_mm_per_c_day / 24.0 * air.temp_c.max(0.0) * h).min(self.snow_mm);
            self.snow_mm -= melts;
            self.water_mm += t.rain_mm_h * falling.rain * h + melts;
            // Under snow nothing dries: the air never reaches it.
            if self.snow_mm <= 0.0 {
                self.water_mm -= dries_mm_h(t, air) * h;
            }
            self.water_mm = self.water_mm.clamp(0.0, t.hollows_mm);
        }
        self
    }

    /// What the shader draws: how wet a surface is (0 to 1), how full the hollows are (0 to 1), and how
    /// deep the snow is in metres.
    pub fn drawn(self, t: &CoverTuning) -> [f32; 3] {
        [
            (self.water_mm / t.film_mm).clamp(0.0, 1.0),
            ((self.water_mm - t.film_mm) / (t.hollows_mm - t.film_mm)).clamp(0.0, 1.0),
            self.snow_mm / t.snow_kg_m3,
        ]
    }
}

/// Water the air and the Sun take in an hour, mm (Penman, as above; heat in MJ a square metre a day).
/// No air dries nothing here: a world without any has no rain either.
pub fn dries_mm_h(t: &CoverTuning, air: Drying) -> f32 {
    if !(air.pressure_kpa > 0.0) {
        return 0.0;
    }
    let c = air.temp_c.clamp(-40.0, 60.0);
    let holds_kpa = 0.6108 * det_math::exp(17.27 * c / (c + 237.3));
    let slope = 4098.0 * holds_kpa / ((c + 237.3) * (c + 237.3));
    let gamma = 0.665e-3 * air.pressure_kpa;
    let lacks_kpa = holds_kpa * (1.0 - air.humidity.clamp(0.0, 1.0));
    let sun = air.sun_w_m2.max(0.0) * t.sun_share * 0.0864;
    let wind = 6.43 * (1.0 + 0.536 * air.wind_mps.clamp(0.0, 40.0)) * lacks_kpa;
    (slope * sun + gamma * wind) / (2.45 * (slope + gamma)) / 24.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> CoverTuning {
        let text = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/weather/ground_cover.ron")).expect("the shipped numbers");
        CoverTuning::from_ron(&text).expect("they parse")
    }

    const NOON: Drying = Drying { temp_c: 20.0, humidity: 0.6, pressure_kpa: 101.3, wind_mps: 3.0, sun_w_m2: 900.0 };
    const NIGHT: Drying = Drying { sun_w_m2: 0.0, ..NOON };

    /// A SHOWER WETS THE GROUND IN MINUTES, FILLS THE HOLLOWS IN A QUARTER OF AN HOUR, AND THE SUN HAS IT
    /// DRY THE SAME AFTERNOON; a night takes a day over it.
    #[test]
    fn rain_wets_the_ground_and_the_sun_dries_it() {
        let t = shipped();
        let rain = Falling { rain: 1.0, snow: 0.0 };
        let dry = GroundCover::default();
        assert_eq!(dry.after(&t, rain, NIGHT, 0.05).drawn(&t)[0], 1.0, "three minutes of hard rain");
        let full = dry.after(&t, rain, NIGHT, 0.25);
        assert_eq!(full.drawn(&t)[1], 1.0, "a quarter of an hour of it");
        assert_eq!(dry.after(&t, rain, NIGHT, 5.0), full, "the rest runs off");
        assert!((0.4..0.8).contains(&dries_mm_h(&t, NOON)), "{} mm an hour at noon", dries_mm_h(&t, NOON));
        assert!((0.05..0.12).contains(&dries_mm_h(&t, NIGHT)), "{} mm an hour by night", dries_mm_h(&t, NIGHT));
        assert!(full.after(&t, Falling::NONE, NOON, 2.0).drawn(&t)[0] == 1.0, "still wet two hours on");
        assert_eq!(full.after(&t, Falling::NONE, NOON, 7.0), dry, "dry after seven");
        assert!(full.after(&t, Falling::NONE, NIGHT, 7.0).water_mm > 1.5, "a night leaves the puddles");
    }

    /// Snow lies while it freezes, ten times as deep as its water, and a thaw turns it into wet ground.
    #[test]
    fn snow_lies_until_it_thaws() {
        let t = shipped();
        let cold = Drying { temp_c: -5.0, ..NIGHT };
        let lies = GroundCover::default().after(&t, Falling { rain: 0.0, snow: 1.0 }, cold, 3.0);
        assert!((lies.drawn(&t)[2] - 0.12).abs() < 1e-3, "{} m deep", lies.drawn(&t)[2]);
        assert_eq!(lies.after(&t, Falling::NONE, cold, 48.0).snow_mm, lies.snow_mm, "two days of frost");
        let thaw = Drying { temp_c: 6.0, ..NOON };
        let half = lies.after(&t, Falling::NONE, thaw, 8.0);
        assert!(half.snow_mm < lies.snow_mm * 0.6 && half.snow_mm > 0.0, "{half:?}");
        assert!(half.drawn(&t)[0] > 0.9, "the ground under it is wet: {half:?}");
        assert_eq!(lies.after(&t, Falling::NONE, thaw, 40.0), GroundCover::default());
    }

    /// A clock at a hundred times the speed lands where a slow one does.
    #[test]
    fn a_fast_clock_lands_where_a_slow_one_does() {
        let t = shipped();
        let start = GroundCover { water_mm: 0.0, snow_mm: 3.0 };
        let (falling, air) = (Falling { rain: 0.02, snow: 0.01 }, Drying { temp_c: 1.5, ..NIGHT });
        let slow = (0..1200).fold(start, |c, _| c.after(&t, falling, air, 0.01));
        let fast = (0..6).fold(start, |c, _| c.after(&t, falling, air, 2.0));
        assert!((slow.water_mm - fast.water_mm).abs() < 0.03 && (slow.snow_mm - fast.snow_mm).abs() < 0.03, "{slow:?} {fast:?}");
    }

    /// Someone who arrives in the rain finds wet ground, in the snow white ground, else dry ground.
    #[test]
    fn whoever_arrives_finds_the_weather_there() {
        let t = shipped();
        assert_eq!(GroundCover::found(&t, Falling::NONE), GroundCover::default());
        assert_eq!(GroundCover::found(&t, Falling { rain: 0.3, snow: 0.0 }).drawn(&t)[0], 1.0);
        assert!(GroundCover::found(&t, Falling { rain: 0.0, snow: 1.0 }).drawn(&t)[2] > 0.1);
    }

    /// A broken file never divides by nothing or runs backwards.
    #[test]
    fn stray_numbers_are_held() {
        let t = CoverTuning::from_ron("(rain_mm_h:-5,snow_mm_h:1,film_mm:0,hollows_mm:0,snow_kg_m3:0,melt_mm_per_c_day:-1,sun_share:9)").unwrap();
        let c = GroundCover { water_mm: 5.0, snow_mm: 5.0 }.after(&t, Falling { rain: 1.0, snow: 1.0 }, NOON, 1.0);
        assert!(c.drawn(&t).iter().all(|v| v.is_finite() && *v >= 0.0), "{c:?}");
    }
}

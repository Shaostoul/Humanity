//! HOW OFTEN EACH KIND OF WEATHER COMES, by season: `data/weather/seasons.ron` (2026-12-26; until then written in `weather.rs`). Two sets, as
//! every effect has: `Show` with clear nights often enough for the stars and the northern lights, and `Real`.

use humanity_core::uses::Uses;
use serde::Deserialize;

use crate::time::Season;
use crate::weather::WeatherCondition;

/// The file, and where its numbers are kept in the data store.
pub const FILE: &str = "weather/seasons.ron";
pub const KEY: &str = "weather_seasons";

/// Each kind and its share, whatever they add up to.
type Shares = Vec<(WeatherCondition, f32)>;

/// One set of numbers.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Year {
    pub spring: Shares,
    pub summer: Shares,
    pub autumn: Shares,
    pub winter: Shares,
}

/// The whole file.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seasons {
    #[serde(default)]
    pub uses: Uses,
    pub show: Year,
    pub real: Year,
}

impl Year {
    fn of(&self, season: Season) -> &Shares {
        match season {
            Season::Spring => &self.spring,
            Season::Summer => &self.summer,
            Season::Autumn => &self.autumn,
            Season::Winter => &self.winter,
        }
    }
}

impl Seasons {
    pub fn from_ron(bytes: &[u8]) -> Result<Self, String> {
        let text = std::str::from_utf8(bytes).map_err(|e| format!("{FILE}: {e}"))?;
        let all: Self = ron::from_str(text).map_err(|e| format!("{FILE}: {e}"))?;
        for (set, year) in [("show", &all.show), ("real", &all.real)] {
            for season in [Season::Spring, Season::Summer, Season::Autumn, Season::Winter] {
                let shares = year.of(season);
                if let Some((kind, share)) = shares.iter().find(|(_, s)| !(0.0..=1.0e6).contains(s)) {
                    return Err(format!("{FILE}: {set}, {season:?}: {kind:?} is {share}, and has to be 0 or more"));
                }
                if shares.iter().map(|(_, s)| s).sum::<f32>() <= 0.0 {
                    return Err(format!("{FILE}: {set}, {season:?}: no weather has a share over 0"));
                }
            }
        }
        Ok(all)
    }

    /// The weather that `roll`, 0 to 1, draws in a season.
    pub fn pick(&self, season: Season, roll: f32) -> WeatherCondition {
        let shares = match self.uses {
            Uses::Show => &self.show,
            Uses::Real => &self.real,
        }
        .of(season);
        let mut left = roll * shares.iter().map(|(_, s)| s).sum::<f32>();
        for (kind, share) in shares {
            left -= share;
            if left < 0.0 {
                return *kind;
            }
        }
        shares.last().map_or(WeatherCondition::Clear, |(kind, _)| *kind)
    }
}

/// The file as it was built in, for a place that has loaded none.
pub fn built_in() -> &'static Seasons {
    static BUILT_IN: std::sync::OnceLock<Seasons> = std::sync::OnceLock::new();
    BUILT_IN.get_or_init(|| {
        humanity_core::embedded_data::note_builtin_copy("weather/seasons.ron", "none was loaded");
        Seasons::from_ron(humanity_core::embedded_data::WEATHER_SEASONS_RON.as_bytes()).expect("the built-in seasons.ron reads (a test reads it)")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CLEAR NIGHTS COME OFTEN ENOUGH (the operator, 2026-12-26, about the northern lights over Silverdale): as shown, at least three weathers in ten
    /// are clear in every season, and none of a season's own weather is missing. The real set is grayer in winter.
    /// Seen red (run 52059986685) with the old winter in the first set: "Winter: 100 of 1000 are clear".
    #[test]
    fn every_season_has_clear_nights() {
        let all = built_in();
        let clear = |all: &Seasons, season| (0..1000).filter(|k| all.pick(season, *k as f32 / 1000.0) == WeatherCondition::Clear).count();
        for season in [Season::Spring, Season::Summer, Season::Autumn, Season::Winter] {
            assert!(clear(all, season) >= 300, "{season:?}: {} of 1000 are clear", clear(all, season));
        }
        assert_eq!(all.uses, Uses::Show, "everybody sees the livelier one first");
        let snows = (0..1000).filter(|k| all.pick(Season::Winter, *k as f32 / 1000.0) == WeatherCondition::Snow).count();
        assert!((200..400).contains(&snows), "{snows} of 1000 winter weathers bring snow");
        let real = Seasons { uses: Uses::Real, ..all.clone() };
        assert_eq!((clear(&real, Season::Winter), clear(&real, Season::Summer)), (100, 550));
    }

    /// A wrong file says where, in words; and a roll at the very end still draws something.
    #[test]
    fn a_wrong_season_says_where() {
        let text = humanity_core::embedded_data::WEATHER_SEASONS_RON;
        let e = Seasons::from_ron(text.replacen("(Clear, 40)", "(Clear, -1)", 1).as_bytes()).unwrap_err();
        assert!(e.contains("show, Spring: Clear is -1"), "{e}");
        let e = Seasons::from_ron(text.replacen("[(Clear, 40), (Cloudy, 27), (Rain, 23), (Fog, 5), (Storm, 5)]", "[]", 1).as_bytes()).unwrap_err();
        assert!(e.contains("no weather has a share"), "{e}");
        assert_eq!(built_in().pick(Season::Winter, 1.0), WeatherCondition::Storm);
    }
}

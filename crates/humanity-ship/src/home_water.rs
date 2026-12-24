//! WATER PUT INTO A HOME with the Pool and Spout tools (2026-12-24, docs/design/water-effects.md, section 6): a garden
//! fountain, a sink and its tap, a bath. A part of the home's own file, so a text editor puts one in just as well:
//!
//!     water: (
//!         pools: [(at: (12.0, 0.1, 8.0), level: 0.4)],
//!         spouts: [(at: (12.0, 0.45, 8.0), tip: (12.0, 1.65, 8.0), wide_m: 0.012)],
//!     ),
//!
//! That is a pool whose water stands 40 cm high and a jet in it that goes up 1.2 m. Where the pool ends is not in the
//! file: it is whatever stops the water there now (renderer/moving_water/basin.rs), so a rim that is moved takes the pool with it.

use serde::{Deserialize, Serialize};

/// A place in the home's own metres: across, up, along.
type At = (f32, f32, f32);

/// The strongest and the weakest a spout can be, by how high its water would go straight up, metres.
pub const REACHES_M: (f32, f32) = (0.02, 30.0);
/// The narrowest and the widest one, metres.
pub const WIDE_M: (f32, f32) = (0.002, 0.2);

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HomeWater {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pools: Vec<PlacedPool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spouts: Vec<PlacedSpout>,
}

/// Water that stands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlacedPool {
    /// A point on the ground it stands on: from there it spreads until something stops it.
    pub at: At,
    /// How high its water stands. It is kept there: what is too much drains, what is missing comes back.
    pub level: f32,
    /// On an open floor nothing stops it: then it is a round one this wide, metres, with a rim of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round_m: Option<f32>,
}

/// Water that comes out: a line of two points.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlacedSpout {
    /// Where on a surface it comes out.
    pub at: At,
    /// The line's other end. It says which way, and how strongly: water sent straight up rises as high as the line is long.
    pub tip: At,
    pub wide_m: f32,
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    pub on: bool,
    /// Spouts with the same number here are set together, like the jets of one pump: a change to one changes all. 0: on
    /// its own.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub set: u32,
}

fn yes() -> bool {
    true
}
fn is_yes(on: &bool) -> bool {
    *on
}
fn is_zero(n: &u32) -> bool {
    *n == 0
}

impl PlacedSpout {
    /// The line itself.
    pub fn line(&self) -> [f32; 3] {
        [self.tip.0 - self.at.0, self.tip.1 - self.at.1, self.tip.2 - self.at.2]
    }

    /// How high it would throw straight up: the line's own length, within what a spout can do.
    pub fn reaches_m(&self) -> f32 {
        let [x, y, z] = self.line();
        (x * x + y * y + z * z).sqrt().clamp(REACHES_M.0, REACHES_M.1)
    }

    /// How fast it leaves where things fall at `pull`, m/s.
    pub fn speed_m_s(&self, pull: f32) -> f32 {
        (2.0 * pull * self.reaches_m()).sqrt()
    }

    /// Water a minute, litres.
    pub fn litres_a_minute(&self, pull: f32) -> f32 {
        std::f32::consts::FRAC_PI_4 * self.wide_m * self.wide_m * self.speed_m_s(pull) * 60_000.0
    }
}

impl HomeWater {
    pub fn is_empty(&self) -> bool {
        self.pools.is_empty() && self.spouts.is_empty()
    }

    /// Give spout `i` and all that are set with it its width, its strength and whether it runs. Each keeps its own way.
    pub fn set_together(&mut self, i: usize) {
        let Some(one) = self.spouts.get(i).filter(|s| s.set != 0).cloned() else { return };
        let long = one.reaches_m();
        for s in self.spouts.iter_mut().filter(|s| s.set == one.set) {
            let (line, own) = (s.line(), s.reaches_m());
            s.tip = (s.at.0 + line[0] * long / own, s.at.1 + line[1] * long / own, s.at.2 + line[2] * long / own);
            (s.wide_m, s.on) = (one.wide_m, one.on);
        }
    }

    /// Put spout `i` in one set with `other`: a new set, or the one it is in already.
    pub fn join(&mut self, i: usize, other: usize) {
        if i == other || i.max(other) >= self.spouts.len() {
            return;
        }
        if self.spouts[other].set == 0 {
            self.spouts[other].set = self.spouts.iter().map(|s| s.set).max().unwrap_or(0) + 1;
        }
        self.spouts[i].set = self.spouts[other].set;
        self.set_together(other);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: f32 = 9.80665;

    fn up(x: f32, high: f32, set: u32) -> PlacedSpout {
        PlacedSpout { at: (x, 0.4, 0.0), tip: (x, 0.4 + high, 0.0), wide_m: 0.02, on: true, set }
    }

    #[test]
    fn a_line_is_as_long_as_its_water_goes_high() {
        let s = up(1.0, 5.0, 0);
        // The town square's jet: 9.9 m/s for 5 metres.
        assert!((s.speed_m_s(G) - 9.903).abs() < 0.001, "{}", s.speed_m_s(G));
        assert!((s.speed_m_s(G).powi(2) / (2.0 * G) - 5.0).abs() < 1.0e-4);
        // 2 cm wide at 9.9 m/s: 187 litres a minute.
        assert!((s.litres_a_minute(G) - 186.7).abs() < 0.5, "{}", s.litres_a_minute(G));
        let nothing = PlacedSpout { tip: s.at, ..s };
        assert!(nothing.speed_m_s(G) > 0.5, "a line of no length still drips");
    }

    #[test]
    fn spouts_of_one_set_are_set_together_and_keep_their_own_way() {
        let slant = PlacedSpout { tip: (3.0 + 0.3, 0.4 + 0.4, 0.0), ..up(3.0, 1.0, 0) };
        let mut w = HomeWater { pools: vec![], spouts: vec![up(1.0, 2.0, 0), up(2.0, 1.0, 0), slant] };
        w.join(2, 0);
        assert_eq!((w.spouts[0].set, w.spouts[1].set, w.spouts[2].set), (1, 0, 1));
        assert!((w.spouts[2].reaches_m() - 2.0).abs() < 1.0e-5);
        let [x, y, _] = w.spouts[2].line();
        assert!((x / y - 0.75).abs() < 1.0e-5, "it points where it did");
        w.spouts[2].wide_m = 0.03;
        w.spouts[2].on = false;
        w.set_together(2);
        assert_eq!((w.spouts[0].wide_m, w.spouts[0].on), (0.03, false));
        assert_eq!((w.spouts[1].wide_m, w.spouts[1].on), (0.02, true), "the one on its own is left alone");
        w.join(1, 2);
        assert_eq!(w.spouts[1].set, 1);
    }

    /// What a person writes by hand reads, and a home without water has no line about it.
    #[test]
    fn it_reads_as_a_person_writes_it() {
        let w: HomeWater = ron::from_str("(pools: [(at: (12.0, 0.1, 8.0), level: 0.4)], spouts: [(at: (12.0, 0.45, 8.0), tip: (12.0, 1.65, 8.0), wide_m: 0.012)])").expect("it reads");
        assert!(w.spouts[0].on && w.spouts[0].set == 0 && w.pools[0].round_m.is_none());
        let again: HomeWater = ron::from_str(&ron::to_string(&w).unwrap()).unwrap();
        assert_eq!(again, w);
        assert_eq!(ron::to_string(&HomeWater::default()).unwrap(), "()");
    }
}

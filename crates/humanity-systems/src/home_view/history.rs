//! THE HOME'S READINGS OVER TIME (Your home's graphs, 2026-12-18; docs/design/companion-play.md,
//! "The dashboard", rung D12): what the home made, used, drew from the ship and gave back, its water
//! and its air, one sample every [`STEP_S`] game seconds for the last [`KEEP_S`], so Your home can
//! draw a line of each over the time the person picks.
//!
//! WHY ON THE GAME CLOCK. The readings are the simulation's, and the simulation only moves while the
//! world runs: a held world (the app open, the world not entered) adds no samples and a graph of it
//! shows the time the world ran, never a flat line of time that did not pass. Sampled by the clock,
//! a faster game speed fills the same span sooner, as it should.
//!
//! WHO RECORDS. The engine, each frame, from the readings it has just copied for the pages
//! (engine/frame_cards.rs), whether or not a page shows them: a graph opened after an hour of play
//! shows that hour.
//!
//! NOT A CACHE (CLAUDE.md, the no-caches rule): a record of readings as they were, which nothing
//! derives again, kept in memory for this run only and empty at start. A save of another home, or
//! a clock that goes back (a save loaded), starts it again.

use std::collections::VecDeque;

/// Game seconds between two samples: a minute holds six, so a ten-minute graph still has a shape.
pub const STEP_S: f64 = 10.0;
/// Game seconds the record keeps: a whole game hour times 24, the longest span the page offers.
pub const KEEP_S: f64 = 24.0 * 3600.0;

/// One sample: the home's readings at game time `t` (seconds on the game clock).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Sample {
    pub t: f64,
    /// Power the home's own machines make, W.
    pub making_w: f32,
    /// Power the home's machines use, W.
    pub using_w: f32,
    /// Power drawn from the ship's feed, W.
    pub drawn_w: f32,
    /// Power given back to the ship, W.
    pub returned_w: f32,
    /// Charge in the home's batteries, Wh.
    pub battery_wh: f32,
    /// Water in the home's tanks, L.
    pub water_l: f32,
    /// Water made and used, L a minute.
    pub water_making_lpm: f32,
    pub water_using_lpm: f32,
    /// The home's own air: oxygen and carbon dioxide, percent of the mix (0 with no air of its own).
    pub o2_pct: f32,
    pub co2_pct: f32,
}

/// The record: samples oldest first, at least [`STEP_S`] apart, none older than [`KEEP_S`] before
/// the newest.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct History {
    samples: VecDeque<Sample>,
}

impl History {
    /// Take `s` when it is the first, or [`STEP_S`] or more after the newest; a clock that went
    /// back (another save loaded, a new world) starts the record again with it. Drops what is now
    /// older than [`KEEP_S`].
    pub fn record(&mut self, s: Sample) {
        if let Some(last) = self.samples.back() {
            if s.t < last.t {
                self.samples.clear();
            } else if s.t - last.t < STEP_S {
                return;
            }
        }
        self.samples.push_back(s);
        while self.samples.front().is_some_and(|f| s.t - f.t > KEEP_S) {
            self.samples.pop_front();
        }
    }

    /// Start again (the home changed under the record: another save).
    pub fn clear(&mut self) {
        self.samples.clear();
    }

    /// The samples within `span_s` of the newest, oldest first.
    pub fn last(&self, span_s: f64) -> impl Iterator<Item = &Sample> + '_ {
        let newest = self.samples.back().map_or(0.0, |s| s.t);
        self.samples.iter().filter(move |s| newest - s.t <= span_s)
    }

    /// The newest sample's time, None while the record is empty.
    pub fn newest_t(&self) -> Option<f64> {
        self.samples.back().map(|s| s.t)
    }

    pub fn len(&self) -> usize {
        self.samples.len()
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(t: f64) -> Sample {
        Sample { t, making_w: t as f32, ..Default::default() }
    }

    /// Samples closer than a step are not taken, so a frame rate of any speed records the same.
    #[test]
    fn a_sample_is_taken_once_a_step() {
        let mut h = History::default();
        for i in 0..100 {
            h.record(at(f64::from(i) * 0.5));
        }
        // 0, 10, 20, 30, 40 (49.5 is the last frame).
        assert_eq!(h.len(), 5, "{h:?}");
    }

    /// Nothing older than the kept span stays.
    #[test]
    fn the_record_keeps_a_game_day() {
        let mut h = History::default();
        let mut t = 0.0;
        while t <= KEEP_S * 2.0 {
            h.record(at(t));
            t += STEP_S;
        }
        let newest = h.newest_t().unwrap();
        assert!(h.last(f64::INFINITY).all(|s| newest - s.t <= KEEP_S), "nothing older than a day");
        assert_eq!(h.len(), (KEEP_S / STEP_S) as usize + 1);
    }

    /// A clock that goes back is another world's: the record starts again.
    #[test]
    fn a_clock_that_goes_back_starts_again() {
        let mut h = History::default();
        h.record(at(1000.0));
        h.record(at(1010.0));
        h.record(at(5.0));
        assert_eq!(h.len(), 1);
        assert_eq!(h.newest_t(), Some(5.0));
    }

    /// `last` gives the samples within a span of the newest, oldest first.
    #[test]
    fn last_gives_a_span_oldest_first() {
        let mut h = History::default();
        for i in 0..10 {
            h.record(at(f64::from(i) * STEP_S));
        }
        let ts: Vec<f64> = h.last(30.0).map(|s| s.t).collect();
        assert_eq!(ts, vec![60.0, 70.0, 80.0, 90.0]);
    }
}

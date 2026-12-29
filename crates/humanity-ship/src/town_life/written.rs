//! ROUNDS WRITTEN OUT POINT BY POINT (2026-12-25, docs/design/crowd-simulation.md, "One town's day"): people where the
//! walking map of the square does not reach, first on the town hall's planted roof. The orchestrator, of that roof: "a few
//! people up there, somebody pruning and somebody on a bench".
//!
//! WHY NOT PLANNED LIKE THE OTHERS. The square's people find their way on a map of one floor, and wait and step round each
//! other among a hundred. Up there are five, on paths 1.8 m wide with a stair between, so each round's line is written in the
//! timetable (`TownDay::elsewhere`) and a test holds that no two of them ever come near each other, at any speed of the clock.
//!
//! THE SAME FOR EVERYBODY. A round begins again and again, each time with somebody else, all of them as often as the longest
//! takes and a break, and `after` of that later than the first. So where they are is only the file and the clock again:
//! nothing is kept, sent or planned ahead, and a round once begun is walked to its end.

use super::people::{residents, within};
use super::plan::{Here, Key, Rhythm, Stand, Visit};
use super::TownDay;
use glam::{Vec2, Vec3};
use serde::Deserialize;

/// The people on rounds written out, and the hours at which they begin one.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Elsewhere {
    pub hours: (f32, f32),
    pub break_min: f32,
    pub rounds: Vec<Round>,
}

/// One round: what they do, in words `town_life.doing.<id>`, and the way they go.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Round {
    pub id: String,
    /// It is their work, in the crew's clothes, and the same person's every day.
    #[serde(default)]
    pub crew: bool,
    /// How much later than the first round it begins, as a share of the time from one beginning to the next.
    #[serde(default)]
    pub after: f32,
    pub pace: f32,
    pub way: Vec<Leg>,
}

/// A step of a round, in metres from the town centre's corner. The stops are where the last `To` led.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub enum Leg {
    /// Walk to (x, height, z).
    To(f32, f32, f32),
    /// Stand so many minutes, looking toward (x, z).
    Stand { min: f32, look: (f32, f32) },
    /// The same, the hands at a bush there.
    Tend { min: f32, look: (f32, f32) },
    /// Sit down on the seat so called (data/characters/interactions.ron) that is nearest: they stand before it.
    Sit { min: f32, look: (f32, f32), seat: String },
}

impl Leg {
    fn stop(&self) -> Option<(f32, (f32, f32))> {
        match self {
            Leg::To(..) => None,
            Leg::Stand { min, look } | Leg::Tend { min, look } | Leg::Sit { min, look, .. } => Some((*min, *look)),
        }
    }
}

/// Where in a round's stop somebody is: which leg of which round, and how long they have been at it and have still, seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct At {
    pub round: usize,
    pub leg: usize,
    pub since: f32,
    pub left: f32,
}

impl Round {
    pub(super) fn check(&self) -> Result<(), String> {
        let good = |v: f32| v.is_finite() && v.abs() < 1000.0;
        let err = |what: &str| Err(format!("elsewhere, round {:?}: {what}", self.id));
        if !(0.0..1.0).contains(&self.after) || !(0.1..4.0).contains(&self.pace) {
            return err("`after` is from 0 up to 1, and `pace` metres a second");
        }
        if !matches!(self.way.first(), Some(Leg::To(..))) || !matches!(self.way.last(), Some(Leg::To(..))) {
            return err("its way begins and ends with a `To`");
        }
        for leg in &self.way {
            match leg {
                Leg::To(x, y, z) if ![*x, *y, *z].into_iter().all(good) => return err("a `To` is three numbers, metres"),
                Leg::Stand { min, look } | Leg::Tend { min, look } | Leg::Sit { min, look, .. } if !(good(*min) && *min > 0.0 && good(look.0) && good(look.1)) => return err("a stop has minutes and a spot to look at"),
                _ => {}
            }
        }
        Ok(())
    }

    /// The round as it is walked, from second 0, and the leg each of its stops is.
    fn walked(&self, stair_pace: f32, rhythm: Rhythm) -> (Visit, Vec<usize>) {
        let (mut keys, mut stands, mut legs): (Vec<Key>, Vec<Stand>, Vec<usize>) = Default::default();
        let mut t = 0.0;
        for (i, leg) in self.way.iter().enumerate() {
            let from = keys.last().copied();
            let at = match (leg, from) {
                (Leg::To(x, y, z), from) => {
                    let at = Vec3::new(*x, *y, *z);
                    let step = from.map_or(Vec3::ZERO, |k| at - k.at);
                    t += step.length() / if step.y.abs() > 0.02 { self.pace * stair_pace } else { self.pace };
                    at
                }
                (stop, Some(k)) => {
                    let (min, look) = stop.stop().expect("a stop");
                    let from = t;
                    t += rhythm.stop_s(min);
                    stands.push(Stand { from, to: t, face: (Vec2::from(look) - Vec2::new(k.at.x, k.at.z)).normalize_or(Vec2::Y), stop: true });
                    legs.push(i);
                    k.at
                }
                (_, None) => continue,
            };
            keys.push(Key { t, at });
        }
        (Visit { id: 0, errand: 0, keys, stands }, legs)
    }
}

/// How long from one beginning of a round to the next, seconds: the longest of them and the break.
fn every_s(e: &Elsewhere, walked: &[(Visit, Vec<usize>)], rhythm: Rhythm) -> f64 {
    let longest = walked.iter().filter_map(|w| w.0.keys.last()).map(|k| k.t).fold(1.0, f32::max);
    f64::from(longest) + f64::from(rhythm.stop_s(e.break_min))
}

/// Everybody on a round written out at `t`, `Here::errand` being which of them, and the stop each is at.
pub fn people_on(day: &TownDay, rhythm: Rhythm, t: f64) -> Vec<(Here, Option<At>)> {
    let e = &day.elsewhere;
    let walked: Vec<_> = e.rounds.iter().map(|r| r.walked(day.stair_pace, rhythm)).collect();
    let every = every_s(e, &walked, rhythm);
    // Numbered past everybody the timetable can call on and its crew (`people::on_a_round`).
    let first = residents(day) + (day.errands.len() * 64 * day.shifts.len()) as u32;
    let mut out = Vec::new();
    for (n, (round, (visit, legs))) in e.rounds.iter().zip(&walked).enumerate() {
        let nth = ((t - f64::from(round.after) * every) / every).floor();
        let began = (nth + f64::from(round.after)) * every;
        let hour = rhythm.hour(began);
        if !within(e.hours, hour) {
            continue;
        }
        let since = (t - began) as f32;
        let Some(mut here) = visit.here(since) else { continue };
        let who = if round.crew { day.shifts.iter().position(|s| within(s.at_work, hour)).unwrap_or(0) } else { 8 + (nth as i64).rem_euclid(1000) as usize };
        (here.id, here.errand) = (first + (n * 1024 + who) as u32, n);
        let stop = visit.stands.iter().zip(legs).find(|(s, _)| since >= s.from && since <= s.to);
        out.push((here, stop.map(|(s, leg)| At { round: n, leg: *leg, since: since - s.from, left: s.to - since })));
    }
    out
}

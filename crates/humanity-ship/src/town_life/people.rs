//! WHO THEY ARE: one town's people, each from their number and the town's seed alone
//! (docs/design/crowd-simulation.md, "One town's day"). Nothing about them is stored.

use super::{mix, Dice, TownDay};
use serde::Deserialize;

/// A townsperson. Their name and colours are `Folk`'s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Person {
    pub id: u32,
    /// Which of `TownDay::shifts` they live by.
    pub shift: usize,
    /// Where between an errand's slowest and quickest they walk, 0 to 1.
    pub quick: f32,
}

/// What the townspeople are called, and the colours of their skin and hair (data/crowd/townspeople.ron).
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Folk {
    pub first: Vec<String>,
    pub family: Vec<String>,
    pub complexions: Vec<Complexion>,
}

/// A skin and the hair that goes with it, red, green and blue.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Complexion {
    pub skin: (f32, f32, f32),
    pub hair: Vec<(f32, f32, f32)>,
}

impl Folk {
    pub fn parse(text: &str) -> Result<Folk, String> {
        let folk: Folk = ron::from_str(text).map_err(|e| e.to_string())?;
        if folk.first.is_empty() || folk.family.is_empty() {
            return Err("it needs first and family names".into());
        }
        let colour = |c: &(f32, f32, f32)| [c.0, c.1, c.2].iter().all(|v| (0.0..=1.0).contains(v));
        if folk.complexions.iter().any(|c| c.hair.is_empty() || !colour(&c.skin) || !c.hair.iter().all(colour)) {
            return Err("a complexion is a skin and at least one hair, each colour from 0 to 1".into());
        }
        Ok(folk)
    }

    /// The name of person `id` of the town with this seed; empty without a list.
    pub fn name(&self, seed: u64, id: u32) -> String {
        let one = |list: &[String], n: u64| pick(list, seed, n, id).cloned().unwrap_or_default();
        format!("{} {}", one(&self.first, 31), one(&self.family, 32)).trim().to_string()
    }

    /// The colours of their skin and their hair; None without a list.
    pub fn colours(&self, seed: u64, id: u32) -> Option<([f32; 3], [f32; 3])> {
        let c = pick(&self.complexions, seed, 33, id)?;
        let hair = pick(&c.hair, seed, 34, id)?;
        Some(([c.skin.0, c.skin.1, c.skin.2], [hair.0, hair.1, hair.2]))
    }
}

/// Person `id`'s own of a list.
fn pick<T>(list: &[T], seed: u64, what: u64, id: u32) -> Option<&T> {
    list.get((mix(seed, &[what, u64::from(id)]) % list.len().max(1) as u64) as usize)
}

/// True when `hour` is from the first of the two hours to the second, over midnight too.
pub(crate) fn within((from, to): (f32, f32), hour: f32) -> bool {
    if from <= to {
        hour >= from && hour < to
    } else {
        hour >= from || hour < to
    }
}

/// How many people the timetable can call on: the town's own, and for a level over "as in life" those
/// of the towns round about. The crew on rounds are numbered from here (`on_a_round`).
pub(crate) fn residents(day: &TownDay) -> u32 {
    let most = day.levels.iter().map(|l| l.people).fold(1.0, f32::max);
    (day.people as f32 * most) as u32
}

/// The number of the crew member who has errand `errand`'s round `nth` at `hour`: one person for each
/// shift, so whoever sweeps at noon sweeps at noon tomorrow.
pub(crate) fn on_a_round(day: &TownDay, errand: usize, nth: u32, hour: f32) -> u32 {
    let shift = day.shifts.iter().position(|s| within(s.at_work, hour)).unwrap_or(0);
    residents(day) + (errand as u32 * 64 + nth) * day.shifts.len() as u32 + shift as u32
}

/// A number that is this person's alone, whatever town they are of: what their looks are drawn from.
pub fn number(seed: u64, id: u32) -> u64 {
    mix(seed, &[41, u64::from(id)])
}

/// Person `id` of the town with this seed.
pub fn person(day: &TownDay, seed: u64, id: u32) -> Person {
    let mut dice = Dice(mix(seed, &[21, u64::from(id)]));
    let shift = match id.checked_sub(residents(day)) {
        Some(crew) => crew as usize % day.shifts.len().max(1),
        None => dice.weighted(day.shifts.iter().map(|s| s.share)).unwrap_or(0),
    };
    Person { id, shift, quick: dice.unit() }
}

/// True when this person is up and off work at `hour`.
pub(crate) fn is_free(day: &TownDay, who: &Person, hour: f32) -> bool {
    day.shifts.get(who.shift).is_none_or(|s| !within(s.asleep, hour) && !within(s.at_work, hour))
}

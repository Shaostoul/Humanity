//! A price over time, as candles or as a line: what is known, what is not, and the sums of drawing it
//! (docs/design/price-chart.md).
//!
//! A candle stands for one stretch of time: the first, the highest, the lowest and the last price of it, and how
//! much money changed hands. Three things can be true of a moment, and a chart must not mix them up:
//! every trade was read ([`Series::known`], so a stretch without a candle had no trade); one price was looked up for it
//! ([`Series::prices`], so nothing is known of what lay between); or nothing is known at all.
//!
//! Nothing here knows what is being sold: a coin today, a food or a material another day. The website's twin is
//! web/shared/candles.js, held to this one by scripts/tests/fixtures/candles-v1.json.

use serde::{Deserialize, Serialize};

use crate::calendar::{civil_from_days, days_from_civil};

const DAY: i64 = 86_400;

/// How long one candle can stand for, in seconds: 5 minutes, 1 hour, 4 hours, 1 day.
pub const STEPS: [i64; 4] = [300, 3_600, 14_400, DAY];
/// How far back a chart can look, in seconds: 1 day, 1 week, 1 month, 3 months, 1 year, and all there is (0).
pub const RANGES: [i64; 6] = [DAY, 7 * DAY, 30 * DAY, 90 * DAY, 365 * DAY, 0];
/// The most candles one answer carries, but for whole days. A shorter step that would need more is not offered for a range.
pub const MOST: i64 = 1_000;
/// How long candles drawn as one may be together, in seconds: each can be made of whole ones before it that fit.
const TOGETHER: [i64; 14] = [300, 900, 1_800, 3_600, 7_200, 14_400, 28_800, DAY, 2 * DAY, 4 * DAY, 8 * DAY, 16 * DAY, 32 * DAY, 64 * DAY];

/// One stretch of time. Times are seconds since 1970, prices in the money the series is told in.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Candle {
    /// When it begins.
    pub at: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    /// How much money changed hands. None: not known.
    #[serde(default)]
    pub traded: Option<f64>,
}

/// What is known of a price, oldest first.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Series {
    /// How long each candle stands for.
    pub step: i64,
    pub candles: Vec<Candle>,
    /// The stretches of which every trade was read, from and to.
    pub known: Vec<(i64, i64)>,
    /// Single prices looked up for the time before, each with its moment.
    #[serde(default)]
    pub prices: Vec<(i64, f64)>,
    /// How far apart those were asked for, 0 without any.
    #[serde(default)]
    pub apart: i64,
}

impl Series {
    /// Whether it can be drawn: in order, without a price that is none.
    pub fn sound(&self) -> bool {
        let price = |p: f64| p.is_finite() && p >= 0.0;
        let whole = |c: &Candle| [c.open, c.high, c.low, c.close].iter().all(|p| price(*p)) && c.low <= c.open.min(c.close) && c.high >= c.open.max(c.close) && c.traded.is_none_or(price);
        self.step > 0
            && self.candles.iter().all(whole)
            && self.candles.windows(2).all(|w| w[0].at + self.step <= w[1].at)
            && self.known.iter().all(|k| k.0 < k.1)
            && self.known.windows(2).all(|w| w[0].1 <= w[1].0)
            && self.prices.iter().all(|p| price(p.1))
            && self.prices.windows(2).all(|w| w[0].0 < w[1].0)
            && (self.prices.is_empty() || self.apart > 0)
    }

    /// From the first moment something is known of to the last.
    pub fn whole(&self) -> Option<(i64, i64)> {
        let told = self.told();
        Some((told.first()?.0, told.last()?.1))
    }

    /// The stretches something is known of, those that touch as one.
    fn told(&self) -> Vec<(i64, i64)> {
        joined(self.prices.iter().map(|p| (p.0, p.0 + self.apart)).chain(self.known.iter().copied()).collect())
    }

    /// The stretches between `from` and `to` of which nothing is known.
    pub fn unknown(&self, from: i64, to: i64) -> Vec<(i64, i64)> {
        let mut out = Vec::new();
        let mut at = from;
        for (a, b) in self.told() {
            if a > at && at < to {
                out.push((at, a.min(to)));
            }
            at = at.max(b);
        }
        if at < to {
            out.push((at, to));
        }
        out
    }

    /// The price as a line, one run for each stretch something is known of: the last price of each candle, level while
    /// nobody traded, and the single prices before. Never a line over a stretch nothing is known of.
    pub fn line(&self) -> Vec<Vec<(i64, f64)>> {
        let mut out = Vec::new();
        for (from, to) in self.told() {
            let mut run: Vec<(i64, f64)> = Vec::new();
            for p in self.prices.iter().filter(|p| from <= p.0 && p.0 < to && !self.known.iter().any(|k| k.0 <= p.0 && p.0 < k.1)) {
                run.push(*p);
            }
            let mut ended = None;
            for c in self.candles.iter().filter(|c| from < c.at + self.step && c.at < to) {
                match ended {
                    Some((end, close)) if end < c.at => run.push((c.at, close)),
                    Some(_) => {}
                    None => run.push((c.at.max(from), c.open)),
                }
                let end = (c.at + self.step).min(to);
                run.push((end, c.close));
                ended = Some((end, c.close));
            }
            match run.last().copied() {
                Some((end, price)) if end < to => run.push((to, price)),
                None => continue,
                _ => {}
            }
            out.push(run);
        }
        out
    }

    /// The same with every price, and not the money traded, `by` times as much: the value of all coins there are.
    pub fn times(&self, by: f64) -> Series {
        let candles = self.candles.iter().map(|c| Candle { open: c.open * by, high: c.high * by, low: c.low * by, close: c.close * by, ..*c }).collect();
        Series { candles, prices: self.prices.iter().map(|p| (p.0, p.1 * by)).collect(), ..self.clone() }
    }

    /// What there is from a moment on.
    pub fn from(&self, moment: i64) -> Series {
        Series {
            candles: self.candles.iter().filter(|c| c.at >= moment).copied().collect(),
            known: self.known.iter().filter(|k| k.1 > moment).map(|k| (k.0.max(moment), k.1)).collect(),
            prices: self.prices.iter().filter(|p| p.0 >= moment).copied().collect(),
            ..*self
        }
    }

    /// The same drawn with longer candles, each of whole ones. How much was traded is told only of a candle every trade
    /// of which was read, up to now for the newest: a part of it would read as all of it.
    pub fn gathered(&self, step: i64) -> Series {
        let known = joined(self.known.clone());
        let now = known.last().map_or(0, |k| k.1);
        let mut candles = together(&self.candles, step);
        for c in &mut candles {
            let stretch = known.partition_point(|k| k.0 <= c.at).checked_sub(1).map(|i| known[i].1);
            if stretch.is_none_or(|to| to <= c.at || to < (c.at + step).min(now)) {
                c.traded = None;
            }
        }
        Series { step, candles, ..self.clone() }
    }

    /// What is known of a moment.
    pub fn at(&self, moment: i64) -> At {
        let after = self.candles.partition_point(|c| c.at <= moment);
        let before = after.checked_sub(1).map(|n| self.candles[n]);
        if let Some(c) = before.filter(|c| moment < c.at + self.step) {
            return At::Candle(c);
        }
        if let Some(k) = self.known.iter().find(|k| k.0 <= moment && moment < k.1) {
            // Nobody traded, so the price stayed: the one before in this stretch, or the one the next trade began with.
            let stayed = before.filter(|c| c.at + self.step > k.0).map(|c| c.close);
            return stayed.or_else(|| self.candles.get(after).filter(|c| c.at < k.1).map(|c| c.open)).map_or(At::Nothing, At::Quiet);
        }
        let price = self.prices.iter().rev().find(|p| p.0 <= moment);
        price.filter(|p| moment < p.0 + self.apart).map_or(At::Nothing, |p| At::Price(p.0, p.1))
    }

    /// The last price there is.
    pub fn last(&self) -> Option<f64> {
        self.candles.last().map(|c| c.close).or_else(|| self.prices.last().map(|p| p.1))
    }
}

/// What is known of a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum At {
    /// Every trade of its stretch.
    Candle(Candle),
    /// Nobody traded: the price it stayed at.
    Quiet(f64),
    /// One price, looked up for this moment.
    Price(i64, f64),
    Nothing,
}

/// Stretches in their order, those that touch as one.
fn joined(mut all: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    all.sort_unstable();
    let mut out: Vec<(i64, i64)> = Vec::new();
    for (from, to) in all {
        match out.last_mut() {
            Some(last) if from <= last.1 => last.1 = last.1.max(to),
            _ => out.push((from, to)),
        }
    }
    out
}

/// Neighbors as one candle each, `step` seconds long: a whole number of the ones there are. What was traded is known
/// only where it is known of every one of them.
fn together(candles: &[Candle], step: i64) -> Vec<Candle> {
    let mut out: Vec<Candle> = Vec::new();
    for c in candles {
        let at = c.at.div_euclid(step) * step;
        match out.last_mut() {
            Some(last) if last.at == at => {
                last.high = last.high.max(c.high);
                last.low = last.low.min(c.low);
                last.close = c.close;
                last.traded = last.traded.zip(c.traded).map(|(a, b)| a + b);
            }
            _ => out.push(Candle { at, ..*c }),
        }
    }
    out
}

/// How long one drawn candle stands for, where one of `step` seconds would be `wide` points and `least` are needed to
/// tell a hollow one from a filled one.
pub fn drawn_step(step: i64, wide: f64, least: f64) -> i64 {
    let fits = |s: &i64| *s >= step && *s % step == 0 && wide * (*s / step) as f64 >= least;
    TOGETHER.iter().copied().find(fits).unwrap_or(step)
}

/// Whether candles of `step` seconds are offered for a look `range` seconds back, over all there is (`age`) where that
/// is 0.
pub fn offered(step: i64, range: i64, age: i64) -> bool {
    let long = if range == 0 { age } else { range };
    step * 2 <= long.max(DAY) && (step == STEPS[3] || long / step <= MOST)
}

/// The shortest of the steps offered for a range that leaves no more than 300 candles, or the longest offered.
pub fn fitting(range: i64, age: i64) -> i64 {
    let long = if range == 0 { age } else { range };
    let offered = |s: &i64| offered(*s, range, age);
    STEPS.iter().copied().filter(offered).find(|s| long / s <= 300).or_else(|| STEPS.iter().copied().rev().find(offered)).unwrap_or(STEPS[3])
}

/// The part of the time the chart shows, in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    pub from: f64,
    pub to: f64,
}

impl View {
    /// `by` times as long (under 1: closer), the moment `at` staying where it is, at least `least` long and never past `whole`.
    pub fn zoomed(self, at: f64, by: f64, whole: View, least: f64) -> View {
        let long = self.to - self.from;
        let all = whole.to - whole.from;
        let now = (long * by).max(least.min(all)).min(all);
        let from = at - (at - self.from) * (now / long);
        View { from, to: from + now }.moved(0.0, whole)
    }

    /// Later by so many seconds (earlier under 0), never past `whole`, nor longer than it.
    pub fn moved(self, by: f64, whole: View) -> View {
        let long = (self.to - self.from).min(whole.to - whole.from);
        let from = (self.from + by).min(whole.to - long).max(whole.from);
        View { from, to: from + long }
    }
}

/// Round prices between `low` and `high`, no closer than a part in `most`, and how many places after the point tell them apart.
pub fn price_marks(low: f64, high: f64, most: usize) -> (Vec<f64>, usize) {
    if !(high > low) || most == 0 {
        return (vec![low], 0);
    }
    let rough = (high - low) / most as f64;
    let ten = 10f64.powf(rough.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0].into_iter().map(|n| n * ten).find(|s| *s >= rough * (1.0 - 1e-9)).unwrap_or(ten * 10.0);
    let places = (-(step * (1.0 + 1e-9)).log10().floor()).clamp(0.0, 20.0) as usize;
    let first = (low / step - 1e-9).ceil() as i64;
    let last = (high / step + 1e-9).floor() as i64;
    ((first..=last).map(|n| n as f64 * step).collect(), places)
}

/// What the words under a mark of the time say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mark {
    Clock,
    Day,
    Month,
    Year,
}

/// Round moments between `from` and `to`, about `most` of them, by the reader's own clock: `offset` says how many seconds
/// that is ahead of UTC at a moment. The hour a clock skips in spring has no mark.
pub fn time_marks(from: i64, to: i64, most: usize, offset: &dyn Fn(i64) -> i64) -> Vec<(i64, Mark)> {
    if to <= from || most == 0 {
        return Vec::new();
    }
    let here = |at: i64| at + offset(at);
    // The moment the reader's clock shows `local`.
    let moment = |local: i64| local - offset(local - offset(from));
    let long = to - from;
    let inside = |at: &(i64, Mark)| from <= at.0 && at.0 <= to;
    for step in [300, 900, 1_800, 3_600, 10_800, 21_600, 43_200, DAY, 2 * DAY, 7 * DAY, 14 * DAY] {
        if long / step < most as i64 {
            let first = here(from).div_euclid(step);
            let word = |local: i64| if local.rem_euclid(DAY) == 0 { Mark::Day } else { Mark::Clock };
            let mut out: Vec<(i64, Mark)> = (first..=first + long / step + 2).map(|n| (moment(n * step), word(n * step))).filter(inside).collect();
            out.dedup_by_key(|m| m.0);
            return out;
        }
    }
    let (year, month, _) = civil_from_days(here(from).div_euclid(DAY));
    let first = year * 12 + i64::from(month) - 1;
    let months = long / (28 * DAY) + 2;
    let every = [1, 3, 6, 12, 24, 60, 120].into_iter().find(|n| months / n < most as i64).unwrap_or(1_200);
    (first.div_euclid(every)..=(first + months).div_euclid(every))
        .map(|n| n * every)
        .map(|m| (moment(days_from_civil(m.div_euclid(12), m.rem_euclid(12) as u32 + 1, 1) * DAY), if m.rem_euclid(12) == 0 { Mark::Year } else { Mark::Month }))
        .filter(inside)
        .collect()
}

/// A price or an amount of money as people write one: four digits that count, never an exponent.
/// 0.00000050446 is 0.0000005045, and 12345.6 is 12,346.
pub fn written_out(n: f64) -> String {
    if n == 0.0 {
        return "0".into();
    }
    // Far inside f64's own 17 digits, so what is written is what was read.
    let text = written_to(n, (3 - n.abs().log10().floor() as i32).clamp(0, 20) as usize);
    if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text }
}

/// A number with so many places after the point, and a comma after every three digits before it.
pub fn written_to(n: f64, places: usize) -> String {
    let text = format!("{n:.places$}");
    let (whole, rest) = text.split_once('.').unwrap_or((&text, ""));
    let (sign, whole) = whole.strip_prefix('-').map_or(("", whole), |w| ("-", w));
    let mut said = sign.to_string();
    for (i, digit) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            said.push(',');
        }
        said.push(digit);
    }
    if rest.is_empty() { said } else { format!("{said}.{rest}") }
}

/// A made-up price that wanders, for samples and tests: the same every time, with a quiet stretch, one of which nothing is
/// known, and single prices before it all. Ends at `end`.
pub fn made_up(step: i64, candles: i64, end: i64) -> Series {
    let end = end.div_euclid(step) * step;
    let from = end - candles * step;
    let mut seed: u32 = 20_270_101;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(seed >> 8) / 16_777_216.0
    };
    let (gap, quiet) = ((candles * 2 / 5, candles / 2), (candles * 7 / 10, candles * 3 / 4));
    let mut out = Series { step, apart: step * 4, ..Series::default() };
    let mut price = 2.0;
    for n in (1..=candles / 20 + 2).rev() {
        out.prices.push((from - n * step * 4, price));
        price *= 0.97 + 0.07 * next();
    }
    for n in 0..candles {
        let (a, b, c, d) = (next(), next(), next(), next());
        let close = price * (0.975 + 0.053 * a);
        let unread = gap.0 <= n && n < gap.1;
        if !unread && !(quiet.0 <= n && n < quiet.1) {
            let (high, low) = (price.max(close) * (1.0 + 0.012 * b), price.min(close) * (1.0 - 0.012 * c));
            out.candles.push(Candle { at: from + n * step, open: price, high, low, close, traded: Some((200.0 + 4_000.0 * d * d * d).round()) });
        }
        if !(quiet.0 <= n && n < quiet.1) {
            price = close;
        }
    }
    out.known = vec![(from, from + gap.0 * step), (from + gap.1 * step, end)];
    out
}

#[cfg(test)]
#[path = "candles_tests.rs"]
mod tests;

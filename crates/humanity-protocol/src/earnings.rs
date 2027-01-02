//! Your earnings: what somebody earned, sold and paid, on their own device only (2027-01-01,
//! docs/design/earnings.md, rung 1). The entries, what a right one needs, and a year's sums. Where the
//! list is kept: `src/gui/earnings_store.rs`; the website's twin is web/shared/earnings.js, held to the same
//! bytes and sums by scripts/tests/fixtures/earnings-v1.json.
//!
//! An entry is kept **as the person typed it**, half done too, so nothing typed is ever lost. One that is not right yet
//! counts in no sum, and the page says what it lacks.

use serde::{Deserialize, Serialize};

use crate::calendar::parse_date;
use crate::server_books::{cents, is_amount, is_currency};

/// The money a year is summed in. Another country comes with its own, after its own dated finding.
pub const MONEY: &str = "USD";

/// The longest name, short field (a day, an amount, a kind) and reason, in characters.
pub const WHO_MAX: usize = 120;
pub const SHORT_MAX: usize = 32;
pub const LONG_MAX: usize = 500;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Something came in.
    #[default]
    In,
    /// Something was paid.
    Cost,
    /// Coins were sold, swapped or spent.
    Sold,
}

fn is_zero(n: &i32) -> bool {
    *n == 0
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// One line. The fields are written in this order and empty ones are left out, as the website writes them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// 32 lowercase hex, made on the device that added it.
    pub id: String,
    pub kind: Kind,
    /// The day on the person's own calendar, `2027-01-01`, the time if they know it, `14:05`, and the minutes their clock
    /// stood ahead of UTC then, so that both times can be told.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub day: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub time: String,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub zone: i32,
    /// The service, the shop, the payee.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub who: String,
    /// What kind of income it is: an id of data/donate/income_kinds.json, as in a server's books.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub what: String,
    /// The whole amount, before a service's own cut, and of what ("USD", "SOL").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub amount: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub unit: String,
    /// What it was worth that day in the country's money, and where that was read. Empty where `unit` is that money.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub worth: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub read_at: String,
    /// What the service kept of it, in the country's money.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cut: String,
    /// The number of the statement or of the transfer.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub proof: String,
    /// Perhaps a gift.
    #[serde(default, skip_serializing_if = "is_false")]
    pub gift: bool,
    /// Why it was given, what a cost was for, or anything else worth knowing later.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub updated_at: u64,
}

/// What an entry lacks before it can count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lacks {
    Day,
    Time,
    Amount,
    Worth,
    Cut,
}

impl Lacks {
    pub fn as_str(self) -> &'static str {
        match self {
            Lacks::Day => "day",
            Lacks::Time => "time",
            Lacks::Amount => "amount",
            Lacks::Worth => "worth",
            Lacks::Cut => "cut",
        }
    }
}

/// Words kept: no control characters but line breaks where `lines`, at most `max` characters.
fn clean(text: &str, max: usize, lines: bool) -> String {
    text.chars().filter(|c| !c.is_control() || (lines && *c == '\n')).take(max).collect()
}

impl Entry {
    /// The entry as it may be kept; none when its id is not one.
    pub fn clamped(self) -> Option<Entry> {
        if self.id.len() != 32 || !self.id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
            return None;
        }
        let short = |t: &str| clean(t, SHORT_MAX, false);
        Some(Entry {
            day: short(&self.day),
            time: short(&self.time),
            zone: self.zone.clamp(-24 * 60, 24 * 60),
            who: clean(&self.who, WHO_MAX, false),
            what: short(&self.what),
            amount: short(&self.amount),
            unit: short(&self.unit),
            worth: short(&self.worth),
            read_at: clean(&self.read_at, WHO_MAX, false),
            cut: short(&self.cut),
            proof: clean(&self.proof, WHO_MAX, false),
            why: clean(&self.why, LONG_MAX, true),
            ..self
        })
    }

    /// Is the amount in the country's own money, so that it needs no second value?
    pub fn in_money(&self, money: &str) -> bool {
        self.unit == money
    }

    /// What it comes to, in cents of the country's money, or what it still lacks.
    pub fn cents(&self, money: &str) -> Result<i64, Lacks> {
        parse_date(&self.day).ok_or(Lacks::Day)?;
        if !self.time.is_empty() && !is_time(&self.time) {
            return Err(Lacks::Time);
        }
        let whole = if self.in_money(money) {
            cents(&self.amount).ok_or(Lacks::Amount)?
        } else if is_currency(&self.unit) && is_amount(&self.amount) {
            cents(&self.worth).ok_or(Lacks::Worth)?
        } else {
            return Err(Lacks::Amount);
        };
        match self.cut_cents() {
            Some(cut) if cut <= whole => Ok(whole),
            _ => Err(Lacks::Cut),
        }
    }

    /// What the service kept; 0 where nothing is written.
    fn cut_cents(&self) -> Option<i64> {
        if self.cut.is_empty() { Some(0) } else { cents(&self.cut) }
    }

    /// Its year on the person's calendar; empty while it has no right day.
    pub fn year(&self) -> &str {
        parse_date(&self.day).and_then(|_| self.day.get(..4)).unwrap_or_default()
    }
}

/// Is `text` a time of day, `00:00` to `23:59`?
pub fn is_time(text: &str) -> bool {
    let b = text.as_bytes();
    let two = |at: usize, below: u8| b[at..at + 2].iter().all(u8::is_ascii_digit) && (b[at] - b'0') * 10 + (b[at + 1] - b'0') < below;
    b.len() == 5 && b[2] == b':' && two(0, 24) && two(3, 60)
}

/// A year's sums, in cents.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Year {
    /// What came in, whole, without what may be a gift.
    pub came_in: i64,
    pub gifts: i64,
    /// What was paid, with what the services kept.
    pub paid: i64,
    /// What coins were sold for.
    pub sold: i64,
    /// Entries of this year, or without a day, that count in none of these yet.
    pub unfinished: usize,
}

/// The sums of `year` ("2027") over the whole list.
pub fn sums(entries: &[Entry], year: &str, money: &str) -> Year {
    let mut y = Year::default();
    for e in entries.iter().filter(|e| e.year() == year || e.year().is_empty()) {
        let Ok(c) = e.cents(money) else {
            y.unfinished += 1;
            continue;
        };
        match e.kind {
            Kind::In if e.gift => y.gifts += c,
            Kind::In => y.came_in += c,
            Kind::Cost => y.paid += c,
            Kind::Sold => y.sold += c,
        }
        y.paid += e.cut_cents().unwrap_or(0);
    }
    y
}

/// The years that have an entry, the newest first.
pub fn years(entries: &[Entry]) -> Vec<&str> {
    let mut all: Vec<&str> = entries.iter().map(Entry::year).filter(|y| !y.is_empty()).collect();
    all.sort_unstable_by(|a, b| b.cmp(a));
    all.dedup();
    all
}

/// Where each entry of `year` stands in the list, the newest first; those without a day before them all.
pub fn of_year(entries: &[Entry], year: &str) -> Vec<usize> {
    let mut at: Vec<usize> = (0..entries.len()).filter(|&i| entries[i].year() == year || entries[i].year().is_empty()).collect();
    at.sort_by(|&a, &b| {
        let key = |i: usize| (entries[i].year().is_empty(), entries[i].day.as_str(), entries[i].time.as_str(), entries[i].created_at);
        key(b).cmp(&key(a))
    });
    at
}

#[cfg(test)]
#[path = "earnings_tests.rs"]
mod tests;

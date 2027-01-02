//! Your earnings: what somebody earned, sold and paid, on their own device only (2027-01-01,
//! docs/design/earnings.md, rungs 1 and 2). The entries, what a right one needs, a year's sums, and where coins that
//! were sold had come from. Where the
//! list is kept: `src/gui/earnings_store.rs`; the website's twin is web/shared/earnings.js, held to the same
//! bytes and sums by scripts/tests/fixtures/earnings-v1.json.
//!
//! An entry is kept **as the person typed it**, half done too, so nothing typed is ever lost. One that is not right yet
//! counts in no sum, and the page says what it lacks.

use std::collections::{BTreeMap, VecDeque};

use serde::{Deserialize, Serialize};

use crate::calendar::{date_string, parse_date};
use crate::server_books::{cents, is_amount, is_currency};

/// The money a year is summed in. Another country comes with its own, after its own dated finding.
pub const MONEY: &str = "USD";

/// The longest name, short field (a day, an amount, a kind) and reason, in characters.
pub const WHO_MAX: usize = 120;
pub const SHORT_MAX: usize = 32;
pub const LONG_MAX: usize = 500;
/// How many files one entry keeps, and how many bytes one of them may have.
pub const FILES_MAX: usize = 20;
pub const FILE_BYTES_MAX: u64 = 25 * 1024 * 1024;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Something came in.
    #[default]
    In,
    /// Something was paid.
    Cost,
    /// Coins were bought.
    Bought,
    /// Coins were sold or swapped.
    Sold,
    /// Coins went from one of the person's own wallets into another, which is no sale.
    Moved,
    /// A fee that could be claimed and was not yet, as it stood on that day. It counts in no sum: whether it is income
    /// already is open (the finding of 2027-01-01, Finding 1), so the record holds both moments.
    Waiting,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::In => "in",
            Kind::Cost => "cost",
            Kind::Bought => "bought",
            Kind::Sold => "sold",
            Kind::Moved => "moved",
            Kind::Waiting => "waiting",
        }
    }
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
    /// For coins: the person's own name for the wallet they are in, and for coins moved the one they went into. Coins are
    /// counted wallet by wallet; somebody with one wallet leaves it empty.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub wallet: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub into: String,
    /// What it was worth that day in the country's money (for coins bought what was paid, fees included, for coins sold
    /// what came in), and where that was read. Empty where `unit` is that money.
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
    /// The files kept with it. What is in them lies beside the list, sealed like it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<Proof>,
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

/// A file kept with an entry: a statement, a receipt, a photo of one.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proof {
    /// 32 lowercase hex, made on the device that added it.
    pub id: String,
    pub name: String,
}

/// What an entry lacks before it can count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lacks {
    Day,
    Time,
    Amount,
    Wallets,
    Worth,
    Cut,
}

impl Lacks {
    pub fn as_str(self) -> &'static str {
        match self {
            Lacks::Day => "day",
            Lacks::Time => "time",
            Lacks::Amount => "amount",
            Lacks::Wallets => "wallets",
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
        let is_id = |id: &str| id.len() == 32 && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        if !is_id(&self.id) {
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
            wallet: short(&self.wallet),
            into: short(&self.into),
            worth: short(&self.worth),
            read_at: clean(&self.read_at, WHO_MAX, false),
            cut: short(&self.cut),
            proof: clean(&self.proof, WHO_MAX, false),
            files: self.files.iter().filter(|f| is_id(&f.id)).take(FILES_MAX).map(|f| Proof { id: f.id.clone(), name: clean(&f.name, WHO_MAX, false) }).collect(),
            why: clean(&self.why, LONG_MAX, true),
            ..self
        })
    }

    /// Is the amount in the country's own money, so that it needs no second value?
    pub fn in_money(&self, money: &str) -> bool {
        self.unit == money
    }

    /// Is this entry about coins alone?
    pub fn of_coins(&self) -> bool {
        matches!(self.kind, Kind::Bought | Kind::Sold | Kind::Moved | Kind::Waiting)
    }

    /// What it comes to, in cents of the country's money (0 for coins that were only moved), or what it still lacks.
    pub fn cents(&self, money: &str) -> Result<i64, Lacks> {
        parse_date(&self.day).ok_or(Lacks::Day)?;
        if !self.time.is_empty() && !is_time(&self.time) {
            return Err(Lacks::Time);
        }
        let whole = if self.in_money(money) && !self.of_coins() {
            cents(&self.amount).ok_or(Lacks::Amount)?
        } else if self.kind == Kind::Waiting && self.amount == "0" && is_currency(&self.unit) && !self.in_money(money) {
            // Nothing was left unclaimed: worth writing down too.
            return Ok(0);
        } else if self.in_money(money) || !is_currency(&self.unit) || !is_amount(&self.amount) {
            return Err(Lacks::Amount);
        } else if self.kind == Kind::Moved {
            return if purse(&self.wallet) == purse(&self.into) { Err(Lacks::Wallets) } else { Ok(0) };
        } else {
            cents(&self.worth).ok_or(Lacks::Worth)?
        };
        match self.cut_cents() {
            Some(cut) if cut <= whole => Ok(whole),
            _ => Err(Lacks::Cut),
        }
    }

    /// What the service kept of what came in; 0 where nothing is written.
    fn cut_cents(&self) -> Option<i64> {
        if self.cut.is_empty() || !matches!(self.kind, Kind::In | Kind::Sold) { Some(0) } else { cents(&self.cut) }
    }

    /// What came in less what the service kept of it, in cents; 0 while it is not right.
    fn net(&self, money: &str) -> i64 {
        self.cents(money).map_or(0, |c| c - self.cut_cents().unwrap_or(0))
    }

    /// What it still lacks, as the end of the key of the words that say so; nothing once it counts.
    pub fn lacks(&self, money: &str) -> Option<&'static str> {
        match self.cents(money).err()? {
            Lacks::Amount if self.of_coins() => Some("coins"),
            l => Some(l.as_str()),
        }
    }

    /// Where it stands in time. Without a time of day, coins that came in were there first thing that day, then coins were
    /// moved, and what left did so last ("24" stands after every time of day).
    fn when(&self) -> (&str, &str, u64) {
        let time = match self.kind {
            _ if !self.time.is_empty() => self.time.as_str(),
            Kind::In | Kind::Bought => "",
            Kind::Moved => "24",
            _ => "24:00",
        };
        (&self.day, time, self.created_at)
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

/// A wallet's name as it is compared: capitals and the spaces around it make no other wallet.
fn purse(name: &str) -> String {
    name.trim().to_lowercase()
}

/// How many parts a whole coin is counted in: the 9 digits an amount may have after its dot.
const PARTS: u128 = 1_000_000_000;

/// A right amount in parts of a coin.
fn parts(amount: &str) -> u128 {
    let (whole, rest) = amount.split_once('.').unwrap_or((amount, ""));
    whole.parse::<u128>().unwrap_or(0) * PARTS + format!("{rest:0<9}").parse::<u128>().unwrap_or(0)
}

/// Parts of a coin as an amount is written, "0.05".
fn written(parts: u128) -> String {
    format!("{}.{:09}", parts / PARTS, parts % PARTS).trim_end_matches('0').trim_end_matches('.').to_string()
}

/// What the first `n` of `whole` parts are worth, to the nearest cent. What stands between two such numbers is what the
/// parts between them are worth, so that no cent is ever lost or made.
fn share(cents: i64, n: u128, whole: u128) -> i64 {
    ((2 * cents as u128 * n + whole) / (2 * whole)) as i64
}

/// Coins that left and came from one entry: which, how many, what they brought now, what they had cost (what they were
/// worth when they came in, or what was paid for them), and whether they were held for more than a year.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Piece {
    pub from: usize,
    pub amount: String,
    pub brought: i64,
    pub cost: i64,
    pub long: bool,
}

/// Where the coins that left came from.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Origin {
    pub pieces: Vec<Piece>,
    /// How many no entry accounts for; empty when all are found.
    pub missing: String,
    /// Some came as a gift: then what they had cost their giver decides, which this record does not know.
    pub gift: bool,
    /// What they brought, less what they had cost. None for coins that were only moved, and while it cannot be known.
    pub gain: Option<i64>,
}

/// Where the coins of every entry that sold, spent or moved some came from, by the entry's place in the list. **In each
/// wallet those first acquired leave first**, whenever they were moved into it: the US tax office's own order where nobody
/// said at the time which coins were sold (its answer 86 on digital assets). An entry that is not right yet is left out.
pub fn origins(entries: &[Entry], money: &str) -> BTreeMap<usize, Origin> {
    /// Coins in a wallet: the parts from `at` to `end` of what an entry brought.
    struct Lot {
        from: usize,
        at: u128,
        end: u128,
    }
    /// Coins come into a wallet, and take their place by the day they were first acquired.
    fn put(held: &mut VecDeque<Lot>, more: Vec<Lot>, entries: &[Entry]) {
        let place = |l: &Lot| (entries[l.from].when(), l.from, l.at);
        for lot in more {
            let at = held.iter().rposition(|l| place(l) < place(&lot)).map_or(0, |p| p + 1);
            held.insert(at, lot);
        }
    }
    let mut steps: Vec<(usize, i64)> = (0..entries.len())
        .filter(|&i| !entries[i].in_money(money) && entries[i].kind != Kind::Waiting)
        .filter_map(|i| Some((i, entries[i].cents(money).ok()?)))
        .collect();
    steps.sort_by(|a, b| entries[a.0].when().cmp(&entries[b.0].when()));
    let mut wallets: BTreeMap<(&str, String), VecDeque<Lot>> = BTreeMap::new();
    let mut all = BTreeMap::new();
    for (i, cents) in steps {
        let e = &entries[i];
        let whole = parts(&e.amount);
        if matches!(e.kind, Kind::In | Kind::Bought) {
            put(wallets.entry((e.unit.as_str(), purse(&e.wallet))).or_default(), vec![Lot { from: i, at: 0, end: whole }], entries);
            continue;
        }
        let net = e.net(money);
        let (mut origin, mut gone, mut moved) = (Origin::default(), 0, Vec::new());
        let held = wallets.entry((e.unit.as_str(), purse(&e.wallet))).or_default();
        while gone < whole {
            let Some(lot) = held.front_mut() else { break };
            let took = (whole - gone).min(lot.end - lot.at);
            let source = &entries[lot.from];
            let (came, worth) = (parts(&source.amount), source.cents(money).unwrap_or(0));
            origin.gift |= source.gift;
            origin.pieces.push(Piece {
                from: lot.from,
                amount: written(took),
                brought: share(net, gone + took, whole) - share(net, gone, whole),
                cost: share(worth, lot.at + took, came) - share(worth, lot.at, came),
                long: more_than_a_year(&source.day, &e.day),
            });
            moved.push(Lot { from: lot.from, at: lot.at, end: lot.at + took });
            (lot.at, gone) = (lot.at + took, gone + took);
            if lot.at == lot.end {
                held.pop_front();
            }
        }
        if gone < whole {
            origin.missing = written(whole - gone);
        }
        if e.kind == Kind::Moved {
            put(wallets.entry((e.unit.as_str(), purse(&e.into))).or_default(), moved, entries);
        } else if gone == whole && !origin.gift {
            origin.gain = Some(origin.pieces.iter().map(|p| p.brought - p.cost).sum::<i64>());
        }
        all.insert(i, origin);
    }
    all
}

/// Were coins that came on `from` held for more than a year when they left on `to`? The year begins on the day after.
fn more_than_a_year(from: &str, to: &str) -> bool {
    let year = from.get(..4).and_then(|y| y.parse::<u32>().ok()).unwrap_or(0);
    *to > *format!("{:04}{}", year + 1, from.get(4..).unwrap_or_default())
}

/// The last 31 December and the coin that year's last commission came in, when nobody wrote down yet what was left
/// unclaimed that day.
pub fn year_end_open(entries: &[Entry], today: i64, money: &str) -> Option<(String, String)> {
    let day = date_string(today);
    let year = day.get(..4)?.parse::<u32>().ok()?;
    let end = format!("{:04}-12-31", if day.ends_with("-12-31") { year } else { year - 1 });
    let earned = entries.iter().filter(|e| e.kind == Kind::In && e.what == "commission" && !e.in_money(money) && end.starts_with(e.year()) && !e.year().is_empty());
    let unit = earned.max_by_key(|e| e.when())?.unit.clone();
    (!entries.iter().any(|e| e.kind == Kind::Waiting && e.day == end)).then_some((end, unit))
}

/// A year's sums, in cents.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Year {
    /// What came in, whole, without what may be a gift.
    pub came_in: i64,
    pub gifts: i64,
    /// What was paid, with what the services kept of what came in.
    pub paid: i64,
    /// What coins were sold for.
    pub sold: i64,
    /// What coins that were sold or spent brought, less what they had cost; below 0 a loss. Then the part of it from coins
    /// held for more than a year, and how many entries it is not known for yet.
    pub gain: i64,
    pub gain_long: i64,
    pub gain_unknown: usize,
    /// Entries of this year, or without a day, that count in none of these yet.
    pub unfinished: usize,
}

/// The sums of `year` ("2027") over the whole list.
pub fn sums(entries: &[Entry], year: &str, money: &str) -> Year {
    let mut y = Year::default();
    for (_, o) in origins(entries, money).iter().filter(|(i, _)| entries[**i].year() == year && entries[**i].kind != Kind::Moved) {
        y.gain += o.gain.unwrap_or(0);
        y.gain_long += o.gain.map_or(0, |_| o.pieces.iter().filter(|p| p.long).map(|p| p.brought - p.cost).sum::<i64>());
        y.gain_unknown += usize::from(o.gain.is_none());
    }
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
            Kind::Bought | Kind::Moved | Kind::Waiting => {}
        }
        if e.kind == Kind::In {
            y.paid += e.cut_cents().unwrap_or(0);
        }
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

#[path = "earnings_tables.rs"]
pub mod tables;

#[cfg(test)]
#[path = "earnings_tests.rs"]
mod tests;

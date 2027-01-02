//! What the Solana blockchain says about who can change a coin (2026-12-22, step 4 of
//! docs/design/money-page.md; docs/design/coin-check.md).
//!
//! **Facts, never a verdict.** Each fact is a question, its answer, and what the answer means and does
//! not rule out. Nothing here scores a coin or calls one safe. What could not be read
//! is said to be not known ([`Known`]), never left out and never counted as a no. What the page must say
//! and why: docs/reference/findings/2026-12-22-publishing-coin-income-and-a-coin-checker.md.
//!
//! **Bytes in, words out, no network.** [`Check`] says which accounts it needs, whoever asks Solana
//! (the server, `src/relay/coin_check.rs`) hands them over, and [`Check::report`] tells what they
//! say. The report names its sentences by key, so both apps draw the same words in the reader's own
//! language from one place, and neither decodes anything.
//!
//! - `accounts`: the bytes. Anybody can make an account hold anything, so every reading may only run
//!   out or say "not that", never panic, and an account counts only when the program that should own
//!   it does.
//! - `answers`: the facts, and which sentence each one is.
//! - `price`: what it trades for, and how much money stands behind that.
//! - `data/coins/known_programs.json` ([`KnownPrograms`]): the launch sites and trading pools known by
//!   name. A new pool is a row there; a new launch site is one too when it keeps its records as one
//!   already there does ([`Layout`]). It also holds which coins the app's maker earns from, so the notice
//!   that says so is data and every coin is read by the same rules, and the coin the checker opens on.

mod accounts;
mod answers;
mod price;
pub use price::Trading;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Deserializer, Serialize};
use sha2::{Digest, Sha256};

/// An address on Solana: 32 bytes, written in base58.
pub type Key = [u8; 32];

/// An address from its written form; None when the text is not one.
pub fn key(text: &str) -> Option<Key> {
    let mut bytes = [0u8; 32];
    // Into 32 bytes and no more: reading base58 takes the square of its length.
    matches!(bs58::decode(text).onto(&mut bytes), Ok(32)).then_some(bytes)
}

/// An address as people write it.
pub fn written(key: &Key) -> String {
    bs58::encode(key).into_string()
}

/// Whether an address can have a private key: only a point on the ed25519 curve can. Every address a
/// program works out for itself is off it, so nobody's key opens one.
pub fn has_key(key: &Key) -> bool {
    ed25519_dalek::VerifyingKey::from_bytes(key).is_ok()
}

/// The address a program works out from `seeds` (Solana's "program derived address"): the hash with
/// the highest last seed, from 255 down, that is off the curve.
pub fn derived(seeds: &[&[u8]], program: &Key) -> Option<Key> {
    (0..=255u8).rev().find_map(|bump| {
        let mut hash = Sha256::new();
        for seed in seeds {
            hash.update(seed);
        }
        hash.update([bump]);
        hash.update(program);
        hash.update(b"ProgramDerivedAddress");
        Some(Key::from(hash.finalize())).filter(|k| !has_key(k))
    })
}

/// Where the launch sites, the pools, the notices and the example are, under data/.
pub const KNOWN_PROGRAMS: &str = "coins/known_programs.json";

/// The launch sites and trading pools known by name (`data/coins/known_programs.json`).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct KnownPrograms {
    pub launch_sites: Vec<LaunchSite>,
    pub pools: Vec<TradingPool>,
    /// The coins somebody behind this app earns from. The answers are the same with or without a row.
    #[serde(default)]
    pub disclosures: Vec<Disclosure>,
    /// The coin the checker opens on, as it is written in the file; read it with [`KnownPrograms::example`].
    #[serde(default)]
    example: Option<String>,
    #[serde(default)]
    price: Pricing,
    /// How much a server asks Solana about old prices. Without it none are read.
    #[serde(default)]
    pub trades: Option<TradesRead>,
}

/// How much a server asks Solana about the trades of the coins people look at (docs/design/price-chart.md).
#[derive(Clone, Debug, Deserialize)]
pub struct TradesRead {
    /// Questions a second, and in a day.
    pub a_second: f64,
    pub a_day: u32,
    /// Trades of one coin read at a time. Where there were more, one price is kept instead.
    pub a_round: usize,
    /// Coins followed at once, and for how many days after somebody last looked at one.
    pub coins: usize,
    pub days: i64,
    /// The time before; without it none is looked up.
    #[serde(default)]
    pub past: PastRead,
}

/// How far back single prices are looked up, from before a coin's trades were read.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct PastRead {
    /// One price for each of so many hours, and before that for each of so many days, both counted from today.
    pub hours: i64,
    pub days: i64,
    /// Moments looked up at a time, for all coins together.
    pub a_round: usize,
}

/// How a coin's price is worked out from the place it trades.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Pricing {
    /// A place with less SOL than this has no price worth telling.
    #[serde(default)]
    least_sol: f64,
    /// Where dollar figures come from. None: prices are told in SOL alone.
    #[serde(default)]
    dollars: Option<DollarPool>,
}

/// A pool of SOL against USDC: the two accounts that hold its coins, and the fewest dollars it may hold
/// and still be believed.
#[derive(Clone, Debug, Deserialize)]
struct DollarPool {
    name: String,
    #[serde(deserialize_with = "from_written")]
    sol: Key,
    #[serde(deserialize_with = "from_written")]
    usdc: Key,
    least: f64,
}

/// A coin whose check says who here earns from it.
#[derive(Clone, Debug, Deserialize)]
pub struct Disclosure {
    #[serde(deserialize_with = "from_written")]
    pub coin: Key,
    /// The notice, by its key among the app's words (under `coin_facts.`).
    pub notice: String,
    /// The line over the checker's box while this coin is its example, which it says, by its key.
    #[serde(default)]
    pub as_example: Option<String>,
    /// The line beside its price that says so again, by its key.
    #[serde(default)]
    pub by_price: Option<String>,
}

impl KnownPrograms {
    pub fn parse(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| e.to_string())
    }

    /// The address of the coin the checker opens on, to show how a check works. None when the row is
    /// empty, gone, or no address: the box is empty then.
    pub fn example(&self) -> Option<&str> {
        self.example.as_deref().map(str::trim).filter(|address| key(address).is_some())
    }

    /// The line over the box that also tells of the example, when that is a coin somebody here earns
    /// from. None for any other example, so that no line says of one coin what is true of another.
    pub fn line_with_example(&self) -> Option<&str> {
        let example = key(self.example()?)?;
        self.disclosures.iter().find(|d| d.coin == example)?.as_example.as_deref()
    }
}

/// A site coins are started on, and the programs that keep its records.
#[derive(Clone, Debug, Deserialize)]
pub struct LaunchSite {
    pub name: String,
    pub layout: Layout,
    #[serde(deserialize_with = "from_written")]
    pub launch_program: Key,
    #[serde(deserialize_with = "from_written")]
    pub pool_program: Key,
    #[serde(deserialize_with = "from_written")]
    pub fee_program: Key,
    /// The sites a fee receiver's account can be on, by the number the fee record keeps for each.
    #[serde(default)]
    pub platforms: BTreeMap<String, String>,
}

/// How a launch site keeps its records. Each is a reading written in `accounts`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    Pump,
}

/// A place coins are traded. A pool is told by the program its account belongs to, or by the one
/// address that holds the coins of every pool there.
#[derive(Clone, Debug, Deserialize)]
pub struct TradingPool {
    pub name: String,
    #[serde(default, deserialize_with = "maybe_written")]
    pub program: Option<Key>,
    #[serde(default, deserialize_with = "maybe_written")]
    pub holder: Option<Key>,
}

fn from_written<'de, D: Deserializer<'de>>(d: D) -> Result<Key, D::Error> {
    let text = String::deserialize(d)?;
    key(&text).ok_or_else(|| serde::de::Error::custom(format!("\"{text}\" is not a Solana address")))
}

fn maybe_written<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Key>, D::Error> {
    from_written(d).map(Some)
}

/// One account as Solana gave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    /// The program it belongs to: the only one that can have written what it holds.
    pub owner: Key,
    /// What it holds, or the start of it.
    pub data: Vec<u8>,
    /// How long all of it is.
    pub size: u64,
}

/// What was found at an address. [`Seen::NotRead`] is not [`Seen::Nothing`]: the first is no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Seen {
    There(Account),
    Nothing,
    NotRead,
}

/// How much of a question could be answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Known {
    All,
    Part,
    No,
}

/// One sentence: its key among the app's words (always under `coin_facts.`), and what goes into its gaps.
/// The gap `time` is left to the app: when Solana was asked ([`Report::read_at`]), as its reader writes it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Say {
    pub say: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub with: BTreeMap<String, String>,
}

/// One question about a coin, answered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    pub ask: Say,
    pub known: Known,
    /// The answer, a sentence each.
    pub answer: Vec<Say>,
    /// What it lists, one row each: rules, receivers, holders.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<Say>,
    /// The address on the blockchain where anybody can check it, to be shown with a button that copies it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look_up: Option<String>,
    /// What else there is to say of it, below the list and the address.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub after: Vec<Say>,
    /// What that means, and what it does not rule out.
    pub means: Vec<Say>,
}

/// Everything read about one address.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub address: String,
    /// "$" and the coin's short name, ready to be shown beside its address. None when it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    pub answers: Vec<Answer>,
    /// When Solana was asked, in milliseconds since 1970.
    pub read_at: u64,
    /// Who behind this app earns from this coin ([`KnownPrograms::disclosures`]). Shown above the answers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notice: Option<Say>,
    /// The coin's own address, when the one asked about only holds some of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instead: Option<String>,
    /// Whether everything asked for was read: only then is the report worth keeping for the next person.
    #[serde(skip)]
    pub whole: bool,
}

/// What came of asking for the accounts that hold the most of a coin.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Largest {
    /// The largest first, each with how much it holds.
    Are(Vec<(Key, u64)>),
    /// The Solana server asked does not answer this for anybody.
    NotOffered,
    #[default]
    NotRead,
}

/// One coin being checked: ask for what it [`wants`](Check::wants), [`give`](Check::give) it, and again
/// until it wants nothing more (four times at the most, and twice without the largest accounts), then [`report`](Check::report).
#[derive(Debug)]
pub struct Check<'a> {
    known: &'a KnownPrograms,
    address: Key,
    /// Where Metaplex keeps the coin's name, and each launch site its records. Worked out once: finding
    /// one takes several tries.
    metaplex: Option<Key>,
    launches: Vec<Option<answers::Launch>>,
    seen: HashMap<Key, Seen>,
    largest: Largest,
}

impl<'a> Check<'a> {
    pub fn new(known: &'a KnownPrograms, address: Key) -> Self {
        Check {
            known,
            address,
            metaplex: answers::metaplex_address(&address),
            launches: known.launch_sites.iter().map(|site| answers::Launch::of(site, &address)).collect(),
            seen: HashMap::new(),
            largest: Largest::default(),
        }
    }

    /// What was found at `address`.
    pub fn give(&mut self, address: Key, seen: Seen) {
        self.seen.insert(address, seen);
    }

    pub fn give_largest(&mut self, largest: Largest) {
        self.largest = largest;
    }

    fn sites(&self) -> impl Iterator<Item = (&LaunchSite, &answers::Launch)> {
        self.known.launch_sites.iter().zip(&self.launches).filter_map(|(site, at)| Some((site, at.as_ref()?)))
    }

    /// Who here earns from this coin, if anybody does.
    fn disclosure(&self) -> Option<&Disclosure> {
        self.known.disclosures.iter().find(|d| d.coin == self.address)
    }

    fn largest(&self) -> &[(Key, u64)] {
        match &self.largest {
            Largest::Are(them) => &them[..them.len().min(answers::MOST_LARGEST)],
            Largest::NotOffered | Largest::NotRead => &[],
        }
    }

    /// The accounts still to be read, as far as what is known by now tells. Each only once.
    pub fn wants(&self) -> Vec<Key> {
        let mut wants: Vec<Key> = Vec::new();
        for key in self.needs() {
            if !self.seen.contains_key(&key) && !wants.contains(&key) {
                wants.push(key);
            }
        }
        wants
    }
}

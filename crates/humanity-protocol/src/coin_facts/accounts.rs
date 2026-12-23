//! What the bytes of a coin's accounts say (`coin_facts.rs` tells what for).
//!
//! The layouts were read on 2026-12-22 from their public sources and checked against live accounts:
//! Solana's two coin programs (github.com/solana-program/token and token-2022), Metaplex's metadata
//! account (github.com/metaplex-foundation/mpl-token-metadata) and Pump.fun's
//! (github.com/pump-fun/pump-public-docs, idl/). The offsets in the comments count from an account's
//! first byte.
//!
//! A stranger writes these bytes. [`Bytes`] can only run out; a length is believed only as far as
//! there are bytes for it; and whoever calls has checked which program owns the account.

use super::Key;
use crate::names;

/// Solana's zero address, which its programs write for "nobody".
const NOBODY: Key = [0; 32];

/// The longest a coin's name is shown, in characters.
const LONGEST_NAME: usize = 40;
/// More rules than any coin has: Solana knows about 30 kinds.
const MOST_RULES: usize = 64;
/// More receivers than a fee record takes (ten).
const MOST_SHARES: usize = 20;

fn somebody(key: Key) -> Option<Key> {
    (key != NOBODY).then_some(key)
}

/// Bytes read from the front, each once. Every reading is None once they run out.
struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    /// The bytes from `at` on.
    fn from(data: &'a [u8], at: usize) -> Option<Self> {
        data.get(at..).map(Bytes)
    }

    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, tail) = self.0.split_at_checked(n)?;
        self.0 = tail;
        Some(head)
    }

    fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.take(N)?.try_into().ok()
    }

    fn u8(&mut self) -> Option<u8> {
        self.array::<1>().map(|b| b[0])
    }

    fn u16(&mut self) -> Option<u16> {
        self.array().map(u16::from_le_bytes)
    }

    fn u32(&mut self) -> Option<u32> {
        self.array().map(u32::from_le_bytes)
    }

    fn u64(&mut self) -> Option<u64> {
        self.array().map(u64::from_le_bytes)
    }

    fn f64(&mut self) -> Option<f64> {
        self.array().map(f64::from_le_bytes)
    }

    fn key(&mut self) -> Option<Key> {
        self.array()
    }

    /// Yes or no, written as 1 or 0. Anything else is not one.
    fn flag(&mut self) -> Option<bool> {
        match self.u8()? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }

    /// A text with its length before it.
    fn text(&mut self) -> Option<String> {
        let length = self.u32()?;
        let bytes = self.take(usize::try_from(length).ok()?)?;
        Some(String::from_utf8_lossy(bytes).into_owned())
    }

    /// Solana's older "maybe an address": four bytes that say whether, and the address either way.
    fn maybe(&mut self) -> Option<Option<Key>> {
        let there = self.u32()?;
        let key = self.key()?;
        match there {
            0 => Some(None),
            1 => Some(Some(key)),
            _ => None,
        }
    }
}

/// A coin's own account, its "mint".
#[derive(Debug, PartialEq)]
pub(super) struct Mint {
    /// Who can make more.
    pub maker: Option<Key>,
    pub supply: u64,
    pub decimals: u8,
    /// Who can freeze an account that holds it.
    pub freezer: Option<Key>,
    /// What the newer coin program lets a coin have beside that. Empty for the older program.
    pub rules: Vec<Rule>,
    /// Whether the list of rules could not be read to its end.
    pub cut: bool,
}

/// One special rule of a coin (a "Token-2022 extension").
#[derive(Debug, PartialEq)]
pub(super) enum Rule {
    /// Part of every transfer is kept back, in hundredths of a percent and at most `most` units.
    Fee { changer: Option<Key>, before: (u64, u16), now: (u64, u16) },
    /// Who can delete the coin's account once there are none left.
    Closer(Option<Key>),
    HiddenAmounts,
    HiddenFees,
    HiddenSupply,
    /// Whether an account made to hold it starts frozen.
    NewHolders { frozen: bool },
    /// It cannot be sent.
    Stuck,
    /// The number shown grows by this rate a year, in hundredths of a percent.
    Interest { changer: Option<Key>, rate: i16 },
    /// Who can take it out of any account.
    Taker(Option<Key>),
    /// A program that runs on every transfer and can refuse it.
    Hook { changer: Option<Key>, program: Option<Key> },
    /// Where its name is kept, and who can point elsewhere.
    NameAt { changer: Option<Key>, at: Option<Key> },
    Name(Name),
    /// It names a group of coins, or is one.
    Group,
    /// The number shown is the number held times this.
    Shown { changer: Option<Key>, times: f64, next: f64 },
    /// Who can stop every transfer, and whether they are stopped.
    Stopper { holder: Option<Key>, stopped: bool },
    /// Whose agreement burning it takes.
    BurnGuard(Option<Key>),
    /// A rule by its number on Solana's list, not known here or not as it should be.
    NotRead(u16),
}

/// What a coin calls itself, and who can change that.
#[derive(Debug, PartialEq)]
pub(super) struct Name {
    pub changer: Option<Key>,
    pub name: String,
    pub symbol: String,
}

/// A coin's account under the older coin program (82 bytes) or the newer one (82, or longer with
/// rules). None for anything else. `size` is the account's whole length: `data` may be its start.
pub(super) fn mint(address: &Key, data: &[u8], size: u64) -> Option<Mint> {
    const PLAIN: u64 = 82;
    let mut bytes = Bytes(data);
    let maker = bytes.maybe()?; // 0
    let supply = bytes.u64()?; // 36
    let decimals = bytes.u8()?; // 44
    if !bytes.flag()? {
        return None; // 45: not set up yet, so not a coin
    }
    let freezer = bytes.maybe()?; // 46
    let (rules, cut) = match size {
        PLAIN => (Vec::new(), false),
        // Past the length of an account that holds a coin (165) a byte says which of the two it is.
        _ => match *data.get(165)? {
            1 if size > 165 => rules(address, data, size),
            _ => return None,
        },
    };
    Some(Mint { maker, supply, decimals, freezer, rules, cut })
}

/// The list of rules from byte 166 on: number, length, contents, each after the other. Whether it broke
/// off before its end.
fn rules(address: &Key, data: &[u8], size: u64) -> (Vec<Rule>, bool) {
    let mut rules = Vec::new();
    let mut bytes = Bytes(data.get(166..).unwrap_or_default());
    let whole = size == data.len() as u64;
    loop {
        // Fewer bytes than a number and a length take, or number 0: the rest is empty room.
        let rest = bytes.0;
        let (Some(number), Some(length)) = (bytes.u16().filter(|n| *n != 0), bytes.u16()) else {
            return (rules, !whole || rest.iter().any(|b| *b != 0));
        };
        let Some(contents) = bytes.take(length.into()).filter(|_| rules.len() < MOST_RULES) else {
            rules.push(Rule::NotRead(number));
            return (rules, true);
        };
        rules.push(rule(address, number, contents).unwrap_or(Rule::NotRead(number)));
    }
}

/// One rule by its number on Solana's list; None when the number is not one of a coin's rules known
/// here, or its contents are not as that rule's should be.
fn rule(address: &Key, number: u16, contents: &[u8]) -> Option<Rule> {
    let size = contents.len();
    let mut bytes = Bytes(contents);
    let mut who = || bytes.key().map(somebody);
    let sized = |right: usize| (size == right).then_some(());
    Some(match number {
        1 => {
            sized(108)?;
            let changer = who()?;
            // Who collects it, and what is waiting to be collected.
            bytes.take(32 + 8)?;
            let mut fee = || {
                bytes.u64()?; // the period it starts in
                Some((bytes.u64()?, bytes.u16()?))
            };
            Rule::Fee { changer, before: fee()?, now: fee()? }
        }
        3 => sized(32).and(who()).map(Rule::Closer)?,
        4 => sized(65).map(|_| Rule::HiddenAmounts)?,
        6 => {
            sized(1)?;
            match bytes.u8()? {
                1 => Rule::NewHolders { frozen: false },
                2 => Rule::NewHolders { frozen: true },
                _ => return None,
            }
        }
        9 => sized(0).map(|_| Rule::Stuck)?,
        10 => {
            sized(52)?;
            let changer = who()?;
            bytes.take(8 + 2 + 8)?; // since when, the rate before, and when that ended
            Rule::Interest { changer, rate: i16::from_le_bytes(bytes.array()?) }
        }
        12 => sized(32).and(who()).map(Rule::Taker)?,
        14 => {
            sized(64)?;
            Rule::Hook { changer: who()?, program: who()? }
        }
        16 => sized(129).map(|_| Rule::HiddenFees)?,
        18 => {
            sized(64)?;
            Rule::NameAt { changer: who()?, at: who()? }
        }
        19 => {
            let changer = who()?;
            if bytes.key()? != *address {
                return None;
            }
            Rule::Name(Name { changer, name: readable(&bytes.text()?), symbol: readable(&bytes.text()?) })
        }
        20..=23 => Rule::Group,
        24 => sized(196).map(|_| Rule::HiddenSupply)?,
        25 => {
            sized(56)?;
            let changer = who()?;
            let times = bytes.f64()?;
            bytes.take(8)?; // when the next one starts
            let next = bytes.f64()?;
            if !times.is_finite() || !next.is_finite() {
                return None;
            }
            Rule::Shown { changer, times, next }
        }
        26 => {
            sized(33)?;
            Rule::Stopper { holder: who()?, stopped: bytes.flag()? }
        }
        28 => sized(32).and(who()).map(Rule::BurnGuard)?,
        _ => return None,
    })
}

/// The coin and the owner of an account that holds some of one, and how much. Both coin programs
/// begin it the same way.
pub(super) fn holding(data: &[u8], size: u64) -> Option<(Key, Key, u64)> {
    if size != 165 && !(size > 165 && data.get(165) == Some(&2)) {
        return None;
    }
    let mut bytes = Bytes(data);
    let held = (bytes.key()?, bytes.key()?, bytes.u64()?);
    // Byte 108 says whether it was ever set up.
    matches!(data.get(108), Some(1 | 2)).then_some(held)
}

/// Metaplex's account beside an older coin: its name, and who can change it.
pub(super) fn metaplex(address: &Key, data: &[u8]) -> Option<Name> {
    let mut bytes = Bytes(data);
    if bytes.u8()? != 4 {
        return None;
    }
    let changer = bytes.key()?; // 1
    if bytes.key()? != *address {
        return None; // 33
    }
    let (name, symbol) = (bytes.text()?, bytes.text()?);
    bytes.text()?; // the link to its picture
    bytes.u16()?; // the part of a sale its makers ask for
    if bytes.flag()? {
        // The makers it names: an address, whether they agreed, and their part.
        let makers = bytes.u32()?;
        bytes.take(usize::try_from(makers).ok()?.checked_mul(34)?)?;
    }
    bytes.flag()?; // whether it was ever sold
    let changeable = bytes.flag()?;
    Some(Name { changer: somebody(changer).filter(|_| changeable), name: readable(&name), symbol: readable(&symbol) })
}

/// A name as it may be shown: on one line, without what nobody sees or what turns the text's direction,
/// with every quotation mark and lookalike a plain apostrophe (it is shown between a pair, and must not
/// close it early), and not longer than [`LONGEST_NAME`].
fn readable(name: &str) -> String {
    let seen: String = name
        .chars()
        .map(|c| if c.is_whitespace() || c.is_control() { ' ' } else { c })
        .filter(|c| *c == ' ' || !names::is_invisible(*c))
        .map(|c| if names::quote_like(c) { '\'' } else { c })
        .collect();
    let words = seen.split_whitespace().collect::<Vec<_>>().join(" ");
    if words.chars().count() <= LONGEST_NAME {
        return words;
    }
    words.chars().take(LONGEST_NAME - 1).chain(['\u{2026}']).collect()
}

/// A coin's sale at Pump.fun, before it moves to a pool: its "bonding curve". An account made before a
/// field existed ends before it, which reads as no.
#[derive(Debug, PartialEq)]
pub(super) struct Curve {
    /// The coins and the lamports its price is worked out from: more of each than are there.
    pub coins: u64,
    pub counted: u64,
    /// How many are still for sale there.
    pub left: u64,
    /// The lamports people have paid in, less what was paid out again.
    pub money: u64,
    /// Whether the sale is over.
    pub over: bool,
    pub fee: FeeTo,
    /// What it is paid with; None for SOL.
    pub paid_with: Option<Key>,
}

/// Where the creator fee goes.
#[derive(Debug, PartialEq)]
pub(super) struct FeeTo {
    pub creator: Option<Key>,
    /// It goes back to whoever trades.
    pub traders: bool,
    /// It is set aside for whoever holds the coin.
    pub holders: bool,
}

fn after(data: &[u8], at: usize) -> bool {
    data.get(at).is_some_and(|b| *b != 0)
}

fn key_at(data: &[u8], at: usize) -> Option<Key> {
    Bytes::from(data, at)?.key().and_then(somebody)
}

pub(super) fn curve(data: &[u8]) -> Option<Curve> {
    let mut bytes = Bytes(data);
    if bytes.array::<8>()? != [23, 183, 248, 55, 96, 216, 172, 96] {
        return None;
    }
    let (coins, counted) = (bytes.u64()?, bytes.u64()?); // 8, 16
    let (left, money) = (bytes.u64()?, bytes.u64()?); // 24, 32
    bytes.take(8)?;
    let over = bytes.flag()?; // 48
    let fee = FeeTo { creator: key_at(data, 49), traders: after(data, 82), holders: after(data, 124) };
    Some(Curve { coins, counted, left, money, over, fee, paid_with: key_at(data, 83) })
}

/// A pool at PumpSwap, and where the creator fee goes.
#[derive(Debug, PartialEq)]
pub(super) struct Pool {
    /// What the coin trades against there.
    pub against: Key,
    /// The accounts that hold its coins, and the money.
    pub vault: Key,
    pub money: Key,
    /// What the price counts beside the money held: less when fees wait to be collected, more in a pool
    /// the site props up.
    pub pretend: i128,
    /// The fees that wait there.
    pub fees: u64,
    pub fee: FeeTo,
}

pub(super) fn pool(address: &Key, data: &[u8]) -> Option<Pool> {
    if data.get(..8)? != [241, 154, 109, 4, 17, 177, 109, 188] || Bytes::from(data, 43)?.key()? != *address {
        return None;
    }
    let fee = FeeTo { creator: key_at(data, 211), traders: after(data, 244), holders: after(data, 270) };
    // An account from before these were kept ends before them, which reads as none.
    let number = |at: usize| Bytes::from(data, at).and_then(|mut b| b.u64());
    let pretend = Bytes::from(data, 245).and_then(|mut b| b.array::<16>()).map_or(0, i128::from_le_bytes);
    Some(Pool {
        against: Bytes::from(data, 75)?.key()?,
        vault: Bytes::from(data, 139)?.key()?,
        money: Bytes::from(data, 171)?.key()?,
        pretend,
        fees: number(271).unwrap_or(0).saturating_add(number(279).unwrap_or(0)),
        fee,
    })
}

/// A coin's fee record at Pump.fun: who gets the creator fee, in hundredths of a percent.
#[derive(Debug, PartialEq)]
pub(super) struct FeeRecord {
    pub paused: bool,
    /// The coin's maker, and whether they gave up changing it.
    pub maker: Key,
    pub given_up: bool,
    pub shares: Vec<(Key, u16)>,
}

pub(super) fn fee_record(address: &Key, data: &[u8]) -> Option<FeeRecord> {
    let mut bytes = Bytes(data);
    if bytes.array::<8>()? != [216, 74, 9, 0, 56, 140, 93, 75] {
        return None;
    }
    bytes.take(2)?; // its last seed and its version
    let paused = match bytes.u8()? {
        0 => true,
        1 => false,
        _ => return None,
    };
    if bytes.key()? != *address {
        return None; // 11
    }
    let maker = bytes.key()?; // 43
    let given_up = bytes.flag()?; // 75
    let count = usize::try_from(bytes.u32()?).ok().filter(|n| *n <= MOST_SHARES)?;
    let shares = (0..count).map(|_| Some((bytes.key()?, bytes.u16()?))).collect::<Option<_>>()?;
    Some(FeeRecord { paused, maker, given_up, shares })
}

/// What a receiver of the fee is, when it is an account of the fee program itself.
#[derive(Debug, PartialEq)]
pub(super) enum Receiver {
    /// Somebody's account on another site: the number the record keeps for the site, and the account's
    /// own.
    Social { site: u8, id: String },
    /// A box that passes it on as a donation.
    Donations,
}

pub(super) fn receiver(data: &[u8]) -> Option<Receiver> {
    let mut bytes = Bytes(data);
    match bytes.array::<8>()? {
        [139, 96, 53, 17, 42, 169, 206, 150] => {
            bytes.take(2)?; // its last seed and its version
            let id = readable(&bytes.text()?);
            Some(Receiver::Social { site: bytes.u8()?, id }).filter(|r| !matches!(r, Receiver::Social { id, .. } if id.is_empty()))
        }
        [246, 197, 96, 9, 193, 30, 93, 115] => Some(Receiver::Donations),
        _ => None,
    }
}

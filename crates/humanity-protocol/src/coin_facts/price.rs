//! What a coin trades for, worked out from the coins and the money in the place it trades (`coin_facts.rs`
//! tells what for). The operator, 2026-12-23: "Why not show the current price of the coin?"
//!
//! A price alone misleads: anybody can set one with a little money. So the money that is really there is
//! told beside it, always, with the time it was read, the place and that place's address on the blockchain,
//! where anybody can check it. There is no change over a day, no market value and nothing about what the
//! reader holds.
//!
//! Only places whose records are known here are read (`accounts`): Pump.fun's first sale and its pools,
//! against SOL. Anything else is not known, never zero and never a guess.

use serde::{Deserialize, Serialize};

use super::accounts::{Mint, Rule};
use super::answers::{program, say, told, Launch, Read, What};
use super::{derived, written, Answer, Check, Key, Known, LaunchSite, Say, Seen};
pub(super) use crate::candles::written_out;
use crate::coin_trades::Place;

/// A price outside this is no price a person can read, and none that honest numbers give.
const READABLE: std::ops::RangeInclusive<f64> = 1e-15..=1e12;
/// SOL in dollars, outside which the reading is wrong rather than surprising.
const SOL_IN_DOLLARS: std::ops::RangeInclusive<f64> = 0.01..=1e6;
/// How many units one SOL and one USDC are divided into.
const LAMPORTS: f64 = 1e9;
const USDC_UNITS: f64 = 1e6;

/// Where a coin's trades are read from: the place its price is told from, and the pool that says what SOL was worth.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Trading {
    /// The address whose list of transactions holds them all.
    pub at: String,
    pub place: Place,
    pub dollars: Option<Place>,
    /// How many of the coin there are.
    pub coins: f64,
}

/// One place the coin trades against SOL.
struct Market<'a> {
    site: &'a str,
    /// Its address on the blockchain.
    at: Key,
    /// How its trades are read. `itself`: it is still in its first sale there, before it has a pool.
    place: Place,
    /// SOL for one coin.
    price: f64,
    /// The SOL that is really there, for people who sell.
    money: f64,
    /// What the site counts as there beyond that when it works out the price.
    pretend: f64,
}

impl<'a> Market<'a> {
    /// From the coins there, the lamports its price counts and those really there. None when no price
    /// comes of them.
    fn of((site, at): (&'a str, Key), place: Place, mint: &Mint, coins: u64, counted: i128, money: u64) -> Option<Self> {
        let coins = units(coins.into(), mint);
        let (counted, money) = (counted as f64 / LAMPORTS, money as f64 / LAMPORTS);
        // No coins, no money or less than none: a division by nothing, or a price of zero.
        let price = Some(counted / coins).filter(|price| READABLE.contains(price))?;
        Some(Market { site, at, place, price, money, pretend: counted - money })
    }
}

/// Coins as people count them.
fn units(amount: i128, mint: &Mint) -> f64 {
    amount as f64 / 10f64.powi(mint.decimals.into())
}

/// Why no price of a coin with these rules can be told.
fn unclear(mint: &Mint) -> Option<&'static str> {
    // One coin on a wallet's screen may not be what the pool counts as one.
    if mint.rules.iter().any(|r| matches!(r, Rule::Interest { .. } | Rule::Shown { .. })) {
        return Some("coin_facts.price_amounts");
    }
    (mint.cut || mint.rules.iter().any(|r| matches!(r, Rule::NotRead(_)))).then_some("coin_facts.price_rule_unread")
}

/// The one with the most money: a price there is the hardest to push about.
fn deepest<'m, 'a>(markets: &'m [Market<'a>]) -> Option<&'m Market<'a>> {
    markets.iter().max_by(|a, b| a.money.total_cmp(&b.money))
}

impl Check<'_> {
    /// The pools of `site` that may trade the coin: its first one, and any that holds some of the largest
    /// accounts.
    pub(super) fn pools(&self, site: &LaunchSite, at: &Launch) -> Vec<Key> {
        let paid_with = match self.curve(site, at) {
            Read::Is(curve) => curve.paid_with,
            _ => None,
        };
        let mut pools: Vec<Key> = at.pool(site, &self.address, paid_with).into_iter().collect();
        for (account, _) in self.largest() {
            if let Read::Is((_, owner, _)) = self.holding(account) {
                if !pools.contains(&owner) && matches!(self.pool(site, &owner), Read::Is(_)) {
                    pools.push(owner);
                }
            }
        }
        pools
    }

    /// Every place it trades that could be read, and whether one was there that could not.
    fn markets(&self, mint: &Mint) -> (Vec<Market<'_>>, bool) {
        let mut markets = Vec::new();
        let mut unread = false;
        for (site, at) in self.sites() {
            match self.curve(site, at) {
                Read::Is(sale) if !sale.over && sale.paid_with.is_none_or(|with| with == *program::SOL) => {
                    let holds = self.coins_of(&at.curve).unwrap_or_default();
                    // What lies there, which is not what it counts with. Not read yet, or not at all: the ratio of a trade alone is told.
                    let there = match self.holding(&holds) {
                        Read::Is((_, _, there)) => there,
                        _ => sale.coins,
                    };
                    let more = (units(i128::from(sale.coins) - i128::from(there), mint), (i128::from(sale.counted) - i128::from(sale.money)) as f64 / LAMPORTS);
                    let place = Place { coins: written(&holds), sol: written(&at.curve), itself: true, more };
                    markets.extend(Market::of((&site.name, at.curve), place, mint, sale.coins, sale.counted.into(), sale.money));
                }
                Read::Is(_) | Read::Not => {}
                Read::Unknown => unread = true,
            }
            let name = self.known.pools.iter().find(|p| p.program == Some(site.pool_program)).map_or(&site.name, |p| &p.name);
            for address in self.pools(site, at) {
                let pool = match self.pool(site, &address) {
                    Read::Is(pool) => pool,
                    Read::Not => continue,
                    Read::Unknown => {
                        unread = true;
                        continue;
                    }
                };
                match (self.holding(&pool.vault), self.holding(&pool.money)) {
                    // Each is the pool's own account, of the right coin: a pool against anything but SOL ends here.
                    (Read::Is((coin, one, coins)), Read::Is((sol, other, held))) if coin == self.address && sol == *program::SOL && one == address && other == address => {
                        // Fees that wait there to be collected are nobody's who sells.
                        let money = held.saturating_sub(pool.fees);
                        let counted = i128::from(held).checked_add(pool.pretend);
                        let place = Place { coins: written(&pool.vault), sol: written(&pool.money), itself: false, more: (0.0, pool.pretend as f64 / LAMPORTS) };
                        markets.extend(counted.and_then(|counted| Market::of((name, address), place, mint, coins, counted, money)));
                    }
                    (Read::Unknown, _) | (_, Read::Unknown) => unread = true,
                    _ => {}
                }
            }
        }
        (markets, unread)
    }

    /// What one SOL is worth in US dollars, by the pool the data file names.
    fn sol_in_dollars(&self) -> Option<f64> {
        let pool = self.known.price.dollars.as_ref()?;
        let (Read::Is((sol, one, sols)), Read::Is((usdc, other, dollars))) = (self.holding(&pool.sol), self.holding(&pool.usdc)) else { return None };
        let dollars = dollars as f64 / USDC_UNITS;
        if sol != *program::SOL || usdc != *program::USDC || one != other || dollars < pool.least {
            return None;
        }
        Some(dollars / (sols as f64 / LAMPORTS)).filter(|worth| SOL_IN_DOLLARS.contains(worth))
    }

    /// Where the coins of `holder` lie. Every coin program has the one address for it that its name and the coin's give.
    /// None before the coin itself was read.
    pub(super) fn coins_of(&self, holder: &Key) -> Option<Key> {
        let Some(Seen::There(coin)) = self.seen.get(&self.address) else { return None };
        derived(&[holder, &coin.owner, &self.address], &program::HOLDINGS)
    }

    /// Where the coin's trades can be read. None for a coin whose price is not told either.
    pub fn trading(&self) -> Option<Trading> {
        let Some(What::Coin(mint)) = self.what() else { return None };
        if unclear(&mint).is_some() {
            return None;
        }
        let markets = self.markets(&mint).0;
        let best = deepest(&markets).filter(|best| best.money >= self.known.price.least_sol)?;
        Some(Trading {
            at: written(&best.at),
            place: best.place.clone(),
            // There SOL is what is bought, and dollars are what it is paid with.
            dollars: self.known.price.dollars.as_ref().map(|pool| Place { coins: written(&pool.sol), sol: written(&pool.usdc), itself: false, more: (0.0, 0.0) }),
            coins: units(mint.supply.into(), &mint),
        })
    }

    pub(super) fn price(&self, mint: &Mint) -> Answer {
        let none = |why: &str, with: &[(&str, &str)]| told("coin_facts.price_ask", Known::No, vec![say(why, with)], Vec::new());
        if let Some(why) = unclear(mint) {
            return none(why, &[]);
        }
        let (markets, unread) = self.markets(mint);
        let Some(best) = deepest(&markets) else {
            return none(if unread { "coin_facts.price_unread" } else { "coin_facts.price_unknown" }, &[]);
        };
        if best.money < self.known.price.least_sol {
            return none("coin_facts.price_too_little", &[("sol", &written_out(self.known.price.least_sol))]);
        }
        let dollars = self.sol_in_dollars();
        let (price, money) = (written_out(best.price), written_out(best.money));
        let mut means = vec![say("coin_facts.price_means", &[])];
        let mut answer = match (&self.known.price.dollars, dollars) {
            (Some(pool), Some(worth)) => {
                means.push(say("coin_facts.price_dollars_means", &[("pool", &pool.name)]));
                vec![
                    say("coin_facts.price_is_dollars", &[("sol", &price), ("dollars", &written_out(best.price * worth))]),
                    say("coin_facts.price_money_dollars", &[("sol", &money), ("dollars", &written_out(best.money * worth))]),
                ]
            }
            (asked, _) => {
                let mut answer = vec![say("coin_facts.price_is", &[("sol", &price)])];
                answer.extend(asked.as_ref().map(|_| say("coin_facts.price_no_dollars", &[])));
                answer.push(say("coin_facts.price_money", &[("sol", &money)]));
                answer
            }
        };
        if best.pretend >= 0.01 {
            answer.push(say("coin_facts.price_pretend", &[("site", best.site), ("sol", &written_out(best.pretend))]));
        }
        answer.push(match (best.place.itself, markets.len()) {
            (true, _) => say("coin_facts.price_from_sale", &[("site", best.site)]),
            (false, 1) => say("coin_facts.price_from_pool", &[("site", best.site)]),
            (false, count) => say("coin_facts.price_from_pools", &[("site", best.site), ("count", &count.to_string())]),
        });
        answer.push(say("coin_facts.price_look_up", &[]));
        // Beside the price itself, when somebody here earns from the coin.
        let after: Vec<Say> = self.disclosure().and_then(|d| d.by_price.as_deref()).map(|key| say(key, &[])).into_iter().collect();
        let gap = unread || (self.known.price.dollars.is_some() && dollars.is_none());
        let known = if gap { Known::Part } else { Known::All };
        Answer { look_up: Some(written(&best.at)), after, ..told("coin_facts.price_ask", known, answer, means) }
    }
}

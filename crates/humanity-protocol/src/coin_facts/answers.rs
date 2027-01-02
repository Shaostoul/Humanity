//! From a coin's accounts to the facts a person reads (`coin_facts.rs` tells what for).
//!
//! Every sentence is named by its key under `coin_facts` in data/i18n/en.json, and holds only what the
//! blockchain says. One that was not read says so ([`Known`]), and no answer depends on which coin is
//! asked about.

use super::accounts::{self, FeeRecord, FeeTo, Mint, Name, Receiver, Rule};
use super::{derived, has_key, key, written, Account, Answer, Check, Key, Known, Largest, LaunchSite, Layout, Report, Say, Seen};

/// How many of the largest accounts are told: as many as Solana gives. The words say so.
pub(super) const MOST_LARGEST: usize = 20;
/// The longest short name shown without quotation marks: as long as Metaplex allows one to be.
const LONGEST_TICKER: usize = 10;

/// The programs every coin may meet. Spelled out once, read once.
pub(super) mod program {
    use super::{key, Key};
    use std::sync::LazyLock;

    fn of(text: &str) -> Key {
        // A misspelled constant would make every coin unreadable; the tests read each of them.
        key(text).unwrap_or_default()
    }

    pub static SYSTEM: Key = [0; 32];
    pub static OLDER_COINS: LazyLock<Key> = LazyLock::new(|| of("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"));
    pub static NEWER_COINS: LazyLock<Key> = LazyLock::new(|| of("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb"));
    /// What gives every holder the one address its coins of a kind lie at.
    pub static HOLDINGS: LazyLock<Key> = LazyLock::new(|| of("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"));
    pub static METAPLEX: LazyLock<Key> = LazyLock::new(|| of("metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s"));
    /// SOL as a coin of its own, what most pools trade against.
    pub static SOL: LazyLock<Key> = LazyLock::new(|| of("So11111111111111111111111111111111111111112"));
    /// The coin meant to be worth a US dollar that dollar figures are worked out from.
    pub static USDC: LazyLock<Key> = LazyLock::new(|| of("EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v"));
}

pub(super) fn say(key: &str, with: &[(&str, &str)]) -> Say {
    Say { say: key.into(), with: with.iter().map(|(gap, value)| (gap.to_string(), value.to_string())).collect() }
}

/// An answer without a list.
pub(super) fn told(ask: &str, known: Known, answer: Vec<Say>, means: Vec<Say>) -> Answer {
    Answer { ask: say(ask, &[]), known, answer, rows: Vec::new(), look_up: None, after: Vec::new(), means }
}

/// What reading one thing came to.
pub(super) enum Read<T> {
    Is(T),
    /// There is no such thing.
    Not,
    /// Nobody can tell: Solana did not say, or what is there is not as it should be.
    Unknown,
}

/// What is at an address.
pub(super) enum What {
    Coin(Mint),
    /// An account that holds some of this coin.
    Holds(Key),
    /// A person's wallet, or an address nothing was put at yet.
    Wallet,
    Nothing,
    /// An account of this program, which is no coin.
    Other(Key),
}

/// The accounts a launch site keeps for one coin.
#[derive(Debug)]
pub(super) struct Launch {
    pub curve: Key,
    record: Key,
    /// The one holder of the coin's first pool.
    pool_holder: Key,
}

impl Launch {
    pub(super) fn of(site: &LaunchSite, coin: &Key) -> Option<Self> {
        let Layout::Pump = site.layout;
        Some(Launch {
            curve: derived(&[b"bonding-curve", coin], &site.launch_program)?,
            record: derived(&[b"sharing-config", coin], &site.fee_program)?,
            pool_holder: derived(&[b"pool-authority", coin], &site.launch_program)?,
        })
    }

    /// The coin's first pool, by what it is traded against.
    pub(super) fn pool(&self, site: &LaunchSite, coin: &Key, paid_with: Option<Key>) -> Option<Key> {
        let against = paid_with.unwrap_or(*program::SOL);
        derived(&[b"pool", &0u16.to_le_bytes(), &self.pool_holder, coin, &against], &site.pool_program)
    }
}

/// Where Metaplex keeps a coin's name.
pub(super) fn metaplex_address(coin: &Key) -> Option<Key> {
    derived(&[b"metadata", &*program::METAPLEX, coin], &program::METAPLEX)
}

impl Check<'_> {
    /// Every account the report is made from, as far as what is known by now tells. The coin first.
    pub(super) fn needs(&self) -> Vec<Key> {
        let coin = &self.address;
        let mut needs = vec![*coin];
        needs.extend(self.metaplex);
        // Read with the coin itself, not after it: one question to Solana less.
        for (site, at) in self.sites() {
            needs.extend([at.curve, at.record]);
            // What its first sale holds, as long as it lasts: how its trades are read (price.rs).
            if matches!(self.curve(site, at), Read::Is(sale) if !sale.over) {
                needs.extend(self.coins_of(&at.curve));
            }
            for address in self.pools(site, at) {
                needs.push(address);
                if let Read::Is(pool) = self.pool(site, &address) {
                    needs.extend([pool.vault, pool.money]);
                }
            }
            if let Read::Is(record) = self.record(site, at) {
                needs.extend(record.shares.iter().map(|(to, _)| *to));
            }
        }
        needs.extend(self.known.price.dollars.iter().flat_map(|pool| [pool.sol, pool.usdc]));
        for (account, _) in self.largest() {
            needs.push(*account);
            if let Read::Is((_, owner, _)) = self.holding(account) {
                needs.push(owner);
            }
        }
        needs
    }

    /// What the account at `address` says, read by `reading`. An account of any other program than
    /// `owner` is not the thing: anybody can put anything into an account of their own.
    fn read<T>(&self, address: &Key, owner: &Key, reading: impl Fn(&Account) -> Option<T>) -> Read<T> {
        match self.seen.get(address) {
            Some(Seen::There(account)) if account.owner == *owner => reading(account).map_or(Read::Unknown, Read::Is),
            Some(Seen::There(_) | Seen::Nothing) => Read::Not,
            Some(Seen::NotRead) | None => Read::Unknown,
        }
    }

    pub(super) fn curve(&self, site: &LaunchSite, at: &Launch) -> Read<accounts::Curve> {
        self.read(&at.curve, &site.launch_program, |a| accounts::curve(&a.data))
    }

    fn record(&self, site: &LaunchSite, at: &Launch) -> Read<FeeRecord> {
        self.read(&at.record, &site.fee_program, |a| accounts::fee_record(&self.address, &a.data))
    }

    pub(super) fn pool(&self, site: &LaunchSite, at: &Key) -> Read<accounts::Pool> {
        self.read(at, &site.pool_program, |a| accounts::pool(&self.address, &a.data))
    }

    /// The coin, owner and amount of an account that holds some of a coin.
    pub(super) fn holding(&self, account: &Key) -> Read<(Key, Key, u64)> {
        let reading = |a: &Account| accounts::holding(&a.data, a.size);
        match self.read(account, &program::NEWER_COINS, reading) {
            Read::Not => self.read(account, &program::OLDER_COINS, reading),
            got => got,
        }
    }

    /// None when Solana did not say what is there.
    pub(super) fn what(&self) -> Option<What> {
        let account = match self.seen.get(&self.address)? {
            Seen::There(account) => account,
            Seen::Nothing => return Some(What::Nothing),
            Seen::NotRead => return None,
        };
        let coins = account.owner == *program::OLDER_COINS || account.owner == *program::NEWER_COINS;
        if account.owner == program::SYSTEM {
            return Some(What::Wallet);
        }
        let newer = account.owner == *program::NEWER_COINS;
        let coin = accounts::mint(&self.address, &account.data, account.size).filter(|_| coins && (newer || account.size == 82));
        Some(match (coin, accounts::holding(&account.data, account.size).filter(|_| coins)) {
            (Some(coin), _) => What::Coin(coin),
            (None, Some((coin, ..))) => What::Holds(coin),
            (None, None) => What::Other(account.owner),
        })
    }

    /// What is known, as sentences, with Solana asked at `read_at` (milliseconds since 1970). None when
    /// it did not even say what is at the address.
    pub fn report(&self, read_at: u64) -> Option<Report> {
        let address = written(&self.address);
        let (mut instead, mut ticker) = (None, None);
        let answers = match self.what()? {
            What::Coin(mint) => {
                ticker = self.ticker(&mint);
                vec![
                    self.name(&mint),
                    more(&mint),
                    freeze(&mint),
                    self.change(&mint),
                    special_rules(&mint),
                    self.fee(),
                    supply(&mint),
                    self.accounts(&mint),
                    self.price(&mint),
                ]
            }
            other => {
                let answer = match other {
                    What::Holds(coin) => {
                        instead = Some(written(&coin));
                        say("coin_facts.what_holds", &[("address", &written(&coin))])
                    }
                    What::Wallet => say("coin_facts.what_wallet", &[]),
                    What::Nothing => say("coin_facts.what_nothing", &[]),
                    What::Other(program) => say("coin_facts.what_other", &[("address", &written(&program))]),
                    What::Coin(_) => say("coin_facts.what_nothing", &[]), // answered above
                };
                vec![told("coin_facts.what_ask", Known::All, vec![answer], vec![say("coin_facts.what_means", &[])])]
            }
        };
        let notice = self.disclosure().map(|d| say(&d.notice, &[]));
        let whole = self.largest != Largest::NotRead && self.wants().is_empty() && !self.seen.values().any(|s| *s == Seen::NotRead);
        Some(Report { address, ticker, answers, read_at, notice, instead, whole })
    }

    /// The names the coin has, and whether one is kept where this page cannot look.
    fn names(&self, mint: &Mint) -> (Vec<Name>, bool) {
        let mut names = Vec::new();
        let mut unread = mint.cut;
        for rule in &mint.rules {
            match rule {
                Rule::Name(n) => names.push(Name { changer: n.changer, name: n.name.clone(), symbol: n.symbol.clone() }),
                Rule::NotRead(19) => unread = true,
                Rule::NameAt { at: Some(at), .. } if *at != self.address && Some(*at) != self.metaplex => unread = true,
                _ => {}
            }
        }
        match self.metaplex.map(|at| self.read(&at, &program::METAPLEX, |a| accounts::metaplex(&self.address, &a.data))) {
            Some(Read::Is(name)) => names.push(name),
            Some(Read::Not) => {}
            Some(Read::Unknown) | None => unread = true,
        }
        (names, unread)
    }

    /// "$" and the coin's short name. One short word stands as it is. Anything else could read as words of
    /// this app's own, so it is quoted, as the name is. None when it has none, or two that differ.
    fn ticker(&self, mint: &Mint) -> Option<String> {
        let (names, _) = self.names(mint);
        // Some makers write the "$" themselves.
        let mut short = names.iter().map(|n| n.symbol.trim_start_matches(['$', ' '])).filter(|s| !s.is_empty());
        let first = short.next()?;
        if short.any(|other| other != first) {
            return None;
        }
        let one_word = first.chars().count() <= LONGEST_TICKER && first.chars().all(char::is_alphanumeric);
        Some(if one_word { format!("${first}") } else { format!("\"${first}\"") })
    }

    fn name(&self, mint: &Mint) -> Answer {
        let (names, unread) = self.names(mint);
        let mut answer: Vec<Say> = Vec::new();
        for n in &names {
            let line = match (n.name.is_empty(), n.symbol.is_empty()) {
                (false, false) => say("coin_facts.name_is", &[("name", &n.name), ("symbol", &n.symbol)]),
                (false, true) => say("coin_facts.name_only", &[("name", &n.name)]),
                (true, false) => say("coin_facts.name_only", &[("name", &n.symbol)]),
                (true, true) => say("coin_facts.name_blank", &[]),
            };
            // A coin can carry its name in two places. Told twice only when they differ.
            if !answer.contains(&line) {
                answer.push(line);
            }
        }
        let known = match (answer.is_empty(), unread) {
            (_, false) => Known::All,
            (false, true) => Known::Part,
            (true, true) => Known::No,
        };
        if unread {
            answer.push(say("coin_facts.name_unread", &[]));
        } else if answer.is_empty() {
            answer.push(say("coin_facts.name_none", &[]));
        }
        told("coin_facts.name_ask", known, answer, vec![say("coin_facts.name_means", &[])])
    }

    /// Whether the name and picture can be changed: by whoever may change a name, and by whoever may
    /// point the coin at another.
    fn change(&self, mint: &Mint) -> Answer {
        let (names, unread) = self.names(mint);
        let mut answer: Vec<Say> = Vec::new();
        let mut one = |line: Say| {
            if !answer.contains(&line) {
                answer.push(line);
            }
        };
        let mut pointer_unread = false;
        for rule in &mint.rules {
            match rule {
                Rule::NameAt { changer: Some(who), .. } => one(say("coin_facts.change_points", &[("address", &written(who))])),
                Rule::NotRead(18) => pointer_unread = true,
                _ => {}
            }
        }
        for who in names.iter().filter_map(|n| n.changer) {
            one(say("coin_facts.change_yes", &[("address", &written(&who))]));
        }
        let unread = unread || pointer_unread;
        let yes = !answer.is_empty();
        let known = match (yes, unread) {
            (_, false) => Known::All,
            (true, true) => Known::Part,
            (false, true) => Known::No,
        };
        let means = if yes {
            "coin_facts.change_yes_means"
        } else if unread {
            answer.push(say("coin_facts.change_unread", &[]));
            "coin_facts.change_unread_means"
        } else if !names.is_empty() {
            answer.push(say("coin_facts.change_no", &[]));
            "coin_facts.change_no_means"
        } else if let Some(maker) = &mint.maker {
            // Metaplex lets whoever can make more of a coin give it a name.
            answer.push(say("coin_facts.change_first", &[("address", &written(maker))]));
            "coin_facts.change_yes_means"
        } else {
            answer.push(say("coin_facts.change_none", &[]));
            "coin_facts.change_none_means"
        };
        told("coin_facts.change_ask", known, answer, vec![say(means, &[])])
    }

    /// Who gets the creator fee, and who can change that: from the launch site the coin was started
    /// on, when it is one whose records are known.
    fn fee(&self) -> Answer {
        let mut unread = None;
        for (site, at) in self.sites() {
            match self.curve(site, at) {
                Read::Is(curve) => return self.fee_at(site, at, curve),
                Read::Not => {}
                Read::Unknown => unread = Some(site),
            }
        }
        let answer = match unread {
            Some(site) => say("coin_facts.fee_unread", &[("site", &site.name)]),
            None => {
                let sites: Vec<&str> = self.known.launch_sites.iter().map(|s| s.name.as_str()).collect();
                say("coin_facts.fee_elsewhere", &[("sites", &sites.join(", "))])
            }
        };
        told("coin_facts.fee_ask", Known::No, vec![answer], vec![say("coin_facts.fee_what", &[])])
    }

    fn fee_at(&self, site: &LaunchSite, at: &Launch, curve: accounts::Curve) -> Answer {
        let name = [("site", site.name.as_str())];
        let fee = |known, answer| told("coin_facts.fee_ask", known, answer, vec![say("coin_facts.fee_means", &name), say("coin_facts.fee_named", &[])]);
        let unread = || fee(Known::No, vec![say("coin_facts.fee_unread", &name)]);
        // Once the first sale is over the coin's pool says who is paid. Until there is one, the sale does.
        let pool = at.pool(site, &self.address, curve.paid_with).map_or(Read::Unknown, |pool| self.pool(site, &pool));
        let FeeTo { creator, traders, holders } = match (curve.over, pool) {
            (true, Read::Is(pool)) => pool.fee,
            (true, Read::Unknown) => return unread(),
            _ => curve.fee,
        };
        if holders {
            // Pump.fun's published notes: a coin made or turned into one of these stays one.
            return fee(Known::All, vec![say("coin_facts.fee_holders", &name), say("coin_facts.fee_holders_fixed", &name)]);
        }
        if traders {
            return fee(Known::Part, vec![say("coin_facts.fee_traders", &name), say("coin_facts.fee_change_unread", &[])]);
        }
        let site_can = say("coin_facts.fee_site_can", &name);
        let Some(creator) = creator else {
            return fee(Known::All, vec![say("coin_facts.fee_nobody", &name), say("coin_facts.fee_site_can_name", &name)]);
        };
        if creator != at.record {
            let to = written(&creator);
            return fee(Known::All, vec![say("coin_facts.fee_creator", &[("address", &to), name[0]]), site_can]);
        }
        let Read::Is(record) = self.record(site, at) else { return unread() };
        let mut known = Known::All;
        let rows: Vec<Say> = record.shares.iter()
            .map(|(to, share)| {
                let (row, sure) = self.receiver(site, to, *share);
                if !sure {
                    known = Known::Part;
                }
                row
            })
            .collect();
        let to = if rows.is_empty() { say("coin_facts.fee_nobody", &name) } else { say("coin_facts.fee_goes_to", &[]) };
        let mut after = Vec::new();
        if record.paused {
            after.push(say("coin_facts.fee_paused", &[]));
        }
        after.push(match record.given_up {
            true => say("coin_facts.fee_maker_cannot", &[]),
            false => say("coin_facts.fee_maker_can", &[("address", &written(&record.maker))]),
        });
        after.push(site_can);
        Answer { rows, after, ..fee(known, vec![to]) }
    }

    /// One receiver of the fee, and whether it could be told what it is.
    fn receiver(&self, site: &LaunchSite, to: &Key, share: u16) -> (Say, bool) {
        let share = hundredths(share.into());
        let address = written(to);
        match self.read(to, &site.fee_program, |a| accounts::receiver(&a.data)) {
            Read::Is(Receiver::Social { site: number, id }) => match site.platforms.get(&number.to_string()) {
                Some(platform) => (say("coin_facts.fee_to_social", &[("percent", &share), ("platform", platform), ("id", &id)]), true),
                None => {
                    let number = number.to_string();
                    (say("coin_facts.fee_to_social_unknown", &[("percent", &share), ("number", &number), ("id", &id)]), false)
                }
            },
            Read::Is(Receiver::Donations) => (say("coin_facts.fee_to_donations", &[("percent", &share), ("address", &address)]), true),
            Read::Not => (say("coin_facts.fee_to_address", &[("percent", &share), ("address", &address)]), true),
            Read::Unknown => (say("coin_facts.fee_to_unread", &[("percent", &share), ("address", &address)]), false),
        }
    }

    /// Which accounts hold the most, or, when nobody would tell, what the coin's own launch site and pool
    /// hold. Accounts and not people: one person can have many.
    fn accounts(&self, mint: &Mint) -> Answer {
        let whole = u128::from(mint.supply);
        let mut rows: Vec<Say> = Vec::new();
        let mut sure = true;
        for (account, amount) in self.largest().iter().filter(|(_, amount)| *amount > 0) {
            let (row, known) = self.holder(account, &part_of(u128::from(*amount), whole));
            sure &= known;
            rows.push(row);
        }
        let mut answer = vec![match &self.largest {
            Largest::Are(_) if rows.is_empty() => say("coin_facts.largest_none", &[]),
            Largest::Are(_) => say("coin_facts.largest_are", &[]),
            Largest::NotOffered => say("coin_facts.largest_not_offered", &[]),
            Largest::NotRead => say("coin_facts.largest_unread", &[]),
        }];
        if !matches!(self.largest, Largest::Are(_)) {
            sure = false;
            rows = self.launch_holds(whole);
            if !rows.is_empty() {
                answer.push(say("coin_facts.largest_some", &[]));
            }
        }
        let known = match (sure, rows.is_empty()) {
            (true, _) => Known::All,
            (false, false) => Known::Part,
            (false, true) => Known::No,
        };
        Answer { rows, ..told("coin_facts.largest_ask", known, answer, vec![say("coin_facts.largest_means", &[])]) }
    }

    /// One of the largest accounts, and whether it could be told whose it is.
    fn holder(&self, account: &Key, percent: &str) -> (Say, bool) {
        let owner = match self.holding(account) {
            Read::Is((coin, owner, _)) if coin == self.address => owner,
            _ => return (say("coin_facts.held_unread", &[("percent", percent), ("address", &written(account))]), false),
        };
        if let Some((site, _)) = self.sites().find(|(_, at)| at.curve == owner) {
            return (say("coin_facts.held_sale", &[("percent", percent), ("site", &site.name)]), true);
        }
        let address = written(&owner);
        let belongs_to = match self.seen.get(&owner) {
            Some(Seen::There(a)) => Some(a.owner),
            Some(Seen::Nothing) => None,
            Some(Seen::NotRead) | None => {
                return (say("coin_facts.held_unread", &[("percent", percent), ("address", &address)]), false);
            }
        };
        if let Some(pool) = self.known.pools.iter().find(|p| p.holder == Some(owner) || (p.program.is_some() && p.program == belongs_to)) {
            return (say("coin_facts.held_pool", &[("percent", percent), ("pool", &pool.name)]), true);
        }
        // A wallet has a private key. Whatever has none is moved by a program.
        let wallet = has_key(&owner) && belongs_to.is_none_or(|program| program == program::SYSTEM);
        let row = if wallet { "coin_facts.held_wallet" } else { "coin_facts.held_program" };
        (say(row, &[("percent", percent), ("address", &address)]), true)
    }

    /// What the launch site's sale and the coin's first pool hold, read without the list of the largest.
    fn launch_holds(&self, whole: u128) -> Vec<Say> {
        let mut rows = Vec::new();
        for (site, at) in self.sites() {
            let Read::Is(curve) = self.curve(site, at) else { continue };
            if !curve.over {
                let percent = part_of(curve.left.into(), whole);
                rows.push(say("coin_facts.held_sale", &[("percent", &percent), ("site", &site.name)]));
            }
            let Some(pool) = at.pool(site, &self.address, curve.paid_with) else { continue };
            let Read::Is(pool) = self.pool(site, &pool) else { continue };
            if let Read::Is((coin, _, amount)) = self.holding(&pool.vault) {
                let name = self.known.pools.iter().find(|p| p.program == Some(site.pool_program)).map_or(&site.name, |p| &p.name);
                if coin == self.address {
                    rows.push(say("coin_facts.held_pool", &[("percent", &part_of(amount.into(), whole)), ("pool", name)]));
                }
            }
        }
        rows
    }
}

fn more(mint: &Mint) -> Answer {
    let (answer, means) = match &mint.maker {
        Some(who) => (say("coin_facts.more_yes", &[("address", &written(who))]), "coin_facts.more_yes_means"),
        None => (say("coin_facts.more_no", &[]), "coin_facts.more_no_means"),
    };
    told("coin_facts.more_ask", Known::All, vec![answer], vec![say(means, &[])])
}

fn freeze(mint: &Mint) -> Answer {
    let (answer, means) = match &mint.freezer {
        Some(who) => (say("coin_facts.freeze_yes", &[("address", &written(who))]), "coin_facts.freeze_yes_means"),
        None => (say("coin_facts.freeze_no", &[]), "coin_facts.freeze_no_means"),
    };
    told("coin_facts.freeze_ask", Known::All, vec![answer], vec![say(means, &[])])
}

/// The rules beside the name's, which have a question of their own.
fn special_rules(mint: &Mint) -> Answer {
    let rows: Vec<Say> = mint.rules.iter().flat_map(|rule| rule_rows(rule, mint)).collect();
    let unread = mint.cut || mint.rules.iter().any(|r| matches!(r, Rule::NotRead(_)));
    let cut = mint.cut.then(|| say("coin_facts.rules_cut", &[]));
    let (answer, after) = match (rows.is_empty(), cut) {
        (false, cut) => (say("coin_facts.rules_yes", &[]), Vec::from_iter(cut)),
        (true, Some(cut)) => (cut, Vec::new()),
        (true, None) => (say("coin_facts.rules_no", &[]), Vec::new()),
    };
    let known = match (unread, rows.is_empty()) {
        (false, _) => Known::All,
        (true, false) => Known::Part,
        (true, true) => Known::No,
    };
    let means = if rows.is_empty() && !mint.cut { "coin_facts.rules_no_means" } else { "coin_facts.rules_yes_means" };
    Answer { rows, after, ..told("coin_facts.rules_ask", known, vec![answer], vec![say(means, &[])]) }
}

/// What one rule lets whom do, a sentence or two.
fn rule_rows(rule: &Rule, mint: &Mint) -> Vec<Say> {
    // Whoever holds a right, or that nobody does.
    let held = |yes: &str, no: &str, who: &Option<Key>| match who {
        Some(who) => say(yes, &[("address", &written(who))]),
        None => say(no, &[]),
    };
    match rule {
        Rule::Fee { changer, before, now } => {
            let percent = hundredths(now.1.into());
            let mut rows = vec![if now.1 == 0 {
                say("coin_facts.rule_fee_zero", &[])
            } else {
                say("coin_facts.rule_fee", &[("percent", &percent), ("most", &amount(now.0, mint.decimals))])
            }];
            if before != now {
                let (most, before) = (amount(before.0, mint.decimals), hundredths(before.1.into()));
                rows.push(say("coin_facts.rule_fee_before", &[("percent", &before), ("most", &most)]));
            }
            rows.push(held("coin_facts.rule_fee_change", "coin_facts.rule_fee_fixed", changer));
            rows
        }
        Rule::Closer(who) => vec![held("coin_facts.rule_close", "coin_facts.rule_close_nobody", who)],
        Rule::HiddenAmounts => vec![say("coin_facts.rule_hidden_amounts", &[])],
        Rule::HiddenFees => vec![say("coin_facts.rule_hidden_fees", &[])],
        Rule::HiddenSupply => vec![say("coin_facts.rule_hidden_supply", &[])],
        // Whoever can freeze also says how new accounts start.
        Rule::NewHolders { frozen: true } => vec![held("coin_facts.rule_new_frozen", "coin_facts.rule_new_frozen_nobody", &mint.freezer)],
        Rule::NewHolders { frozen: false } => vec![held("coin_facts.rule_new_open", "coin_facts.rule_new_open_nobody", &mint.freezer)],
        Rule::Stuck => vec![say("coin_facts.rule_stuck", &[])],
        Rule::Interest { changer, rate } => vec![
            say("coin_facts.rule_interest", &[("percent", &hundredths((*rate).into()))]),
            held("coin_facts.rule_shown_change", "coin_facts.rule_shown_fixed", changer),
        ],
        Rule::Taker(who) => vec![held("coin_facts.rule_take", "coin_facts.rule_take_nobody", who)],
        Rule::Hook { changer, program } => vec![
            held("coin_facts.rule_hook", "coin_facts.rule_hook_none", program),
            held("coin_facts.rule_hook_change", "coin_facts.rule_hook_fixed", changer),
        ],
        // Under the question about the name.
        Rule::NameAt { .. } | Rule::Name(_) => Vec::new(),
        Rule::Group => vec![say("coin_facts.rule_group", &[])],
        Rule::Shown { changer, times, next } => {
            let mut rows = vec![say("coin_facts.rule_shown", &[("times", &number(*times))])];
            if next != times {
                rows.push(say("coin_facts.rule_shown_next", &[("times", &number(*next))]));
            }
            rows.push(held("coin_facts.rule_shown_change", "coin_facts.rule_shown_fixed", changer));
            rows
        }
        Rule::Stopper { holder, stopped } => {
            let stopped = stopped.then(|| say("coin_facts.rule_stopped", &[]));
            stopped.into_iter().chain([held("coin_facts.rule_stop", "coin_facts.rule_stop_nobody", holder)]).collect()
        }
        Rule::BurnGuard(who) => vec![held("coin_facts.rule_burn", "coin_facts.rule_burn_nobody", who)],
        Rule::NotRead(number) => vec![say("coin_facts.rule_unknown", &[("number", &number.to_string())])],
    }
}

fn supply(mint: &Mint) -> Answer {
    let hidden = mint.cut || mint.rules.iter().any(|r| matches!(r, Rule::HiddenSupply | Rule::NotRead(24)));
    let mut answer = vec![say("coin_facts.supply_is", &[("amount", &amount(mint.supply, mint.decimals))])];
    if hidden {
        answer.push(say("coin_facts.supply_hidden", &[]));
    }
    let known = if hidden { Known::Part } else { Known::All };
    told("coin_facts.supply_ask", known, answer, vec![say("coin_facts.supply_means", &[])])
}

/// So many hundredths, written: 3333 is 33.33, 50 is 0.5.
pub(super) fn hundredths(n: i64) -> String {
    let (sign, n) = (if n < 0 { "-" } else { "" }, n.unsigned_abs());
    let text = format!("{sign}{}.{:02}", n / 100, n % 100);
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// `part` of `whole` in percent, rounded down to a hundredth; a smaller part is still not nothing.
pub(super) fn part_of(part: u128, whole: u128) -> String {
    match (part * 10_000).checked_div(whole) {
        None => "?".into(),
        Some(0) if part > 0 => "<0.01".into(),
        Some(n) => hundredths(i64::try_from(n).unwrap_or(i64::MAX)),
    }
}

/// An amount as people count it: `units` with the point `decimals` places in, and commas.
pub(super) fn amount(units: u64, decimals: u8) -> String {
    let places = usize::from(decimals);
    let digits = format!("{units:0>width$}", width = places + 1);
    let (whole, rest) = digits.split_at(digits.len() - places);
    let mut text = String::new();
    for (i, digit) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            text.push(',');
        }
        text.push(digit);
    }
    let rest = rest.trim_end_matches('0');
    if rest.is_empty() { text } else { format!("{text}.{rest}") }
}

/// A number a stranger chose: a very large or very small one the short way.
pub(super) fn number(n: f64) -> String {
    let size = n.abs();
    if size != 0.0 && !(1e-6..1e15).contains(&size) { format!("{n:e}") } else { n.to_string() }
}

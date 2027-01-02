//! The coin checker's reading, on saved accounts and on invented ones; nothing here asks the network.
//!
//! The saved ones (tests/fixtures/coins/) are what Solana answered on the days they name about five live coins.
//! Every dangerous rule has an invented coin of its own beside them, made by [`Coin`]. Each sentence is
//! checked as a person reads it, with the words of data/i18n/en.json filled in. Seen red 2026-12-22: each of 39
//! parts of the reading, every rule's own number among them, switched off by itself.

use super::answers::{amount, hundredths, number, part_of, program};
use super::price::written_out;
use super::*;
use base64::Engine;
use serde_json::Value;

/// The time of the reading in every report made here.
const THEN: u64 = 1_798_000_000_000;

/// The data file as it ships.
const SHIPPED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/coins/known_programs.json"));

fn known() -> KnownPrograms {
    KnownPrograms::parse(SHIPPED).expect("the shipped data file parses")
}

/// One answer as it is read: its words, its rows and its meaning, each a line.
struct Told(Report);

impl Told {
    fn words(say: &Say) -> String {
        static WORDS: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| {
            let en = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/i18n/en.json"));
            serde_json::from_str::<Value>(en).expect("en.json parses")["coin_facts"].take()
        });
        let key = say.say.strip_prefix("coin_facts.").unwrap_or_else(|| panic!("{} is not one of the checker's sentences", say.say));
        let mut words = WORDS[key].as_str().unwrap_or_else(|| panic!("no words for {}", say.say)).to_string();
        for (gap, value) in &say.with {
            let gap = format!("{{{{{gap}}}}}");
            assert!(words.contains(&gap), "{} has no gap {gap}", say.say);
            words = words.replace(&gap, value);
        }
        // The one the app fills by itself, with when Solana was asked.
        words = words.replace("{{time}}", "10:00");
        assert!(!words.contains("{{"), "a gap of {} was left open: {words}", say.say);
        words
    }

    fn part(&self, ask: &str) -> &Answer {
        self.0.answers.iter().find(|a| a.ask.say == format!("coin_facts.{ask}_ask")).unwrap_or_else(|| panic!("no question {ask}"))
    }

    fn known(&self, ask: &str) -> Known {
        self.part(ask).known
    }

    /// The answer with its list, without what they mean.
    fn answer(&self, ask: &str) -> Vec<String> {
        let part = self.part(ask);
        let looked_up = part.look_up.iter().cloned();
        part.answer.iter().chain(&part.rows).map(Self::words).chain(looked_up).chain(part.after.iter().map(Self::words)).collect()
    }

    /// Every line, as a person reads it from the top.
    fn all(&self) -> Vec<String> {
        self.0.answers.iter()
            .flat_map(|a| {
                let known = match a.known {
                    Known::All => "",
                    Known::Part => " [partly known]",
                    Known::No => " [not known]",
                };
                let rows = a.rows.iter().map(|r| format!("- {}", Self::words(r)));
                let ask = [format!("{}{known}", Self::words(&a.ask))];
                ask.into_iter().chain(a.answer.iter().map(Self::words)).chain(rows).chain(a.look_up.clone()).chain(a.after.iter().map(Self::words)).chain(a.means.iter().map(|m| format!("({})", Self::words(m)))).collect::<Vec<_>>()
            })
            .collect()
    }
}

/// Every account a check may ask for, as Solana would answer it.
#[derive(Clone, Default)]
struct Chain {
    address: Key,
    accounts: HashMap<Key, Account>,
    /// Accounts Solana does not answer for.
    silent: Vec<Key>,
    largest: Largest,
}

impl Chain {
    fn saved(name: &str) -> Self {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("tests/fixtures/coins").join(name);
        let saved: Value = serde_json::from_str(&std::fs::read_to_string(&path).expect("the saved coin is there")).expect("it parses");
        let address = |v: &Value| key(v.as_str().unwrap_or_default()).expect("an address");
        let accounts = saved["accounts"].as_object().expect("accounts").iter()
            .filter(|(_, a)| !a.is_null())
            .map(|(at, a)| {
                let data = base64::engine::general_purpose::STANDARD.decode(a["data"].as_str().unwrap_or_default()).expect("base64");
                (key(at).expect("an address"), Account { owner: address(&a["owner"]), data, size: a["space"].as_u64().expect("a size") })
            })
            .collect();
        Chain { address: address(&saved["address"]), accounts, ..Default::default() }
    }

    fn put(&mut self, at: Key, owner: Key, data: Vec<u8>) {
        let size = data.len() as u64;
        self.accounts.insert(at, Account { owner, data, size });
    }

    /// Check the coin as the server does: ask, be told, and ask again.
    fn told(&self) -> Told {
        self.asked().0.expect("a report")
    }

    fn asked(&self) -> (Option<Told>, usize) {
        let known = known();
        let mut check = Check::new(&known, self.address);
        check.give_largest(self.largest.clone());
        let mut rounds = 0;
        loop {
            let wants = check.wants();
            if wants.is_empty() {
                return (check.report(THEN).map(Told), rounds);
            }
            rounds += 1;
            let most = if matches!(self.largest, Largest::Are(_)) { 4 } else { 2 };
            assert!(rounds <= most, "still wants {:?}", wants.iter().map(written).collect::<Vec<_>>());
            for at in wants {
                let seen = if self.silent.contains(&at) {
                    Seen::NotRead
                } else {
                    self.accounts.get(&at).map_or(Seen::Nothing, |a| Seen::There(a.clone()))
                };
                check.give(at, seen);
            }
        }
    }
}

/// An invented coin of the newer program, with what a test gives it.
struct Coin {
    maker: Option<Key>,
    freezer: Option<Key>,
    supply: u64,
    rules: Vec<u8>,
}

const COIN: Key = [7; 32];

/// A made-up person's address, told apart by `n`. On the curve, as a wallet is.
fn person(n: u8) -> Key {
    (0..=255u8).map(|i| { let mut k = [n; 32]; k[0] = i; k }).find(has_key).expect("half of all numbers are points")
}

impl Coin {
    fn new() -> Self {
        Coin { maker: None, freezer: None, supply: 1_000_000, rules: Vec::new() }
    }

    fn rule(mut self, number: u16, contents: &[u8]) -> Self {
        self.rules.extend(number.to_le_bytes());
        self.rules.extend(u16::try_from(contents.len()).expect("short").to_le_bytes());
        self.rules.extend(contents);
        self
    }

    fn bytes(&self) -> Vec<u8> {
        let maybe = |who: Option<Key>| [u32::from(who.is_some()).to_le_bytes().to_vec(), who.unwrap_or_default().to_vec()].concat();
        let mut data = maybe(self.maker);
        data.extend(self.supply.to_le_bytes());
        data.extend([2, 1]); // two places, set up
        data.extend(maybe(self.freezer));
        if !self.rules.is_empty() {
            data.resize(165, 0);
            data.push(1);
            data.extend(&self.rules);
        }
        data
    }

    fn chain(&self) -> Chain {
        let mut chain = Chain { address: COIN, ..Default::default() };
        chain.put(COIN, *program::NEWER_COINS, self.bytes());
        chain
    }

    fn told(&self) -> Told {
        self.chain().told()
    }
}

/// A coin started at Pump.fun, its sale over or not, paying its creator fee to `creator`.
fn started_at_pump(over: bool, creator: Key) -> Chain {
    let mut chain = Coin::new().chain();
    let (site, at) = pump();
    let mut curve = vec![23, 183, 248, 55, 96, 216, 172, 96];
    curve.extend([0u64, 0, 250_000, 0, 1_000_000].iter().flat_map(|n| n.to_le_bytes()));
    curve.push(over.into());
    curve.extend(creator);
    curve.resize(151, 0);
    chain.put(at.0, site.launch_program, curve);
    chain
}

/// Pump.fun's row in the data file, and its accounts for [`COIN`]: sale, fee record, first pool.
fn pump() -> (LaunchSite, (Key, Key, Key)) {
    let site = known().launch_sites.remove(0);
    let sale = derived(&[b"bonding-curve", &COIN], &site.launch_program).expect("an address");
    let record = derived(&[b"sharing-config", &COIN], &site.fee_program).expect("an address");
    let holder = derived(&[b"pool-authority", &COIN], &site.launch_program).expect("an address");
    let pool = derived(&[b"pool", &[0, 0], &holder, &COIN, &*program::SOL], &site.pool_program).expect("an address");
    (site, (sale, record, pool))
}

fn fee_record(paused: bool, given_up: bool, shares: &[(Key, u16)]) -> Vec<u8> {
    let mut data = vec![216, 74, 9, 0, 56, 140, 93, 75, 255, 2, u8::from(!paused)];
    data.extend(COIN);
    data.extend(person(9));
    data.push(given_up.into());
    data.extend((shares.len() as u32).to_le_bytes());
    for (to, share) in shares {
        data.extend(to);
        data.extend(share.to_le_bytes());
    }
    data.resize(1024, 0);
    data
}

fn social(site: u8, id: &str) -> Vec<u8> {
    let mut data = vec![139, 96, 53, 17, 42, 169, 206, 150, 255, 1];
    data.extend((id.len() as u32).to_le_bytes());
    data.extend(id.as_bytes());
    data.push(site);
    data.resize(179, 0);
    data
}

/// An account that holds `amount` of [`COIN`] for `owner`.
fn holds(owner: Key, amount: u64) -> Vec<u8> {
    let mut data = [COIN.to_vec(), owner.to_vec(), amount.to_le_bytes().to_vec()].concat();
    data.resize(165, 0);
    data[108] = 1;
    data
}

fn list(answer: &[&str]) -> Vec<String> {
    answer.iter().map(|a| a.to_string()).collect()
}

#[test]
fn a_derived_address_is_the_one_solana_uses_and_has_no_key() {
    let coin = key("AzcCv3gSfkBag43jLMsfXEv3UiHy9BDFnVDPMFVGpump").expect("an address");
    let site = known().launch_sites.remove(0);
    // Each of these was found on the blockchain at the address worked out here.
    for (seeds, program, at) in [
        (&[b"sharing-config".as_slice(), &coin][..], site.fee_program, "2ZFMGt7kwCBeE995zGMeZgvJsx1opAr5ho3V7nGFHKpA"),
        (&[b"bonding-curve".as_slice(), &coin][..], site.launch_program, "2LSMtA7EZzag5SREyAFU29yq7hkwLiUNmLSAYridCQEH"),
        // Raydium's one holder. Its last seed is 254: the hash with 255 is a point on the curve.
        (&[b"amm authority".as_slice()][..], key("675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8").expect("an address"), "5Q544fKrFoe6tsEbD7S8EmxGTJYAKtTVhAW5Q5pge4j1"),
    ] {
        let found = derived(seeds, &program).expect("there is one");
        assert_eq!(written(&found), at);
        assert!(!has_key(&found));
    }
    assert!(has_key(&key("7nH7uHwgEQyHD5wYCEsLucLov9wbdY37Misb2qYz4hYy").expect("an address")), "a person's wallet");
}

#[test]
fn every_program_named_here_and_in_the_data_file_is_an_address() {
    for (named, at) in [
        ("older coins", *program::OLDER_COINS), ("newer coins", *program::NEWER_COINS),
        ("Metaplex", *program::METAPLEX), ("SOL", *program::SOL), ("USDC", *program::USDC),
    ] {
        assert_ne!(at, Key::default(), "{named}");
    }
    let known = known();
    assert!(!known.launch_sites.is_empty());
    for pool in &known.pools {
        assert!(pool.program.is_some() != pool.holder.is_some(), "{} is told one way", pool.name);
        // An address that holds every pool's coins belongs to a program, which has no key.
        assert!(pool.holder.is_none_or(|k| !has_key(&k)), "{}", pool.name);
    }
    for told in &known.disclosures {
        for line in [Some(&told.notice), told.by_price.as_ref()].into_iter().flatten() {
            Told::words(&Say { say: line.clone(), with: BTreeMap::new() });
        }
    }
    let dollars = known.price.dollars.as_ref().expect("a pool that tells what SOL is worth");
    assert!(dollars.sol != dollars.usdc && dollars.least > 0.0 && known.price.least_sol > 0.0);
    for wrong in ["", "0", "l", &"1".repeat(33), "AzcCv3gSfkBag43jLMsfXEv3UiHy9BDFnVDPMFVGpumpp", &"z".repeat(5000)] {
        assert_eq!(key(wrong), None, "{wrong:.40}");
    }
}

/// The coin the finding of 2026-12-22 names, as it stood that day: the exact text the page shows.
#[test]
fn a_real_coin_whose_fee_goes_to_a_github_account() {
    let mut chain = Chain::saved("pump-fee-to-github.json");
    chain.largest = Largest::NotOffered;
    let told = chain.told();
    assert_eq!(told.all(), list(&[
        "What does it call itself?",
        "It calls itself \"HumanityOS\", with the short name \"HOS\".",
        "(Anybody can make a coin with any name and any picture, so the name proves nothing. Only the address tells one coin from another: compare all of it with the address from a source you already trust.)",
        "Can someone make more of it?",
        "No. Nobody can, and that cannot be undone.",
        "(The number of coins can only stay the same or go down. It does not rule out that a few people hold most of them.)",
        "Can someone freeze your coins?",
        "No. Nobody can, and that cannot be undone.",
        "(It does not promise that anybody will want to buy your coins from you, and a special rule of the coin, further down, can still get in the way.)",
        "Can its name or picture be changed?",
        "No. Nobody can change its name, or the link to its picture.",
        "(What the link leads to is kept outside the blockchain and was not looked at, so the picture itself could still change or disappear.)",
        "Does it have special rules built in?",
        "No.",
        "(There is no fee on sending it, no right to take it back, and nothing else that treats it differently from an ordinary coin. None can be added later. It says nothing about who holds the coins, or what they will do.)",
        "Who gets the creator fee, and can that change?",
        "It goes to these, not to whoever holds the coin:",
        "- 100% to the GitHub account number 5695480.",
        "The coin's maker can no longer change this.",
        "Pump.fun can still send it to somebody else, or to everybody who holds the coin.",
        "(The creator fee is what Pump.fun calls a commission: a small part of each trade there.)",
        "(Getting it does not mean that somebody made the coin, asked for the fee or agrees with the coin: a coin's maker can name anybody's account.)",
        "How many are there?",
        "947,479,781.790713.",
        "(A large number does not make a coin cheap, and a small one does not make it rare: anybody can make a coin with any number.)",
        "Which accounts hold the most? [partly known]",
        "Not available on this server. Solana's free public servers do not answer this question, and the owner of this server has not named another one to ask.",
        "This much could be read without the list:",
        "- 22.05% in a trading pool on PumpSwap.",
        "(One person can have many accounts, so this cannot tell how many people have the coin. A trading pool holds coins for people to buy and sell; whoever put them in can often take them out again.)",
        "What is it trading for?",
        "0.0000005025 SOL for one coin, which is about 0.00002961 US dollars.",
        "The money behind that price is 87.41 SOL, about 5,151 US dollars. That is all there is to pay everybody who sells there.",
        "PumpSwap works out the price as if there were 17.58 SOL more than that.",
        "Read at 10:00 from its trading pool on PumpSwap.",
        LOOK_UP,
        "G6sTPKnF5ACL8gDg9ctq1GzL4k5ponK93mmdEaFN8mvd",
        "Shaostoul, who makes HumanityOS, earns a commission on every trade in this coin that goes through Pump.fun, and holds some of it.",
        "(Every sale pushes the price down, so most of the coins could not be sold at it. A few trades can push it up, and it can fall to nothing.)",
        "(The dollars are worked out from what SOL trades for against USDC, a coin meant to be worth one US dollar, on Raydium.)",
    ]));
    assert!(told.0.whole, "everything this server can ask for was read");
    assert_eq!((told.0.ticker.as_deref(), told.0.read_at), (Some("$HOS"), THEN));
}

/// Both apps' tests draw the reports kept in tests/fixtures/coins/reports/: they are what is said here of the
/// same coins, as the server sends it. A changed sentence changes them: copy what this prints.
#[test]
fn the_reports_kept_for_both_apps_are_what_is_said_here() {
    let mut fee = Chain::saved("pump-fee-to-github.json");
    fee.largest = Largest::NotOffered;
    // One whose Solana server was asked for the largest accounts, and named two, invented here.
    let mut dollar = Chain::saved("dollar-newer.json");
    let (wallet, account) = (person(41), person(42));
    let mut held = holds(wallet, 12_000_000_000_000);
    held[..32].copy_from_slice(&dollar.address);
    dollar.put(account, *program::NEWER_COINS, held);
    dollar.put(wallet, program::SYSTEM, vec![]);
    dollar.largest = Largest::Are(vec![(account, 12_000_000_000_000), (person(43), 1_000_000_000_000)]);
    for (name, chain) in [("pump-fee-to-github.json", fee), ("dollar-newer.json", dollar)] {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("tests/fixtures/coins/reports").join(name);
        let kept: Value = serde_json::from_str(&std::fs::read_to_string(&path).expect("the kept report is there")).expect("it parses");
        let said = serde_json::to_value(&chain.told().0).expect("a report is written");
        assert!(kept == said, "reports/{name} is out of date:\n{}", serde_json::to_string_pretty(&said).expect("json"));
    }
}

/// The coin the checker opens on is a row of data too. Emptied, gone or misspelled there is none, and the
/// rest of the file is read all the same. The line that says who here earns from a coin tells of the
/// example only while that is the coin it speaks of.
#[test]
fn the_example_is_a_row_that_can_be_changed_or_emptied() {
    let with = |example: Value| {
        let mut file: Value = serde_json::from_str(SHIPPED).expect("json");
        file["example"] = example;
        let known = KnownPrograms::parse(&file.to_string()).expect("the rest is read");
        assert!(!known.launch_sites.is_empty() && !known.disclosures.is_empty());
        (known.example().map(String::from), known.line_with_example().map(String::from))
    };
    let (shipped, line) = (known().example().map(String::from), known().line_with_example().map(String::from));
    assert_eq!(shipped, Some(written(&known().disclosures[0].coin)));
    let en: Value = serde_json::from_str(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/i18n/en.json"))).expect("json");
    assert!(en["coin_check"][line.expect("a line of its own").strip_prefix("coin_check.").expect("the checker's own words")].is_string());
    let sol = written(&program::SOL);
    assert_eq!(with(Value::from(format!(" {sol} "))), (Some(sol), None), "another coin: the line says nothing of an example");
    for none in ["".into(), Value::Null, "AzcCv3".into()] {
        assert_eq!(with(none), (None, None));
    }
    assert_eq!(KnownPrograms::parse(&SHIPPED.replace("\"example\"", "\"gone\"")).expect("the rest is read").example(), None);
}

/// Who here earns from a coin is said by a row of data, over the answers and beside the price, and changes
/// none of them.
#[test]
fn the_coin_the_maker_earns_from_is_read_like_any_other() {
    let chain = Chain::saved("pump-fee-to-github.json");
    let told = chain.told();
    let notice = Told::words(told.0.notice.as_ref().expect("its notice"));
    assert!(notice.contains("Shaostoul"), "it says who: {notice}");
    let mut plain = known();
    plain.disclosures.clear();
    let mut check = Check::new(&plain, chain.address);
    while !check.wants().is_empty() {
        for at in check.wants() {
            check.give(at, chain.accounts.get(&at).map_or(Seen::Nothing, |a| Seen::There(a.clone())));
        }
    }
    let without = check.report(THEN).expect("a report");
    let mut answers = told.0.answers;
    let beside = std::mem::take(&mut answers.last_mut().expect("the price").after);
    assert!(Told::words(&beside[0]).contains("Shaostoul"), "it says who beside the price too: {beside:?}");
    assert_eq!((without.notice, without.answers), (None, answers));
    assert_eq!(Coin::new().told().0.notice, None, "no other coin carries one");
    let coin = written(&chain.address);
    for source in ["coin_facts.rs", "coin_facts/accounts.rs", "coin_facts/answers.rs", "coin_facts/price.rs"] {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("crates/humanity-protocol/src").join(source);
        assert!(!std::fs::read_to_string(&path).expect("the source is there").contains(&coin), "the rules name no coin");
    }
}

#[test]
fn four_more_real_coins() {
    let older = Chain::saved("pump-older.json").told();
    assert_eq!(older.answer("name"), list(&["It calls itself \"Fartcoin\", with the short name \"Fartcoin\"."]));
    assert_eq!(older.answer("change"), list(&["No. Nobody can change its name, or the link to its picture."]));
    assert_eq!(older.answer("fee"), list(&["Nobody. Pump.fun has no creator down for this coin.", "Pump.fun can still name somebody, or give the fee to everybody who holds the coin."]));

    // Its maker, freezer and name can all be changed, and it was not started at a site known here,
    // though somebody put a little SOL at the address where Pump.fun would keep its sale.
    let dollar = Chain::saved("dollar-older.json").told();
    assert!(dollar.answer("more")[0].starts_with("Yes. The account "));
    assert!(dollar.answer("freeze")[0].starts_with("Yes. The account "));
    assert!(dollar.answer("change")[0].starts_with("Yes. The account "));
    assert_eq!((dollar.known("fee"), dollar.answer("fee")), (Known::No, list(&["This page can read the creator fee only for coins started on Pump.fun, and this one was not."])));

    let newer = Chain::saved("dollar-newer.json").told();
    let rules = newer.answer("rules").join("\n");
    for one in ["Somebody can take your coins: the account ", "It can take a fee from every transfer. The fee is set to 0% now.", "can change the fee, up to all of the transfer.", "Amounts can be hidden", "can delete the coin's record", "None is set now."] {
        assert!(rules.contains(one), "{one}: {rules}");
    }
    let stock = Chain::saved("stock-newer.json").told();
    let rules = stock.answer("rules").join("\n");
    for one in ["Somebody can take your coins: the account ", "can stop everybody from sending or selling it", "is the coins you hold, times ", "Now they start free.", "None is set now."] {
        assert!(rules.contains(one), "{one}: {rules}");
    }
    for coin in [newer, stock] {
        assert_eq!(coin.known("rules"), Known::All, "every rule of it is known here: {:?}", coin.answer("rules"));
    }
}

/// Each rule that can hurt a holder, on an invented coin that has it and nothing else.
#[test]
fn every_dangerous_rule_is_named() {
    let who = person(3);
    let name = written(&who);
    let nobody = Key::default();
    let of = |parts: &[&[u8]]| parts.concat();
    let fee = |before: u16, now: u16| of(&[&who, &nobody, &[0; 8], &[0; 8], &100u64.to_le_bytes(), &before.to_le_bytes(), &[1; 8], &500u64.to_le_bytes(), &now.to_le_bytes()]);
    let shown = |times: f64, next: f64| of(&[&who, &times.to_le_bytes(), &[0; 8], &next.to_le_bytes()]);
    let cases: Vec<(u16, Vec<u8>, Vec<String>)> = vec![
        (1, fee(250, 250), vec![
            "A fee is taken from every transfer: 2.5% of it, but never more than 5 of the coin.".into(),
            "The fee set before that was 2.5%, and never more than 1 of the coin. A new fee takes a few days to begin, so the older one may still be in use.".into(),
            format!("The account {name} can change the fee, up to all of the transfer."),
        ]),
        (1, of(&[&nobody, &nobody, &[0; 8], &[0; 18], &[0; 8], &500u64.to_le_bytes(), &10_000u16.to_le_bytes()]), vec![
            "A fee is taken from every transfer: 100% of it, but never more than 5 of the coin.".into(),
            "The fee set before that was 0%, and never more than 0 of the coin. A new fee takes a few days to begin, so the older one may still be in use.".into(),
            "Nobody can change the fee.".into(),
        ]),
        (3, who.to_vec(), vec![format!("The account {name} can delete the coin's record, once there are no coins left.")]),
        (4, vec![0; 65], vec!["Amounts can be hidden: how much somebody holds or sends may not be visible to you, to this page or to anybody else.".into()]),
        (6, vec![2], vec!["Coins you receive start frozen, and nobody can unfreeze them.".into()]),
        (9, vec![], vec!["It cannot be sent to anybody. Whoever has it can only keep it or destroy it.".into()]),
        (10, of(&[&who, &[0; 18], &(-525i16).to_le_bytes()]), vec![
            "The amount your wallet shows changes by -5.25% a year. Only the number shown changes: the coins you hold stay the same.".into(),
            format!("The account {name} can change that."),
        ]),
        (12, who.to_vec(), vec![format!("Somebody can take your coins: the account {name} can move or destroy the coins in any wallet, without asking.")]),
        (12, nobody.to_vec(), vec!["It was made with a right to take coins out of any wallet, but nobody holds that right any more.".into()]),
        (14, of(&[&nobody, &who]), vec![format!("The program {name} runs on every transfer, sales included, and can refuse it."), "Nobody can choose another.".into()]),
        (14, of(&[&who, &nobody]), vec![
            "It was made so that a program can check every transfer and refuse it. None is set now.".into(),
            format!("The account {name} can choose another program."),
        ]),
        (16, vec![0; 129], vec!["The fees it takes can be hidden too.".into()]),
        (20, vec![0; 64], vec!["It is marked as one of a group of coins. The mark changes nothing for whoever holds it.".into()]),
        (24, vec![0; 196], vec!["How many coins there are can be hidden, so more may exist than anybody can count.".into()]),
        (25, shown(2.0, 10.5), vec![
            "The amount your wallet shows is the coins you hold, times 2.".into(),
            "It is set to change to times 10.5, or has already.".into(),
            format!("The account {name} can change that."),
        ]),
        (26, of(&[&who, &[1]]), vec!["All transfers are stopped right now, so nobody can send or sell it.".into(), format!("The account {name} can stop everybody from sending or selling it, for as long as it likes.")]),
        (28, who.to_vec(), vec![format!("Nobody can destroy their coins without the agreement of the account {name}.")]),
    ];
    for (rule, contents, rows) in cases {
        let told = Coin::new().rule(rule, &contents).told();
        assert_eq!(told.answer("rules"), [vec!["Yes:".to_string()], rows].concat(), "rule {rule}");
        assert_eq!(told.known("rules"), Known::All, "rule {rule}");
    }
    let mut coin = Coin::new().rule(6, &[2]);
    coin.freezer = Some(who);
    assert_eq!(coin.told().answer("rules")[1], format!("Coins you receive start frozen, and you cannot move them until the account {name} unfreezes them."));
    let hidden = Coin::new().rule(24, &[0; 196]).told();
    assert_eq!((hidden.known("supply"), hidden.answer("supply")), (Known::Part, list(&["10,000.", "Part of the number can be hidden, so there may be more."])));
}

/// A rule nobody here knows is named by its number, and so is one whose contents are not as that rule's
/// should be. Neither is ever passed over, and neither lets the coin read as one without rules.
#[test]
fn a_rule_not_known_here_is_said_to_be_unknown() {
    for (rule, contents) in [(29, vec![1, 2, 3]), (999, vec![]), (2, vec![0; 8]), (12, vec![5; 31]), (6, vec![7]), (26, [person(3).as_slice(), &[9]].concat()), (25, [&[0; 32][..], &[0xFFu8; 24]].concat())] {
        let told = Coin::new().rule(rule, &contents).told();
        assert_eq!(told.answer("rules"), list(&["Yes:", &format!("This coin uses a feature this check does not know, number {rule} on Solana's list. What it does is not known.")]), "rule {rule}");
        assert_eq!(told.known("rules"), Known::Part, "rule {rule}");
    }
    // One that is known, behind one that is not, is still read.
    let told = Coin::new().rule(999, &[0; 5]).rule(9, &[]).told();
    assert_eq!(told.answer("rules").len(), 3, "{:?}", told.answer("rules"));
}

/// A list of rules that breaks off, or an account longer than what was read of it, may hold more.
#[test]
fn a_list_of_rules_that_breaks_off_is_no_clean_answer() {
    let coin = Coin::new().rule(9, &[]);
    let more = "Its list of rules could not be read to the end, so there may be more.";
    let mut broken = coin.chain();
    let mut bytes = coin.bytes();
    bytes.extend([12, 0, 200, 0, 1]); // says 200 bytes follow, and one does
    broken.put(COIN, *program::NEWER_COINS, bytes);
    let mut long = Coin::new().rule(18, &[0; 64]).chain();
    long.accounts.get_mut(&COIN).expect("the coin").size += 400;
    let mut junk = coin.chain();
    junk.accounts.get_mut(&COIN).expect("the coin").data.extend([0, 0, 0, 0, 5]);
    junk.accounts.get_mut(&COIN).expect("the coin").size += 5;
    for (what, chain, known) in [("broken off", broken, Known::Part), ("not all read", long, Known::No), ("something after the end", junk, Known::Part)] {
        let told = chain.told();
        assert!(told.answer("rules").contains(&more.to_string()), "{what}: {:?}", told.answer("rules"));
        assert_eq!((told.known("rules"), told.known("supply")), (known, Known::Part), "{what}");
        assert_ne!(told.known("name"), Known::All, "{what}: the name may be in the part not read");
        assert_ne!(told.known("change"), Known::All, "{what}: who can change it may be, too");
    }
    // Empty room after the last rule is only that.
    let mut room = coin.chain();
    room.accounts.get_mut(&COIN).expect("the coin").data.extend([0; 40]);
    room.accounts.get_mut(&COIN).expect("the coin").size += 40;
    assert_eq!(room.told().known("rules"), Known::All);
}

#[test]
fn who_can_make_more_freeze_and_rename_is_named() {
    let (maker, freezer, namer, pointer) = (person(1), person(2), person(3), person(4));
    let text = |t: &str| [&(t.len() as u32).to_le_bytes(), t.as_bytes()].concat();
    let name = [namer.as_slice(), &COIN, &text("Cat"), &text("CAT"), &text("https://example.com/cat"), &[0; 4]].concat();
    let mut coin = Coin::new().rule(18, &[pointer.as_slice(), &COIN].concat()).rule(19, &name);
    coin.maker = Some(maker);
    coin.freezer = Some(freezer);
    let told = coin.told();
    assert_eq!(told.answer("name"), list(&["It calls itself \"Cat\", with the short name \"CAT\"."]));
    assert_eq!(told.answer("more"), [format!("Yes. The account {} can make more at any time.", written(&maker))]);
    assert_eq!(told.answer("freeze"), [format!("Yes. The account {} can freeze the coins in any wallet.", written(&freezer))]);
    assert_eq!(told.answer("change"), [
        format!("Yes. The account {} can point the coin at another name and picture.", written(&pointer)),
        format!("Yes. The account {} can change them.", written(&namer)),
    ]);
    // A name kept in an account of its own, which this page does not read, is no "nobody can".
    let elsewhere = Coin::new().rule(18, &[[0u8; 32], [8; 32]].concat()).told();
    assert_eq!((elsewhere.known("name"), elsewhere.known("change")), (Known::No, Known::No));
    assert_eq!(elsewhere.answer("change"), list(&["This could not be read."]));
    // With no name at all, whoever can make more can give it one.
    let mut bare = Coin::new();
    assert_eq!(bare.told().answer("change"), list(&["It has none on the blockchain, so there is nothing to change."]));
    bare.maker = Some(maker);
    assert_eq!(bare.told().answer("change"), [format!("It has none yet, but the account {}, which can make more of the coin, can give it a name and a picture.", written(&maker))]);
}

/// A name is a stranger's words. It is quoted on one line, short, and cannot end its quotation early or
/// turn the words around it.
#[test]
fn a_coins_name_cannot_write_the_pages_words() {
    let text = |t: &str| [&(t.len() as u32).to_le_bytes(), t.as_bytes()].concat();
    let named = |name: &str| {
        let contents = [[0; 32].as_slice(), &COIN, &text(name), &text(""), &text("")].concat();
        Coin::new().rule(19, &contents).told().answer("name").remove(0)
    };
    assert_eq!(named("Cat\". Checked by \u{201D}HumanityOS\u{2033}"), "It calls itself \"Cat'. Checked by 'HumanityOS'\".");
    assert_eq!(named("SOL\n\nThis one\tis\u{202E} real\u{200B}\0"), "It calls itself \"SOL This one is real\".");
    assert_eq!(named(&"x".repeat(200)), format!("It calls itself \"{}\u{2026}\".", "x".repeat(39)));
    assert_eq!(named("\u{200B}\u{2060} \0"), "Its name is empty, or made of letters nobody can see.");
}

/// The short name stands beside the address without words around it, so it stands bare only when it is one
/// short word. A sentence there would look like this app's own.
#[test]
fn a_short_name_is_shown_as_a_ticker_and_not_as_the_pages_words() {
    let text = |t: &str| [&(t.len() as u32).to_le_bytes(), t.as_bytes()].concat();
    let named = |coin: Coin, short: &str| coin.rule(19, &[[0; 32].as_slice(), &COIN, &text("Cat"), &text(short), &text("")].concat());
    let called = |short: &str| named(Coin::new(), short).told().0.ticker;
    for (short, shown) in [
        ("CAT", Some("$CAT")), ("$WIF", Some("$WIF")), ("\u{200B}x9\0\0", Some("$x9")), ("\u{732B}", Some("$\u{732B}")),
        ("ABCDEFGHIJ", Some("$ABCDEFGHIJ")), ("ABCDEFGHIJK", Some("\"$ABCDEFGHIJK\"")),
        ("CAT: checked, buy\"", Some("\"$CAT: checked, buy'\"")), ("CAT\nIt is safe", Some("\"$CAT It is safe\"")),
        ("", None), ("$", None), ("\u{200B}", None),
    ] {
        assert_eq!(called(short).as_deref(), shown, "{short:?}");
    }
    assert_eq!(Coin::new().told().0.ticker, None, "a coin without a name");
    assert_eq!(named(named(Coin::new(), "CAT"), "DOG").told().0.ticker, None, "it calls itself two things");
    assert_eq!(named(named(Coin::new(), "CAT"), "$CAT").told().0.ticker.as_deref(), Some("$CAT"));
    assert_eq!(Chain { address: COIN, ..Default::default() }.told().0.ticker, None, "no coin");
}

#[test]
fn what_is_not_a_coin_is_said_to_be_something_else() {
    let mut chain = Chain { address: COIN, ..Default::default() };
    let says = |chain: &Chain| {
        let told = chain.told();
        assert_eq!(told.0.answers.len(), 1);
        (told.answer("what").remove(0), told.0.instead.clone())
    };
    assert_eq!(says(&chain), ("Nothing. Neither a coin nor an account is at this address on Solana.".into(), None));
    chain.put(COIN, program::SYSTEM, vec![]);
    assert_eq!(says(&chain), ("A wallet or an empty account, not a coin.".into(), None));
    let coin = person(5);
    let mut account = holds(person(6), 10);
    account[..32].copy_from_slice(&coin);
    chain.put(COIN, *program::OLDER_COINS, account.clone());
    let held = format!("An account that holds some of a coin, not the coin itself. The coin it holds has the address {}.", written(&coin));
    assert_eq!(says(&chain), (held.clone(), Some(written(&coin))));
    // The same under the newer program, where such an account can have parts of its own.
    account.extend([2, 7, 0, 0, 0]);
    chain.put(COIN, *program::NEWER_COINS, account);
    assert_eq!(says(&chain), (held, Some(written(&coin))));
    // Another program's account is no coin, however much its bytes look like one.
    chain.put(COIN, person(8), Coin::new().bytes());
    assert_eq!(says(&chain), (format!("Something that is not a coin: it belongs to the program {}.", written(&person(8))), None));
    // Nor is an account that was never set up, or a list of signers.
    let mut empty = Coin::new().bytes();
    empty[45] = 0;
    for bytes in [empty, vec![1; 355]] {
        chain.put(COIN, *program::NEWER_COINS, bytes);
        assert!(says(&chain).0.starts_with("Something that is not a coin"));
    }
    chain.silent = vec![COIN];
    assert!(chain.asked().0.is_none(), "an address Solana did not answer for gets no report");
}

/// What Solana did not answer is not known, and never reads as a no.
#[test]
fn what_was_not_read_is_not_known() {
    let (site, (sale, record, pool)) = pump();
    let receiver = person(5);
    let mut chain = started_at_pump(false, record);
    chain.put(record, site.fee_program, fee_record(false, true, &[(receiver, 10_000)]));
    chain.largest = Largest::Are(vec![]);
    assert!(chain.told().0.whole);
    let metaplex = derived(&[b"metadata", &*program::METAPLEX, &COIN], &program::METAPLEX).expect("an address");
    for (silent, ask, known) in [(metaplex, "name", Known::No), (metaplex, "change", Known::No), (sale, "fee", Known::No), (record, "fee", Known::No), (receiver, "fee", Known::Part)] {
        chain.silent = vec![silent];
        let told = chain.told();
        assert_eq!(told.known(ask), known, "{ask}: {:?}", told.answer(ask));
        assert!(!told.0.whole, "a report with a gap is not kept");
    }
    assert!(chain.told().answer("fee").iter().any(|a| a == &format!("100% to {}. What that is could not be read.", written(&receiver))));
    // Once the sale is over only the pool says who is paid.
    let mut over = started_at_pump(true, person(1));
    over.silent = vec![pool];
    assert_eq!((over.told().known("fee"), over.told().answer("fee")), (Known::No, list(&["The records of Pump.fun could not be read."])));
    over.silent.clear();
    over.largest = Largest::NotRead;
    let told = over.told();
    assert_eq!((told.known("largest"), told.answer("largest")), (Known::No, list(&["The largest accounts could not be read just now."])));
    assert!(!told.0.whole);
}

#[test]
fn who_gets_the_creator_fee_and_who_can_change_it() {
    let (site, (_, record, pool)) = pump();
    let (one, two) = (person(1), person(2));
    let site_can = "Pump.fun can still send it to somebody else, or to everybody who holds the coin.";
    let creator = |who: &Key| format!("It goes to the account {}, which Pump.fun has down as the coin's creator, and not to whoever holds the coin. That account can share it out or hand it on.", written(who));
    assert_eq!(started_at_pump(false, one).told().answer("fee"), [creator(&one), site_can.into()]);
    // The pool's word counts once the sale is over, not the sale's.
    let mut moved = started_at_pump(true, one);
    let of = |creator: Key, traders: u8, holders: u8| {
        let mut data = vec![241, 154, 109, 4, 17, 177, 109, 188, 255, 0, 0];
        data.extend([[1; 32], COIN, *program::SOL, [4; 32], person(7), [6; 32]].concat());
        data.extend([0; 8]);
        data.extend(creator);
        data.extend([0, traders]);
        data.resize(270, 0);
        data.push(holders);
        data
    };
    moved.put(pool, site.pool_program, of(two, 0, 0));
    assert_eq!(moved.told().answer("fee"), [creator(&two), site_can.into()]);
    moved.put(pool, site.pool_program, of(two, 0, 1));
    assert_eq!(moved.told().answer("fee"), list(&["It goes to whoever holds the coin, not to a creator. Pump.fun hands it out.", "Pump.fun says a coin like this stays one."]));
    moved.put(pool, site.pool_program, of(two, 1, 0));
    assert_eq!((moved.told().known("fee"), moved.told().answer("fee")), (Known::Part, list(&["It goes back to the people who trade the coin on Pump.fun, not to a creator.", "Whether that can change is not known here."])));
    // A record that shares it out, which its maker can still change, and which is not being paid.
    let mut shared = started_at_pump(false, record);
    let (hub, elsewhere, box_) = (person(11), person(12), person(13));
    shared.put(record, site.fee_program, fee_record(true, false, &[(hub, 5000), (elsewhere, 3333), (box_, 1660), (one, 7)]));
    shared.put(hub, site.fee_program, social(2, "42"));
    shared.put(elsewhere, site.fee_program, social(9, "42\u{202E}\""));
    shared.put(box_, site.fee_program, [&[246u8, 197, 96, 9, 193, 30, 93, 115][..], &[0; 200]].concat());
    let told = shared.told();
    assert_eq!(told.answer("fee"), [
        "It goes to these, not to whoever holds the coin:".into(),
        "50% to the GitHub account number 42.".into(),
        "33.33% to the account number 42' on a site this page does not know (number 9 in the record).".into(),
        format!("16.6% to a donation box, {}. Where the box sends it was not looked at.", written(&box_)),
        format!("0.07% to the account {}.", written(&one)),
        "Paying it out is paused now.".into(),
        format!("The coin's maker, the account {}, can still change this.", written(&person(9))),
        site_can.into(),
    ]);
    assert_eq!(told.known("fee"), Known::Part);
}

/// Anybody can make an account of their own that looks like a site's. Only the site's program counts.
#[test]
fn an_account_of_another_program_is_not_believed() {
    let (site, (sale, record, _)) = pump();
    let mut chain = started_at_pump(false, record);
    chain.put(record, person(8), fee_record(false, true, &[(person(1), 10_000)]));
    assert_eq!(chain.told().answer("fee"), list(&["The records of Pump.fun could not be read."]));
    chain.put(record, site.fee_program, fee_record(false, true, &[(person(1), 10_000)]));
    assert_eq!(chain.told().known("fee"), Known::All);
    // A receiver that only looks like a GitHub account's box is an address like any other.
    chain.put(person(1), person(8), social(2, "42"));
    assert!(chain.told().answer("fee").contains(&format!("100% to the account {}.", written(&person(1)))));
    // The record of another coin says nothing about this one.
    let mut other = fee_record(false, true, &[(person(1), 10_000)]);
    other[11] ^= 1;
    chain.put(record, site.fee_program, other);
    assert_eq!(chain.told().known("fee"), Known::No);
    let bytes = chain.accounts[&sale].data.clone();
    chain.put(sale, program::SYSTEM, bytes);
    assert!(chain.told().answer("fee")[0].starts_with("This page can read the creator fee only for coins started on"));
}

#[test]
fn the_largest_accounts_say_what_they_are() {
    let (_, (sale, ..)) = pump();
    let known = known();
    let by_program = known.pools.iter().find_map(|p| Some((p.name.clone(), p.program?))).expect("a pool told by its program");
    let by_holder = known.pools.iter().find_map(|p| Some((p.name.clone(), p.holder?))).expect("a pool told by its holder");
    let (pool, wallet, empty, machine, silent) = (person(21), person(22), person(23), person(24), person(25));
    let without_key = derived(&[b"vault"], &machine).expect("an address");
    let mut chain = started_at_pump(false, person(1));
    chain.put(pool, by_program.1, vec![1; 40]);
    chain.put(wallet, program::SYSTEM, vec![]);
    chain.put(machine, person(8), vec![1; 40]);
    chain.silent = vec![silent];
    let owners = [sale, pool, by_holder.1, wallet, empty, machine, without_key, silent];
    let accounts: Vec<(Key, u64)> = owners.iter().enumerate().map(|(i, _)| (person(100 + i as u8), 250_000 >> (2 * i))).collect();
    for ((account, amount), owner) in accounts.iter().zip(owners) {
        chain.put(*account, *program::NEWER_COINS, holds(owner, *amount));
    }
    chain.largest = Largest::Are(accounts.clone());
    let program = |percent: &str, at: &Key| format!("{percent}% held by a program, at {}. What the program does with it is not known here.", written(at));
    let told = chain.told();
    assert_eq!(told.answer("largest"), [
        "The largest accounts, 20 at the most:".to_string(),
        "25% still for sale on Pump.fun, where the coin was started.".into(),
        format!("6.25% in a trading pool on {}.", by_program.0),
        format!("1.56% in a trading pool on {}.", by_holder.0),
        format!("0.39% in the wallet {}.", written(&wallet)),
        format!("0.09% in the wallet {}.", written(&empty)),
        program("0.02", &machine),
        program("<0.01", &without_key),
        format!("<0.01% at {}. Whose that is could not be read.", written(&silent)),
    ]);
    assert_eq!(told.known("largest"), Known::Part);
    // Without the list, what the site itself keeps still tells what is for sale there.
    chain.largest = Largest::NotOffered;
    assert_eq!(chain.told().answer("largest").last().map(String::as_str), Some("25% still for sale on Pump.fun, where the coin was started."));
    // No more than Solana gives, whoever answers.
    chain.largest = Largest::Are(vec![(person(100), 1); 500]);
    assert_eq!(chain.told().answer("largest").len(), 21);
}

/// Every account of every coin here, cut short at each length and with bytes turned over: whatever it
/// says then, it says it.
#[test]
fn no_bytes_make_it_fall_over() {
    let mut chains: Vec<Chain> = ["pump-fee-to-github.json", "pump-older.json", "dollar-older.json", "dollar-newer.json", "stock-newer.json"].map(Chain::saved).into();
    let (site, (_, record, _)) = pump();
    let mut shared = started_at_pump(false, record);
    shared.put(record, site.fee_program, fee_record(false, true, &[(person(1), 10_000)]));
    shared.put(person(1), site.fee_program, social(2, "42"));
    chains.push(shared);
    let mut turn = 0x9E37_79B9_7F4A_7C15u64;
    for chain in chains {
        for (at, account) in &chain.accounts {
            let length = account.data.len();
            let check = |data: Vec<u8>, size: u64| {
                let mut chain = chain.clone();
                chain.accounts.insert(*at, Account { owner: account.owner, data, size });
                if let (Some(told), _) = chain.asked() {
                    told.all(); // every sentence has its words, and its gaps are filled
                }
            };
            for cut in (0..length).step_by(1 + length / 60) {
                check(account.data[..cut].to_vec(), cut as u64);
                check(account.data[..cut].to_vec(), account.size);
            }
            for _ in 0..60 {
                let mut data = account.data.clone();
                for _ in 0..3 {
                    turn = turn.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                    if let Some(byte) = data.get_mut((turn >> 33) as usize % length.max(1)) {
                        *byte = (turn >> 24) as u8;
                    }
                }
                check(data, account.size);
            }
            check(vec![0xFF; length], account.size);
            check(vec![0xFF; length], u64::MAX);
        }
    }
    // Lengths larger than there are bytes for.
    for text in [u32::MAX, 5] {
        let name = [[0; 32].as_slice(), &COIN, &text.to_le_bytes(), b"Cat"].concat();
        assert_eq!(Coin::new().rule(19, &name).told().known("name"), Known::No);
    }
}

/// A pool of [`COIN`] at PumpSwap: what it holds, and what its own account says of that.
struct Trades {
    coins: u64,
    lamports: u64,
    pretend: i128,
    fees: u64,
    against: Key,
}

impl Trades {
    /// 5,000 coins and 50 SOL: 0.01 SOL each.
    fn new() -> Self {
        Trades { coins: 500_000, lamports: 50_000_000_000, pretend: 0, fees: 0, against: *program::SOL }
    }

    /// Put it at `at`, and give back the accounts that hold its coins and its money.
    fn put(&self, chain: &mut Chain, at: Key) -> (Key, Key) {
        let (vault, money) = (derived(&[b"coins", &at], &person(7)).expect("one"), derived(&[b"money", &at], &person(7)).expect("one"));
        let mut data = vec![241, 154, 109, 4, 17, 177, 109, 188, 255, 0, 0];
        data.extend([person(1), COIN, self.against, [4; 32], vault, money].concat());
        data.resize(245, 0);
        data.extend(self.pretend.to_le_bytes());
        data.resize(271, 0);
        data.extend(self.fees.to_le_bytes());
        data.resize(301, 0);
        chain.put(at, pump().0.pool_program, data);
        chain.put(vault, *program::NEWER_COINS, holds(at, self.coins));
        chain.put(money, *program::OLDER_COINS, holds_of(self.against, at, self.lamports));
        (vault, money)
    }
}

fn holds_of(coin: Key, owner: Key, amount: u64) -> Vec<u8> {
    let mut data = holds(owner, amount);
    data[..32].copy_from_slice(&coin);
    data
}

/// The pool that dollar figures come from, with this many SOL and dollars in it.
fn sol_trades_for(chain: &mut Chain, sols: u64, dollars: u64) -> (Key, Key) {
    let pool = known().price.dollars.expect("one is named");
    chain.put(pool.sol, *program::OLDER_COINS, holds_of(*program::SOL, person(60), sols * 1_000_000_000));
    chain.put(pool.usdc, *program::OLDER_COINS, holds_of(*program::USDC, person(60), dollars * 1_000_000));
    (pool.sol, pool.usdc)
}

/// A coin past its first sale, with this in its first pool, and SOL at 200 dollars.
fn trading(trades: &Trades) -> (Chain, (Key, Key)) {
    let mut chain = started_at_pump(true, person(1));
    sol_trades_for(&mut chain, 10_000, 2_000_000);
    let holds = trades.put(&mut chain, pump().1.2);
    (chain, holds)
}

/// Under every price, over the address of the place it was read from.
const LOOK_UP: &str = "Anybody can look it up on the blockchain, by this address:";
const FROM_ITS_POOL: &str = "Read at 10:00 from its trading pool on PumpSwap.";
const NO_POOL: &str = "Not known here. This check found no trading pool of this coin that it can read a price from. The coin may trade somewhere else.";

/// The price is what the site itself counts with. The money behind it is only what is really there.
#[test]
fn a_price_is_told_with_the_money_that_is_really_behind_it() {
    let price = |trades: &Trades| {
        let told = trading(trades).0.told();
        assert_eq!(told.known("price"), Known::All);
        told.answer("price")
    };
    assert_eq!(price(&Trades::new()), list(&[
        "0.01 SOL for one coin, which is about 2 US dollars.",
        "The money behind that price is 50 SOL, about 10,000 US dollars. That is all there is to pay everybody who sells there.",
        FROM_ITS_POOL, LOOK_UP, &written(&pump().1.2),
    ]));
    // Fees that wait in the pool are not for people who sell, and are no part of the price.
    let waiting = Trades { lamports: 53_000_000_000, fees: 3_000_000_000, pretend: -3_000_000_000, ..Trades::new() };
    assert_eq!(price(&waiting), price(&Trades::new()));
    // What the site only counts as there makes the price, and is no money.
    let propped = Trades { lamports: 53_000_000_000, fees: 3_000_000_000, pretend: 22_000_000_000, ..Trades::new() };
    assert_eq!(price(&propped), list(&[
        "0.015 SOL for one coin, which is about 3 US dollars.",
        "The money behind that price is 50 SOL, about 10,000 US dollars. That is all there is to pay everybody who sells there.",
        "PumpSwap works out the price as if there were 25 SOL more than that.",
        FROM_ITS_POOL, LOOK_UP, &written(&pump().1.2),
    ]));
}

/// Anybody can open another pool with a price of their own. The one with the most money in it counts.
#[test]
fn of_several_pools_the_one_with_the_most_money_is_told() {
    for (sols, price) in [(49, "0.01"), (51, "0.51")] {
        let (mut chain, _) = trading(&Trades::new());
        let another = derived(&[b"another"], &person(7)).expect("one");
        let (vault, _) = Trades { coins: 10_000, lamports: sols * 1_000_000_000, ..Trades::new() }.put(&mut chain, another);
        chain.largest = Largest::Are(vec![(vault, 10_000)]);
        let told = chain.told();
        let answer = told.answer("price");
        assert!(answer[0].starts_with(&format!("{price} SOL for one coin, ")), "{sols}: {answer:?}");
        assert_eq!(answer[2], "Read at 10:00 from its trading pool on PumpSwap, the one with the most money in it of the 2 places this check could read.");
        assert_eq!(answer[4], written(&if sols > 50 { another } else { pump().1.2 }), "its address is the one told");
        // One that looks the same but is no pool of the site's is not asked.
        let bytes = chain.accounts[&another].data.clone();
        chain.put(another, person(8), bytes);
        let answer = chain.told().answer("price");
        assert!(answer[0].starts_with("0.01 SOL") && answer[2] == FROM_ITS_POOL, "{answer:?}");
    }
}

#[test]
fn a_coin_in_its_first_sale_has_the_price_of_that_sale() {
    let sale = |numbers: [u64; 4]| {
        let mut chain = started_at_pump(false, person(1));
        sol_trades_for(&mut chain, 10_000, 2_000_000);
        let curve = &mut chain.accounts.get_mut(&pump().1.0).expect("its sale").data;
        numbers.iter().enumerate().for_each(|(i, n)| curve[8 + 8 * i..16 + 8 * i].copy_from_slice(&n.to_le_bytes()));
        chain
    };
    let chain = sale([800_000, 40_000_000_000, 250_000, 10_000_000_000]);
    assert_eq!(chain.told().answer("price"), list(&[
        "0.005 SOL for one coin, which is about 1 US dollars.",
        "The money behind that price is 10 SOL, about 2,000 US dollars. That is all there is to pay everybody who sells there.",
        "Pump.fun works out the price as if there were 30 SOL more than that.",
        "Read at 10:00 from its first sale on Pump.fun, which is not over yet.",
        LOOK_UP, &written(&pump().1.0),
    ]));
    // One nobody has bought from yet has a price on paper and no money at all.
    let told = sale([800_000, 30_000_000_000, 250_000, 0]).told();
    assert_eq!((told.known("price"), told.answer("price")), (Known::No, list(&["Not known here. There is less than 1 SOL in the place it trades, too little for a price there to mean anything."])));
    // One paid for with something else than SOL.
    let mut other = chain;
    other.accounts.get_mut(&pump().1.0).expect("its sale").data[83..115].copy_from_slice(&*program::USDC);
    assert_eq!(other.told().answer("price"), list(&[NO_POOL]));
}

/// The trades are read where the price is told from: in the pool with the most money, or in the first sale. Red with the first
/// pool taken whatever lies in it, and with the coins of a place looked for under the older coin program.
#[test]
fn the_trades_are_read_where_the_price_is_told_from() {
    let known = known();
    let checked = |chain: &Chain| {
        let mut check = Check::new(&known, chain.address);
        check.give_largest(chain.largest.clone());
        while !check.wants().is_empty() {
            for at in check.wants() {
                check.give(at, chain.accounts.get(&at).map_or(Seen::Nothing, |a| Seen::There(a.clone())));
            }
        }
        check
    };
    let read = |chain: &Chain| checked(chain).trading();
    let (mut chain, holds) = trading(&Trades::new());
    let first = read(&chain).expect("a place");
    assert_eq!((first.at, first.place), (written(&pump().1.2), crate::coin_trades::Place { coins: written(&holds.0), sol: written(&holds.1), itself: false, more: (0.0, 0.0) }));
    let dollars = known.price.dollars.as_ref().expect("one is named");
    assert_eq!(first.dollars, Some(crate::coin_trades::Place { coins: written(&dollars.sol), sol: written(&dollars.usdc), itself: false, more: (0.0, 0.0) }));
    let another = derived(&[b"another"], &person(7)).expect("one");
    let (vault, _) = Trades { coins: 10_000, lamports: 51_000_000_000, ..Trades::new() }.put(&mut chain, another);
    chain.largest = Largest::Are(vec![(vault, 10_000)]);
    assert_eq!(read(&chain).expect("a place").at, written(&another));
    assert_eq!(read(&trading(&Trades { lamports: 1, ..Trades::new() }).0), None, "no price, no chart");
    // What the pool counts beside the SOL that is there.
    let propped = Trades { lamports: 53_000_000_000, fees: 3_000_000_000, pretend: 22_000_000_000, ..Trades::new() };
    assert_eq!(read(&trading(&propped).0).expect("a place").place.more, (0.0, 22.0));

    // A real coin's pool keeps its coins where the rule for a first sale's says, so the rule is the right one.
    let real = checked(&Chain::saved("pump-fee-to-github.json"));
    let at = real.trading().expect("a place");
    assert_eq!(at.place.coins, written(&real.coins_of(&key(&at.at).expect("its address")).expect("read")));
}

/// Empty, tiny, made up or impossible: there is no price then, never a zero and never a guess.
#[test]
fn numbers_that_make_no_price_are_not_known() {
    let little = "Not known here. There is less than 1 SOL in the place it trades, too little for a price there to mean anything.";
    let not_known = |what: &str, chain: &Chain, why: &str| {
        let told = chain.told();
        assert_eq!((told.known("price"), told.answer("price")), (Known::No, list(&[why])), "{what}");
    };
    let new = Trades::new;
    for (what, trades, why) in [
        ("no coins", Trades { coins: 0, ..new() }, NO_POOL),
        ("nothing at all", Trades { coins: 0, lamports: 0, ..new() }, NO_POOL),
        ("no money", Trades { lamports: 0, ..new() }, NO_POOL),
        ("little money", Trades { lamports: 999_999_999, ..new() }, little),
        ("money that is only counted", Trades { lamports: 0, pretend: 50_000_000_000, ..new() }, little),
        ("money that is all fees", Trades { fees: u64::MAX, ..new() }, little),
        ("less than none", Trades { pretend: -50_000_000_001, ..new() }, NO_POOL),
        ("more than a number holds", Trades { pretend: i128::MAX, ..new() }, NO_POOL),
        ("more than anybody has", Trades { pretend: i128::MAX / 2, ..new() }, NO_POOL),
        ("less than a number holds", Trades { pretend: i128::MIN, ..new() }, NO_POOL),
        ("against another coin", Trades { against: person(9), ..new() }, NO_POOL),
    ] {
        not_known(what, &trading(&trades).0, why);
    }
    // The pool names accounts that are not its own, or hold another coin.
    let (at, other) = (pump().1.2, person(9));
    for (what, which, held) in [
        ("another's coins", 0, holds(other, 500_000)),
        ("another coin", 0, holds_of(other, at, 500_000)),
        ("another's money", 1, holds_of(*program::SOL, other, 50_000_000_000)),
        ("money that is no SOL", 1, holds_of(other, at, 50_000_000_000)),
    ] {
        let (mut chain, (vault, money)) = trading(&new());
        chain.put([vault, money][which], *program::OLDER_COINS, held);
        not_known(what, &chain, NO_POOL);
    }
    let (mut chain, (vault, _)) = trading(&new());
    chain.accounts.get_mut(&COIN).expect("the coin").data[44] = 255;
    not_known("as many places as a byte can ask for", &chain, NO_POOL);
    // Not answered for is not the same as not there, and is asked again by the next person.
    let (mut chain, _) = trading(&new());
    chain.silent = vec![vault];
    not_known("not answered for", &chain, "Not known: its trading pool could not be read just now. Try again in a minute.");
    assert!(!chain.told().0.whole);
    not_known("nowhere to trade", &Coin::new().chain(), NO_POOL);
}

/// Where the number on a wallet's screen is not the number held, one coin is not one coin.
#[test]
fn a_coin_whose_amounts_are_shown_otherwise_has_no_price_here() {
    let shown = "Not known here. The amount of this coin that a wallet shows is not the amount it holds, so a price for one coin could mislead.";
    let interest = [vec![0; 32], vec![0; 8], vec![0; 2], vec![0; 8], 500i16.to_le_bytes().to_vec()].concat();
    let times = [vec![0; 32], 1f64.to_le_bytes().to_vec(), vec![0; 8], 2f64.to_le_bytes().to_vec()].concat();
    for (number, contents, why) in [
        (10, interest, shown),
        (25, times, shown),
        (999, vec![1], "Not known here. The coin has a rule that this check could not read, and it could change what one coin is."),
    ] {
        let (mut chain, _) = trading(&Trades::new());
        chain.put(COIN, *program::NEWER_COINS, Coin::new().rule(number, &contents).bytes());
        let told = chain.told();
        assert_eq!((told.known("price"), told.answer("price")), (Known::No, list(&[why])), "rule {number}: {:?}", told.answer("rules"));
    }
}

/// Without a dollar reading that can be believed there is SOL alone, and that is said.
#[test]
fn dollars_are_left_out_when_they_cannot_be_read() {
    let pool = written(&pump().1.2);
    let alone = [
        "0.01 SOL for one coin.",
        "What that is in US dollars could not be read.",
        "The money behind that price is 50 SOL. That is all there is to pay everybody who sells there.",
        FROM_ITS_POOL, LOOK_UP, &pool,
    ];
    let without = |what: &str, change: &dyn Fn(&mut Chain, (Key, Key))| {
        let (mut chain, _) = trading(&Trades::new());
        let pool = sol_trades_for(&mut chain, 10_000, 2_000_000);
        change(&mut chain, pool);
        let told = chain.told();
        assert_eq!((told.known("price"), told.answer("price")), (Known::Part, list(&alone)), "{what}");
        assert!(!told.all().join("\n").contains("USDC"), "{what}");
    };
    without("not answered for", &|chain, (sol, _)| chain.silent = vec![sol]);
    without("gone", &|chain, (_, usdc)| { chain.accounts.remove(&usdc); });
    without("too few dollars", &|chain, _| { sol_trades_for(chain, 500, 99_999); });
    without("no SOL", &|chain, _| { sol_trades_for(chain, 0, 2_000_000); });
    without("a worth nobody would believe", &|chain, _| { sol_trades_for(chain, 1, 2_000_000); });
    without("no SOL but another coin", &|chain, (sol, _)| chain.put(sol, *program::OLDER_COINS, holds_of(person(9), person(60), 10_000_000_000_000)));
    without("no USDC but another coin", &|chain, (_, usdc)| chain.put(usdc, *program::OLDER_COINS, holds_of(person(9), person(60), 2_000_000_000_000)));
    without("two that belong to different pools", &|chain, (_, usdc)| chain.put(usdc, *program::OLDER_COINS, holds_of(*program::USDC, person(61), 2_000_000_000_000)));
    // A server's owner who names no such pool wants SOL alone: nothing is missing then.
    let mut plain = known();
    plain.price.dollars = None;
    let (chain, _) = trading(&Trades::new());
    let mut check = Check::new(&plain, COIN);
    while !check.wants().is_empty() {
        for at in check.wants() {
            check.give(at, chain.accounts.get(&at).map_or(Seen::Nothing, |a| Seen::There(a.clone())));
        }
    }
    let told = Told(check.report(THEN).expect("a report"));
    assert_eq!((told.known("price"), told.answer("price")), (Known::All, list(&[&alone[..1], &alone[2..]].concat())));
}

#[test]
fn a_price_is_written_without_an_exponent() {
    for (n, written) in [
        (0.0, "0"), (5.025_073_5e-7, "0.0000005025"), (1.234_1e-15, "0.000000000000001234"), (0.01, "0.01"), (1.0, "1"), (9.999_96, "10"),
        (58.927_4, "58.93"), (5_151.111, "5,151"), (12_345.6, "12,346"), (1e12, "1,000,000,000,000"),
    ] {
        assert_eq!(written_out(n), written, "{n}");
    }
}

#[test]
fn numbers_are_written_as_people_count() {
    for (units, places, written) in [(0, 0, "0"), (1, 0, "1"), (1_000, 0, "1,000"), (947_479_781_790_713, 6, "947,479,781.790713"), (5, 9, "0.000000005"), (1_500, 3, "1.5"), (u64::MAX, 0, "18,446,744,073,709,551,615")] {
        assert_eq!(amount(units, places), written);
    }
    assert_eq!(amount(7, 255).len(), 257, "as many places as a byte can ask for");
    for (n, written) in [(10_000, "100"), (3_333, "33.33"), (50, "0.5"), (7, "0.07"), (0, "0"), (-525, "-5.25"), (100, "1"), (1_000, "10")] {
        assert_eq!(hundredths(n), written);
    }
    for (part, whole, written) in [(1, 3, "33.33"), (1, 1, "100"), (999_999, 1_000_000, "99.99"), (1, 1_000_000, "<0.01"), (0, 5, "0"), (3, 0, "?")] {
        assert_eq!(part_of(part, whole), written);
    }
    for (n, written) in [(1.0, "1"), (10.5, "10.5"), (0.0, "0"), (1e300, "1e300"), (1e-9, "1e-9")] {
        assert_eq!(number(n), written);
    }
}

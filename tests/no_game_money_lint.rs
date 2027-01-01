//! There is no money in the game (2026-12-24, docs/design/ship-stores.md).
//!
//! The operator: "Let's keep anything involving money to the real world only. Trading in HOS gameplay is
//! merely sharing build codes for whatever the item is." So the game has no credits, no prices and nothing
//! to buy or sell, and players do not trade across a window; things aboard are printed, shared, given by hand
//! and recycled. Real money keeps its places: Life's Market, the Wallet, tips and a server's own books.
//!
//! This holds the line:
//!
//! 1. THE SERVER takes no trade: no `/api/trade...` address, none of the old trade messages, and no table
//!    `trades`, `trade_orders` or `trade_history` is made (the migration that drops them stays).
//! 2. THE PLAYER carries no money: no `Wallet` component on a character, and no `credits` in a save.
//! 3. THE GAME'S DATA has no price: the price files are gone, no list has a price column, and no key of the
//!    game's own files is one of [`PRICE_KEYS`].
//! 4. THE WORDS of the game never say credits, a price, buying or selling: the groups of data/i18n/en.json in
//!    [`GAME_WORDS`], and Play's help topics. The few sentences that may are named in [`MAY_SAY`].
//!
//! A comment may tell the history. Std-only, compiled standalone like the other lints (`just lints`):
//!   CARGO_MANIFEST_DIR=<repo> rustc --test --edition 2021 tests/no_game_money_lint.rs
//!
//! SEEN RED: `the_checks_catch_what_they_are_for` gives each check the thing as it was and wants it caught.

use std::fs;
use std::path::{Path, PathBuf};

/// What the server and the apps once said to each other about trades.
const OLD_MESSAGES: &[&str] = &[
    "\"trade_request\"", "\"trade_response\"", "\"trade_update_items\"", "\"trade_confirm\"", "\"trade_cancel\"", "\"trade_data\"",
    "\"trade_complete\"", "'trade_request'", "'trade_response'", "'trade_update_items'", "'trade_confirm'", "'trade_cancel'", "/api/trade",
];

/// The one test that makes the old tables: it opens a server's database from before (its file's tests are not read).
const OLD_DATABASE_TEST: &str = "src/relay/storage/fleet_ledger.rs";

/// Files that held prices.
const PRICE_FILES: &[&str] = &["data/trade_goods.ron", "data/economy.ron", "schemas/economy.toml", "data/market/order_currencies.json"];

/// The game's lists and the files of its things, whose keys are read.
const GAME_DATA: &[&str] = &[
    "data/items.csv", "data/recipes.csv", "data/plants.csv", "data/creatures.csv", "data/materials.csv", "data/structures.csv",
    "data/components.csv", "data/equipment.csv", "data/game.csv", "data/things/columns.csv", "data/npcs.ron", "data/manufacturing.ron",
    "data/ship", "data/machines", "data/blueprints", "data/quests", "data/attacks", "data/vehicles", "data/homes", "data/printing",
    "data/asteroids", "data/npc", "data/food", "data/gameplay",
    "data/piping", "data/electrical.ron", "data/transportation.ron",
];

/// A column or a key that puts a price on something.
const PRICE_KEYS: &[&str] = &[
    "price", "prices", "credits", "base_value", "trade_value", "sell_value", "buy_price", "sell_price", "seed_value", "harvest_value",
    "cost_per_kg", "cost_per_m", "cost_per_m2", "cost_per_m3", "cost_per_meter", "cost_credits", "currency", "price_scale", "buyback", "shop_inventory", "trade_price_variance", "pays",
];

/// The groups of data/i18n/en.json a person reads in the game.
const GAME_WORDS: &[&str] = &[
    "abilities", "attack", "avatar", "campfire", "carry", "civilization", "colony", "combat", "construction", "cooking", "crafting", "animals",
    "effects_row", "farming", "first_steps", "fleet", "furniture_detail", "game", "game_example", "gameplay", "garden", "home_acts", "home_actions",
    "home_map", "home_outside", "home_systems", "household", "hud", "illness", "inventory", "livestock", "lock_gate", "medbay", "mining",
    "play_mode", "player", "preserving", "puzzle", "quests", "reach", "recycling", "refuge", "room_types", "shared_world", "ship_air",
    "ship_rooms", "ship_stores", "ship_zones", "sleep", "storage_card", "talk", "tank", "traffic_admin", "tram", "tram_stops", "treatment",
    "vessel", "weather", "where_you_live", "workshop", "world_prep", "wounds", "yard", "your_home",
];

/// The help topics about the game.
const GAME_TOPICS: &[&str] = &["avatar", "cheats", "colony", "game", "quests", "workshop", "your-home"];

/// Sentences that say there is no money, and the one about the real world's prices on Colony's Earth: what
/// each begins with, as group.key (a line of the help is its own key).
const MAY_SAY: &[&str] = &["workshop.no_money", "ship_stores.about", "colony.<strong>What things really cost</strong> (on Earth)"];

/// Words that mean money or a sale.
const MONEY_WORDS: &[&str] = &[
    "credits", "price", "prices", "priced", "buy", "buys", "buying", "bought", "sell", "sells", "selling", "sold", "vendor", "vendors",
    "merchant", "merchants", "for sale", "sell order", "sell orders", "currency",
];

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    fs::read_to_string(repo().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// Every file with one of `exts` under `rel` (a folder, or the file itself), repo-relative with `/`.
fn files(rel: &str, exts: &[&str]) -> Vec<String> {
    fn walk(at: &Path, exts: &[&str], out: &mut Vec<PathBuf>) {
        if at.is_file() {
            if at.extension().and_then(|x| x.to_str()).is_some_and(|x| exts.contains(&x)) {
                out.push(at.to_path_buf());
            }
            return;
        }
        let skip = at.file_name().and_then(|n| n.to_str()).is_some_and(|n| matches!(n, "vendor" | "node_modules" | "target"));
        let Ok(dir) = fs::read_dir(at) else { return };
        if !skip {
            for e in dir.flatten() {
                walk(&e.path(), exts, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(&repo().join(rel), exts, &mut out);
    let mut out: Vec<String> = out.iter().map(|p| p.strip_prefix(repo()).unwrap().to_string_lossy().replace('\\', "/")).collect();
    out.sort();
    out
}

/// A line that is only a comment, in Rust, JavaScript, HTML, RON or a CSV.
fn comment(line: &str) -> bool {
    let t = line.trim_start();
    !t.starts_with("#[") && ["//", "/*", "* ", "<!--", "#", "--"].iter().any(|c| t.starts_with(c))
}

/// The line without what a trailing `//` comment says (never cutting an address such as `https://`).
fn code(line: &str) -> &str {
    line.find(" // ").map_or(line, |at| &line[..at])
}

/// Whether `text` holds `word` as a whole word, whatever its letters' case.
fn has_word(text: &str, word: &str) -> bool {
    let low = text.to_lowercase();
    let part = |c: char| c.is_alphanumeric() || c == '_';
    low.match_indices(word).any(|(at, _)| !low[..at].chars().next_back().is_some_and(part) && !low[at + word.len()..].chars().next().is_some_and(part))
}

/// The lines of `text` that speak of a trade as the server and the apps once did.
fn trade_lines(text: &str) -> Vec<(usize, String)> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| !comment(l))
        .filter(|(_, l)| {
            let l = code(l);
            OLD_MESSAGES.iter().any(|m| l.contains(m))
                || ["trades", "trade_orders", "trade_history"].iter().any(|t| l.contains("CREATE TABLE") && has_word(l, t))
        })
        .map(|(n, l)| (n + 1, l.trim().to_string()))
        .collect()
}

/// The price keys of a data file: the columns a CSV's header names, or the `key:` of a RON or JSON line.
fn price_keys(rel: &str, text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut header = rel.ends_with(".csv");
    for (n, line) in text.lines().enumerate() {
        if line.trim().is_empty() || comment(line) {
            continue;
        }
        let l = code(line);
        if rel.ends_with(".csv") {
            // The header, and in the lists that name a key or a unit a row (columns.csv, game.csv), every cell.
            if header || rel.ends_with("columns.csv") || rel.ends_with("game.csv") {
                out.extend(l.split(',').map(str::trim).filter(|c| PRICE_KEYS.contains(c)).map(|c| (n + 1, c.to_string())));
            }
            header = false;
            continue;
        }
        for key in PRICE_KEYS {
            for form in [format!("{key}:"), format!("\"{key}\":")] {
                let whole = l.match_indices(&form).any(|(at, _)| !l[..at].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '"'));
                if whole {
                    out.push((n + 1, key.to_string()));
                }
            }
        }
    }
    out
}

/// The sentences of `groups` in a JSON file laid out as ours are (a group at two spaces) that speak of money:
/// (group.key, sentence).
fn money_sentences(json: &str, groups: &[&str], indent: usize) -> Vec<(String, String)> {
    let (mut group, mut out) = (String::new(), Vec::new());
    for line in json.lines() {
        let depth = line.len() - line.trim_start().len();
        let t = line.trim();
        let Some((key, value)) = t.strip_prefix('"').and_then(|r| r.split_once('"')) else { continue };
        if depth == indent && value.trim_start_matches(':').trim_start().starts_with('{') {
            group = key.to_string();
            continue;
        }
        if !groups.contains(&group.as_str()) {
            continue;
        }
        // "key": "sentence", or a bare "sentence" in a list.
        let sentence = match value.strip_prefix(": \"") {
            Some(s) => s,
            None if value.trim() == "," || value.trim().is_empty() => key,
            None => t,
        };
        let id = format!("{group}.{key}");
        if !MAY_SAY.iter().any(|m| id.starts_with(m)) && MONEY_WORDS.iter().any(|w| has_word(sentence, w)) {
            out.push((id.chars().take(80).collect(), sentence.chars().take(160).collect()));
        }
    }
    out
}

fn show(what: &str, hits: &[String]) {
    assert!(hits.is_empty(), "{what}\nThere is no money in the game (docs/design/ship-stores.md):\n  {}", hits.join("\n  "));
}

#[test]
fn the_server_and_the_apps_take_no_trade() {
    let mut read_files = 0;
    let mut hits = Vec::new();
    for (dir, exts) in [("src", &["rs"][..]), ("crates", &["rs"][..]), ("web", &["js", "html"][..])] {
        for f in files(dir, exts) {
            read_files += 1;
            let text = read(&f);
            let text = if f == OLD_DATABASE_TEST { text.split("#[cfg(test)]").next().unwrap_or_default() } else { &text };
            hits.extend(trade_lines(text).into_iter().map(|(n, l)| format!("{f}:{n}: {l}")));
        }
    }
    assert!(read_files > 1000, "only {read_files} files were read");
    assert!(read(OLD_DATABASE_TEST).contains("CREATE TABLE trades ("), "{OLD_DATABASE_TEST} makes no old table any more: read all of it");
    show("A trade between players is back:", &hits);
}

#[test]
fn a_character_carries_no_money_and_a_save_holds_none() {
    let parts = read("crates/humanity-core/src/ecs/components.rs");
    assert!(parts.contains("pub struct Controllable"), "the components are where they were");
    assert!(!parts.contains("pub struct Wallet"), "a character has a Wallet again");
    let save = read("crates/humanity-systems/src/persistence.rs");
    assert!(save.contains("pub struct WorldSave"), "the save is where it was");
    let hits: Vec<String> = save.lines().enumerate().filter(|(_, l)| !comment(l) && l.contains("pub credits")).map(|(n, l)| format!("persistence.rs:{}: {}", n + 1, l.trim())).collect();
    show("A save holds credits again:", &hits);
}

#[test]
fn no_data_of_the_game_has_a_price() {
    let mut hits: Vec<String> = PRICE_FILES.iter().filter(|f| repo().join(f).exists()).map(|f| format!("{f} is back")).collect();
    let mut read_files = 0;
    for place in GAME_DATA {
        let found = files(place, &["csv", "ron", "json"]);
        assert!(!found.is_empty(), "{place} is gone: take it off GAME_DATA");
        for f in found {
            read_files += 1;
            hits.extend(price_keys(&f, &read(&f)).into_iter().map(|(n, k)| format!("{f}:{n}: {k}")));
        }
    }
    assert!(read_files > 60, "only {read_files} data files were read");
    show("Something in the game has a price again:", &hits);
}

#[test]
fn no_words_of_the_game_speak_of_money() {
    let en = read("data/i18n/en.json");
    for g in GAME_WORDS {
        assert!(en.contains(&format!("\n  \"{g}\": {{")), "en.json has no group {g:?}: take it off GAME_WORDS");
    }
    let help = read("data/help/topics.json");
    for g in GAME_TOPICS {
        assert!(help.contains(&format!("\n    \"{g}\": {{")), "topics.json has no topic {g:?}: take it off GAME_TOPICS");
    }
    let mut hits: Vec<String> = money_sentences(&en, GAME_WORDS, 2).into_iter().map(|(k, s)| format!("en.json {k}: {s}")).collect();
    hits.extend(money_sentences(&help, GAME_TOPICS, 4).into_iter().map(|(k, s)| format!("topics.json {k}: {s}")));
    show("The game's words speak of money again:", &hits);
}

#[test]
fn the_checks_catch_what_they_are_for() {
    assert_eq!(trade_lines("        .route(\"/api/trades\", get(list))\n// \"/api/trades\" went\n").len(), 1, "the address");
    assert_eq!(trade_lines("    #[serde(rename = \"trade_request\")]\n    send(\"trade_cancel\"); // gone\n").len(), 2, "the messages");
    assert_eq!(trade_lines("CREATE TABLE IF NOT EXISTS trade_orders (id TEXT);\nDROP TABLE trades;\nCREATE TABLE market_trades (id TEXT);").len(), 1, "the table, not its removal");
    assert_eq!(price_keys("data/items.csv", "# price\nid,name,base_value\nrope_0,Rope,price\n"), vec![(2, "base_value".to_string())], "a column");
    assert_eq!(price_keys("data/things/columns.csv", "list,key,unit\nplants,seed_value,credits\n").len(), 2, "a unit");
    assert_eq!(price_keys("data/ship/stores.ron", "// price: 3\n(id: \"rope_0\", price: 3.0),\n(id: \"x\", floor_price_note: 1),\n"), vec![(2, "price".to_string())], "a key");
    assert_eq!(price_keys("data/quests/a.json", "  \"credits\": 50,\n").len(), 1, "a quest's pay");
    let en = "{\n  \"hud\": {\n    \"purse\": \"{{n}} credits\",\n    \"near\": \"Walk nearer\"\n  },\n  \"market\": {\n    \"price\": \"Price\"\n  },\n  \"workshop\": {\n    \"no_money\": \"Nothing is sold.\"\n  }\n}";
    assert_eq!(money_sentences(en, &["hud", "workshop"], 2), vec![("hud.purse".to_string(), "{{n}} credits\"".trim_end_matches(',').to_string() + ",")], "the purse, never the Market or the line that says there is none");
    let help = "  \"topics\": {\n    \"colony\": {\n      \"body\": [\n        \"<strong>Sell orders</strong> list game items at a price.\"\n      ]\n    }\n  }";
    assert_eq!(money_sentences(help, &["colony"], 4).len(), 1, "a line of the help");
}

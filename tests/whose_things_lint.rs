//! NOBODY TAKES WHAT IS ANOTHER PLAYER'S (2026-12-23; docs/design/game-modes.md, "No stealing"). The operator, that day:
//! "Players are disallowed from stealing from each other through the game."
//!
//! Everything a player asks of the shared world is a message of one kind or another, and the server takes them all in one
//! place (src/relay/relay.rs). Each has to say here whose things it can change. So whoever adds one answers the question
//! before it ships: anything that touches another player's things has to be refused by the server, unless they agreed to
//! it or gave a household permit.
//!
//! Std-only, compiled standalone like the other lints:
//!   CARGO_MANIFEST_DIR=<repo> rustc --test --edition 2021 tests/whose_things_lint.rs

use std::collections::BTreeMap;
use std::path::PathBuf;

/// Whose things a message can change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Whose {
    /// Nobody's: it asks, or it says where the sender is or how they look.
    Nobodys,
    /// The sender's own.
    Own,
    /// The ship's: its stores, its doors and guns, an attack on it.
    Ships,
    /// Both people's, and both agreed to it.
    BothAgreed,
    /// Whoever lives on the plot has said so in a household permit.
    ByPermit,
    /// Any, by the server's staff.
    Staffs,
}
use Whose::*;

const ANSWERS: &[(&str, Whose)] = &[
    ("game_attack_aim", Ships),
    ("game_attack_down", Own),
    ("game_attack_strike", Ships),
    ("game_attack_work", Ships),
    ("game_ban", Staffs),
    ("game_banned_list_request", Staffs),
    ("game_build", ByPermit),
    ("game_choose_home", Own),
    ("game_fleet_gives_request", Own),
    ("game_fleet_give", Own),
    ("game_fleet_give_adjust", Own),
    ("game_fleet_ledger_request", Nobodys),
    ("game_fleet_power", Own),
    ("game_fleet_totals_request", Staffs),
    ("game_home_request", Nobodys),
    ("game_interact", Ships),
    ("game_join", Own),
    ("game_leave", Own),
    ("game_look", Own),
    ("game_perceive", Nobodys),
    ("game_permit_check", Nobodys),
    ("game_pieces_request", Nobodys),
    ("game_position_update", Own),
    ("game_query_entity", Nobodys),
    ("game_query_inventory", Nobodys),
    ("game_release_plot", Staffs),
    ("game_unban", Staffs),
    ("game_unbuild", ByPermit),
    ("trade_cancel", BothAgreed),
    ("trade_confirm", BothAgreed),
    ("trade_list_request", Nobodys),
    ("trade_request", Nobodys),
    ("trade_response", BothAgreed),
    ("trade_update_items", Own),
];

/// Every `game_` and `trade_` message the arms in `src` take.
fn taken(src: &str) -> Vec<String> {
    let mut out: Vec<String> = src
        .lines()
        .filter(|l| l.trim_start().starts_with("Some(") && l.contains("=>"))
        .flat_map(|l| l.split('"').skip(1).step_by(2))
        .filter(|w| (w.starts_with("game_") || w.starts_with("trade_")) && w.chars().all(|c| c.is_ascii_lowercase() || c == '_'))
        .map(str::to_string)
        .collect();
    out.sort();
    out.dedup();
    out
}

/// RED 2026-12-23 with "game_unbuild" taken out of ANSWERS: "whose things can these change? ... ["game_unbuild"]".
#[test]
fn every_message_says_whose_things_it_can_change() {
    let at = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/relay/relay.rs");
    let found = taken(&std::fs::read_to_string(&at).expect("read src/relay/relay.rs"));
    assert!(found.len() > 25, "the arms are not where this looks for them: {found:?}");
    let answers: BTreeMap<&str, Whose> = ANSWERS.iter().copied().collect();
    let new: Vec<&String> = found.iter().filter(|m| !answers.contains_key(m.as_str())).collect();
    assert!(
        new.is_empty(),
        "whose things can these change? Add each to ANSWERS in tests/whose_things_lint.rs. If it is another player's, the server \
         has to refuse it unless they agreed or gave a household permit (docs/design/game-modes.md, \"No stealing\"): {new:?}"
    );
    let gone: Vec<&str> = answers.keys().copied().filter(|m| !found.iter().any(|f| f == m)).collect();
    assert!(gone.is_empty(), "the server takes these no longer, so they go from ANSWERS: {gone:?}");
}

#[test]
fn a_new_message_is_found() {
    let src = "  Some(\"trade_request\") => {\n  Some(kind @ (\"game_ban\" | \"game_steal\")) => {\n  Some(\"dm_put\") => {\n  let x = \"game_note\";\n";
    assert_eq!(taken(src), ["game_ban", "game_steal", "trade_request"]);
}

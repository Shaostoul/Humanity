//! NOBODY TAKES WHAT IS ANOTHER PLAYER'S (2026-12-23; docs/design/game-modes.md, "No stealing"). The operator, that day:
//! "Players are disallowed from stealing from each other through the game."
//!
//! Everything a player's game asks of the shared world and of its own account is a message of one kind or another,
//! and the server takes them all in one place (src/relay/relay.rs, the `Some("...") =>` arms). Each has to say here whose things
//! it can change. (Not read here: the typed messages, `RelayMessage`: chat, tasks, and what somebody offers on the Market.) So whoever adds one answers the question
//! before it ships: anything that touches another player's things has to be refused by the server, unless they gave a
//! household permit.
//!
//! Std-only, compiled standalone like the other lints:
//!   CARGO_MANIFEST_DIR=<repo> rustc --test --edition 2021 tests/whose_things_lint.rs

use std::collections::BTreeMap;
use std::path::PathBuf;

/// Whose things a message can change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Whose {
    /// Nobody's: it asks, it says where the sender is or how they look, or it is a blow, which takes no thing from anybody
    /// (crates/humanity-systems/src/people_blows.rs says what it does).
    Nobodys,
    /// The sender's own.
    Own,
    /// The ship's: its stores, its doors and guns, an attack on it.
    Ships,
    /// What somebody has put down for whoever wants it, or holds out to the sender (docs/design/game-modes.md, section 7.6).
    PutDown,
    /// Two people's, and both agreed to it, or one of them calls it off.
    BothAgreed,
    /// Whoever lives on the plot has said so in a household permit.
    ByPermit,
    /// Any, by the server's staff.
    Staffs,
}
use Whose::*;

const ANSWERS: &[(&str, Whose)] = &[
    ("call_credentials", Nobodys),
    ("cert_list", Own),
    ("cert_restore", Own),
    ("cert_revoke", Own),
    ("game_attack_aim", Ships),
    ("game_attack_down", Own),
    ("game_attack_strike", Ships),
    ("game_attack_work", Ships),
    ("game_ban", Staffs),
    ("game_banned_list_request", Staffs),
    ("game_bring", Own),
    ("game_build", ByPermit),
    ("game_choose_home", Own),
    ("game_fleet_gives_request", Own),
    ("game_fleet_give", Own),
    ("game_fleet_give_adjust", Own),
    ("game_fleet_ledger_request", Nobodys),
    ("game_fleet_power", Own),
    ("game_fleet_totals_request", Staffs),
    ("game_friends_homes", Nobodys),
    ("game_give_home_back", Own),
    ("game_home_guests", Own),
    ("game_home_request", Nobodys),
    ("game_house", Own),
    ("game_in_my_home", Nobodys),
    ("game_interact", Ships),
    ("game_here", Own),
    ("game_join", Own),
    ("game_knock", Nobodys),
    ("game_leave", Own),
    ("game_let_in", Own),
    ("game_look", Own),
    ("game_map_suns_request", Nobodys),
    ("game_move_home", Own),
    ("game_moves_had", Own),
    ("game_moves_request", Nobodys),
    ("game_perceive", Nobodys),
    ("game_lend_back", BothAgreed),
    ("game_offer_off", BothAgreed),
    ("game_own_home", Own),
    ("game_permit_check", Nobodys),
    ("game_pick_up", PutDown),
    ("game_pieces_request", Nobodys),
    ("game_position_update", Own),
    ("game_put_down", Own),
    ("game_query_entity", Nobodys),
    ("game_query_inventory", Nobodys),
    ("game_release_plot", Staffs),
    ("game_show_out", Own),
    ("game_star", Own),
    ("game_strike_person", Nobodys),
    ("game_take_bunk", Own),
    ("game_things_home", Own),
    ("game_transport_list", Own),
    ("game_unban", Staffs),
    ("game_unbuild", ByPermit),
    ("game_view_again", Nobodys),
    ("held_act", Staffs),
    ("held_list", Staffs),
    ("key_card_request", Nobodys),
    ("owner_change_accept", Staffs),
    ("owner_change_begin", Staffs),
    ("owner_change_cancel", Staffs),
    ("owner_change_decline", Staffs),
    ("owner_change_finish", Staffs),
    ("owner_claim", Staffs),
    ("block_list_put", Own),
    ("reach_set", Own),
    ("report_decide", Staffs),
    ("report_v2", Nobodys),
    ("reports_list", Staffs),
    ("skill_endorsements_request", Nobodys),
    ("skill_update", Own),
    ("skill_verify_request", Nobodys),
    ("skill_verify_response", Nobodys),
    ("sync_load", Own),
    ("sync_save", Own),
    ("task_comment", Own),
    ("task_create", Staffs),
    ("task_update", Staffs),
];

/// Every message the arms in `src` take, also an arm that goes on over several lines.
fn taken(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut arm = String::new();
    for line in src.lines().map(str::trim) {
        if arm.is_empty() && !line.starts_with("Some(\"") && !line.starts_with("Some(kind @") {
            continue;
        }
        arm.push_str(line);
        if let Some((names, _)) = arm.split_once("=>") {
            out.extend(names.split('"').skip(1).step_by(2).map(str::to_string));
            arm.clear();
        }
    }
    out.sort();
    out.dedup();
    out
}

/// RED 2026-12-23 with "game_unbuild" taken out of ANSWERS: "whose things can these change? ... ["game_unbuild"]".
#[test]
fn every_message_says_whose_things_it_can_change() {
    let at = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/relay/relay.rs");
    let found = taken(&std::fs::read_to_string(&at).expect("read src/relay/relay.rs"));
    assert!(found.len() > 50, "the arms are not where this looks for them: {found:?}");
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
    let src = "  Some(\"chest_look\") => say(\"hello\"),\n  Some(kind @ (\"game_ban\" | \"game_steal\")) => {\n  let x = \"game_note\";\n  \
               Some(\"chest_open\"\n    | \"chest_empty\") => {\n  Some(n) => n,\n";
    assert_eq!(taken(src), ["chest_empty", "chest_look", "chest_open", "game_ban", "game_steal"]);
}

//! data/chat_commands.json lists exactly the commands the server answers (2026-12-21, GitHub #91):
//! five hand-kept lists had drifted apart, offering `/me`, `/nick` and `/bio`, which did not exist.

use std::collections::BTreeSet;

use humanity_core::chat_commands::{groups, Runs};

/// The commands `relay.rs` answers: the string patterns of its command match.
fn answered() -> BTreeSet<String> {
    let src = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/src/relay/relay.rs")).unwrap();
    let body = &src[src.find("humanity_core::chat_commands::typed(trimmed)").expect("the command match")..];
    let body = &body[..body.find("Unknown command").expect("its last arm")];
    body.lines()
        .map(str::trim)
        .filter(|l| l.starts_with("\"/") && l.contains("=>"))
        .flat_map(|l| l.split("=>").next().unwrap().split('|').map(|p| p.trim().trim_matches('"').to_string()).collect::<Vec<_>>())
        .collect()
}

/// Seen red 2026-12-21 with `/nick` taken out of the file, and with a `/me` added to it.
#[test]
fn the_list_is_what_the_server_answers() {
    let listed: BTreeSet<String> = groups().iter().filter(|g| g.runs == Runs::Server).flat_map(|g| g.commands.iter().map(|c| c.cmd.clone())).collect();
    let answered = answered();
    assert!(answered.len() > 30, "the match was read: {answered:?}");
    assert_eq!(answered.difference(&listed).collect::<Vec<_>>(), Vec::<&String>::new(), "answered by the server and not in data/chat_commands.json");
    assert_eq!(listed.difference(&answered).collect::<Vec<_>>(), Vec::<&String>::new(), "in data/chat_commands.json and not answered by the server");
}

#[test]
fn help_lists_what_the_person_may_use() {
    let (everyone, staff, admin) = (super::help(""), super::help("mod"), super::help("admin"));
    assert!(everyone.contains("/nick <name>: Change the name people see") && !everyone.contains("/kick") && !everyone.contains("/recovery"), "{everyone}");
    assert!(staff.contains("/kick") && !staff.contains("/wipe"), "{staff}");
    assert!(admin.contains("/kick") && admin.contains("/wipe-all") && admin.contains("/server-trust <id> <0-3>"), "{admin}");
}

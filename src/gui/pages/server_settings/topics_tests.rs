// Child of pages/server_settings/topics.rs: the data file and the code hold the same parts, and each person
// sees what is theirs.

use super::*;
use std::collections::BTreeSet;

fn ids(file: &File, role: &str) -> Vec<String> {
    file.seen_by(role).iter().flat_map(|(_, topics)| topics.iter().map(|t| t.id.clone())).collect()
}

/// NOTHING IS LOST: every part the page can draw stands in exactly one topic, and every part a topic names can
/// be drawn. The file in the data folder reads as the built-in one does.
/// Seen red 2026-12-25 with a part under a name the file does not know.
#[test]
fn every_part_stands_in_exactly_one_topic() {
    let file = read();
    let parts: Vec<&str> = file.headings.iter().flat_map(|h| &h.topics).flat_map(|t| &t.parts).map(|p| p.id.as_str()).collect();
    let named: BTreeSet<&str> = parts.iter().copied().collect();
    let drawn: BTreeSet<&str> = super::super::PARTS.iter().map(|(id, ..)| *id).collect();
    assert_eq!(named.len(), parts.len(), "a part stands in two topics: {parts:?}");
    assert_eq!(drawn.len(), super::super::PARTS.len(), "two parts share an id");
    assert_eq!(named, drawn, "the file's parts and the page's");
    let topics: BTreeSet<&str> = file.headings.iter().flat_map(|h| &h.topics).map(|t| t.id.as_str()).collect();
    assert_eq!(topics.len(), file.headings.iter().map(|h| h.topics.len()).sum::<usize>(), "a topic's id is its own");
}

/// NOBODY SEES AN ENTRY THEY MAY NOT USE: a member has the three about themselves and who runs the server; a
/// moderator what they may do, and no more; an admin everything but the owner's; the owner all of it. The
/// server's own spelling "moderator" counts, and so does a role it adds that is no staff.
/// Seen red 2026-12-25 with the reports shown to everybody.
#[test]
fn everybody_sees_what_is_theirs() {
    let file = built_in();
    let member = ids(&file, "member");
    assert_eq!(member, ["you", "inviting", "operator"]);
    assert_eq!(ids(&file, "donor"), member, "a role that is no staff sees what a member does");
    let moderator = ids(&file, "mod");
    assert_eq!(moderator, ["overview", "you", "inviting", "operator", "channels", "reports", "members", "muted"]);
    assert_eq!(ids(&file, "moderator"), moderator, "both spellings of moderator");
    let channels = file.headings.iter().flat_map(|h| &h.topics).find(|t| t.id == "channels").expect("a topic");
    assert_eq!(channels.parts_for("mod").map(|p| p.id.as_str()).collect::<Vec<_>>(), ["pin"], "of Channels, a moderator has the pin");
    let (admin, owner) = (ids(&file, "admin"), ids(&file, "owner"));
    let theirs: Vec<&String> = owner.iter().filter(|t| !admin.contains(t)).collect();
    assert_eq!(theirs, ["books", "giving"], "the owner's own topics");
    assert_eq!(owner.len(), file.headings.iter().map(|h| h.topics.len()).sum::<usize>(), "the owner sees all of it");
}

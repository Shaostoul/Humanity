// Child of engine/org_mail_tests.rs (#[path]): organisations rung 3g between desktop apps, with the
// two-app and the door harnesses above (docs/design/organisations.md section 8c.1): an
// organisation's chat lines and announcements, each test seen failing once on purpose, recorded at
// the test.

use super::*;
use crate::gui::pages::chat::org_chat;
use crate::gui::ChatMessage;

/// Ana founds `name` and brings Bo in (named "Bo" in the directory); both apps hold the same log.
fn ana_and_bo(name: &str, n: (u8, u8)) -> (GuiState, Receiver<String>, (crate::net::keys::IdentityKeys, String), GuiState, Receiver<String>, (crate::net::keys::IdentityKeys, String), String) {
    let ((sa, ka), (sb, kb)) = (identity(n.0), identity(n.1));
    let (mut a, sent_a) = app(sa.secret(), &ka, &[(sb.secret(), &kb)]);
    let (mut b, sent_b) = app(sb.secret(), &kb, &[(sa.secret(), &ka)]);
    let org = a.chat.orgs_page.found(&sa, name, "", Directory::Members).expect("founds");
    let (inv, _) = a.chat.orgs_page.sign(&sa, &org, Act::Invite { who: hex::decode(&kb).unwrap(), role: MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
    deliver(&mut a, &sent_a, &mut b, &kb, sb.secret());
    b.chat.orgs_page.sign(&sb, &org, Act::Accept { invite: inv.object_id().unwrap().to_hex() }).unwrap();
    b.chat.orgs_page.sign(&sb, &org, Act::Listing { name: "Bo".into(), level: humanity_protocol::org::Listing::Members }).unwrap();
    deliver(&mut b, &sent_b, &mut a, &ka, sa.secret());
    deliver(&mut a, &sent_a, &mut b, &kb, sb.secret());
    a.chat.orgs_page.sign(&sa, &org, Act::Listing { name: "Ana".into(), level: humanity_protocol::org::Listing::Members }).unwrap();
    deliver(&mut a, &sent_a, &mut b, &kb, sb.secret());
    (a, sent_a, (sa, ka), b, sent_b, (sb, kb), org)
}

/// The rows the Chat shows for `org`'s conversation, as `gs` projects them (chat/org_chat.rs).
fn shown(gs: &mut GuiState, org: &str) -> Vec<ChatMessage> {
    let channel = format!("org:{org}");
    gs.chat.chat_active_channel = channel.clone();
    org_chat::project(gs, &channel);
    gs.chat.chat_messages.iter().filter(|m| m.channel == channel).cloned().collect()
}

fn texts(gs: &GuiState, org: &str) -> Vec<String> {
    gs.chat.orgs_page.chat(org).map(|b| b.chat.lines().iter().map(|k| k.line.text.clone()).collect()).unwrap_or_default()
}

/// A MEMBER'S LINE SHOWS UNDER `org:<id>`, NEVER AS A DIRECT MESSAGE (rung 3g): Ana says a line in
/// the Cart crew's chat; the sealed note reaches Bo's app, which screens it from the DMs (no
/// conversation, no message row elsewhere) and keeps the line; Bo's Groups row is unread until the
/// conversation is open; the row is Ana's, named as the directory names her; a notice waits for the
/// live path (`org_line`, conversation `org:<id>`). Bo's reply names the line it answers, and Ana's
/// row shows it as a reply. Five lines Ana says before the pump share ONE note to Bo.
/// Seen red 2026-12-14 with the rows' sender keys left empty (`keys_by_did`'s answer unused in
/// chat/org_chat.rs `rows_of`): "the row is Ana's" failed (the key empty); with `is_private_channel`
/// not knowing `org:` it fails at "a private conversation" too.
#[test]
fn a_members_line_shows_under_the_organisations_channel_never_as_a_dm() {
    let (mut a, sent_a, (sa, ka), mut b, sent_b, (sb, kb), org) = ana_and_bo("Cart crew", (201, 202));
    b.chat.orgs_page.heard.clear();
    let line = a.chat.orgs_page.say(&crate::net::keys::IdentityKeys::from_seed(sa.secret()).unwrap(), &org, "Cans at nine", None).expect("Ana says a line");
    assert_eq!(deliver(&mut a, &sent_a, &mut b, &kb, sb.secret()), 1, "one note to Bo");
    assert_eq!(texts(&b, &org), vec!["Cans at nine".to_string()], "Bo keeps Ana's line");
    assert!(b.chat.chat_dms.is_empty(), "no direct message conversation");
    assert!(!b.chat.chat_messages.iter().any(|m| m.content == "Cans at nine"), "no row anywhere until the conversation is open");
    assert_eq!(b.chat.orgs_page.unread(&org), 1, "Bo's Groups row is unread");
    let heard = b.chat.orgs_page.heard.last().expect("a notice waits for the live path");
    assert_eq!((heard.kind.as_str(), heard.conversation.as_str(), heard.sender.as_str(), heard.room_name.as_str()), ("org_line", format!("org:{org}").as_str(), "Ana", "Cart crew"));
    let rows = shown(&mut b, &org);
    let row = rows.iter().find(|m| m.content == "Cans at nine").expect("the line is a row of the organisation's conversation");
    assert!((row.sender_key.as_str(), row.sender_name.as_str(), row.group_object_id.as_str()) == (ka.as_str(), "Ana", line.id.as_str()), "the row is Ana's: her key, her listed name, the line's id (key {:.16})", row.sender_key);
    assert!(crate::gui::pages::chat::is_private_channel(&row.channel), "a private conversation");
    assert_eq!(b.chat.orgs_page.unread(&org), 0, "open, it is read");
    assert_eq!(rows[0].origin.voice().map(|v| v.key()), Some("chat.org_joined_later"), "Bo joined after it began: the line at the top says so");

    b.chat.orgs_page.say(&crate::net::keys::IdentityKeys::from_seed(sb.secret()).unwrap(), &org, "On my way", Some(&line.id)).expect("Bo replies");
    deliver(&mut b, &sent_b, &mut a, &ka, sa.secret());
    let rows = shown(&mut a, &org);
    let reply = rows.iter().find(|m| m.content == "On my way").expect("Bo's reply reaches Ana");
    assert_eq!(reply.reply_to.as_ref().map(|r| (r.sender_key.as_str(), r.timestamp_ms)), Some((ka.as_str(), line.ts)), "shown as a reply to Ana's line");
    assert_eq!(rows[0].origin.voice().map(|v| v.key()), Some("chat.org_start"), "Ana founded it: the start of the chat");

    for n in 0..5 {
        a.chat.orgs_page.say(&crate::net::keys::IdentityKeys::from_seed(sa.secret()).unwrap(), &org, &format!("Line {n}"), None).unwrap();
    }
    assert_eq!(deliver(&mut a, &sent_a, &mut b, &kb, sb.secret()), 1, "five lines to one member share one note");
    assert_eq!(texts(&b, &org).len(), 7);
}

/// ONLY A MEMBER'S LINES, AND NOT FROM SOMEONE SWITCHED OFF, ON EITHER PATH (rung 3g): a stranger's
/// line by the ordinary path is dropped; Ana turns Bo off and Bo's line by the ordinary path is not
/// kept; through the door, Cy turns Bo off and Bo's door note's line is dropped while Ana (who did not)
/// keeps it. (A stranger's note is set aside by the arrival rule before the chat's rule is asked; the
/// chat's own member check is held by the fixture's invitee in gui/org_mail_tests.rs.)
/// Seen red 2026-12-14 with `ordinary_gate`'s switch check taken out (gui/org_door.rs): "a
/// switched-off member's line by the ordinary path is not kept" failed.
#[test]
fn a_strangers_or_switched_off_senders_line_is_dropped_on_both_paths() {
    // The ordinary path: a stranger, then a member Ana switched off.
    let (mut a, _sent_a, (sa, ka), mut b, sent_b, (sb, kb), org) = ana_and_bo("Cart crew", (203, 204));
    let (sc, kc) = identity(205);
    let (mut c, sent_c) = app(sc.secret(), &kc, &[(sa.secret(), &ka)]);
    let stranger = humanity_protocol::org_chat::Line::new([9; 16], now_ms(), "Buy my cans", None).unwrap();
    c.chat.orgs_page.queue(vec![OutItem { org: org.clone(), to: ka.clone(), say: vec![stranger], ..OutItem::default() }]);
    assert_eq!(deliver(&mut c, &sent_c, &mut a, &ka, sa.secret()), 1, "set up: the stranger's note reached Ana's app");
    assert!(texts(&a, &org).is_empty(), "a stranger's line is dropped");
    a.chat.orgs_page.door_edit(|r| r.set_switch(&org, &kb, true, &[]));
    b.chat.orgs_page.say(&crate::net::keys::IdentityKeys::from_seed(sb.secret()).unwrap(), &org, "Switched off", None).unwrap();
    assert!(deliver(&mut b, &sent_b, &mut a, &ka, sa.secret()) >= 1, "set up: Bo's note reached Ana's app");
    assert!(texts(&a, &org).is_empty(), "a switched-off member's line by the ordinary path is not kept");

    // The door: Ana brings Bo and Cy in; Bo and Cy are no friends, so their notes go through passes.
    let ids: Vec<(crate::net::keys::IdentityKeys, String)> = (206..209).map(identity).collect();
    let mut nodes = nodes_for(&ids);
    let (ana, bo, cy) = (0, 1, 2);
    let friends = [(ana, bo), (ana, cy)];
    let mut held = Vec::new();
    let org = nodes[ana].gs.chat.orgs_page.found(&crate::net::keys::IdentityKeys::from_seed(ids[ana].0.secret()).unwrap(), "Allotment", "", Directory::Members).expect("founds");
    for who in [bo, cy] {
        let k = hex::decode(&nodes[who].key).unwrap();
        let (inv, _) = nodes[ana].gs.chat.orgs_page.sign(&crate::net::keys::IdentityKeys::from_seed(ids[ana].0.secret()).unwrap(), &org, Act::Invite { who: k, role: MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
        settle(&mut nodes, &friends, &mut held, 20, DAY);
        nodes[who].gs.chat.orgs_page.sign(&crate::net::keys::IdentityKeys::from_seed(ids[who].0.secret()).unwrap(), &org, Act::Accept { invite: inv.object_id().unwrap().to_hex() }).unwrap();
        settle(&mut nodes, &friends, &mut held, 40, DAY);
    }
    nodes[bo].gs.chat.orgs_page.say(&crate::net::keys::IdentityKeys::from_seed(ids[bo].0.secret()).unwrap(), &org, "Through the door", None).unwrap();
    settle(&mut nodes, &friends, &mut held, 20, DAY);
    assert_eq!(texts(&nodes[cy].gs, &org), vec!["Through the door".to_string()], "set up: Bo's line reaches Cy through the door");
    let bo_key = nodes[bo].key.clone();
    nodes[cy].gs.chat.orgs_page.door_edit(|r| r.set_switch(&org, &bo_key, true, &[]));
    nodes[bo].gs.chat.orgs_page.say(&crate::net::keys::IdentityKeys::from_seed(ids[bo].0.secret()).unwrap(), &org, "After the switch", None).unwrap();
    settle(&mut nodes, &friends, &mut held, 20, DAY);
    assert_eq!(texts(&nodes[cy].gs, &org), vec!["Through the door".to_string()], "a switched-off member's line through the door is dropped");
    assert_eq!(texts(&nodes[ana].gs, &org), vec!["Through the door".to_string(), "After the switch".into()], "Ana, who did not switch Bo off, keeps it");
}

/// A NEWCOMER SEES NO EARLIER LINES (rung 3g, section 8c.1): Ana and Mo talk; Nel joins through the
/// door; Nel's app holds none of the lines said before, and the line at the top of Nel's conversation
/// says why; a line said after reaches Nel. Seen red 2026-12-14 with the join carrying the chat so
/// far (the inviter's `forward_joins` queuing every kept line to the newcomer beside the join's
/// stream, the break made for the test): "Nel holds no line said before Nel joined" failed.
#[test]
fn a_newcomer_sees_no_earlier_lines() {
    let ids: Vec<(crate::net::keys::IdentityKeys, String)> = (211..214).map(identity).collect();
    let mut nodes = nodes_for(&ids);
    let (ana, mo, nel) = (0, 1, 2);
    let friends = [(ana, mo), (ana, nel)];
    let mut held = Vec::new();
    let org = nodes[ana].gs.chat.orgs_page.found(&crate::net::keys::IdentityKeys::from_seed(ids[ana].0.secret()).unwrap(), "Choir", "", Directory::Members).expect("founds");
    let join = |nodes: &mut Vec<Node>, held: &mut Vec<(usize, Value)>, who: usize| {
        let k = hex::decode(&nodes[who].key).unwrap();
        let (inv, _) = nodes[ana].gs.chat.orgs_page.sign(&crate::net::keys::IdentityKeys::from_seed(ids[ana].0.secret()).unwrap(), &org, Act::Invite { who: k, role: MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
        settle(nodes, &friends, held, 20, DAY);
        nodes[who].gs.chat.orgs_page.sign(&crate::net::keys::IdentityKeys::from_seed(ids[who].0.secret()).unwrap(), &org, Act::Accept { invite: inv.object_id().unwrap().to_hex() }).unwrap();
        settle(nodes, &friends, held, 40, DAY);
    };
    join(&mut nodes, &mut held, mo);
    nodes[ana].gs.chat.orgs_page.say(&crate::net::keys::IdentityKeys::from_seed(ids[ana].0.secret()).unwrap(), &org, "Rehearsal moved", None).unwrap();
    nodes[mo].gs.chat.orgs_page.say(&crate::net::keys::IdentityKeys::from_seed(ids[mo].0.secret()).unwrap(), &org, "Thanks", None).unwrap();
    settle(&mut nodes, &friends, &mut held, 20, DAY);
    assert_eq!(texts(&nodes[mo].gs, &org).len(), 2, "set up: Mo holds both lines");
    join(&mut nodes, &mut held, nel);
    let nel_key = hex::decode(&nodes[nel].key).unwrap();
    assert!(nodes[nel].gs.chat.orgs_page.state_of(&org).is_some_and(|st| st.member(&nel_key).is_some()), "set up: Nel is a member");
    assert!(texts(&nodes[nel].gs, &org).is_empty(), "Nel holds no line said before Nel joined");
    let rows = shown(&mut nodes[nel].gs, &org);
    assert_eq!(rows.first().and_then(|m| m.origin.voice()).map(|v| v.key()), Some("chat.org_joined_later"), "and the conversation says why");
    nodes[mo].gs.chat.orgs_page.say(&crate::net::keys::IdentityKeys::from_seed(ids[mo].0.secret()).unwrap(), &org, "Welcome, Nel", None).unwrap();
    settle(&mut nodes, &friends, &mut held, 20, DAY);
    assert_eq!(texts(&nodes[nel].gs, &org), vec!["Welcome, Nel".to_string()], "a line said after reaches Nel");
}

/// THE DAY'S DOOR ALLOWANCE USED UP KEEPS THE LINE, AND THE COMPOSER SAYS SO (rung 3g, section
/// 8c.3): Bo's line goes as a note; the relay refuses it for the day's door budget; the line waits
/// in Bo's outbox (nothing goes until the relay's next day), and the composer of the organisation's
/// conversation says the allowance is used up; on the next day it goes and Ana keeps it.
/// Seen red 2026-12-14 with the sent note's lines left out of the item kept for its answer (`say` of
/// the sent item empty in engine/org_mail.rs): "the line waits" failed (left 0, right 1).
#[test]
fn a_door_budget_refusal_keeps_the_line_and_says_so() {
    use crate::net::put_answers::Answer;
    let (mut a, _sent_a, (sa, ka), mut b, sent_b, (sb, _kb), org) = ana_and_bo("Cart crew", (215, 216));
    b.chat.orgs_page.door_live.today = Some(DAY);
    b.chat.orgs_page.say(&crate::net::keys::IdentityKeys::from_seed(sb.secret()).unwrap(), &org, "Bring gloves", None).unwrap();
    b.chat.pass_pacer = Default::default();
    pump(&mut b, std::time::Instant::now());
    assert_eq!(opened(&sent_b, &ka, sa.secret()).len(), 1, "set up: the note went");
    // The newest note to Ana waiting for its answer is the line's (the harness answers none, so the
    // set-up's notes wait too; my own mailbox's copy waits for none).
    let reference = b.chat.orgs_page.mail.sent.iter().rev().find(|(_, it, _)| it.to == ka).map(|(r, _, _)| r.clone()).expect("set up: the note to Ana waits for its answer");
    assert!(on_answer(&mut b, &Answer::Refused(reference, "door_budget".into())));
    assert_eq!(b.chat.orgs_page.lines_waiting(&org), 1, "the line waits");
    assert_eq!(org_chat::waiting_words(&b, &org).map(|(_, held)| held), Some(true), "the composer says the day's allowance is used up");
    b.chat.pass_pacer = Default::default();
    pump(&mut b, std::time::Instant::now());
    assert!(opened(&sent_b, &ka, sa.secret()).is_empty(), "nothing goes until the relay's next day");
    b.chat.orgs_page.door_live.today = Some(DAY + 1);
    assert_eq!(org_chat::waiting_words(&b, &org).map(|(_, held)| held), Some(false), "a new day: it waits only to go");
    deliver(&mut b, &sent_b, &mut a, &ka, sa.secret());
    assert_eq!(texts(&a, &org), vec!["Bring gloves".to_string()], "and goes, and Ana keeps it");
}

/// THE ANNOUNCEMENT TICK: ONLY WITH `announce.post`, AND IT SIGNS AN `announce` ENTRY (rung 3g,
/// section 8c.1): Bo, a member, has no tick, and a tick left on sends his text as a line; Ana, the
/// owner, ticks it and sends: a signed `announce` entry, not a line, which reaches Bo's app as news
/// (`org_news`), stands at the top of his conversation (the strip's newest) and is in its timeline as
/// a card marked Announcement. Seen red 2026-12-14 with `send` ignoring the tick (its announcement
/// branch never taken): "the tick is cleared once it went" failed.
#[test]
fn the_announcement_tick_needs_announce_post_and_signs_an_announce_entry() {
    let (mut a, sent_a, (sa, ka), mut b, sent_b, (sb, kb), org) = ana_and_bo("Cart crew", (217, 218));
    assert!(!org_chat::may_announce(&mut b, &org), "Bo has no tick");
    assert!(org_chat::may_announce(&mut a, &org), "Ana has");
    b.chat.orgs_page.announce_tick = true;
    assert!(org_chat::send(&mut b, &org, "Not an announcement"));
    assert!(state(&mut b, &org).announcements.is_empty(), "a tick Bo may not have signs nothing");
    deliver(&mut b, &sent_b, &mut a, &ka, sa.secret());
    assert_eq!(texts(&a, &org), vec!["Not an announcement".to_string()], "it went as a line");

    b.chat.orgs_page.heard.clear();
    a.chat.orgs_page.announce_tick = true;
    assert!(org_chat::send(&mut a, &org, "Cart day moves to Sunday"));
    assert!(!a.chat.orgs_page.announce_tick, "the tick is cleared once it went");
    let st = state(&mut a, &org);
    let ann = st.announcements.values().find(|x| x.text == "Cart day moves to Sunday").expect("an announce entry is signed");
    assert_eq!(hex::encode(&ann.by), ka);
    assert_eq!(texts(&a, &org), vec!["Not an announcement".to_string()], "not a line");
    deliver(&mut a, &sent_a, &mut b, &kb, sb.secret());
    assert_eq!(b.chat.orgs_page.heard.last().map(|c| (c.kind.as_str(), c.text.as_str())), Some(("org_news", "Cart day moves to Sunday")), "news for Bo's live path");
    let bst = state(&mut b, &org);
    assert_eq!(org_chat::newest_announcement(&bst).map(|x| x.text.as_str()), Some("Cart day moves to Sunday"), "the strip's newest");
    let rows = shown(&mut b, &org);
    assert!(rows.iter().any(|m| m.announcement && m.content == "Cart day moves to Sunday" && m.sender_name == "Ana"), "a card in the timeline, marked Announcement");
}

/// A BLOCKED PERSON'S LINES ARE HIDDEN (rung 3g): Bo blocks Ana; her next line is kept (Bo's copy
/// stays whole) but its row is hidden like every blocked person's, and it raises no notice.
/// Seen red 2026-12-14 with the rows' sender keys left empty (`keys_by_did`'s answer unused): "Ana's
/// line is hidden" failed.
#[test]
fn a_blocked_persons_lines_are_hidden() {
    let (mut a, sent_a, (sa, ka), mut b, _sent_b, (sb, kb), org) = ana_and_bo("Cart crew", (219, 220));
    b.chat.block_list = Some(crate::net::block_list::BlockList::in_temp(&crate::net::keys::IdentityKeys::from_seed(sb.secret()).unwrap(), &kb, "org-chat"));
    crate::engine::block::block(&mut b, &ka);
    b.chat.orgs_page.heard.clear();
    a.chat.orgs_page.say(&crate::net::keys::IdentityKeys::from_seed(sa.secret()).unwrap(), &org, "Hello Bo", None).unwrap();
    deliver(&mut a, &sent_a, &mut b, &kb, sb.secret());
    assert_eq!(texts(&b, &org), vec!["Hello Bo".to_string()], "set up: the line is kept");
    assert!(b.chat.orgs_page.heard.is_empty(), "no notice from someone blocked");
    let rows = shown(&mut b, &org);
    let row = rows.iter().find(|m| m.content == "Hello Bo").expect("set up: projected");
    assert!(crate::engine::block::hides_message(&b, row), "Ana's line is hidden");
}

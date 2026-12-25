//! Finding and adding people on a phone (chat/people.rs and its children, 2026-11-30): the list and
//! its search, the People button and the list as drawn at the operator's phone size, Add on a card
//! sending the request only when tapped, and a group's invitation drawn with Join and never as its
//! ticket. Each test was seen to fail before it passed; what it saw red is in its comment. The red
//! run (2026-11-30) applied every test's own break at once (one build), so where two breaks touch
//! one test its comment says which failure showed first.

use super::*;
use crate::gui::ChatUser;

/// The operator's phone, in points.
const PHONE: egui::Vec2 = egui::vec2(412.0, 915.0);

fn key(n: u8) -> String {
    format!("{n:02x}").repeat(32)
}

fn user(name: &str, k: &str, status: &str) -> ChatUser {
    ChatUser { name: name.into(), public_key: k.into(), role: String::new(), status: status.into() }
}

/// A village server: me, Ana (online), Ben (offline, a friend), Cora (online, a friend), Dan
/// (offline).
fn village() -> GuiState {
    let mut s = GuiState::default();
    s.profile.profile_public_key = key(1);
    s.chat.connected_server_url = "https://united-humanity.us".into();
    s.chat.chat_users = vec![user("Me", &key(1), "online"), user("Ana", &key(2), "online"), user("Ben", &key(3), "offline"), user("Cora", &key(4), "online"), user("Dan", &key(5), "offline")];
    s.chat.chat_friends = vec![user("Ben", &key(3), "offline"), user("Cora", &key(4), "online")];
    s.chat.chat_channels = vec![crate::gui::state_types::ChatChannel { id: "global".into(), name: "global".into(), ..Default::default() }];
    s.chat.chat_active_channel = "global".into();
    s
}

fn names(rows: &[Row]) -> Vec<&str> {
    rows.iter().map(|r| r.name.as_str()).collect()
}

/// THE SEARCH KEEPS THE NAMES THAT HOLD WHAT IS TYPED, in any case, spaces around it ignored, and a
/// key's start of eight hex characters or more; the list without a search is who is online now,
/// then friends, then everyone else, me never.
///
/// Seen red 2026-11-30 with `matches` comparing without lowering the case, in the run that also took
/// out the list's each-person-once checks, which showed first: the list without a search (left
/// ["Ana", "Cora", "Cora", "Ben", "Ana", "Cora", "Ben", "Dan"], right ["Ana", "Cora", "Ben", "Dan"]).
/// The website's twin saw the case break alone: the search for "an" left ["Dan"].
#[test]
fn the_search_keeps_the_names_that_hold_it() {
    let s = village();
    let all = rows(&s, "");
    assert_eq!(names(&all), ["Ana", "Cora", "Ben", "Dan"], "online now, then friends, then everyone else");
    assert_eq!(all.iter().map(|r| r.section).collect::<Vec<_>>(), [Section::Here, Section::Here, Section::Friends, Section::Others]);
    assert_eq!(names(&rows(&s, "an")), ["Ana", "Dan"], "a part of a name, anywhere in it");
    assert_eq!(names(&rows(&s, "ANA")), ["Ana"], "ANA finds Ana");
    assert_eq!(names(&rows(&s, "  cora ")), ["Cora"], "spaces around are ignored");
    assert_eq!(names(&rows(&s, &key(4)[..8])), ["Cora"], "a key's start");
    assert!(rows(&s, "0404").is_empty(), "four hex characters are no key's start, and no name holds them");
    assert!(rows(&s, "zed").is_empty());
    assert!(!rows(&s, "").iter().any(|r| r.key == key(1)), "I am never in the list");
}

/// EACH PERSON ONCE, and the open group's members or the open conversation's other person first:
/// a key listed twice by the server and again as a friend is one row; a group's member the app has
/// no name for is listed by the start of their key.
///
/// Seen red 2026-11-30 without the checks against the rows already placed: "Ana is listed once"
/// (left 5, right 1).
#[test]
fn each_person_once_and_the_conversation_first() {
    let mut s = village();
    s.chat.chat_users.push(user("Ana", &key(2), "online"));
    s.chat.chat_friends.push(user("Ana", &key(2), "online"));
    assert_eq!(rows(&s, "").iter().filter(|r| r.key == key(2)).count(), 1, "Ana is listed once");

    s.chat.p2p_groups = vec![crate::net::api_v2::P2pGroupInfo { group_id: "g1".into(), name: "Garden".into(), members: vec![key(1), key(5), key(6)], is_creator: false }];
    s.chat.chat_active_channel = "p2pgroup:g1".into();
    assert_eq!(here_of(&s), Here::Group("Garden".into()));
    let here: Vec<Row> = rows(&s, "").into_iter().filter(|r| r.section == Section::Here).collect();
    let mut keys: Vec<String> = here.iter().map(|r| r.key.clone()).collect();
    keys.sort();
    assert_eq!(keys, [key(5), key(6)], "the group's members, me left out");
    assert!(here.iter().all(|r| !r.name.is_empty()), "a member with no known name is listed by their key's start");

    s.chat.chat_active_channel = format!("dm:{}", key(3));
    assert_eq!(here_of(&s), Here::Conversation);
    assert_eq!(names(&rows(&s, "")[..1]), ["Ben"], "the conversation's other person first");
}

fn headless() -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    (ctx, theme)
}

fn tap(at: egui::Pos2) -> Vec<egui::Event> {
    let b = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    vec![egui::Event::PointerMoved(at), b(true), b(false)]
}

/// One headless phone frame of `draw` with `events` arriving.
fn frame(ctx: &egui::Context, events: Vec<egui::Event>, draw: &mut dyn FnMut(&egui::Context)) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, PHONE)), events, ..Default::default() };
    ctx.run_pass(input, |ctx| draw(ctx))
}

fn settle(ctx: &egui::Context, draw: &mut dyn FnMut(&egui::Context)) -> egui::FullOutput {
    let mut out = frame(ctx, vec![], draw);
    for _ in 0..3 {
        out = frame(ctx, vec![], draw);
    }
    out
}

/// Where the text exactly `text` is drawn, if it is.
fn drawn_text(out: &egui::FullOutput, text: &str) -> Option<egui::Rect> {
    crate::gui::screen_surface::find_text_in_shapes(&out.shapes, text).filter(|f| f.text == text).map(|f| f.rect)
}

/// Whether any drawn text holds `needle`.
fn any_text_holds(out: &egui::FullOutput, needle: &str) -> bool {
    fn walk(shape: &egui::Shape, needle: &str) -> bool {
        match shape {
            egui::Shape::Text(t) => t.galley.text().contains(needle),
            egui::Shape::Vec(v) => v.iter().any(|s| walk(s, needle)),
            _ => false,
        }
    }
    out.shapes.iter().any(|cs| walk(&cs.shape, needle))
}

/// THE PEOPLE BUTTON OPENS A SEARCHABLE LIST OF FINGER-TALL ROWS, and a tap on a person opens their
/// card: on the operator's phone (412 x 915) the header's People button is a finger wide and tall,
/// beside the title and the menu, not over them; its tap puts the list up in place of the
/// conversation, each row at least the theme's touch target tall; typing in the search leaves only
/// the people whose name holds it; a row's tap opens that person's card; Close comes back.
///
/// Seen red 2026-11-30 with the header drawing no People button: "the header's People button is
/// drawn".
#[test]
fn the_people_button_opens_a_searchable_list() {
    let (ctx, theme) = headless();
    let mut s = village();
    let mut draw = |ctx: &egui::Context| super::super::phone::columns(ctx, &theme, &mut s);
    let _ = settle(&ctx, &mut draw);
    let people = super::super::phone::drawn(&ctx, "people").expect("the header's People button is drawn");
    let (title, menu) = (super::super::phone::drawn(&ctx, "title").unwrap(), super::super::phone::drawn(&ctx, "room_menu").unwrap());
    assert!(people.width() >= theme.touch_target && people.height() >= theme.touch_target, "a finger wide and tall: {people:?}");
    assert!(title.right() <= people.left() && people.right() <= menu.left(), "beside the title and the menu: {title:?} {people:?} {menu:?}");

    let _ = frame(&ctx, tap(people.center()), &mut draw);
    let out = settle(&ctx, &mut draw);
    assert!(shown(&ctx), "the People button put the list up");
    assert!(super::super::phone::drawn(&ctx, "rooms").is_none(), "the list takes the conversation's place");
    let row = super::super::phone::drawn(&ctx, "people_row").expect("a row is drawn");
    assert!(row.height() >= theme.touch_target, "a row is a finger tall: {row:?}");
    for name in ["Ana", "Ben", "Cora", "Dan"] {
        assert!(drawn_text(&out, name).is_some(), "{name} is listed");
    }

    // Typing "cor" in the search leaves Cora alone.
    let search = super::super::phone::drawn(&ctx, "people_search").expect("the search box is drawn");
    let _ = frame(&ctx, tap(search.center()), &mut draw);
    let _ = frame(&ctx, vec![egui::Event::Text("cor".into())], &mut draw);
    let out = settle(&ctx, &mut draw);
    assert!(drawn_text(&out, "Cora").is_some() && drawn_text(&out, "Ana").is_none(), "the search left only Cora");

    // A tap on Cora opens her card.
    let cora = drawn_text(&out, "Cora").unwrap();
    let _ = frame(&ctx, tap(cora.center()), &mut draw);
    drop(draw);
    assert!(s.chat.chat_user_modal_open && s.chat.chat_user_modal_key == key(4), "a row's tap opens that person's card");

    // Close comes back to the conversation.
    s.chat.chat_user_modal_open = false;
    let mut draw = |ctx: &egui::Context| super::super::phone::columns(ctx, &theme, &mut s);
    let out = settle(&ctx, &mut draw);
    let close = drawn_text(&out, t("chat.phone.close")).expect("the list has Close");
    let _ = frame(&ctx, tap(close.center()), &mut draw);
    let _ = settle(&ctx, &mut draw);
    assert!(!shown(&ctx), "Close took the list down");
    assert!(super::super::phone::drawn(&ctx, "people").is_some(), "the conversation's header is back");
}

/// ADD SENDS THE CONTACT REQUEST ONLY WHEN TAPPED: Ben's code opens his card and sends nothing,
/// however many frames it stands; Add's tap sends exactly one `dm_put`, to Ben and flagged
/// `contact_request` (the request his "Who can reach me: Friends" lets past), and the card then
/// says Request sent. Recorded on a client that hands over every frame sent (`WsClient::recording`).
///
/// Seen red 2026-11-30 with Add calling `set_follow` (what the card's Follow did): "Add's tap sent
/// one contact request" (a follow notice went, no frame flagged contact_request).
#[test]
fn add_sends_the_request_only_when_tapped() {
    let (ann_seed, ann) = crate::engine::reach::tests::identity(121);
    let (ben_seed, ben) = crate::engine::reach::tests::identity(122);
    let mut s = crate::engine::reach::tests::app(&ann, &ann_seed, "people-add");
    s.profile.user_name = "Ann".into();
    s.identity.peer_kyber_keys.insert(ben.clone(), crate::net::dm_pq::DmPqKeypair::from_bip39_seed(ben_seed.secret()).unwrap().public_base64());
    s.chat.chat_users.push(user("Ben", &ben, "online"));
    let (client, sent) = crate::net::ws_client::WsClient::recording();
    s.chat.ws_client = Some(client);
    let (ctx, theme) = headless();
    let code = add_link::code_of_key(&ben).unwrap();
    let _ = ctx.run_pass(egui::RawInput::default(), |ctx| add_link::open_code(ctx, &mut s, &code));
    assert!(s.chat.chat_user_modal_open && s.chat.chat_user_modal_key == ben, "Ben's code opens his card");

    let puts = |sent: &std::sync::mpsc::Receiver<String>| -> Vec<serde_json::Value> {
        sent.try_iter().filter_map(|f| serde_json::from_str::<serde_json::Value>(&f).ok()).filter(|v| v["type"] == "dm_put").collect()
    };
    let mut draw = |ctx: &egui::Context| crate::gui::pages::chat::draw_user_modal(ctx, &theme, &mut s);
    let mut out = settle(&ctx, &mut draw);
    for _ in 0..10 {
        out = frame(&ctx, vec![], &mut draw);
    }
    assert!(puts(&sent).is_empty(), "nothing is sent before Add is tapped");
    assert!(any_text_holds(&out, &tf("chat.card.from_code", &[("name", &"Ben")])), "the card says what Add will do");

    let add = drawn_text(&out, t("chat.card.add")).expect("the card offers Add");
    let _ = frame(&ctx, tap(add.center()), &mut draw);
    let out = settle(&ctx, &mut draw);
    drop(draw);
    let sent_puts = puts(&sent);
    assert_eq!(sent_puts.iter().filter(|p| p["contact_request"] == true).count(), 1, "Add's tap sent one contact request: {sent_puts:?}");
    assert_eq!(sent_puts[0]["to"].as_str(), Some(ben.as_str()), "to Ben");
    assert_eq!(card_actions::standing(&s, &ben), card_actions::Standing::Asked);
    assert!(drawn_text(&out, t("chat.card.request_sent_button")).is_some(), "the card says Request sent");
    s.chat.dm_store.as_ref().unwrap().remove_file_for_test();
}

/// A FRIEND'S CARD OFFERS TO BRING THEM INTO THE SHARED WORLD only while one is in it, on a server that lets friends go
/// ahead of the line, and only a friend's (2026-12-24, engine/world_line.rs sends it).
#[test]
fn a_friends_card_brings_them_into_the_shared_world() {
    let (ann_seed, ann) = crate::engine::reach::tests::identity(123);
    let (_, ben) = crate::engine::reach::tests::identity(124);
    let mut s = crate::engine::reach::tests::app(&ann, &ann_seed, "people-bring");
    s.chat.chat_users.push(user("Ben", &ben, "online"));
    (s.chat.chat_user_modal_open, s.chat.chat_user_modal_key) = (true, ben.clone());
    let (ctx, theme) = headless();
    let offered = |s: &mut GuiState| {
        let mut draw = |ctx: &egui::Context| crate::gui::pages::chat::draw_user_modal(ctx, &theme, s);
        drawn_text(&settle(&ctx, &mut draw), t("chat.card.bring"))
    };
    s.world_people.line.friends_ahead = true;
    assert!(offered(&mut s).is_none(), "not on a stranger's card");
    s.chat.chat_following_keys.insert(ben.clone());
    s.chat.chat_followers.insert(ben.clone());
    s.world_people.line.friends_ahead = false;
    assert!(offered(&mut s).is_none(), "not where nobody goes ahead");
    s.world_people.line.friends_ahead = true;
    let button = offered(&mut s).expect("on a friend's card");
    let _ = frame(&ctx, tap(button.center()), &mut |ctx: &egui::Context| crate::gui::pages::chat::draw_user_modal(ctx, &theme, &mut s));
    let _ = offered(&mut s);
    assert_eq!(s.world_people.line.bring.as_deref(), Some(ben.as_str()));
    s.chat.dm_store.as_ref().unwrap().remove_file_for_test();
}

/// A GROUP'S INVITATION IS DRAWN WITH JOIN AND NEVER AS ITS TICKET: the message round trips to the
/// group's id and name; the conversation list and the footer show "Invitation to Garden"; the card
/// under the message holds the inviter's name, the group's and Join, and no part of the ticket; my
/// own copy has no Join; anything else is no invitation.
///
/// Seen red 2026-11-30 with `dm_preview_text` not knowing the marker: "the conversation list shows
/// the invitation, not its ticket" (the preview was the marker and the ticket).
#[test]
fn a_group_invitation_shows_join_never_its_ticket() {
    let ticket = crate::net::api_v2::encode_invite_ticket("g1", "Garden", "inv1", &[7u8; 32]);
    let text = group_invite::text_for(&ticket);
    let inv = group_invite::parse(&text).expect("the invitation reads back");
    assert_eq!((inv.group_id.as_str(), inv.group_name.as_str(), inv.ticket.as_str()), ("g1", "Garden", ticket.as_str()));
    let preview = crate::engine::dm::dm_preview_text(&text);
    assert!(preview.contains("Garden") && !preview.contains(humanity_core::text::prefix(&ticket, 12)), "the conversation list shows the invitation, not its ticket: {preview:?}");
    assert_eq!(group_invite::parse("hello"), None);
    assert_eq!(group_invite::parse(&format!("{}not a ticket", group_invite::MARKER)), None);

    for mine in [false, true] {
        let (ctx, theme) = headless();
        let s = village();
        let mut joined = false;
        let mut out = None;
        for _ in 0..3 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, PHONE)), ..Default::default() };
            out = Some(ctx.run_pass(input, |ctx| {
                ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                    joined |= group_invite::draw(ui, &theme, &s, &inv, "Ana", mine, theme.bg_panel());
                }));
            }));
        }
        let out = out.unwrap();
        assert!(!joined, "nothing joins before Join is tapped");
        assert!(!any_text_holds(&out, humanity_core::text::prefix(&ticket, 12)), "no part of the ticket is drawn");
        assert!(any_text_holds(&out, "Garden"), "the group's name is drawn");
        assert_eq!(drawn_text(&out, t("chat.invite.join")).is_some(), !mine, "Join on a received invitation only (mine: {mine})");
    }
}

/// ONE PRESS OF MY CODE'S "WHO CAN REACH ME" LANDS ON SETTINGS > SAFETY (BUG-450, 2026-12-01: on
/// the operator's phone the first press opened Settings somewhere above Safety, and only a second
/// press landed on it). Drawn as the app draws the active page, on his phone: My code over the
/// chat, its button pressed once, then Settings drawn for the first time this run; the section the
/// page shows (the one its narrow section box names, read from where the headings were laid out)
/// is Safety.
///
/// Seen red 2026-12-01 with Settings as it was: "one press landed on Safety; left: Data, right:
/// Safety" (the jump used up on the first frame's first pass, which egui lays out again before it
/// shows it); and with the jump made once on a pass that is shown: "left: Media, right: Safety"
/// (the sections above go on settling for a few frames), hence the hold (settings.rs
/// `jump_to_section`).
#[test]
fn one_press_of_who_can_reach_me_lands_on_safety() {
    use crate::gui::{GuiPage, How, SettingsCategory};
    humanity_core::platform::device::set_phone_preview_here(Some(true));
    let (ctx, mut theme) = headless();
    let mut s = village();
    s.go(GuiPage::Chat, How::Replace);
    my_code::open(&ctx);
    let mut draw = |ctx: &egui::Context| {
        let page = s.shell.active_page;
        crate::gui::pages::escape_menu::draw_nav_bar(ctx, &mut theme, &mut s);
        crate::gui::dispatch::draw_tool_page(ctx, page, &mut theme, &mut s);
    };
    let out = settle(&ctx, &mut draw);
    let button = drawn_text(&out, t("chat.my_code.who_can_reach")).expect("My code has Who can reach me");
    let _ = frame(&ctx, tap(button.center()), &mut draw);
    for _ in 0..40 {
        let _ = frame(&ctx, vec![], &mut draw);
    }
    drop(draw);
    humanity_core::platform::device::set_phone_preview_here(None);
    assert_eq!(s.shell.active_page, GuiPage::Settings, "one press opened Settings");
    assert_eq!(s.prefs.settings.category, SettingsCategory::Safety, "one press landed on Safety");
}

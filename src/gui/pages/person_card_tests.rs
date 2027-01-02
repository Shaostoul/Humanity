use super::*;
use humanity_core::person::Person;
use crate::gui::screen_surface::find_text_in_shapes;
use crate::gui::GuiItemSlot;

fn frame(ctx: &egui::Context, theme: &Theme, gs: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 900.0))), events, ..Default::default() };
    ctx.run_pass(input, |ctx| draw(ctx, theme, gs))
}

/// Click at `pos`.
fn click_at(ctx: &egui::Context, theme: &Theme, gs: &mut GuiState, pos: Pos2) {
    let m = egui::Modifiers::default();
    frame(ctx, theme, gs, vec![egui::Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(ctx, theme, gs, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: m }]);
    }
}

/// Click the word `label` that is drawn furthest down.
fn click(ctx: &egui::Context, theme: &Theme, gs: &mut GuiState, label: &str) {
    // A card that grew stands right a frame later.
    frame(ctx, theme, gs, Vec::new());
    let out = frame(ctx, theme, gs, Vec::new());
    let pos = find_text_in_shapes(&out.shapes, label).unwrap_or_else(|| panic!("{label:?} is drawn")).rect.center();
    click_at(ctx, theme, gs, pos);
}

fn ada() -> Person {
    Person { who: "c0de".into(), name: Some("Ada".into()), ..Default::default() }
}

/// Ada's card with what one could give her open, for somebody with a hammer in the hand and twelve beads in the backpack.
fn adas() -> (egui::Context, Theme, GuiState) {
    let (ctx, theme, mut gs) = met();
    gs.world.giving.person.as_mut().unwrap().choosing = true;
    frame(&ctx, &theme, &mut gs, Vec::new());
    (ctx, theme, gs)
}

/// Ada's card as it opens.
fn met() -> (egui::Context, Theme, GuiState) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let mut gs = GuiState::default();
    gs.world.giving.person = Some(PersonCard { person: ada(), ..Default::default() });
    gs.player.outfit.put_on("grip_r", "hammer".into(), 40, 2);
    gs.world.inventory_items = vec![None, Some(GuiItemSlot { item_id: "beads".into(), name: "Beads".into(), quantity: 12, wear: 0, quality: 0, age_s: 0.0 })];
    frame(&ctx, &theme, &mut gs, Vec::new());
    (ctx, theme, gs)
}

/// WHAT IS IN THE HAND STANDS FIRST, and its button holds that out to the person whose card it is, and closes the card.
///
/// RED 2026-12-23 with whichever hand.
#[test]
fn what_is_in_the_hand_is_held_out() {
    let (ctx, theme, mut gs) = adas();
    let out = frame(&ctx, &theme, &mut gs, Vec::new());
    let y = |w: &str| find_text_in_shapes(&out.shapes, w).unwrap_or_else(|| panic!("{w} is drawn")).rect.center().y;
    assert!(y("Ada") < y("hammer") && y("hammer") < y(t("giving.card.in_hand")) && y(t("giving.card.in_hand")) < y("Beads"));
    click(&ctx, &theme, &mut gs, t("giving.card.give"));
    assert_eq!(gs.world.giving.ask, Some(PutDownAsk { from: Source::Hand(Some("grip_r")), to: Some(ada()) }));
    assert_eq!(gs.world.giving.person, None, "and the card is closed");
}

/// OF A STACK, AS MANY AS WERE CHOSEN: all of it, until another amount is typed.
///
/// RED 2026-12-23 with each of: always the whole stack; more than there are.
#[test]
fn as_many_of_a_stack_as_were_chosen() {
    for (there, chosen, given) in [(12, None, 12), (12, Some(5), 5), (12, Some(99), 12), (1, Some(5), 1)] {
        let (ctx, theme, mut gs) = adas();
        gs.player.outfit.take_off("grip_r");
        gs.world.inventory_items[1].as_mut().unwrap().quantity = there;
        gs.world.giving.person.as_mut().unwrap().amounts.extend(chosen.map(|n| (1, n)));
        click(&ctx, &theme, &mut gs, t("giving.card.give"));
        let beads = Goods { item: "beads".into(), qty: given, ..Default::default() };
        assert_eq!(gs.world.giving.ask.map(|a| a.from), Some(Source::Pack(beads)), "{chosen:?} of {there}");
    }
}

/// IT CLOSES with its button, with Esc and with a click beside it, and nothing is held out then. A click on the card itself leaves it.
/// While it is open the keys are the card's.
///
/// RED 2026-12-23 with each of: the card stays open; any click closes it; the keys walk on; esc leaves it.
#[test]
fn it_closes_and_nothing_is_held_out() {
    let (ctx, theme, mut gs) = adas();
    click(&ctx, &theme, &mut gs, "Beads");
    assert!(gs.world.giving.person.is_some(), "a click on the card leaves it");
    let (ctx, theme, mut gs) = met();
    click(&ctx, &theme, &mut gs, t("giving.card.close"));
    assert!(gs.world.giving.person.is_none() && gs.world.giving.ask.is_none());
    let (ctx, theme, mut gs) = adas();
    click_at(&ctx, &theme, &mut gs, Pos2::new(20.0, 880.0));
    assert!(gs.world.giving.person.is_none() && gs.world.giving.ask.is_none());
    let (_, _, mut gs) = adas();
    assert!(gs.in_world_modal_open());
    gs.close_in_world_modals();
    assert!(!gs.in_world_modal_open() && gs.world.giving.person.is_none());
}

/// BLOCK AND REPORT are on it, for somebody without a name too, who is called Somebody. Each closes the card, and nothing is held out.
///
/// RED 2026-12-25 with each of: Block does nothing; Report does nothing; nobody's name.
#[test]
fn somebody_can_be_blocked_and_reported_from_it() {
    use crate::net::block_list::BlockList;
    let (keys, me) = crate::engine::block::tests::identity(145);
    let who = "0c".repeat(16);
    let nameless = || {
        let (ctx, theme, mut gs) = met();
        gs.profile.profile_public_key = me.clone();
        gs.chat.block_list = Some(BlockList::in_temp(&keys, &me, "card"));
        gs.world.giving.person.as_mut().unwrap().person = Person { who: who.clone(), ..Default::default() };
        let out = frame(&ctx, &theme, &mut gs, Vec::new());
        assert!(find_text_in_shapes(&out.shapes, t("person.somebody")).is_some() && find_text_in_shapes(&out.shapes, t("giving.card.nameless")).is_some());
        (ctx, theme, gs)
    };
    let is_blocked = |gs: &GuiState| {
        let list = gs.chat.block_list.as_ref().unwrap();
        list.remove_file_for_test();
        list.is_blocked(&who)
    };
    let (ctx, theme, mut gs) = nameless();
    click(&ctx, &theme, &mut gs, t("chat.block"));
    assert!(is_blocked(&gs) && gs.world.giving.person.is_none() && gs.world.giving.ask.is_none());
    drop(gs);
    let (ctx, theme, mut gs) = nameless();
    click(&ctx, &theme, &mut gs, t("chat.report"));
    assert_eq!(gs.chat.reports.dialog.as_ref().map(|d| d.target.as_str()), Some(who.as_str()));
    assert!(!is_blocked(&gs) && gs.world.giving.person.is_none() && gs.world.giving.ask.is_none());
}

/// A VISITOR (relay: visitors.rs) is said to be one, and whoever looks after the server finds there what to do about them: each button asks
/// the server for its action, by the code this server gives them for that person. Nobody else has those buttons, and nobody is called a
/// visitor who is none. To a visitor nothing is offered: they can pick nothing up (seen red 2027-01-02: "Give" stood on the card).
#[test]
fn a_moderator_finds_on_a_visitors_card_what_to_do() {
    let on_card = |gs: &mut GuiState, ctx: &egui::Context, theme: &Theme, words: &str| find_text_in_shapes(&frame(ctx, theme, gs, Vec::new()).shapes, words).is_some();
    let what = tf("visitors.on_card", &[("name", &"Ada")]);
    for (visitor, role, says, acts) in [(true, "mod", true, true), (true, "", true, false), (false, "admin", false, false)] {
        let (ctx, theme, mut gs) = met();
        gs.world.giving.person.as_mut().unwrap().person.visitor = visitor;
        gs.profile.profile_public_key = "me".into();
        gs.chat.chat_users.push(crate::gui::ChatUser { name: "Me".into(), public_key: "me".into(), role: role.into(), status: String::new() });
        assert_eq!((on_card(&mut gs, &ctx, &theme, &what), on_card(&mut gs, &ctx, &theme, t("visitors.send_out"))), (says, acts), "visitor {visitor}, role {role:?}");
        assert_eq!(on_card(&mut gs, &ctx, &theme, t("giving.card.give_some")), !visitor, "visitor {visitor}: what one carries is offered to whoever can take it");
    }
    for (action, button) in [("members.visitor_mute", "visitors.mute"), ("members.visitor_send_out", "visitors.send_out"), ("members.visitor_keep_out", "visitors.keep_out")] {
        let (ctx, theme, mut gs) = met();
        gs.world.giving.person.as_mut().unwrap().person.visitor = true;
        gs.profile.profile_public_key = "me".into();
        let (client, _sent) = crate::net::ws_client::WsClient::recording();
        (gs.chat.ws_client, gs.servers.server_url) = (Some(client), "http://127.0.0.1:1".into());
        gs.chat.chat_users.push(crate::gui::ChatUser { name: "Me".into(), public_key: "me".into(), role: "mod".into(), status: String::new() });
        gs.servers.admin_console.asked = Some(Vec::new());
        click(&ctx, &theme, &mut gs, t(button));
        assert_eq!(gs.servers.admin_console.asked, Some(vec![(action.to_string(), serde_json::json!({ "who": "c0de" }), None)]));
    }
}

/// IT OPENS WITH WHO THEY ARE and four things to do, and nothing of what one carries. "Give something" turns it over, Back turns it back.
///
/// Seen red 2027-01-02 with a Back that does nothing.
#[test]
fn it_opens_with_who_they_are_and_the_things_only_behind_give() {
    let (ctx, theme, mut gs) = met();
    let seen = |gs: &mut GuiState, words: &str| find_text_in_shapes(&frame(&ctx, &theme, gs, Vec::new()).shapes, words).is_some();
    let does = ["giving.card.hello", "giving.card.give_some", "chat.block", "chat.report"];
    let faces = |gs: &mut GuiState| (does.iter().filter(|w| seen(gs, t(w))).count(), ["hammer", "Beads"].iter().filter(|w| seen(gs, w)).count());
    assert_eq!(faces(&mut gs), (4, 0));
    click(&ctx, &theme, &mut gs, t("giving.card.give_some"));
    assert_eq!(faces(&mut gs), (0, 2));
    click(&ctx, &theme, &mut gs, t("onboarding.back"));
    assert_eq!(faces(&mut gs), (4, 0));
    assert!(gs.world.giving.ask.is_none());
}

/// WHO THEY ARE HERE: whoever looks after the server, and a friend, are said to be that. Somebody of whom neither is true is not.
///
/// Seen red 2027-01-02 with a friend for whoever one follows: "following them alone does not make a friend".
#[test]
fn it_says_who_looks_after_the_server_and_who_is_a_friend() {
    let (ctx, theme, mut gs) = met();
    let said = |gs: &mut GuiState| {
        let role = crate::gui::widgets::role_badge::of(&theme, &[], "mod").expect("a moderator has a badge").words;
        let out = frame(&ctx, &theme, gs, Vec::new());
        [role.as_str(), t("giving.card.friend"), t("giving.card.nameless")].map(|w| find_text_in_shapes(&out.shapes, w).is_some())
    };
    assert_eq!(said(&mut gs), [false; 3]);
    gs.world.giving.person.as_mut().unwrap().person.key = Some("ada".into());
    gs.chat.chat_users.push(crate::gui::ChatUser { name: "Ada".into(), public_key: "ada".into(), role: "mod".into(), status: String::new() });
    gs.chat.chat_following_keys.insert("ada".into());
    assert_eq!(said(&mut gs), [true, false, false], "following them alone does not make a friend");
    gs.chat.chat_followers.insert("ada".into());
    assert_eq!(said(&mut gs), [true, true, false]);
}

/// SAY HELLO opens the chat with a hello in its box, and sends nothing. It goes to a public channel, never into a private conversation
/// that was left open, and never over something already typed.
///
/// Seen red 2027-01-02 with the private conversation left open: the hello stood in "dm:b0b".
#[test]
fn a_hello_is_written_in_public_and_not_sent() {
    let main = humanity_protocol::chat_access::MAIN_CHANNEL;
    let hello = tf("giving.card.hello_to", &[("name", &"Ada")]);
    for (at, typed, goes_to, holds) in [("garden", "", "garden", hello.as_str()), ("dm:b0b", "", main, hello.as_str()), ("dm:b0b", "See you", "dm:b0b", "See you")] {
        let (ctx, theme, mut gs) = met();
        let (client, sent) = crate::net::ws_client::WsClient::recording();
        (gs.chat.ws_client, gs.chat.chat_active_channel, gs.chat.chat_input) = (Some(client), at.into(), typed.into());
        click(&ctx, &theme, &mut gs, t("giving.card.hello"));
        assert_eq!((gs.chat.chat_active_channel.as_str(), gs.chat.chat_input.as_str()), (goes_to, holds), "in {at}");
        assert!(gs.chat.chat_input_active && gs.world.giving.person.is_none() && sent.try_recv().is_err());
    }
}

/// IT STANDS BESIDE THE PERSON, never over them: on the side with more room, and whole in the window. Where neither side has room, at the
/// foot of the window, under their face.
///
/// Seen red 2027-01-02 with the side that has less room.
#[test]
fn it_stands_beside_the_person() {
    let window = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0)).shrink(AWAY);
    let size = Vec2::new(WIDTH + 2.0 * INSIDE, 300.0);
    let card = |window: Rect, left: f32, right: f32, top: f32| Rect::from_min_size(place(window, size, Some(Stands { left, right, top })), size);
    for (left, right, top, on_right) in [(0.45, 0.55, 0.3, true), (0.1, 0.2, 0.1, true), (0.7, 0.85, 0.4, false), (0.5, 0.6, 0.9, false), (0.3, 0.4, -0.2, true)] {
        let c = card(window, left, right, top);
        let (from, to) = (egui::lerp(window.x_range(), left), egui::lerp(window.x_range(), right));
        assert!(window.contains_rect(c), "{c:?} is not whole in {window:?}");
        assert_eq!((c.left() > to, c.right() < from), (on_right, !on_right), "the person from {from} to {to}, the card {c:?}");
    }
    let phone = Rect::from_min_size(Pos2::ZERO, Vec2::new(480.0, 915.0)).shrink(AWAY);
    let c = card(phone, 0.3, 0.7, 0.3);
    assert!((c.bottom() - phone.bottom()).abs() < 0.5 && phone.contains_rect(c), "{c:?} at the foot of {phone:?}");
    assert_eq!(place(window, size, None).y, window.bottom() - size.y, "somebody out of view");
}

/// TURNED OVER IT IS AS TALL AS ITS LIST, wherever it stands: at the foot of a phone's window, and beside somebody whose head is low
/// in the picture, all of it is in the window and the list takes its share of it.
///
/// Seen red 2027-01-02 with the room there was a frame ago: "219 tall with forty things, 219 before".
#[test]
fn its_list_is_as_tall_at_the_foot_of_the_window() {
    for (size, stands) in [(Vec2::new(412.0, 915.0), None), (Vec2::new(1280.0, 900.0), Some(Stands { left: 0.4, right: 0.5, top: 0.8 }))] {
        let (ctx, theme, mut gs) = met();
        gs.world.inventory_items = (0..40).map(|i| Some(GuiItemSlot { item_id: format!("thing_{i}"), name: format!("Thing {i}"), quantity: 1, wear: 0, quality: 0, age_s: 0.0 })).collect();
        gs.world.giving.person.as_mut().unwrap().stands = stands;
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), ..Default::default() };
        let tall = |gs: &mut GuiState| {
            for _ in 0..3 {
                let _ = ctx.run_pass(input.clone(), |ctx| draw(ctx, &theme, gs));
            }
            let card = ctx.memory(|m| m.area_rect(egui::Id::unique("person_card"))).expect("it is drawn");
            assert!(Rect::from_min_size(Pos2::ZERO, size).contains_rect(card), "{card:?} is not whole in {size:?}");
            card.height()
        };
        let before = tall(&mut gs);
        gs.world.giving.person.as_mut().unwrap().choosing = true;
        let after = tall(&mut gs);
        assert!(after > before && after >= size.y * LIST_SHARE, "{size:?}: {after} tall with forty things, {before} before");
    }
}

/// WITH NOTHING ON THEM it says so, and there is no Give.
///
/// RED 2026-12-23 with nothing to give, and not said.
#[test]
fn with_nothing_it_says_so() {
    let (ctx, theme, mut gs) = adas();
    gs.player.outfit = Default::default();
    gs.world.inventory_items.clear();
    let out = frame(&ctx, &theme, &mut gs, Vec::new());
    assert!(find_text_in_shapes(&out.shapes, t("giving.card.nothing")).is_some() && find_text_in_shapes(&out.shapes, t("giving.card.give")).is_none_or(|f| f.text != t("giving.card.give")));
}

/// A LIST THAT GOES ON SHOWS IT: its bar has a place beside the buttons, and a higher window shows more of the things.
///
/// RED 2026-12-25 with each of: the bar lies on the buttons; as high in every window.
#[test]
fn a_long_list_shows_that_it_goes_on() {
    let seen = |things: usize, high: f32| {
        let (ctx, theme, mut gs) = adas();
        gs.player.outfit = Default::default();
        gs.world.inventory_items = (0..things).map(|i| Some(GuiItemSlot { item_id: format!("thing_{i}"), name: format!("Thing {i}"), quantity: 1, wear: 0, quality: 0, age_s: 0.0 })).collect();
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, high))), ..Default::default() };
        // Long enough for the bar to have come in.
        for _ in 0..30 {
            let _ = ctx.run_pass(input.clone(), |ctx| draw(ctx, &theme, &mut gs));
        }
        let out = ctx.run_pass(input, |ctx| draw(ctx, &theme, &mut gs));
        let find = |w: &str| find_text_in_shapes(&out.shapes, w).unwrap_or_else(|| panic!("{w} is drawn"));
        (find("Thing").matches, find(t("giving.card.give")).rect.right())
    };
    let ((few, edge), (many, beside), (more, _)) = (seen(3, 900.0), seen(60, 900.0), seen(60, 1400.0));
    assert_eq!(few, 3);
    assert!(edge - beside >= 4.0, "the bar has a place beside the buttons: they end at {beside}, and at {edge} without it");
    assert!(many > 3 && more > many && more < 60, "{many} of 60 things are seen, and {more} in a higher window");
}

/// IT LIES OVER THE NAMES IN THE WORLD when it is opened again too: the HUD draws them in a layer of the same kind.
///
/// RED 2026-12-25 with one kind keeps its old order.
#[test]
fn it_lies_over_the_names_in_the_world() {
    let (ctx, theme, mut gs) = adas();
    let hud = egui::Id::unique("hud_layer");
    let world = |gs: &mut GuiState| {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 900.0))), ..Default::default() };
        let _ = ctx.run_pass(input, |ctx| {
            layers::area(ctx, hud, layers::Layer::PageFloat).fixed_pos(Pos2::ZERO).interactable(false).show(ctx, |ui| ui.label("Ada"));
            draw(ctx, &theme, gs);
            layers::arrange(ctx);
        });
        let at = |id: egui::Id| ctx.memory(|m| m.layer_ids().position(|l| l.id == id)).expect("it is drawn");
        at(egui::Id::unique("person_card")) > at(hud)
    };
    gs.world.giving.person = None;
    world(&mut gs);
    world(&mut gs);
    gs.world.giving.person = Some(PersonCard { person: ada(), ..Default::default() });
    assert!([world(&mut gs), world(&mut gs)][1], "the card is over the names");
}

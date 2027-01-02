use egui::{Pos2, Rect, Vec2};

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
    let out = frame(ctx, theme, gs, Vec::new());
    let pos = find_text_in_shapes(&out.shapes, label).unwrap_or_else(|| panic!("{label:?} is drawn")).rect.center();
    click_at(ctx, theme, gs, pos);
}

fn ada() -> Person {
    Person { who: "c0de".into(), name: Some("Ada".into()), ..Default::default() }
}

/// Ada's card, for somebody with a hammer in the hand and twelve beads in the backpack.
fn adas() -> (egui::Context, Theme, GuiState) {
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
        let (ctx, theme, mut gs) = adas();
        gs.profile.profile_public_key = me.clone();
        gs.chat.block_list = Some(BlockList::in_temp(&keys, &me, "card"));
        gs.world.giving.person.as_mut().unwrap().person = Person { who: who.clone(), ..Default::default() };
        assert!(find_text_in_shapes(&frame(&ctx, &theme, &mut gs, Vec::new()).shapes, t("person.somebody")).is_some());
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
        let (ctx, theme, mut gs) = adas();
        gs.world.giving.person.as_mut().unwrap().person.visitor = visitor;
        gs.profile.profile_public_key = "me".into();
        gs.chat.chat_users.push(crate::gui::ChatUser { name: "Me".into(), public_key: "me".into(), role: role.into(), status: String::new() });
        assert_eq!((on_card(&mut gs, &ctx, &theme, &what), on_card(&mut gs, &ctx, &theme, t("visitors.send_out"))), (says, acts), "visitor {visitor}, role {role:?}");
        assert_eq!(on_card(&mut gs, &ctx, &theme, t("giving.card.give")), !visitor, "visitor {visitor}: what one carries is offered to whoever can take it");
    }
    for (action, button) in [("members.visitor_mute", "visitors.mute"), ("members.visitor_send_out", "visitors.send_out"), ("members.visitor_keep_out", "visitors.keep_out")] {
        let (ctx, theme, mut gs) = adas();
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

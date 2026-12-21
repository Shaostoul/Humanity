//! Child of chat/reach.rs (#[path]): THE CONTACT REQUEST GOES BY ITSELF (operator, 2026-12-20,
//! docs/design/blocking-and-safe-mode.md 10c, "Changed 2026-12-20"), through the app's real paths:
//! the card's Follow back and a friend code's follow (engine/dm.rs `set_follow`), a message written
//! in the conversation (chat.rs `send_composed_content`, the outbox), the relay's `reach_refused`
//! and its answer to each put (engine/reach.rs and engine/put_answer.rs `on_frame`, as the message
//! pump hands them over), on a socket that records every frame sent (`WsClient::recording`). And
//! the notice, drawn headless: no control in it, in any state.
//!
//! Red first, 2026-12-20: the four tests were run against the code before this change (HEAD
//! 339e71ef2's src/, with only this file and its `mod` line added) and each failed at the
//! assertion its comment names.

use super::*;
use crate::engine::block::tests::{app, identity, tidy};
use humanity_core::i18n::{t, tf};
use serde_json::{json, Value};
use std::sync::mpsc::Receiver;

fn kyber(seed: &[u8]) -> String {
    crate::net::dm_pq::DmPqKeypair::from_bip39_seed(seed).unwrap().public_base64()
}

/// Ann, signed in on a recording socket with her mailbox read, holding the checked key card of
/// each of `others` (a seed number and a name), who are on the member list by that name. Returns
/// her app, the socket's record and the others' keys, in order.
fn ann(n: u8, tag: &str, others: &[(u8, &str)]) -> (GuiState, Receiver<String>, Vec<String>) {
    let (seed, me) = identity(n);
    let mut gs = app(&me, &seed, tag);
    gs.profile.user_name = "Ann".into();
    gs.servers.server_url = "https://recording.invalid".to_string();
    let mut keys = Vec::new();
    for (m, name) in others {
        let (s, k) = identity(*m);
        gs.identity.peer_kyber_keys.insert(k.clone(), kyber(s.secret()));
        gs.chat.chat_users.push(crate::gui::ChatUser { name: name.to_string(), public_key: k.clone(), role: String::new(), status: "online".into() });
        keys.push(k);
    }
    let (client, sent) = crate::net::ws_client::WsClient::recording();
    gs.chat.ws_client = Some(client);
    gs.chat.ws_identified = true;
    gs.chat.pass_pacer = Default::default();
    (gs, sent, keys)
}

fn frames(sent: &Receiver<String>) -> Vec<Value> {
    sent.try_iter().map(|f| serde_json::from_str(&f).unwrap()).collect()
}

/// How many of `frames` are contact requests to `to` (a `dm_put` flagged `contact_request`).
fn requests(frames: &[Value], to: &str) -> usize {
    frames.iter().filter(|v| v["type"] == "dm_put" && v["to"] == to && v["contact_request"] == true).count()
}

/// The contact request to `to` among `frames`.
fn request(frames: &[Value], to: &str) -> Value {
    frames.iter().find(|v| v["type"] == "dm_put" && v["to"] == to && v["contact_request"] == true).cloned().expect("a contact request to them")
}

/// The relay's word that `to`'s gate turned away one of our puts (a message, a follow notice, a
/// pass): `reach_refused`, which it sends before its answer to that put.
fn refused(gs: &mut GuiState, to: &str) {
    crate::engine::reach::on_frame(gs, &json!({ "type": "reach_refused", "kind": "message", "to": to }));
}

/// The relay's answer to the put whose `ref` is `reference`: taken (None), or refused for `reason`.
fn answer(gs: &mut GuiState, reference: &Value, reason: Option<&str>) {
    let frame = match reason {
        None => json!({ "type": "dm_put_ok", "ref": reference }),
        Some(r) => json!({ "type": "dm_put_refused", "ref": reference, "reason": r }),
    };
    assert!(crate::engine::put_answer::on_frame(gs, &frame), "an answer: {frame}");
}

/// Ann writes `words` to `to` in their conversation (the composer's own send), and their gate
/// turns it away: `reach_refused`, then `dm_put_refused` (reach) for the message's put. Every frame
/// the app sent meanwhile.
fn write_refused(gs: &mut GuiState, sent: &Receiver<String>, to: &str, words: &str) -> Vec<Value> {
    gs.chat.chat_active_channel = format!("dm:{to}");
    assert!(super::super::send_composed_content(gs, words), "the message is kept and goes");
    let mut out = frames(sent);
    let put = out
        .iter()
        .find(|v| v["type"] == "dm_put" && v["to"] == to && v["ref"].is_string() && v.get("contact_request").is_none())
        .cloned()
        .expect("the message went to them");
    refused(gs, to);
    answer(gs, &put["ref"], Some("reach"));
    out.extend(frames(sent));
    out
}

fn headless() -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    (ctx, theme)
}

/// One headless frame (the operator's phone, 412 x 915 points) of `draw` with `events` arriving.
fn frame(ctx: &egui::Context, events: Vec<egui::Event>, draw: &mut dyn FnMut(&egui::Context)) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(412.0, 915.0))), events, ..Default::default() };
    ctx.run_pass(input, |ctx| draw(ctx))
}

fn settle(ctx: &egui::Context, draw: &mut dyn FnMut(&egui::Context)) -> egui::FullOutput {
    let mut out = frame(ctx, vec![], draw);
    for _ in 0..3 {
        out = frame(ctx, vec![], draw);
    }
    out
}

fn tap(at: egui::Pos2) -> Vec<egui::Event> {
    let b = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    vec![egui::Event::PointerMoved(at), b(true), b(false)]
}

/// Where the text exactly `text` is drawn, if it is.
fn drawn_text(out: &egui::FullOutput, text: &str) -> Option<egui::Rect> {
    crate::gui::screen_surface::find_text_in_shapes(&out.shapes, text).filter(|f| f.text == text).map(|f| f.rect)
}

/// Every text drawn, joined, so a test can read what a person reads.
fn all_text(out: &egui::FullOutput) -> String {
    fn walk(shape: &egui::Shape, into: &mut String) {
        match shape {
            egui::Shape::Text(t) => {
                into.push_str(t.galley.text());
                into.push('\n');
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, into)),
            _ => {}
        }
    }
    let mut text = String::new();
    out.shapes.iter().for_each(|cs| walk(&cs.shape, &mut text));
    text
}

/// FOLLOWING A GATED PERSON SENDS EXACTLY ONE CONTACT REQUEST, by itself. Ben follows Ann, and his
/// "Who can reach me" is the safe default (Friends, and Ann holds no pass from him), so the card's
/// Follow back sends her follow notice and her pass and his gate turns both away: `reach_refused`
/// for each, then the pass's `dm_put_refused` (reach). The request waits for that answer (one put
/// on its way per person, 10m R6), then goes, once; more refusals send no other. Cy, whom Ann
/// follows from his friend code (engine/friend_code.rs calls `set_follow`), gets his request the
/// moment his gate turns the follow away, and only one.
///
/// Seen red 2026-12-20 against HEAD: "Follow back toward a gated person sends one contact request"
/// (left 0, right 1).
#[test]
fn following_a_gated_person_sends_one_contact_request() {
    let (mut s, sent, keys) = ann(141, "reach-follow", &[(142, "Ben"), (143, "Cy")]);
    let (ben, cy) = (keys[0].clone(), keys[1].clone());
    s.chat.dm_store.as_mut().unwrap().set_follower(&ben, true);
    s.chat.chat_followers.insert(ben.clone());
    s.chat.chat_user_modal_open = true;
    s.chat.chat_user_modal_key = ben.clone();
    let (ctx, theme) = headless();
    let mut draw = |ctx: &egui::Context| crate::gui::pages::chat::draw_user_modal(ctx, &theme, &mut s);
    let out = settle(&ctx, &mut draw);
    let follow_back = drawn_text(&out, t("chat.card.follow_back")).expect("the card offers Follow back");
    let _ = frame(&ctx, tap(follow_back.center()), &mut draw);
    drop(draw);
    let out = frames(&sent);
    assert!(s.chat.dm_store.as_ref().unwrap().is_following(&ben), "Follow back follows him");
    let pass = out.iter().find(|v| v["type"] == "dm_put" && v["to"] == ben.as_str() && v["ref"].is_string()).cloned().expect("and sends Ann's pass");
    assert_eq!(requests(&out, &ben), 0, "nothing is asked before his gate says no");

    refused(&mut s, &ben); // the follow notice
    refused(&mut s, &ben); // the pass
    assert_eq!(requests(&frames(&sent), &ben), 0, "not while her pass waits for its answer (R6)");
    answer(&mut s, &pass["ref"], Some("reach"));
    assert_eq!(requests(&frames(&sent), &ben), 1, "Follow back toward a gated person sends one contact request");
    refused(&mut s, &ben);
    refused(&mut s, &ben);
    assert_eq!(requests(&frames(&sent), &ben), 0, "and no second");

    crate::engine::dm::set_follow(&mut s, &cy, true);
    assert_eq!(requests(&frames(&sent), &cy), 0, "following Cy sends his follow notice, no request yet");
    refused(&mut s, &cy);
    assert_eq!(requests(&frames(&sent), &cy), 1, "his gate turned the follow away: one contact request, at once");
    refused(&mut s, &cy);
    assert_eq!(requests(&frames(&sent), &cy), 0, "and only one");
    tidy(&s);
}

/// A REFUSED MESSAGE SENDS ONE CONTACT REQUEST, AND A SECOND REFUSED MESSAGE SENDS NONE. Ann writes
/// to Ben, whose gate turns it away: one request goes with nothing pressed. Her second message is
/// turned away while that request waits for the server's answer, and her third after the server
/// took it, and a Follow after them is turned away too: none sends another. The message itself
/// stays in her conversation, marked Not sent for his settings, which is what the notice tells her.
///
/// Seen red 2026-12-20 against HEAD: "a refused message sends one contact request" (left 0, right 1).
#[test]
fn a_refused_message_sends_one_contact_request_and_a_second_sends_none() {
    let (mut s, sent, keys) = ann(144, "reach-message", &[(145, "Ben")]);
    let ben = keys[0].clone();
    let first = write_refused(&mut s, &sent, &ben, "hello, are you the Ben from the garden?");
    assert_eq!(requests(&first, &ben), 1, "a refused message sends one contact request");
    let asked = request(&first, &ben);
    let row = s.chat.chat_messages.iter().find(|m| m.content == "hello, are you the Ben from the garden?").expect("the message's row");
    assert_eq!(row.send_state, super::super::line_limit::LineSend::NotSent { reason: "dm_reach".into(), limit: None }, "the message stays here, Not sent");

    let second = write_refused(&mut s, &sent, &ben, "it's Ann");
    assert_eq!(requests(&second, &ben), 0, "a second refused message sends none while the first request waits");
    answer(&mut s, &asked["ref"], None);
    let third = write_refused(&mut s, &sent, &ben, "talk soon");
    assert_eq!(requests(&third, &ben), 0, "nor once the server took it");
    crate::engine::dm::set_follow(&mut s, &ben, true);
    refused(&mut s, &ben);
    assert_eq!(requests(&frames(&sent), &ben), 0, "nor a Follow after the messages");
    tidy(&s);
}

/// "NOT TAKING REQUESTS" SENDS NONE. Ann's message to Ben is turned away and her request goes by
/// itself; his settings say Nobody, so the relay turns the request away too (`reach_refused` with
/// `request: true`, then `dm_put_refused` reach). From then nothing she does sends another: not a
/// second message, not a Follow. The notice says he is not taking requests, as it always has.
///
/// Seen red 2026-12-20 against HEAD: "the first refused message sends one" (left 0, right 1).
#[test]
fn not_taking_requests_sends_none() {
    let (mut s, sent, keys) = ann(146, "reach-nobody", &[(147, "Ben")]);
    let ben = keys[0].clone();
    let first = write_refused(&mut s, &sent, &ben, "hello");
    assert_eq!(requests(&first, &ben), 1, "the first refused message sends one");
    crate::engine::reach::on_frame(&mut s, &json!({ "type": "reach_refused", "kind": "message", "to": ben, "request": true }));
    answer(&mut s, &request(&first, &ben)["ref"], Some("reach"));
    assert_eq!(s.chat.reach.refused.get(&ben), Some(&crate::net::reach::Refusal::NotTakingRequests), "he is not taking requests");

    let second = write_refused(&mut s, &sent, &ben, "hello again");
    assert_eq!(requests(&second, &ben), 0, "a second refused message sends none");
    crate::engine::dm::set_follow(&mut s, &ben, true);
    refused(&mut s, &ben);
    assert_eq!(requests(&frames(&sent), &ben), 0, "nor a Follow");
    tidy(&s);
}

/// THE NOTICE HOLDS NO BUTTON, in any state, and says what happened in words: drawn for Ben with
/// nothing sent yet, with a request sent, with him not taking requests, and for a voice message,
/// it holds no control that takes a click (a button, a link); with a request sent it names him, and
/// says the request went and that his messages stay here marked Not sent.
///
/// Seen red 2026-12-20 against HEAD: "no button in the notice (Refused)" (left 1, right 0): the
/// Send request button.
#[test]
fn the_notice_holds_no_button() {
    use crate::net::reach::Refusal;
    let (mut s, _sent, keys) = ann(148, "reach-notice", &[(149, "Ben")]);
    let ben = keys[0].clone();
    let (ctx, theme) = headless();
    for state in [Refusal::Refused, Refusal::RequestSent, Refusal::NotTakingRequests, Refusal::VoiceRefused] {
        s.chat.reach.refused.insert(ben.clone(), state);
        let mut draw = |ctx: &egui::Context| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_refusal_notice(ui, &theme, &mut s, &ben)));
        };
        let out = settle(&ctx, &mut draw);
        drop(draw);
        let controls = ctx.viewport(|v| {
            v.prev_pass.widgets.layers().flat_map(|(_, w)| w.iter()).filter(|w| w.enabled && w.sense.senses_click() && w.sense.is_focusable()).count()
        });
        assert_eq!(controls, 0, "no button in the notice ({state:?})");
        let text = all_text(&out);
        assert!(!text.trim().is_empty(), "the notice says something ({state:?})");
        if state == Refusal::RequestSent {
            let words = tf("chat.reach.request_sent", &[("name", &"Ben")]);
            assert!(text.contains(&words), "the notice says the request went, naming him: {text}");
            assert!(words.contains("Ben") && words.contains("Not sent"), "and names him and what becomes of his messages");
        }
    }
    tidy(&s);
}

// Child of pages/own_name.rs (#[path]): the name you go by on each server, through the frames as the
// app takes them, with sockets that record what is sent (GitHub #87, #89).

use super::*;
use serde_json::json;
use std::sync::mpsc::Receiver;

const HERE: &str = "https://recording.invalid";
const THERE: &str = "https://two.invalid";

fn app(name: &str) -> (GuiState, Receiver<String>) {
    crate::config::keep_saves_off_disk();
    let mut gs = GuiState::default();
    gs.servers.server_url = HERE.into();
    gs.profile.user_name = name.into();
    let (client, sent) = crate::net::ws_client::WsClient::recording_as(name);
    gs.chat.ws_client = Some(client);
    gs.chat.ws_identified = true;
    gs.chat.chat_active_channel = "global".into();
    (gs, sent)
}

/// A background link to another server, signed in there.
fn link(gs: &mut GuiState, name: &str) -> Receiver<String> {
    let (client, sent) = crate::net::ws_client::WsClient::recording_as(name);
    gs.chat.connections.push(crate::gui::ServerConnection { url: THERE.into(), display_url: THERE.into(), ws: Some(client), identified: true, ..Default::default() });
    sent
}

/// A frame on the socket of the server the app is on.
fn frame(gs: &mut GuiState, val: Value) {
    let (mut world, mut out, socket) = (hecs::World::new(), Vec::new(), crate::gui::pages::own_profile::socket_name(gs));
    crate::engine::frame_ws_poll::on_frame(gs, &mut world, &|_: &str| true, &val, &socket, 0.0, &mut out);
}

fn asked(sent: &Receiver<String>) -> Vec<String> {
    sent.try_iter().map(|f| serde_json::from_str::<Value>(&f).unwrap()).filter(|v| v["type"] == "name_change").map(|v| v["name"].as_str().unwrap().to_string()).collect()
}

fn typed(gs: &mut GuiState, name: &str) {
    gs.profile.own_profile.name.typed = Some(name.into());
    save(gs);
}

fn shown(gs: &GuiState) -> Vec<(String, bool)> {
    words_by_server(gs).into_iter().map(|(_, words, no)| (words, no)).collect()
}

fn chat(gs: &GuiState) -> Vec<String> {
    gs.chat.chat_messages.iter().map(|m| m.content.clone()).collect()
}

/// THE SERVER HOLDS THE NAME: what it says at a sign-in is the name shown and kept, whatever this app
/// offered, so a second device with the old name saved undoes nothing. Every server the app is on is
/// asked for a new one; each yes and no is its own, and a no changes nothing.
///
/// Seen red 2026-12-21 with the frame's `my_name` arm taken out: the name stayed "Old".
#[test]
fn a_name_is_each_servers_and_a_change_is_asked_of_all() {
    let (mut gs, here) = app("Old");
    let there = link(&mut gs, "Old");
    frame(&mut gs, json!({ "type": "my_name", "name": "Ada", "was": null, "asked": null, "refused": null }));
    on_my_name(&mut gs, THERE, &json!({ "type": "my_name", "name": "Ada2" }));
    assert_eq!((gs.profile.user_name.as_str(), on_link(&gs, 0).as_str()), ("Ada", "Ada2"));
    assert!(chat(&gs).is_empty(), "signing in is not news: {:?}", chat(&gs));

    typed(&mut gs, " Grok Bot ");
    assert_eq!((asked(&here), asked(&there)), (vec!["Grok-Bot".to_string()], vec!["Grok-Bot".to_string()]), "a space is a dash, and both are asked");
    assert_eq!(gs.profile.user_name, "Ada", "still me until a server says yes");
    assert_eq!(shown(&gs), vec![(t("names.asking").to_string(), false); 2]);
    frame(&mut gs, json!({ "type": "my_name", "name": "Grok-Bot", "was": "Ada", "asked": "Grok-Bot", "refused": null }));
    on_my_name(&mut gs, THERE, &json!({ "type": "my_name", "name": "Ada2", "asked": "Grok-Bot", "refused": "taken" }));
    assert_eq!((gs.profile.user_name.as_str(), on_link(&gs, 0).as_str()), ("Grok-Bot", "Ada2"));
    let said = shown(&gs);
    assert!(said[0].0.contains("Grok-Bot") && said[0].0.contains("Ada") && !said[0].1, "{said:?}");
    assert_eq!(said[1], (t("names.refused.taken").to_string(), true));
    assert_eq!(chat(&gs).len(), 1, "the change is said in the chat too, once: {:?}", chat(&gs));

    // A Cyrillic o, an address, and the app's own name.
    for (name, why) in [("Gr\u{043E}k", "names.refused.mixed"), ("ada@example.org", "names.refused.form"), ("HumanityOS", "names.refused.reserved")] {
        typed(&mut gs, name);
        assert!(asked(&here).is_empty() && asked(&there).is_empty(), "never sent");
        assert_eq!(shown(&gs), vec![(t(why).to_string(), true); 2], "{name}");
    }
}

/// A name somebody else has: the app keeps the one saved, says so, and signs in there without a name,
/// never as "DesktopUser_" and digits saved for good; refused with none offered (a ban), it stops.
///
/// Seen red 2026-12-21 with `offered` answering the saved name always: "offered there again" failed.
#[test]
fn a_name_refused_at_sign_in_is_kept_and_not_offered_there_again() {
    let (mut gs, _sent) = app("Ada");
    let taken = json!({ "type": "name_taken", "message": "This name belongs to someone else here." });
    frame(&mut gs, taken.clone());
    assert_eq!(gs.profile.user_name, "Ada", "the saved name is kept");
    assert!(gs.chat.ws_client.is_none() && !gs.chat.ws_manually_disconnected, "it dials again by itself");
    assert_eq!((offered(&gs, HERE).as_str(), offered(&gs, THERE).as_str()), ("", "Ada"), "not offered there again");
    assert!(chat(&gs).iter().any(|l| l.contains("did not take Ada")), "{:?}", chat(&gs));
    // Signed in without one, the first name chosen is asked for on that socket.
    let (client, sent) = crate::net::ws_client::WsClient::recording_as("");
    gs.chat.ws_client = Some(client);
    gs.chat.ws_identified = true;
    frame(&mut gs, json!({ "type": "my_name", "name": null }));
    assert_eq!(shown(&gs), [(t("names.none_here").to_string(), false)]);
    typed(&mut gs, "Ada_L");
    assert_eq!(asked(&sent), ["Ada_L"]);
    frame(&mut gs, json!({ "type": "my_name", "name": "Ada_L", "asked": "Ada_L" }));
    assert_eq!((gs.profile.user_name.as_str(), offered(&gs, HERE).as_str()), ("Ada_L", "Ada_L"));

    let (client, _) = crate::net::ws_client::WsClient::recording_as("");
    gs.chat.ws_client = Some(client);
    frame(&mut gs, taken);
    assert!(gs.chat.ws_manually_disconnected, "refused with no name offered: it stops");
}

/// Connect under a name of this person's choosing, on a server that knows them by another: said once.
/// A /nick's no is said in the chat; a no asked for in Settings is said there alone.
#[test]
fn the_chat_says_what_was_asked_there() {
    let (mut gs, _sent) = app("Ada");
    gs.profile.user_name = "Zed".into();
    assert_eq!(entered(&mut gs), "Zed");
    frame(&mut gs, json!({ "type": "my_name", "name": "Ada" }));
    assert!(chat(&gs).len() == 1 && chat(&gs)[0].contains("already knows you as Ada"), "{:?}", chat(&gs));
    gs.chat.chat_messages.clear();
    typed(&mut gs, "Bea");
    let no = json!({ "type": "my_name", "name": "Ada", "asked": "Bea", "refused": "taken" });
    frame(&mut gs, no.clone());
    assert!(chat(&gs).is_empty(), "asked in Settings, answered there");
    assert!(crate::gui::pages::chat::send_composed_content(&mut gs, "/nick Bea"));
    frame(&mut gs, no);
    assert_eq!(chat(&gs), [t("names.refused.taken")]);
    gs.chat.chat_messages.clear();
    assert!(crate::gui::pages::chat::send_composed_content(&mut gs, "/nick Jos\u{E9}"));
    frame(&mut gs, json!({ "type": "my_name", "name": "Ada", "asked": "Jos\u{E9}", "refused": "alike", "close_to": "Jose" }));
    assert_eq!(chat(&gs), [t("names.refused.alike").replace("{{name}}", "Jose")], "it says whose name it is too close to");
}

/// A brand-new account in place of this one has no name, on this server or the next: the old one's is
/// never offered under the new key.
#[test]
fn a_new_account_has_no_name() {
    let (mut gs, _sent) = app("Ada");
    frame(&mut gs, json!({ "type": "my_name", "name": "Ada" }));
    crate::gui::pages::settings::replace_identity(&mut gs);
    assert!(!gs.profile.profile_public_key.is_empty(), "a new key");
    assert_eq!((gs.profile.user_name.as_str(), offered(&gs, HERE).as_str(), offered(&gs, THERE).as_str(), on_server(&gs, HERE)), ("", "", "", None));
}

/// With no server signed in, the name typed is the one to offer; one no server would take is refused.
#[test]
fn with_no_server_the_name_is_kept_to_offer() {
    let (mut gs, _sent) = app("Ada");
    gs.chat.ws_client = None;
    gs.chat.ws_identified = false;
    typed(&mut gs, "Bea B");
    assert_eq!((gs.profile.user_name.as_str(), offered(&gs, HERE).as_str()), ("Bea-B", "Bea-B"));
    assert_eq!(shown(&gs), [(t("names.kept").to_string(), false)]);
    typed(&mut gs, "a.b");
    assert_eq!((gs.profile.user_name.as_str(), shown(&gs)), ("Bea-B", vec![(t("names.refused.form").to_string(), true)]));
}

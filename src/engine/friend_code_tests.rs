// Child of engine/friend_code.rs (#[path]): the server's friend-code answers with a recording
// socket and no screen (the 2026-10-10 batch review, item 6). Each test was seen failing once on
// purpose, recorded at the test.

use super::*;
use crate::net::dm_store::DmStore;
use humanity_protocol::pq_crypto::{derive_dilithium_seed, DilithiumKeypair};

// The server these tests' apps are on, by the address passes and permits name (C8, 2026-11-21:
// a pass names the address the app opened; the DM store's identity, `set_pass_server`, takes it
// too, any text standing for the server's did:hum there).
const SERVER: &str = "relay.example";

/// The test identity as the app holds it: the key holder (src/net/keys.rs) and its public key.
fn identity(n: u8) -> (crate::net::keys::IdentityKeys, String) {
    let (seed, key) = identity_bytes(n);
    (crate::net::keys::IdentityKeys::from_seed(&seed).expect("32 bytes"), key)
}
fn identity_bytes(n: u8) -> (Vec<u8>, String) {
    let seed = vec![n; 32];
    (seed.clone(), hex::encode(DilithiumKeypair::from_seed(&derive_dilithium_seed(&seed)).public_key()))
}

/// A signed-in app on a server of its own, with a socket that records what is sent, a block list
/// in the temp directory, and the protected setup's preset loaded.
fn app(me: &str, seed: &[u8], tag: &str) -> (GuiState, std::sync::mpsc::Receiver<String>) {
    let mut gs = GuiState::default();
    gs.profile.profile_public_key = me.to_string();
    gs.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&seed);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    gs.servers.server_url = format!("https://{tag}-{nanos}.example");
    let mut store = DmStore::load(&crate::net::keys::IdentityKeys::from_seed(seed).unwrap(), me, &crate::gui::pages::chat::norm_server_url(&gs.servers.server_url));
    store.set_pass_server(SERVER);
    gs.chat.dm_store = Some(store);
    gs.chat.block_list = Some(crate::net::block_list::BlockList::in_temp(&crate::net::keys::IdentityKeys::from_seed(seed).unwrap(), me, tag));
    let (client, sent) = crate::net::ws_client::WsClient::recording();
    gs.chat.ws_client = Some(client);
    assert!(crate::engine::protected::ensure_preset(&mut gs));
    (gs, sent)
}

fn tidy(gs: &GuiState) {
    gs.chat.dm_store.as_ref().unwrap().remove_file_for_test();
    gs.chat.block_list.as_ref().unwrap().remove_file_for_test();
}

fn result(owner: &str) -> serde_json::Value {
    serde_json::json!({ "type": "friend_code_result", "success": true, "name": "Ann", "message": "accepted", "owner_key": owner })
}

/// The protected setup on with `pin` (a quick verifier) and nobody approved.
fn protect(gs: &mut GuiState, pin: &str) {
    let preset = gs.chat.protected.preset.clone().unwrap();
    let quick = crate::net::protected::PinVerifier::with_salt(pin, &[3u8; 16], 1_000);
    gs.chat.protected.setup = crate::net::protected::ProtectedSetup::applied(&preset, quick, &gs.profile.profile_public_key.clone(), Vec::new());
}

/// A REDEEMED CODE FOLLOWS ITS OWNER (the review, item 6): the desktop app had no handler for
/// `friend_code_result`, so a code redeemed here followed nobody (the relay keeps no social graph
/// and creates no follow). Now a success follows the owner it names (a follow notice goes to
/// them), through Follow's own gate: with the setup off at once; with it on and the code redeemed
/// with the PIN, at once too (that PIN covers the friend the answer names, who is then approved);
/// with it on and no PIN given for a redeem, the PIN prompt opens for the follow. A failure says
/// why and follows no one; a code the server made is shown.
/// Seen red 2026-10-10 with `on_frame` not taking `friend_code_result` (no handler, as before):
/// "the frame is handled" failed; and with the PIN-given grant left out, "redeemed with the PIN:
/// no second prompt" failed (the prompt opened for Follow).
#[test]
fn a_redeemed_code_follows_its_owner_through_follows_gate() {
    crate::config::keep_saves_off_disk();
    let (seed, me) = identity(190);
    let (ann_seed, ann) = identity(191);
    let (mut gs, sent) = app(&me, seed.secret(), "code-off");
    gs.identity.peer_kyber_keys.insert(ann.clone(), crate::net::dm_pq::DmPqKeypair::from_bip39_seed(ann_seed.secret()).unwrap().public_base64());
    note_sent(&mut gs, "/redeem AB12CD34"); // asked for: the one answer is taken
    assert!(on_frame(&mut gs, &result(&ann)), "the frame is handled");
    assert!(gs.chat.dm_store.as_ref().unwrap().is_following(&ann), "a redeemed code follows its owner");
    assert!(sent.try_iter().any(|f| f.contains("\"dm_put\"")), "and the follow notice goes to them");
    assert!(gs.chat.chat_messages.iter().any(|m| m.content.contains("you now follow Ann")), "and says so");
    tidy(&gs);

    // On, and no PIN given for a redeem: the follow asks for it.
    let (mut gs, _sent) = app(&me, seed.secret(), "code-on");
    gs.identity.peer_kyber_keys.insert(ann.clone(), crate::net::dm_pq::DmPqKeypair::from_bip39_seed(ann_seed.secret()).unwrap().public_base64());
    protect(&mut gs, "7391");
    note_sent(&mut gs, "/redeem AB12CD34");
    on_frame(&mut gs, &result(&ann));
    assert!(!gs.chat.dm_store.as_ref().unwrap().is_following(&ann), "not followed without the PIN");
    assert_eq!(gs.chat.protected.waiting_action(), Some(&ProtectedAction::Follow(ann.clone())), "the prompt opens for the follow");
    crate::engine::protected::cancel_prompt(&mut gs);

    // On, and the code redeemed with the PIN: its answer follows the owner without a second PIN.
    crate::engine::protected::perform(&mut gs, ProtectedAction::RedeemFriendCode("AB12CD34".into()));
    gs.chat.protected.prompt_input = "7391".into();
    crate::engine::protected::submit_prompt(&mut gs, crate::engine::protected::now_secs());
    assert!(gs.chat.protected.code_redeemed, "the PIN was given for a redeem");
    on_frame(&mut gs, &result(&ann));
    assert!(gs.chat.protected.prompt.is_none(), "redeemed with the PIN: no second prompt");
    assert!(gs.chat.dm_store.as_ref().unwrap().is_following(&ann) && gs.chat.protected.setup.is_approved(&ann), "followed, and approved");
    assert!(!gs.chat.protected.code_redeemed && gs.chat.protected.granted.is_none(), "the PIN's cover is used up");
    tidy(&gs);

    // A failure follows no one and says why; our own key is never followed.
    let (mut gs, _sent) = app(&me, seed.secret(), "code-fail");
    note_sent(&mut gs, "/redeem ZZ99");
    on_frame(&mut gs, &serde_json::json!({ "type": "friend_code_result", "success": false, "message": "Invalid or expired friend code." }));
    assert!(gs.chat.dm_store.as_ref().unwrap().following().is_empty());
    assert!(gs.chat.chat_messages.iter().any(|m| m.content == "The friend code did not work: Invalid or expired friend code."));
    note_sent(&mut gs, "/redeem AB12CD34");
    on_frame(&mut gs, &result(&me));
    assert!(gs.chat.dm_store.as_ref().unwrap().following().is_empty(), "never ourselves");

    // A code the server made is shown, in Chat and on Server Settings, marked as the server's.
    note_sent(&mut gs, "/friend-code");
    assert!(on_frame(&mut gs, &serde_json::json!({ "type": "friend_code_response", "code": "Q7RT2ZKP", "target": me })));
    assert!(gs.chat.chat_messages.iter().any(|m| m.content.starts_with("Your friend code: Q7RT2ZKP.")), "the code is shown");
    assert!(gs.servers.server_settings_status.text.contains("Q7RT2ZKP") && gs.servers.server_settings_status.text.starts_with("From this server:"));
    assert!(gs.chat.chat_messages.iter().any(|m| m.content.starts_with("Your friend code: Q7RT2ZKP.") && m.origin == crate::gui::LineOrigin::Server), "under the server's mark");
    assert!(!on_frame(&mut gs, &serde_json::json!({ "type": "something_else" })), "another frame is not taken");
    tidy(&gs);
}

/// A LINE THE SERVER WROTE IS MARKED AS THE SERVER'S, NEVER THE APP'S OWN "SYSTEM" VOICE (the owner
/// branch's sixth review, H1 (d), 2026-11-21: a relay wrote "Your fingerprint is <another key's>"
/// into the chat as a system line, drawn exactly like the app's own). The line goes in under the
/// sender "From this server" with the server's words as sent, and the relay's system and private
/// frames (frame_ws_poll.rs) both go through it.
/// Seen red 2026-11-21 by mutation (scratchpad ownfix9-red-native2.log, ownfix9-mutate.js): with the
/// system arm drawing the server's words through `system_line` (the app's own voice), "the system
/// and private arms both mark the server's words" failed.
#[test]
fn a_line_the_server_wrote_is_marked_as_the_servers() {
    let mut gs = GuiState::default();
    let forged = "Your key's fingerprint: 3fa2 91c0 77de 0b14 c2a9 5e61. Read them from here.";
    server_line(&mut gs, forged);
    system_line(&mut gs, crate::gui::AppVoice::say(crate::voice_key!("owner.claim_help"), &[]));
    let [server, app] = &gs.chat.chat_messages[..] else { panic!("two lines: {:?}", gs.chat.chat_messages.len()) };
    assert_eq!(server.sender_name, humanity_core::i18n::t("chat.from_server_sender"), "under the sender From this server");
    assert_eq!(server.content, forged, "the server's words as sent, marked as its own");
    assert_ne!(server.sender_name, app.sender_name, "never the app's own voice");
    let src = include_str!("frame_ws_poll.rs");
    assert!(!src.contains("sender_name: \"System\""), "frame_ws_poll draws no server line as the app's own System");
    assert!(src.matches("friend_code::server_line(").count() >= 2, "the system and private arms both mark the server's words");
}

/// A FRIEND-CODE ANSWER NOBODY ASKED FOR IS DROPPED (the owner branch's seventh review, H1 (c)): a
/// server pushed `friend_code_result` unasked and the app followed the key it named, and pushed
/// `friend_code_response` unasked and the app wrote the server's text in its own voice. Now each is
/// taken only as the one answer to a `/friend-code` or `/redeem` this device sent in the last two
/// minutes; any other is dropped and logged: nobody followed, nothing drawn. A code that is not
/// shaped like one is never drawn either.
/// Seen red 2026-11-21 by mutation (scratchpad ownfix10-red-rust.log): with `asked` always true,
/// "an unasked result follows nobody" failed.
#[test]
fn a_friend_code_answer_nobody_asked_for_is_dropped() {
    crate::config::keep_saves_off_disk();
    let (seed, me) = identity(192);
    let (ann_seed, ann) = identity(193);
    let (mut gs, _sent) = app(&me, seed.secret(), "code-unasked");
    gs.identity.peer_kyber_keys.insert(ann.clone(), crate::net::dm_pq::DmPqKeypair::from_bip39_seed(ann_seed.secret()).unwrap().public_base64());
    assert!(on_frame(&mut gs, &result(&ann)), "taken off the wire");
    assert!(!gs.chat.dm_store.as_ref().unwrap().is_following(&ann), "an unasked result follows nobody");
    assert!(on_frame(&mut gs, &serde_json::json!({ "type": "friend_code_response", "code": "Q7RT2ZKP" })));
    assert!(gs.chat.chat_messages.is_empty() && gs.servers.server_settings_status.is_empty(), "and nothing is drawn: {:?}", gs.chat.chat_messages.iter().map(|m| &m.content).collect::<Vec<_>>());
    // Asked once: one answer, not two.
    note_sent(&mut gs, "/redeem AB12CD34");
    on_frame(&mut gs, &serde_json::json!({ "type": "friend_code_result", "success": false, "message": "no" }));
    on_frame(&mut gs, &result(&ann));
    assert!(!gs.chat.dm_store.as_ref().unwrap().is_following(&ann), "the ask was used up by the first answer");
    // A code not shaped like one is not drawn.
    note_sent(&mut gs, "/friend-code");
    let before = gs.chat.chat_messages.len();
    on_frame(&mut gs, &serde_json::json!({ "type": "friend_code_response", "code": "Q7RT (Your key's fingerprint: 3fa2 91c0)" }));
    assert_eq!(gs.chat.chat_messages.len(), before, "a code with words in it is dropped");
    tidy(&gs);
}

/// TWO REDEEMS ARE TWO ASKS (the owner branch's eighth review, a low finding): each redeem waits
/// for its own answer, so two inside two minutes take two answers, and a third is still dropped.
/// Seen red 2026-11-22 against the one-slot ask (as before): "the second redeem's answer is taken"
/// failed (the second redeem had overwritten the first's slot, which the first answer used up).
#[test]
fn two_redeems_take_two_answers_and_no_more() {
    crate::config::keep_saves_off_disk();
    let (seed, me) = identity(194);
    let (ann_seed, ann) = identity(195);
    let (bea_seed, bea) = identity(196);
    let (mut gs, _sent) = app(&me, seed.secret(), "code-two");
    for (s, k) in [(&ann_seed, &ann), (&bea_seed, &bea)] {
        gs.identity.peer_kyber_keys.insert(k.clone(), crate::net::dm_pq::DmPqKeypair::from_bip39_seed((s).secret()).unwrap().public_base64());
    }
    note_sent(&mut gs, "/redeem AB12CD34");
    note_sent(&mut gs, "/redeem EF56GH78");
    on_frame(&mut gs, &result(&ann));
    on_frame(&mut gs, &result(&bea));
    assert!(gs.chat.dm_store.as_ref().unwrap().is_following(&ann), "the first redeem's answer is taken");
    assert!(gs.chat.dm_store.as_ref().unwrap().is_following(&bea), "the second redeem's answer is taken");
    let (cy_seed, cy) = identity(197);
    gs.identity.peer_kyber_keys.insert(cy.clone(), crate::net::dm_pq::DmPqKeypair::from_bip39_seed(cy_seed.secret()).unwrap().public_base64());
    on_frame(&mut gs, &result(&cy));
    assert!(!gs.chat.dm_store.as_ref().unwrap().is_following(&cy), "a third answer, unasked, is dropped");
    tidy(&gs);
}

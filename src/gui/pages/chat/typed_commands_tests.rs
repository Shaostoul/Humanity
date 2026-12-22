// Child of chat/typed_commands.rs (#[path]): a typed command through the chat's real send path
// (chat.rs `send_composed_content`), with a socket that records what is sent (GitHub #91).

use crate::gui::pages::chat::send_composed_content;
use crate::gui::GuiState;
use humanity_core::i18n::t;
use std::sync::mpsc::Receiver;

/// An app signed in to one server, in `channel`.
fn here(channel: &str) -> (GuiState, Receiver<String>) {
    crate::config::keep_saves_off_disk();
    let mut gs = GuiState::default();
    let (client, sent) = crate::net::ws_client::WsClient::recording();
    gs.servers.server_url = "https://recording.invalid".into();
    gs.chat.ws_client = Some(client);
    gs.chat.ws_identified = true;
    gs.chat.chat_active_channel = channel.into();
    (gs, sent)
}

/// What was typed and went out, as `(type, content, channel)`.
fn went(sent: &Receiver<String>) -> Vec<(String, String, String)> {
    let word = |v: &serde_json::Value, k: &str| v[k].as_str().unwrap_or("").to_string();
    sent.try_iter().map(|f| serde_json::from_str::<serde_json::Value>(&f).unwrap()).map(|v| (word(&v, "type"), word(&v, "content"), word(&v, "channel"))).collect()
}

fn rows(gs: &GuiState) -> Vec<&str> {
    gs.chat.chat_messages.iter().map(|m| m.content.as_str()).collect()
}

/// In a room a command goes to the server as itself and no line of mine is drawn; one that does not
/// exist goes nowhere and says so; a path is words.
///
/// Seen red 2026-12-21 with `typed_commands::take` not asked in chat.rs: "/users" was drawn as a
/// message of mine.
#[test]
fn a_command_in_a_room_is_sent_as_itself_and_never_drawn() {
    let (mut gs, sent) = here("global");
    assert!(send_composed_content(&mut gs, "/users"));
    assert_eq!(went(&sent), [("chat".into(), "/users".into(), "global".into())]);
    assert!(rows(&gs).is_empty(), "nothing of mine is drawn: {:?}", rows(&gs));
    assert!(send_composed_content(&mut gs, "/hepl me"), "done with: the box empties");
    assert!(went(&sent).is_empty(), "and nothing was sent");
    assert_eq!(rows(&gs), [t("chat.commands.unknown")]);
    gs.chat.chat_messages.clear();
    gs.chat.chat_outbox = Default::default(); // the line's pace after /users
    assert!(send_composed_content(&mut gs, "/uploads/1_a.png"));
    assert_eq!((went(&sent).len(), rows(&gs)), (1, vec!["/uploads/1_a.png"]), "a path is words");
}

/// To a person, a group or an organisation no command is sent as words: it stays in the box.
///
/// Seen red 2026-12-21 with `private` false: "/nick Ada" went out from the DM as a room's line.
#[test]
fn a_command_typed_to_people_is_stopped() {
    for channel in ["dm:k1", "p2pgroup:g1", "org:o1"] {
        let (mut gs, sent) = here(channel);
        for line in ["/nick Ada", "/hepl"] {
            gs.chat.chat_messages.clear();
            assert!(!send_composed_content(&mut gs, line), "{channel}: {line} stays in the box");
            assert_eq!(rows(&gs), [t("chat.commands.not_here")], "{channel}");
        }
        assert!(went(&sent).is_empty(), "{channel}: nothing left");
    }
    let (mut gs, sent) = here("scratchpad");
    assert!(super::take(&mut gs, "scratchpad", "/nick Ada").is_none(), "a note to myself is a note");
    assert!(went(&sent).is_empty());
}

/// /help opens the ? button's window, in a room and to a person alike, and nothing is sent.
#[test]
fn help_opens_the_window_anywhere() {
    for channel in ["global", "dm:k1", "org:o1"] {
        let (mut gs, sent) = here(channel);
        assert!(send_composed_content(&mut gs, "/Help"), "{channel}: done with");
        assert!(gs.shell.show_help_modal, "{channel}");
        assert_eq!((went(&sent).len(), rows(&gs).len()), (0, 0), "{channel}: nothing sent, nothing drawn");
    }
}

/// Not signed in yet, a command waits in the box: the server would drop it.
#[test]
fn a_command_before_the_sign_in_stays_in_the_box() {
    let (mut gs, sent) = here("global");
    gs.chat.ws_identified = false;
    assert!(!send_composed_content(&mut gs, "/users"));
    assert_eq!((went(&sent).len(), rows(&gs)), (0, vec![t("held.not_connected")]));
}

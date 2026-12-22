//! Child of pages/chat.rs: what a command typed in the message box does (2026-12-21, GitHub #91;
//! docs/design/accounts-on-a-server.md 2.7). It goes to the server as itself, which answers this
//! person alone, and no line of theirs is drawn: it was never a message. One the server does not have
//! is said here and goes nowhere, and one typed to a person, a group or an organisation is stopped,
//! since those only carry words. /help opens the help window wherever it is typed. Until now a mistyped command was posted to the room, and /help typed
//! to a person was sent to them. The website's twin is web/chat/chat-my-name.js.
//!
//! The commands themselves are data/chat_commands.json (humanity_core::chat_commands).

use humanity_core::chat_commands;

use super::{commons_room_of, commons_route, org_chat, GuiState};
use crate::engine::friend_code;
use crate::gui::pages::own_name;
use crate::gui::AppVoice;
use crate::voice_key;

/// `line`, typed in `channel`: None when it is words, to be sent as such; Some(true) when it was a
/// command and is done with; Some(false) when it was stopped and stays in the box.
pub(super) fn take(state: &mut GuiState, channel: &str, line: &str) -> Option<bool> {
    if channel == "scratchpad" {
        return None; // notes to oneself, kept as typed
    }
    let cmd = chat_commands::typed(line)?;
    if cmd == "/help" {
        // The ? button's window lists them all, laid out; the server's own answer is one long line.
        state.shell.show_help_modal = true;
        return Some(true);
    }
    let private = channel.starts_with("dm:") || channel.starts_with("p2pgroup:") || org_chat::org_of(channel).is_some();
    // A Commons room only another server carries: the answer would come on a link the chat does not
    // show, so the command is not sent.
    let elsewhere = commons_room_of(channel).is_some_and(|r| !commons_route(state, r).0);
    let ready = state.chat.ws_identified && state.chat.ws_client.as_ref().is_some_and(|c| c.is_connected());
    let stopped = if private {
        Some((voice_key!("chat.commands.not_here"), false))
    } else if !chat_commands::on_the_server(&cmd) {
        Some((voice_key!("chat.commands.unknown"), true))
    } else if elsewhere {
        Some((voice_key!("chat.commands.other_server"), false))
    } else if !ready {
        Some((voice_key!("held.not_connected"), false))
    } else {
        None
    };
    if let Some((words, done)) = stopped {
        friend_code::system_line(state, AppVoice::say(words, &[]));
        return Some(done);
    }
    if cmd == "/nick" {
        own_name::asked_in_chat(state); // its answer is said in the chat, a no too
    }
    super::send_slash_command(state, line);
    super::outbox::line_went_now(state, std::time::Instant::now()); // the relay counts it as a line
    Some(true)
}

#[cfg(test)]
#[path = "typed_commands_tests.rs"]
mod tests;

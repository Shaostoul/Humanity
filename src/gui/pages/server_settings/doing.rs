//! A press on this page whose answer is said on this page (2026-12-25): it runs an action of the server's registry,
//! and once the server has answered, the line under the topic says what happened, in this app's words when it was
//! done and in the server's when it was refused.
//!
//! Until then most of these presses were chat commands: the page said "Sent: /mute ann", and what came of it stood
//! among the chat's messages.

use egui::{RichText, Ui};
use humanity_core::i18n::t;
use serde_json::Value;

use super::admin_api::{run_action, server_base};
use crate::gui::areas::servers::StatusLine;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Button};
use crate::gui::GuiState;

/// An action asked for, and what to say once it is done.
pub struct Doing {
    action: &'static str,
    done: Box<dyn Fn(&Value) -> String + Send + Sync>,
}

/// Run `action`; `done` makes the sentence out of what the server answers with.
pub(super) fn run(state: &mut GuiState, action: &'static str, inputs: Value, done: impl Fn(&Value) -> String + Send + Sync + 'static) {
    let console = &mut state.servers.admin_console;
    console.results.remove(action);
    console.answers.remove(action);
    // One that can't be undone wants its word (data/admin/actions.json `confirm_word`): the page has asked.
    let word = crate::relay::admin::find(action).and_then(|a| a.confirm_word.clone());
    run_action(state, action, inputs, word);
    state.servers.admin_console.doing.push(Doing { action, done: Box::new(done) });
}

/// What `action`, which only reads, last answered with. It is asked for when somebody comes to the part that shows it;
/// until the first answer is here, the part says that it waits, or why there is none.
pub(super) fn known(ui: &mut Ui, theme: &Theme, state: &mut GuiState, action: &'static str) -> Option<Value> {
    if server_base(state).is_none() {
        widgets::body_hint(ui, theme, t("server_settings.admin_api.connect_first"));
        return None;
    }
    let pass = ui.ctx().cumulative_pass_nr();
    let before = ui.data_mut(|d| std::mem::replace(d.get_temp_mut_or(egui::Id::unique(("server_settings_known", action)), 0_u64), pass));
    let came = before + 1 < pass;
    let console = &mut state.servers.admin_console;
    if (came || !console.results.contains_key(action)) && console.in_flight == 0 {
        run_action(state, action, serde_json::json!({}), None);
        // Asked: no sentence yet. (After the question: the first one to a server forgets what another said.)
        state.servers.admin_console.results.insert(action.to_string(), (true, String::new()));
    }
    let console = &mut state.servers.admin_console;
    if let Some(answer) = console.answers.get(action) {
        return Some(answer.clone());
    }
    match console.results.get(action) {
        Some((false, why)) => {
            ui.add(egui::Label::new(RichText::new(why).size(theme.font_size_body).color(theme.danger())).wrap());
            if Button::ghost(t("server_settings.overview.again")).hint("server_settings.overview.again_hint").show(ui, theme) {
                console.results.remove(action);
            }
        }
        _ => widgets::body_hint(ui, theme, t("common.loading")),
    }
    None
}

/// Whether `action` waits for its answer.
pub(super) fn waits(state: &GuiState, action: &str) -> bool {
    state.servers.admin_console.doing.iter().any(|d| d.action == action)
}

/// Say what came of whatever was answered. Every frame of the page.
pub(super) fn answered(state: &mut GuiState) {
    for doing in std::mem::take(&mut state.servers.admin_console.doing) {
        let console = &mut state.servers.admin_console;
        match console.results.remove(doing.action) {
            None => console.doing.push(doing),
            Some((false, why)) => state.servers.server_settings_status = StatusLine::problem(why),
            Some((true, _)) => {
                let data = console.answers.get(doing.action).cloned().unwrap_or_default();
                state.servers.server_settings_status = StatusLine::done((doing.done)(&data));
                // The lists of who is muted, banned or kept out of the game are asked for again.
                match doing.action {
                    "members.mute" | "members.unmute" => state.chat.chat_muted_requested = false,
                    "members.ban" | "members.unban" => state.chat.chat_banned_requested = false,
                    "members.game_ban" | "members.game_unban" => state.servers.game_bans_requested = false,
                    // So is who has powers here ([`known`]).
                    "members.role" => drop(state.servers.admin_console.results.remove("members.powers")),
                    _ => {}
                }
            }
        }
    }
}

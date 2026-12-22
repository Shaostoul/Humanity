//! The server's `/help`, from the one list of commands (data/chat_commands.json, read by
//! humanity_core::chat_commands): the ones this server answers and this person may use.

use humanity_core::chat_commands::{groups, Runs, Who};

use crate::relay::default_channels::english;
use crate::relay::handlers::msg_handlers::{is_admin_role, is_staff_role};

/// What `/help` answers someone whose role is `role`.
pub fn help(role: &str) -> String {
    let may = |who: Who| match who {
        Who::Everyone => true,
        Who::Staff => is_staff_role(role),
        Who::Admin => is_admin_role(role),
    };
    let mut lines = Vec::new();
    for g in groups().iter().filter(|g| g.runs == Runs::Server && may(g.who)) {
        if !lines.is_empty() {
            lines.push(String::new());
        }
        lines.push(english(&g.title).to_string());
        lines.extend(g.commands.iter().map(|c| format!("  {}: {}", c.usage(), english(&c.does))));
    }
    lines.join("\n")
}

#[cfg(test)]
#[path = "chat_commands_tests.rs"]
mod chat_commands_tests;

//! The commands a person can type in the chat, read from data/chat_commands.json (2026-12-21,
//! GitHub #91): the desktop's help list, the server's `/help` and the rule for what counts as a
//! command are all from here, and the website reads the same file (web/shared/chat-commands.js).

use serde::Deserialize;

/// Who may use a group's commands.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Who {
    Everyone,
    Staff,
    Admin,
}

/// Where a group's commands run.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Runs {
    /// Typed in a room; the server answers the person alone.
    Server,
    /// The website's own chat.
    Website,
    /// The website's scratch pad.
    Scratchpad,
}

#[derive(Deserialize, Debug)]
pub struct Command {
    pub cmd: String,
    pub args: String,
    /// What it does, as a word key.
    pub does: String,
}

impl Command {
    /// What to type: the command and what it takes.
    pub fn usage(&self) -> String {
        format!("{} {}", self.cmd, self.args).trim_end().to_string()
    }
}

#[derive(Deserialize, Debug)]
pub struct Group {
    pub id: String,
    /// Its heading, as a word key.
    pub title: String,
    pub who: Who,
    pub runs: Runs,
    pub commands: Vec<Command>,
}

#[derive(Deserialize)]
struct File {
    groups: Vec<Group>,
}

/// Every group, in the file's order. Built into the program: a command is code in the server, so an
/// edited copy could only list what does not work. A file that does not parse fails the tests.
pub fn groups() -> &'static [Group] {
    static ALL: std::sync::OnceLock<Vec<Group>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| serde_json::from_str::<File>(crate::embedded_data::CHAT_COMMANDS_JSON).expect("data/chat_commands.json parses (its test checks)").groups)
}

/// The command a typed line starts with, in lower case, or None when the line is words: its first
/// word is a slash and something after it, with no second slash and no dot, so a path
/// (`/uploads/a.png`, `/home/me`) is words.
pub fn typed(line: &str) -> Option<String> {
    let first = line.split_whitespace().next()?;
    let word = first.strip_prefix('/')?;
    (!word.is_empty() && !word.contains(['/', '.'])).then(|| first.to_lowercase())
}

/// Whether the server answers `cmd` (as [`typed`] gives it).
pub fn on_the_server(cmd: &str) -> bool {
    groups().iter().filter(|g| g.runs == Runs::Server).any(|g| g.commands.iter().any(|c| c.cmd == cmd))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_is_told_from_words() {
        for (line, want) in [
            ("/help", Some("/help")),
            ("  /Nick Ada", Some("/nick")),
            ("/server-add https://example.com", Some("/server-add")),
            ("/uploads/1_a.png", None),
            ("/home/me", None),
            ("/ hello", None),
            ("hello /help", None),
            ("", None),
        ] {
            assert_eq!(typed(line).as_deref(), want, "{line:?}");
        }
    }

    /// Every command has a heading and a sentence in the word file, and is listed once where it runs.
    #[test]
    fn every_command_has_its_words() {
        let english: serde_json::Value = serde_json::from_str(crate::embedded_data::I18N_EN_JSON).unwrap();
        let has = |key: &str| key.split('.').fold(&english, |v, part| &v[part]).is_string();
        let mut seen = std::collections::HashSet::new();
        for g in groups() {
            assert!(has(&g.title), "no words for {}", g.title);
            for c in &g.commands {
                assert!(has(&c.does), "no words for {}: {}", c.cmd, c.does);
                assert_eq!(typed(&c.cmd).as_deref(), Some(c.cmd.as_str()), "{} is not a command as typed", c.cmd);
                assert!(seen.insert((format!("{:?}", g.runs), c.cmd.clone())), "{} is listed twice", c.cmd);
            }
        }
        assert!(on_the_server("/nick") && !on_the_server("/me"));
    }
}

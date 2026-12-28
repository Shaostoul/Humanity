//! Reading and writing the keymap files (2026-12-08): `data/keybinds.toml`, the defaults, and the
//! person's own `keybinds.toml` beside their settings, which holds only what they changed. Same
//! format for both, TOML, because a person in Notepad edits `jump = ["Space"]` without help:
//!
//! ```toml
//! [movement]
//! jump = ["Space"]
//! sprint = ["ShiftLeft", "ShiftRight"]
//! [construction]
//! redo = ["Ctrl+Shift+Z", "Ctrl+Y"]
//! creature_editor = []
//! ```
//!
//! A file that does not read is refused WHOLE, with a [`Problem`] per wrong line in words a person
//! can act on (an unknown key name, an unknown action, a key given to two actions, a key the
//! operating system keeps, or broken TOML), and the caller keeps the keys it had. The words are
//! data/i18n/en.json's (`controls.problem.*`).

use std::collections::HashMap;

use toml::de::{DeTable, DeValue};

use super::bindings::{file_chord, parse_chord, ChordProblem, DefaultKeys, GameAction, Keybinds, Keymap};
use crate::i18n::{t, t_dyn, tf};

/// One thing wrong with a keymap file: the line (1-based; 0 when it is about the whole file) and
/// what is wrong, in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub line: usize,
    pub words: String,
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.line == 0 {
            f.write_str(&self.words)
        } else {
            f.write_str(&tf("controls.problem.at_line", &[("line", &self.line), ("what", &self.words)]))
        }
    }
}

/// One `action = [keys]` line as read.
struct Line {
    /// The `[group]` it sits under; None for a line above every group.
    group: Option<String>,
    action: GameAction,
    keys: Vec<String>,
    line: usize,
}

/// The line number of a byte offset.
fn line_at(text: &str, offset: usize) -> usize {
    text.as_bytes()[..offset.min(text.len())].iter().filter(|b| **b == b'\n').count() + 1
}

/// Every action line of a file, in the file's order, or every problem with it.
fn read_lines(text: &str) -> Result<Vec<Line>, Vec<Problem>> {
    let (lines, problems) = read_all(text);
    if problems.is_empty() {
        Ok(lines)
    } else {
        Err(problems)
    }
}

/// Every action line of a file that read, and every problem with it (sorted by line). Broken TOML
/// reads no line at all. A line with a problem is never among the lines: a key name or action the
/// game does not know drops its line, and of two lines naming one action or one key, the later.
fn read_all(text: &str) -> (Vec<Line>, Vec<Problem>) {
    let doc = match DeTable::parse(text) {
        Ok(doc) => doc,
        Err(e) => {
            let problem = Problem {
                line: e.span().map(|s| line_at(text, s.start)).unwrap_or(0),
                words: tf("controls.problem.syntax", &[("detail", &e.message().trim())]),
            };
            return (Vec::new(), vec![problem]);
        }
    };
    let mut problems = Vec::new();
    let mut lines = Vec::new();
    // The map keeps its entries sorted by name; the spans give the file's own order back.
    let mut top: Vec<_> = doc.get_ref().iter().collect();
    top.sort_by_key(|(k, _)| k.span().start);
    for (name, value) in top {
        match value.get_ref() {
            DeValue::Table(table) => {
                let mut inner: Vec<_> = table.iter().collect();
                inner.sort_by_key(|(k, _)| k.span().start);
                for (id, keys) in inner {
                    read_action(text, Some(name.get_ref()), id, keys, &mut lines, &mut problems);
                }
            }
            DeValue::Array(_) => read_action(text, None, name, value, &mut lines, &mut problems),
            // An action written without its square brackets (`jump = "Space"`): say how to write it.
            _ if GameAction::from_id(name.get_ref()).is_some() => {
                read_action(text, None, name, value, &mut lines, &mut problems)
            }
            _ => problems.push(Problem {
                line: line_at(text, name.span().start),
                words: tf("controls.problem.not_group", &[("name", &name.get_ref())]),
            }),
        }
    }
    // An action written twice, and a key given to two actions.
    let mut seen_action: HashMap<GameAction, usize> = HashMap::new();
    let mut seen_key: HashMap<String, Vec<(GameAction, usize)>> = HashMap::new();
    for l in &mut lines {
        if let Some(first) = seen_action.insert(l.action, l.line) {
            problems.push(Problem {
                line: l.line,
                words: tf("controls.problem.twice", &[("id", &l.action.id()), ("other_line", &first)]),
            });
        }
        let mut own: Vec<String> = Vec::new();
        for k in &l.keys {
            if own.contains(k) {
                continue; // the same key twice in one list does nothing twice
            }
            let holders = seen_key.entry(k.clone()).or_default();
            match holders.iter().find(|(other, _)| *other != l.action && !other.may_share(l.action)) {
                Some((other, other_line)) => problems.push(Problem {
                    line: l.line,
                    words: tf(
                        "controls.problem.doubled",
                        &[("key", &file_chord(k)), ("other", &other.id()), ("other_line", other_line)],
                    ),
                }),
                None => holders.push((l.action, l.line)),
            }
            own.push(k.clone());
        }
        l.keys = own;
    }
    problems.sort_by_key(|p| p.line);
    // The lines a problem names (a doubled key or a second line for one action is named on the
    // later line) are not among the lines that read.
    lines.retain(|l| !problems.iter().any(|p| p.line == l.line));
    (lines, problems)
}

/// Read one `id = [keys]` entry into `lines`, or its problems into `problems`.
fn read_action(
    text: &str,
    group: Option<&str>,
    id: &toml::Spanned<std::borrow::Cow<'_, str>>,
    value: &toml::Spanned<DeValue<'_>>,
    lines: &mut Vec<Line>,
    problems: &mut Vec<Problem>,
) {
    let line = line_at(text, id.span().start);
    let Some(action) = GameAction::from_id(id.get_ref()) else {
        problems.push(Problem { line, words: tf("controls.problem.unknown_action", &[("id", &id.get_ref())]) });
        return;
    };
    let DeValue::Array(items) = value.get_ref() else {
        problems.push(Problem { line, words: t("controls.problem.not_a_list").to_string() });
        return;
    };
    let mut keys = Vec::new();
    let before = problems.len();
    for item in items.iter() {
        let at = line_at(text, item.span().start);
        let DeValue::String(written) = item.get_ref() else {
            problems.push(Problem { line: at, words: t("controls.problem.not_text").to_string() });
            continue;
        };
        match parse_chord(written) {
            Ok(chord) => keys.push(chord),
            Err(why) => problems.push(Problem { line: at, words: chord_words(written, &why) }),
        }
    }
    if problems.len() == before {
        lines.push(Line { group: group.map(str::to_string), action, keys, line });
    }
}

/// What is wrong with a written key, in words.
fn chord_words(written: &str, why: &ChordProblem) -> String {
    match why {
        ChordProblem::Empty => t("controls.problem.empty_key").to_string(),
        ChordProblem::UnknownKey(key) => tf("controls.problem.unknown_key", &[("key", key)]),
        ChordProblem::UnknownModifier(word) => tf("controls.problem.unknown_modifier", &[("word", word)]),
        ChordProblem::Reserved(reason) => {
            tf("controls.problem.reserved", &[("key", &written.trim()), ("why", &t_dyn(reason))])
        }
    }
}

/// Read the DEFAULTS (data/keybinds.toml): every action must be there, each under a `[group]`
/// (its group on the Controls page).
pub fn parse_defaults(text: &str) -> Result<Keymap, Vec<Problem>> {
    let lines = read_lines(text)?;
    let mut problems = Vec::new();
    for l in &lines {
        if l.group.is_none() {
            problems.push(Problem { line: l.line, words: t("controls.problem.no_group").to_string() });
        }
    }
    for a in GameAction::ALL {
        if !lines.iter().any(|l| l.action == *a) {
            problems.push(Problem { line: 0, words: tf("controls.problem.missing", &[("id", &a.id())]) });
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    let entries = lines
        .into_iter()
        .map(|l| DefaultKeys { action: l.action, group: l.group.unwrap_or_default(), keys: l.keys })
        .collect();
    Ok(Keymap { entries })
}

/// Read a PERSON'S file: any actions, each with the keys they want (an action they leave out keeps
/// its default). The `[group]` lines are for reading; an action may sit under any of them.
pub fn parse_person(text: &str) -> Result<Vec<(GameAction, Vec<String>)>, Vec<Problem>> {
    Ok(read_lines(text)?.into_iter().map(|l| (l.action, l.keys)).collect())
}

/// The lines of a PERSON'S file that read, when the file as a whole is refused: what the game
/// starts with (the default for each line to fix), so one typo made while the game was closed does
/// not drop every other change of theirs (BUG-479, config/keybinds_file.rs `load_at_boot`). Broken
/// TOML reads none.
pub fn person_lines_that_read(text: &str) -> Vec<(GameAction, Vec<String>)> {
    read_all(text).0.into_iter().map(|l| (l.action, l.keys)).collect()
}

/// One TOML list of keys as the files write it: `["W", "Ctrl+Shift+Z"]`, `[]`.
fn written_list(keys: &[String]) -> String {
    let inner: Vec<String> = keys.iter().map(|k| format!("\"{}\"", file_chord(k))).collect();
    format!("[{}]", inner.join(", "))
}

/// The person's file for this map, as Settings > Controls writes it: a header saying what the file
/// is (its words from data/i18n/en.json), then every group and action in the defaults' order, an
/// action the person changed as a line and every other as a note (`# jump = ["Space"]`), so the
/// whole list of actions and their defaults is in front of anyone who opens it.
pub fn person_file_text(kb: &Keybinds) -> String {
    let mut out = String::new();
    for line in t("controls.person_file_header").lines() {
        if line.is_empty() {
            out.push_str("#\n");
        } else {
            out.push_str("# ");
            out.push_str(line);
            out.push('\n');
        }
    }
    let defaults = kb.defaults();
    for group in defaults.groups() {
        out.push('\n');
        out.push_str(&format!("[{group}]\n"));
        for action in defaults.in_group(group) {
            let id = action.id();
            if kb.is_default(action) {
                out.push_str(&format!("# {id} = {}\n", written_list(kb.keys(action))));
            } else {
                out.push_str(&format!("{id} = {}\n", written_list(kb.keys(action))));
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "keymap_file_tests.rs"]
mod tests;

//! A FILE OF THE DATA FOLDER THE GAME CANNOT READ, SAID ON THE SCREEN (BUG-673, 2026-12-22;
//! docs/design/data-folder-updates.md section 6).
//!
//! Anyone may edit the game's data files in Notepad, and a file can also be newer than this copy of
//! the game. Either way the loaders use the copy built into the exe and say so in game.log
//! (`embedded_data::note_unreadable`), which nobody playing reads: on 2026-12-22 a machine catalog one
//! release newer than the exe took every bed, crop and machine out of a home, and the screen said
//! nothing. So each such file is said once, by name, with the line and the reader's own words, in an
//! error toast that stays up to be read; Settings > Data lists them for as long as they are unread
//! (pages/settings/data_folder.rs).

use humanity_core::embedded_data::UnusedFile;
use humanity_core::i18n::{add_sentence, t, tf};

/// Files named in one toast; the rest are counted, and Settings names every one.
const NAMED: usize = 3;

/// The most of a parser's words a toast shows, in characters: some quote every field a file may have.
const WORDS: usize = 200;

/// Say the files found unreadable since the last frame. Once a frame, after the hot-reload gates.
pub(crate) fn tell(gui: &mut crate::gui::GuiState, data_dir: &std::path::Path) {
    // A load report calls a file that is not there refused too, and a missing file is no fault of
    // anyone's edit: the built-in copy is what it should be.
    let files: Vec<UnusedFile> = humanity_core::embedded_data::take_untold().into_iter().filter(|f| data_dir.join(&f.rel).is_file()).collect();
    if let Some(words) = words(&files) {
        gui.shell.pending_toasts.push((words, crate::gui::ToastKind::Error));
    }
}

/// The toast for `files`; None for no file.
fn words(files: &[UnusedFile]) -> Option<String> {
    let first = files.first()?;
    let every_one = |built_in: bool| files.iter().all(|f| f.built_in == built_in);
    let mut out = if files.len() == 1 {
        let (_, why) = fault(&first.why);
        let key = if first.built_in { "unread_files.one" } else { "unread_files.one_no_copy" };
        let mut out = tf(key, &[("file", &place(first))]);
        let why = why.trim_end().trim_end_matches('.');
        if !why.is_empty() {
            add_sentence(&mut out, &tf("unread_files.why", &[("why", &shortened(why))]));
        }
        out
    } else {
        let mut named: Vec<String> = files.iter().take(NAMED).map(place).collect();
        if files.len() > NAMED {
            named.push(tf("unread_files.more", &[("n", &(files.len() - NAMED))]));
        }
        let key = match (every_one(true), every_one(false)) {
            (true, _) => "unread_files.many",
            (_, true) => "unread_files.many_no_copy",
            _ => "unread_files.many_mixed",
        };
        let mut out = tf(key, &[("n", &files.len()), ("files", &named.join("; "))]);
        add_sentence(&mut out, t("unread_files.see_settings"));
        out
    };
    if files.iter().any(|f| names_something_unknown(&f.why)) {
        add_sentence(&mut out, t("home_reload.newer_data"));
    }
    Some(out)
}

/// `machines/catalog.ron, line 2038`, or the file alone when its reader gave no line.
fn place(f: &UnusedFile) -> String {
    match fault(&f.why).0 {
        Some(line) => tf("home_reload.file_line", &[("file", &f.rel), ("line", &line)]),
        None => f.rel.clone(),
    }
}

fn shortened(words: &str) -> String {
    match words.char_indices().nth(WORDS) {
        Some((cut, _)) => format!("{}...", words[..cut].trim_end()),
        None => words.to_string(),
    }
}

/// The line a loader's reason names, and the reader's own words without the file's path, which the
/// screen says itself. The loaders write `this version cannot read <path>: <words>` or `<path> does
/// not parse (<words>)`; RON starts its words with the place it stopped, `2038:31-2038:36: `, JSON
/// ends its with `at line 3 column 5`, and a CSV row's begin `line 31 (well_fed), column n`.
pub(crate) fn fault(why: &str) -> (Option<&str>, &str) {
    let mut words = why;
    if let Some(rest) = why.strip_prefix("this version cannot read ") {
        // The path has no ": " in it: a drive's colon is followed by a slash.
        words = rest.split_once(": ").map_or(rest, |(_, w)| w);
    } else {
        for says in [" does not parse (", " could not be used (", " is unusable (", "it does not parse ("] {
            if let Some((_, rest)) = why.split_once(says) {
                words = rest.strip_suffix(')').unwrap_or(rest);
                break;
            }
        }
    }
    for kind in ["RON parse error: ", "JSON parse error: ", "CSV parse error: "] {
        words = words.strip_prefix(kind).unwrap_or(words);
    }
    if let Some((at, rest)) = words.split_once(": ") {
        if is_ron_position(at) {
            return (at.split(':').next(), rest);
        }
    }
    let line = words.find("line ").filter(|&i| i == 0 || words[..i].ends_with(' ')).map(|i| &words[i + 5..]);
    let digits = line.map(|l| &l[..l.bytes().take_while(u8::is_ascii_digit).count()]).filter(|d| !d.is_empty());
    (digits, words)
}

/// RON's place in a file: `75:45` or `75:45-75:49`.
pub(crate) fn is_ron_position(s: &str) -> bool {
    let at = |p: &str| p.split_once(':').is_some_and(|(l, c)| !l.is_empty() && !c.is_empty() && l.bytes().chain(c.bytes()).all(|b| b.is_ascii_digit()));
    match s.split_once('-') {
        Some((a, b)) => at(a) && at(b),
        None => at(s),
    }
}

/// The parser met a field or a variant this version does not know: RON's "Unexpected field named"
/// and "Unexpected variant named", serde's "unknown field" and "unknown variant". A file written
/// for a newer version reads this way here, and so does a typo, which the line's "If you did not
/// edit this file" leaves room for.
pub(crate) fn names_something_unknown(words: &str) -> bool {
    let w = words.to_ascii_lowercase();
    ["unexpected field named", "unexpected variant named", "unknown field", "unknown variant"].iter().any(|p| w.contains(p))
}

#[cfg(test)]
#[path = "unread_files_tests.rs"]
mod tests;

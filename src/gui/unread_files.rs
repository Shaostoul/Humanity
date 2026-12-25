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
//!
//! A file broken WHILE THE GAME RUNS is another story: the reload is refused and the game keeps what
//! it had (engine/registry_reload.rs, engine/home_reload.rs). The loaders under those meet the same file,
//! often two of them, so the reloads hand their refusals over here (`kept`) and the person reads one
//! message for the one fault, never one from each (BUG-675, 2026-12-22).

use humanity_core::embedded_data::UnusedFile;
use humanity_core::i18n::{add_sentence, t, tf};

/// Files named in one toast; the rest are counted, and Settings names every one.
const NAMED: usize = 3;

/// The most of a parser's words a toast shows, in characters: some quote every field a file may have.
const WORDS: usize = 200;

/// A file's mark: when it was last written and how long it is, or None when it is not there.
pub(crate) type Mark = Option<(std::time::SystemTime, u64)>;

pub(crate) fn mark(path: &std::path::Path) -> Mark {
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.modified().unwrap_or(std::time::SystemTime::UNIX_EPOCH), meta.len()))
}

/// What the screen has said, and has still to say, of the files that did not read. Runtime only.
#[derive(Debug, Clone, Default)]
pub struct Unread {
    /// The files a reload refused since the last message, each with why.
    kept: Vec<(String, String)>,
    /// Each file said, as it was saved then: however many readers meet that save, it is said once.
    said: Vec<(String, Mark)>,
}

impl Unread {
    /// A reload refused these files, so the game keeps what it had of them.
    pub(crate) fn kept(&mut self, problems: &[(String, String)]) {
        self.kept.extend_from_slice(problems);
    }

    /// The person asked again, so what is still wrong is said again.
    pub(crate) fn say_again(&mut self) {
        self.said.clear();
    }

    /// Is this save of `rel` still to be said? It counts as said from here on.
    fn first(&mut self, rel: &str, now: Mark) -> bool {
        match self.said.iter_mut().find(|(file, _)| file == rel) {
            // A name that is no one file (a load that stopped partway) has no mark to know it by.
            Some((_, was)) if *was == now && now.is_some() => false,
            Some((_, was)) => {
                *was = now;
                true
            }
            None => {
                self.said.push((rel.to_string(), now));
                true
            }
        }
    }
}

/// Say the files found unreadable since the last frame. Once a frame, after the hot-reload gates.
/// Nothing is said while `reading`: a save is being read off the frame, and only what comes of it
/// tells whether the game keeps what it had or uses its own copy.
pub(crate) fn tell(gui: &mut crate::gui::GuiState, data_dir: &std::path::Path, reading: bool) {
    if reading {
        return;
    }
    let reload = &mut gui.world_dev.data_reload;
    let mut kept: Vec<UnusedFile> = Vec::new();
    for (rel, why) in std::mem::take(&mut reload.unread.kept) {
        if kept.iter().all(|f| f.rel != rel) && reload.unread.first(&rel, mark(&data_dir.join(&rel))) {
            kept.push(UnusedFile { rel, why, built_in: false, unreadable: true });
        }
    }
    let mut kept_words = words(&kept, true);
    // Settings > Data names each file its last reload refused.
    if let Some(words) = kept_words.as_mut().filter(|_| kept.len() > 1) {
        let listed = reload.last.as_ref().map_or(&[] as &[(String, String)], |l| l.problems.as_slice());
        if kept.iter().all(|f| listed.iter().any(|(rel, _)| *rel == f.rel)) {
            add_sentence(words, t("unread_files.see_settings"));
        }
    }
    // A load report calls a file that is not there refused too, and a missing file is no fault of
    // anyone's edit: the built-in copy is what it should be.
    let others: Vec<UnusedFile> = humanity_core::embedded_data::take_untold()
        .into_iter()
        .filter(|f| {
            let now = mark(&data_dir.join(&f.rel));
            now.is_some() && reload.unread.first(&f.rel, now)
        })
        .collect();
    for words in [kept_words, words(&others, false)].into_iter().flatten() {
        gui.shell.pending_toasts.push((words, crate::gui::ToastKind::Error));
    }
}

/// The toast for `files`; None for no file. `kept`: a reload was refused, so the game has what it had
/// before the save.
fn words(files: &[UnusedFile], kept: bool) -> Option<String> {
    let first = files.first()?;
    let every_one = |built_in: bool| files.iter().all(|f| f.built_in == built_in);
    let mut out = if files.len() == 1 {
        let (_, why) = fault(&first.why);
        let key = match (kept, first.built_in) {
            (true, _) => "unread_files.one_kept",
            (_, true) => "unread_files.one",
            _ => "unread_files.one_no_copy",
        };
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
            _ if kept => "unread_files.many_kept",
            (true, _) => "unread_files.many",
            (_, true) => "unread_files.many_no_copy",
            _ => "unread_files.many_mixed",
        };
        let mut out = tf(key, &[("n", &files.len()), ("files", &named.join("; "))]);
        if !kept {
            add_sentence(&mut out, t("unread_files.see_settings"));
        }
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
/// not parse (<words>)`, the home's own check `failed to parse: <words>`; RON starts its words with the place it stopped, `2038:31-2038:36: `, JSON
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
    for kind in ["failed to parse: ", "RON parse error: ", "JSON parse error: ", "CSV parse error: "] {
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

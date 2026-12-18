//! The desktop Notes kept between sessions (2026-10-24).
//!
//! Until then they were saved nowhere: `GuiState.notes` lived only in memory, so every note vanished
//! when the app closed. They are kept in one small file, `personal.json`, beside `config.json`
//! (`AppConfig::config_path`, so a portable sandbox keeps its own), written crash-safely
//! (`atomic_write::write_atomic`: a crash leaves the whole old file or the whole new one).
//!
//! The file is read the first time the Notes page is drawn and written by that page only when its
//! contents changed. Test builds never read or write it, so a page snapshot's sample notes can never
//! reach a person's real file.
//!
//! The Calendar's events were kept here too, in plain sight, until 2026-12-10: they are now my own
//! events, encrypted per identity (gui/calendar_mine.rs, organisations rung 3a), and the old
//! `calendar` list in this file is no longer read (no migration before v1.0).

use crate::gui::{GuiNote, GuiState};
use std::sync::Mutex;

#[derive(serde::Serialize, serde::Deserialize, Default)]
struct Personal {
    #[serde(default)]
    notes: Vec<NoteRec>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct NoteRec {
    id: u64,
    title: String,
    content: String,
    modified: u64,
}

/// The last bytes written (or read), so an unchanged frame writes nothing.
static LAST: Mutex<Option<String>> = Mutex::new(None);

fn path() -> std::path::PathBuf {
    crate::config::AppConfig::config_path().with_file_name("personal.json")
}

fn snapshot(state: &GuiState) -> Personal {
    Personal {
        notes: state
            .tools.notes
            .iter()
            .map(|n| NoteRec { id: n.id, title: n.title.clone(), content: n.content.clone(), modified: n.modified })
            .collect(),
    }
}

/// Put what a file held into the state, and the next new note's id after the highest one read
/// (never below the counter already reached). Counted from 1 at every start, the first new note
/// shared id 1 with a kept note, the page opened and edited the kept note in its place, and Delete
/// (`retain(id != ...)`) removed both (BUG-532).
fn apply(state: &mut GuiState, p: Personal) {
    let next = p.notes.iter().map(|n| n.id.saturating_add(1)).max().unwrap_or(1);
    state.tools.notes_next_id = state.tools.notes_next_id.max(next);
    state.tools.notes = p
        .notes
        .into_iter()
        .map(|n| GuiNote { id: n.id, title: n.title, content: n.content, modified: n.modified })
        .collect();
}

/// Read `personal.json` into the state once per run, the first time Notes is drawn. What is already
/// in memory (nothing, in a normal start) is kept if the file cannot be read.
pub fn ensure_loaded(state: &mut GuiState) {
    if cfg!(test) || state.tools.personal_loaded {
        return;
    }
    state.tools.personal_loaded = true;
    match std::fs::read(path()) {
        Ok(bytes) => match serde_json::from_slice::<Personal>(&bytes) {
            Ok(p) => apply(state, p),
            Err(e) => log::warn!("personal.json could not be read ({e}); notes start empty and the file is kept until something changes"),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => log::warn!("personal.json could not be opened: {e}"),
    }
    if let Ok(s) = serde_json::to_string_pretty(&snapshot(state)) {
        *LAST.lock().unwrap() = Some(s);
    }
}

/// Write `personal.json` when the notes differ from what was last written.
pub fn save_if_changed(state: &GuiState) {
    if cfg!(test) || !state.tools.personal_loaded {
        return;
    }
    let Ok(s) = serde_json::to_string_pretty(&snapshot(state)) else { return };
    let mut last = LAST.lock().unwrap();
    if last.as_deref() == Some(s.as_str()) {
        return;
    }
    match humanity_core::atomic_write::write_atomic(&path(), s.as_bytes()) {
        Ok(()) => *last = Some(s),
        Err(e) => log::warn!("personal.json could not be written: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A note comes back from the file exactly as it went in: the id, the title, the words and the
    /// time.
    #[test]
    fn notes_come_back_from_the_file_as_they_went_in() {
        let mut a = GuiState::default();
        a.tools.notes.push(GuiNote { id: 7, title: "Seeds".into(), content: "Order tomato seed by March.".into(), modified: 1_761_300_000 });
        let json = serde_json::to_string_pretty(&snapshot(&a)).expect("the state saves");
        let mut b = GuiState::default();
        apply(&mut b, serde_json::from_str(&json).expect("the file reads back"));
        assert_eq!(b.tools.notes.len(), 1);
        assert_eq!((b.tools.notes[0].id, b.tools.notes[0].title.as_str(), b.tools.notes[0].content.as_str(), b.tools.notes[0].modified), (7, "Seeds", "Order tomato seed by March.", 1_761_300_000));
    }

    /// After a restart a new note never takes the id of a note read from the file (BUG-532): ids
    /// were counted from 1 every start, so the first new note shared id 1 with a kept one, the page
    /// opened and edited the kept note in its place, and Delete (`retain(id != ...)`) removed both.
    /// Seen red 2026-12-17 without the fix: "the next new note would take id 1".
    #[test]
    fn a_new_note_after_a_restart_never_takes_a_kept_notes_id() {
        let mut a = GuiState::default();
        for id in [1, 2, 5] {
            a.tools.notes.push(GuiNote { id, title: format!("n{id}"), content: String::new(), modified: 1 });
        }
        let json = serde_json::to_string_pretty(&snapshot(&a)).expect("the state saves");
        let mut b = GuiState::default();
        apply(&mut b, serde_json::from_str(&json).expect("the file reads back"));
        assert!(b.tools.notes_next_id > 5, "the next new note would take id {}, which a kept note already has or could have", b.tools.notes_next_id);
    }

    /// A file from before 2026-12-10 still reads its notes; the Calendar's old list beside them is
    /// not read, and the next write leaves it out.
    #[test]
    fn the_old_calendar_list_is_not_read() {
        let p: Personal = serde_json::from_str(r#"{"notes":[{"id":1,"title":"t","content":"c","modified":2}],"calendar":[{"title":"t","year":2026,"month":1,"day":2,"time":"x","color":[1,2,3,255]}]}"#).expect("reads");
        assert_eq!(p.notes.len(), 1);
        assert!(!serde_json::to_string(&p).expect("writes").contains("calendar"), "written without it");
    }
}

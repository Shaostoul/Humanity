//! Avatar's columns: which sections stand in which column, left to right and top to bottom, read from
//! `data/gui/avatar.ron` (docs/design/top-menu-and-game-pages.md section 9, 2026-12-19; Inventory's
//! own columns until Inventory, Crafting and Quests folded into Play the same day).
//!
//! The file is the person's to edit in Notepad (CLAUDE.md's moddable rule): saved while the app
//! runs, it is read again on the next frame (its modified time changed), and a copy this version
//! cannot read is refused, loudly in the log, while the page keeps what it had. The page's Arrange
//! panel ([`arrange`]) moves a section to another column, up or down its own, or out of sight, and
//! writes the same file ([`save`]), keeping its explanation at the top word for word. What each
//! section DRAWS is code (the page); where it stands is data.
//!
//! Kept the way Your home's layout is kept (pages/your_home/layout.rs): read again whenever the
//! file's modified time changes (a reuse tagged with a version, `reuse::keeps`), and every frame
//! with the "turn off all reuse" switch off (CLAUDE.md's reuse rule).

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use egui::Ui;
use humanity_core::i18n::{t, t_dyn};
use serde::Deserialize;

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};

/// The file, relative to the data folder.
pub const FILE: &str = "gui/avatar.ron";

/// The sections the page knows how to draw, by the id the file names them with: the code's own list
/// of kinds (an enum spelled as words), not a list of things in the world. The items, places,
/// recipes and the fleet's kinds all come from their own data.
/// (The home's things, "storage", "garden", "mining" and "vehicles", and its "home" section went to
/// Your home on 2026-12-20: pages/your_home/layout.rs `THINGS`; "crafting" to the Workshop on 2026-12-24.)
pub const SECTIONS: &[&str] = &["picture", "status", "equipment", "pack", "skills", "quests", "fleet"];

/// The page's columns, as the file says.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Layout {
    /// The columns, left to right.
    pub columns: Vec<Column>,
    /// The least width of a column, points: a window narrower than all of them together shows one
    /// at a time.
    pub column_width: f32,
}

/// One column.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Column {
    /// Its heading: a key of data/i18n/en.json.
    pub title: String,
    /// What it holds, in plain words: a key of en.json.
    pub hint: String,
    /// Its sections ([`SECTIONS`]), top to bottom.
    pub sections: Vec<String>,
}

impl Layout {
    /// The columns that hold a section, left to right (an empty one is left out).
    pub fn shown(&self) -> Vec<&Column> {
        self.columns.iter().filter(|c| !c.sections.is_empty()).collect()
    }

    /// Which of [`Layout::shown`]'s columns holds section `id`, when one does: the column Avatar shows
    /// when it opens at that section one column at a time (`GuiState::go_avatar_at`), and the tests'
    /// (this file's and the opening quests', engine/crossing_tests/quests_opening.rs).
    pub fn column_of(&self, id: &str) -> Option<usize> {
        self.shown().iter().position(|c| c.sections.iter().any(|s| s == id))
    }
}

/// Read the file's words, refusing a copy the page could not draw from: no column, a section it does
/// not know or one listed twice, a heading or hint that is no key of en.json, a column too narrow
/// to read.
pub fn parse(text: &str) -> Result<Layout, String> {
    let layout: Layout = ron::from_str(text).map_err(|e| e.to_string())?;
    if layout.columns.is_empty() {
        return Err("columns lists no column".into());
    }
    let mut seen: Vec<&str> = Vec::new();
    for c in &layout.columns {
        for key in [&c.title, &c.hint] {
            if !humanity_core::i18n::has(key) {
                return Err(format!("\"{key}\" is no key of data/i18n/en.json"));
            }
        }
        for s in &c.sections {
            if !SECTIONS.contains(&s.as_str()) {
                return Err(format!("sections names \"{s}\", which is none of {}", SECTIONS.join(", ")));
            }
            if seen.contains(&s.as_str()) {
                return Err(format!("\"{s}\" is listed twice"));
            }
            seen.push(s);
        }
    }
    // Under 240 points a column cannot fit an item's name beside its count.
    if !(240.0..=2000.0).contains(&layout.column_width) {
        return Err(format!("column_width is {}, and must be 240 to 2000 points", layout.column_width));
    }
    Ok(layout)
}

/// The layout's words in the file's own shape, so a file the Arrange panel wrote reads like the
/// shipped one (a test holds the two equal).
pub fn to_text(layout: &Layout) -> String {
    let quote = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""));
    let mut out = String::from("(\n    columns: [\n");
    for c in &layout.columns {
        let sections: Vec<String> = c.sections.iter().map(|s| quote(s)).collect();
        out.push_str(&format!("        (title: {}, hint: {}, sections: [{}]),\n", quote(&c.title), quote(&c.hint), sections.join(", ")));
    }
    out.push_str(&format!("    ],\n    column_width: {:?},\n)\n", layout.column_width));
    out
}

/// The file's explanation: its lines up to the first that is neither a comment nor blank.
fn header(text: &str) -> String {
    let mut len = 0;
    // Line by line with each line's own ending, so a copy saved with CRLF is cut at the right byte.
    for line in text.split_inclusive('\n') {
        let t = line.trim();
        if !(t.is_empty() || t.starts_with("//")) {
            break;
        }
        len += line.len();
    }
    text[..len].to_string()
}

/// The file's modified time when it was last read, and the layout it gave (or the one kept when it
/// did not read).
// reuse: site: kept only while the file's modified time matches (`reuse::keeps`); with all reuse
// off, [`layout`] reads the file every frame.
static KEPT: Mutex<(Option<SystemTime>, Option<Arc<Layout>>)> = Mutex::new((None, None));

/// The layout: the data folder's file, read again whenever its modified time changes. A copy that
/// does not read keeps the layout the page had, the log saying why once; with none yet (the file
/// missing or broken at the first read), the copy built into the exe.
pub fn layout() -> Arc<Layout> {
    let dir = humanity_core::storage::data_dir();
    let path = dir.join(FILE);
    let mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    let mut k = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(have) = &k.1 {
        if mtime.is_some_and(|m| humanity_core::reuse::keeps(k.0, m, humanity_core::reuse::enabled())) {
            return have.clone();
        }
    }
    let read = std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|text| parse(&text));
    let next = match (read, k.1.clone()) {
        (Ok(l), _) => Arc::new(l),
        (Err(e), Some(have)) => {
            if k.0 != mtime {
                log::error!("data/{FILE} cannot be read ({e}): Avatar keeps the columns it had");
            }
            k.0 = mtime;
            return have;
        }
        (Err(_), None) => Arc::new(load(&dir)),
    };
    *k = (mtime, Some(next.clone()));
    next
}

/// The layout from the data folder `data_dir`: its copy when this version can read it, otherwise
/// the copy built into the exe (the log says why).
pub fn load(data_dir: &Path) -> Layout {
    humanity_core::embedded_data::load_text_or_embedded(data_dir, FILE, parse).unwrap_or_else(|e| {
        // The exe's own copy is checked by a test, so this is a data folder AND an exe both broken.
        log::error!("{e}: Avatar shows every section in one column this run");
        fallback()
    })
}

/// Every section in one column: only when neither the file nor the exe's copy reads.
fn fallback() -> Layout {
    Layout {
        columns: vec![Column {
            title: "nav.avatar".into(),
            hint: "nav.avatar_hint".into(),
            sections: SECTIONS.iter().map(|s| (*s).to_string()).collect(),
        }],
        column_width: 420.0,
    }
}

/// Write `layout` to the file in the data folder `data_dir`, keeping the file's explanation at its
/// top. A crash mid-write leaves the whole old file or the whole new one; the page reads it on the
/// next frame, as it would a save from Notepad.
pub fn save(data_dir: &Path, layout: &Layout) -> Result<(), String> {
    let path = data_dir.join(FILE);
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    let mut text = header(&old);
    if text.is_empty() {
        // No file on disk (or one with no notes): the notes come from the exe's own copy, and the
        // log says so, as every read of a built-in copy does.
        // The file named in words, not FILE: scripts/tests/compiled-in.test.js reads this call to know
        // the built-in copy says so when it is used.
        humanity_core::embedded_data::note_builtin_copy("gui/avatar.ron", "no notes in the file on disk, so the Arrange panel writes the exe's own notes above your columns");
        text = header(humanity_core::embedded_data::AVATAR_RON);
    }
    // The body in the file's own line endings (a Windows copy is CRLF), so the notes and the body match.
    if text.contains("\r\n") {
        text.push_str(&to_text(layout).replace('\n', "\r\n"));
    } else {
        text.push_str(&to_text(layout));
    }
    // What it wrote must read back as what it meant to write, or nothing is written.
    match parse(&text) {
        Ok(back) if &back == layout => {}
        Ok(_) => return Err("the words written would not read back the same".into()),
        Err(e) => return Err(e),
    }
    humanity_core::atomic_write::write_atomic(&path, text.as_bytes())
}

/// A section's name, as its heading says it.
pub fn name(id: &str) -> &'static str {
    match id {
        "picture" => t("avatar.picture"),
        "status" => t("inventory.status"),
        "equipment" => t("inventory.equipment"),
        "pack" => t("inventory.backpack"),
        "skills" => t("skills_page.title"),
        "quests" => t("quests.title"),
        "fleet" => t("inventory.fleet"),
        _ => "",
    }
}

/// Where section `id` stands: (column, place in it), or None when no column lists it.
fn place(layout: &Layout, id: &str) -> Option<(usize, usize)> {
    layout.columns.iter().enumerate().find_map(|(c, col)| col.sections.iter().position(|s| s == id).map(|k| (c, k)))
}

/// `layout` with section `id` taken out of wherever it stands and, for `to = Some(c)`, put at the
/// bottom of column `c`; `None` hides it.
pub fn moved(layout: &Layout, id: &str, to: Option<usize>) -> Layout {
    let mut next = layout.clone();
    for col in &mut next.columns {
        col.sections.retain(|s| s != id);
    }
    if let Some(c) = to.filter(|c| *c < next.columns.len()) {
        next.columns[c].sections.push(id.to_string());
    }
    next
}

/// The Arrange panel: one row a section, with its name, the column it stands in (or Hidden), and
/// buttons that move it up or down its column. Returns the layout changed, when a control was used;
/// the page saves it ([`save`]).
pub fn arrange(ui: &mut Ui, theme: &Theme, layout: &Layout) -> Option<Layout> {
    let mut changed: Option<Layout> = None;
    let touch = widgets::touch::min(ui);
    ui.label(egui::RichText::new(t("avatar.arrange_intro")).size(theme.font_size_small).color(theme.text_secondary()));
    ui.add_space(theme.spacing_xs);
    egui::Grid::new("avatar_arrange").num_columns(4).spacing([theme.spacing_sm, theme.spacing_xs]).show(ui, |ui| {
        for id in SECTIONS {
            let at = place(layout, id);
            ui.label(egui::RichText::new(name(id)).color(theme.text_primary()));
            let shown_as = at.map(|(c, _)| t_dyn(&layout.columns[c].title)).unwrap_or(t("avatar.arrange_hidden"));
            let mut pick: Option<Option<usize>> = None;
            egui::ComboBox::from_id_salt(("avatar_arrange_column", *id))
                .selected_text(shown_as)
                .show_ui(ui, |ui| {
                    for (c, col) in layout.columns.iter().enumerate() {
                        if ui.selectable_label(at.map(|a| a.0) == Some(c), t_dyn(&col.title)).hint("avatar.arrange_to_column_hint").clicked() {
                            pick = Some(Some(c));
                        }
                    }
                    if ui.selectable_label(at.is_none(), t("avatar.arrange_hidden")).hint("avatar.arrange_to_hidden_hint").clicked() {
                        pick = Some(None);
                    }
                })
                .response
                .hint("avatar.arrange_column_hint");
            if let Some(to) = pick.filter(|to| *to != at.map(|a| a.0)) {
                changed = Some(moved(layout, id, to));
            }
            let (can_up, can_down) = match at {
                Some((c, k)) => (k > 0, k + 1 < layout.columns[c].sections.len()),
                None => (false, false),
            };
            let up = ui.add_enabled(can_up, egui::Button::new(t("avatar.arrange_up")).min_size(touch)).hint("avatar.arrange_up_hint");
            let down = ui.add_enabled(can_down, egui::Button::new(t("avatar.arrange_down")).min_size(touch)).hint("avatar.arrange_down_hint");
            if let (Some((c, k)), true) = (at, up.clicked() || down.clicked()) {
                let mut next = layout.clone();
                let other = if up.clicked() { k - 1 } else { k + 1 };
                next.columns[c].sections.swap(k, other);
                changed = Some(next);
            }
            ui.end_row();
        }
    });
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> String {
        std::fs::read_to_string(Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(FILE)).expect("read the shipped layout")
    }

    /// The shipped file reads, places every section, and the words [`to_text`] writes for it are its
    /// body exactly: so a file the Arrange panel saves looks like the one a person edits.
    #[test]
    fn the_shipped_layout_reads_and_writes_back_the_same() {
        let text = shipped();
        let layout = parse(&text).expect("the shipped layout reads");
        for s in SECTIONS {
            assert!(layout.column_of(s).is_some(), "the shipped layout places {s}");
        }
        let body = &text[header(&text).len()..];
        assert_eq!(to_text(&layout).replace("\r\n", "\n"), body.replace("\r\n", "\n"), "to_text writes the shipped file's body");
        assert_eq!(parse(&to_text(&layout)).expect("reads back"), layout);
    }

    /// The exe's built-in copy is the shipped file, so a data folder without it still lays out.
    #[test]
    fn the_built_in_copy_reads() {
        parse(humanity_core::embedded_data::AVATAR_RON).expect("the built-in layout reads");
    }

    /// A section the page does not know, one listed twice, a heading that is no key of en.json or a
    /// column too narrow to read is refused, so a typo never draws a broken page.
    #[test]
    fn a_layout_the_page_cannot_draw_is_refused() {
        let good = to_text(&parse(&shipped()).unwrap());
        for (bad, why) in [
            (good.replace("\"fleet\"", "\"fleets\""), "an unknown section"),
            (good.replace("\"fleet\"", "\"quests\""), "a section twice"),
            (good.replace("\"fleet\"", "\"garden\""), "a section the Home page draws, not this page"),
            (good.replace("avatar.col_quests\"", "avatar.col_questz\""), "a heading with no words"),
            (good.replace("column_width: 420.0", "column_width: 20.0"), "a sliver of a column"),
        ] {
            assert_ne!(bad, good, "the test changed the words for {why}");
            assert!(parse(&bad).is_err(), "{why} is refused");
        }
    }

    /// Moving a section takes it out of its column and puts it at the bottom of the other; hiding it
    /// leaves it in none, and an emptied column is left out of the page.
    #[test]
    fn a_section_moves_between_columns_or_hides() {
        let layout = parse(&shipped()).unwrap();
        // Skills stand alone in their column, so moving them empties that column.
        let skills = layout.column_of("skills").unwrap();
        let next = moved(&layout, "skills", Some(0));
        assert_eq!(next.columns[0].sections.last().map(String::as_str), Some("skills"));
        assert!(!next.columns[skills].sections.iter().any(|s| s == "skills"));
        assert!(next.shown().len() < layout.shown().len(), "the Skills column, emptied, is left out");
        let hidden = moved(&layout, "fleet", None);
        assert_eq!(hidden.column_of("fleet"), None);
        assert!(parse(&to_text(&hidden)).is_ok(), "a hidden section still reads");
    }

    /// Saving writes a file that reads back as what was saved, its explanation kept, in a scratch
    /// data folder (tests never touch the real one).
    #[test]
    fn saving_keeps_the_explanation_and_reads_back() {
        let dir = std::env::temp_dir().join(format!("hos_avatar_layout_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("gui")).unwrap();
        std::fs::write(dir.join(FILE), shipped()).unwrap();
        let layout = moved(&parse(&shipped()).unwrap(), "fleet", Some(0));
        save(&dir, &layout).expect("saves");
        let text = std::fs::read_to_string(dir.join(FILE)).unwrap();
        assert!(text.starts_with("// AVATAR'S COLUMNS"), "the explanation stays at the top");
        assert_eq!(parse(&text).unwrap(), layout);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

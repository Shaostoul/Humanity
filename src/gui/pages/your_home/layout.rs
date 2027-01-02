//! Your home's dashboard layout: which widgets show and in what order, and the sizes and air bands
//! they draw with, read from `data/gui/your_home.ron` (docs/design/companion-play.md, "The
//! dashboard", rung D2, 2026-12-18).
//!
//! The file is the person's to edit in Notepad (CLAUDE.md's moddable rule): saved while the app
//! runs, it is read again on the next frame (its modified time changed), and a copy this version
//! cannot read is refused, loudly in the log, while the page keeps what it had. The page's Arrange
//! panel ([`arrange`]) shows, hides and moves the widgets and writes the same file ([`save`]),
//! keeping its explanation at the top word for word. What each widget DRAWS is code (the page);
//! which ones show, in what order, and at what size is data.
//!
//! Kept the way `gui/kept_json.rs` keeps a page's JSON file: read again whenever the file's
//! modified time changes (a reuse tagged with a version, `reuse::keeps`), and every frame with the
//! "turn off all reuse" switch off (CLAUDE.md's reuse rule).

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use egui::Ui;
use humanity_core::i18n::t;
use serde::Deserialize;

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};

/// The file, relative to the data folder.
pub const FILE: &str = "gui/your_home.ron";

/// The widgets the page knows how to draw, by the id the file names them with. The page's code
/// draws each one, so this is the code's own list of kinds (an enum spelled as words), not a list
/// of things in the world: the home's machines, crops and rooms all come from its data.
pub const KINDS: &[&str] = &["where", "show", "house", "household", "status", "needs", "crops", "water", "power", "air", "animals", "storage", "machines", "drone", "loops", "things"];

/// The sections Your things can hold (the "things" widget, 2026-12-20, top-menu-and-game-pages.md
/// section 10), by the id the file's `things` names them with: the inventory's own sections for
/// what the home keeps (pages/inventory.rs `section`), which stood on the Avatar page until then.
/// The code's own list of what it can draw, like [`KINDS`]; which of them show, in what order, is
/// the file's.
pub const THINGS: &[&str] = &["storage", "garden", "mining", "vehicles"];

/// The page's layout, as the file says.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Layout {
    /// The widgets, top to bottom.
    pub widgets: Vec<Slot>,
    /// The sections Your things holds, left to right ([`THINGS`]).
    pub things: Vec<String>,
    /// One place's tile in a grow machine's widget, points (never smaller than a finger on a
    /// phone: the page raises it to the touch target there).
    pub tile_size: f32,
    /// The least width of a widget in the grid, points.
    pub card_width: f32,
    /// The least width of a tile on the status band, points.
    pub stat_width: f32,
    /// Each air reading's scale and good band.
    pub air: AirBands,
    /// The spans the graphs can show, game minutes, in the order their toggle lists them.
    pub graph_minutes: Vec<u32>,
    /// The span the graphs show until the person picks another: one of `graph_minutes`.
    pub graph_start: u32,
}

/// One widget's place in the list.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Slot {
    /// Which widget ([`KINDS`]).
    pub id: String,
    /// False hides it.
    #[serde(default = "shown")]
    pub show: bool,
    /// Its picture on the status band and its heading, any emoji; empty for none.
    #[serde(default)]
    pub icon: String,
}

fn shown() -> bool {
    true
}

/// A reading's scale (the ends of its bar) and the band inside it where it is good.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct Band {
    pub scale: (f32, f32),
    pub good: (f32, f32),
}

/// The air widget's four bars.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct AirBands {
    /// Oxygen, percent of the air.
    pub oxygen: Band,
    /// Carbon dioxide, percent of the air.
    pub co2: Band,
    /// Pressure, atmospheres.
    pub pressure: Band,
    /// Temperature, Celsius.
    pub temperature: Band,
}

impl Layout {
    /// The slot of widget `id`, when the file lists it.
    pub fn slot(&self, id: &str) -> Option<&Slot> {
        self.widgets.iter().find(|s| s.id == id)
    }

    /// Whether widget `id` shows: listed and not hidden.
    pub fn shows(&self, id: &str) -> bool {
        self.slot(id).is_some_and(|s| s.show)
    }

    /// Widget `id`'s picture, empty when none.
    pub fn icon(&self, id: &str) -> &str {
        self.slot(id).map(|s| s.icon.as_str()).unwrap_or("")
    }
}

/// Read the file's words, refusing a copy the page could not draw from: an id it does not know,
/// one listed twice, a size below what a person can read or touch, a band that runs backwards.
pub fn parse(text: &str) -> Result<Layout, String> {
    let layout: Layout = ron::from_str(text).map_err(|e| e.to_string())?;
    let mut seen: Vec<&str> = Vec::new();
    for s in &layout.widgets {
        if !KINDS.contains(&s.id.as_str()) {
            return Err(format!("widgets names \"{}\", which is none of {}", s.id, KINDS.join(", ")));
        }
        if seen.contains(&s.id.as_str()) {
            return Err(format!("widgets lists \"{}\" twice", s.id));
        }
        seen.push(&s.id);
    }
    let mut seen: Vec<&str> = Vec::new();
    for s in &layout.things {
        if !THINGS.contains(&s.as_str()) {
            return Err(format!("things names \"{s}\", which is none of {}", THINGS.join(", ")));
        }
        if seen.contains(&s.as_str()) {
            return Err(format!("things lists \"{s}\" twice"));
        }
        seen.push(s);
    }
    // The least sizes: a tile under 12 points cannot show its picture; a card under 240 points
    // cannot fit a line of words beside its numbers.
    if !(12.0..=200.0).contains(&layout.tile_size) {
        return Err(format!("tile_size is {}, and must be 12 to 200 points", layout.tile_size));
    }
    if !(240.0..=2000.0).contains(&layout.card_width) {
        return Err(format!("card_width is {}, and must be 240 to 2000 points", layout.card_width));
    }
    if !(120.0..=1000.0).contains(&layout.stat_width) {
        return Err(format!("stat_width is {}, and must be 120 to 1000 points", layout.stat_width));
    }
    let a = &layout.air;
    for (name, b) in [("oxygen", a.oxygen), ("co2", a.co2), ("pressure", a.pressure), ("temperature", a.temperature)] {
        if !(b.scale.0 < b.scale.1) || b.good.0 > b.good.1 {
            return Err(format!("air.{name}: a scale runs from its low end to its high one, and so does its good band"));
        }
    }
    // The record keeps a game day (home_view/history.rs `KEEP_S`), so no span is longer.
    let day = (humanity_systems::home_view::history::KEEP_S / 60.0) as u32;
    if layout.graph_minutes.is_empty() || layout.graph_minutes.iter().any(|m| !(1..=day).contains(m)) {
        return Err(format!("graph_minutes lists the graphs' spans, at least one, each 1 to {day} minutes"));
    }
    if !layout.graph_minutes.contains(&layout.graph_start) {
        return Err(format!("graph_start is {}, which graph_minutes does not list", layout.graph_start));
    }
    Ok(layout)
}

/// The layout's words in the file's own shape, so a file the Arrange panel wrote reads like the
/// shipped one (a test holds the two equal).
pub fn to_text(layout: &Layout) -> String {
    let quote = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""));
    let band = |b: &Band| format!("(scale: ({:?}, {:?}), good: ({:?}, {:?}))", b.scale.0, b.scale.1, b.good.0, b.good.1);
    let mut out = String::from("(\n    widgets: [\n");
    for s in &layout.widgets {
        out.push_str(&format!("        (id: {}, show: {}, icon: {}),\n", quote(&s.id), s.show, quote(&s.icon)));
    }
    out.push_str("    ],\n");
    let things: Vec<String> = layout.things.iter().map(|s| quote(s)).collect();
    out.push_str(&format!("    things: [{}],\n", things.join(", ")));
    out.push_str(&format!("    tile_size: {:?},\n    card_width: {:?},\n    stat_width: {:?},\n", layout.tile_size, layout.card_width, layout.stat_width));
    let a = &layout.air;
    out.push_str(&format!(
        "    air: (\n        oxygen: {},\n        co2: {},\n        pressure: {},\n        temperature: {},\n    ),\n",
        band(&a.oxygen),
        band(&a.co2),
        band(&a.pressure),
        band(&a.temperature)
    ));
    let spans: Vec<String> = layout.graph_minutes.iter().map(|m| m.to_string()).collect();
    out.push_str(&format!("    graph_minutes: [{}],\n    graph_start: {},\n)\n", spans.join(", "), layout.graph_start));
    out
}

/// The file's explanation: its lines up to the first that is neither a comment nor blank.
fn header(text: &str) -> String {
    let mut len = 0;
    // Line by line with each line's own ending, so a copy Notepad or git saved with CRLF is cut at
    // the right byte (the body starts at `header(text).len()`).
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
                log::error!("data/{FILE} cannot be read ({e}): Your home keeps the layout it had");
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
        log::error!("{e}: Your home shows every widget at its usual size this run");
        fallback()
    })
}

/// Every widget shown at the shipped sizes: only when neither the file nor the exe's copy reads.
fn fallback() -> Layout {
    let band = |scale, good| Band { scale, good };
    Layout {
        widgets: KINDS.iter().map(|k| Slot { id: (*k).to_string(), show: true, icon: String::new() }).collect(),
        things: THINGS.iter().map(|s| (*s).to_string()).collect(),
        tile_size: 30.0,
        card_width: 540.0,
        stat_width: 230.0,
        air: AirBands {
            oxygen: band((15.0, 25.0), (19.5, 23.5)),
            co2: band((0.0, 1.0), (0.0, 0.5)),
            pressure: band((0.8, 1.2), (0.97, 1.01)),
            temperature: band((10.0, 35.0), (17.8, 26.7)),
        },
        graph_minutes: vec![10, 60, 360, 1440],
        graph_start: 60,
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
        humanity_core::embedded_data::note_builtin_copy("gui/your_home.ron", "no notes in the file on disk, so the Arrange panel writes the exe's own notes above your layout");
        text = header(humanity_core::embedded_data::YOUR_HOME_RON);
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

/// A widget's name, as the page's heading says it.
pub fn name(id: &str) -> &'static str {
    match id {
        "where" => t("where_you_live.heading"),
        "show" => t("home_look.title"),
        "house" => t("home_outside.title"),
        "household" => t("household.title"),
        "status" => t("your_home.w_status"),
        "needs" => t("your_home.needs"),
        "crops" => t("your_home.crops"),
        "water" => t("home_systems.water"),
        "power" => t("home_systems.power"),
        "air" => t("home_systems.air"),
        "animals" => t("your_home.animals"),
        "storage" => t("your_home.storage"),
        "machines" => t("your_home.machines"),
        "drone" => t("your_home.drone"),
        "loops" => t("your_home.loops"),
        "things" => t("your_home.things"),
        _ => "",
    }
}

/// The Arrange panel: one row a widget, with its picture and name, a switch that shows or hides
/// it, and buttons that move it up or down the page. Returns the layout changed, when a control
/// was used; the page saves it ([`save`]).
pub fn arrange(ui: &mut Ui, theme: &Theme, layout: &Layout) -> Option<Layout> {
    let mut changed: Option<Layout> = None;
    let count = layout.widgets.len();
    let touch = widgets::touch::min(ui);
    ui.label(egui::RichText::new(t("your_home.arrange_intro")).size(theme.font_size_small).color(theme.text_secondary()));
    ui.add_space(theme.spacing_xs);
    for (i, slot) in layout.widgets.iter().enumerate() {
        ui.push_id(("your_home_arrange", slot.id.as_str()), |ui| {
            ui.horizontal(|ui| {
                ui.set_min_height(touch.y);
                let up = ui
                    .add_enabled(i > 0, egui::Button::new(t("your_home.arrange_up")).min_size(touch))
                    .hint("your_home.arrange_up_hint");
                let down = ui
                    .add_enabled(i + 1 < count, egui::Button::new(t("your_home.arrange_down")).min_size(touch))
                    .hint("your_home.arrange_down_hint");
                let mut show = slot.show;
                // The name alone: egui's own text draws no emoji (the pictures are the emoji pack's).
                let flipped = widgets::with_hint(ui, "your_home.arrange_show_hint", |ui| widgets::toggle(ui, theme, name(&slot.id), &mut show));
                if up.clicked() || down.clicked() || flipped {
                    let mut next = layout.clone();
                    if up.clicked() {
                        next.widgets.swap(i, i - 1);
                    } else if down.clicked() {
                        next.widgets.swap(i, i + 1);
                    } else {
                        next.widgets[i].show = show;
                    }
                    changed = Some(next);
                }
            });
        });
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> String {
        std::fs::read_to_string(Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(FILE)).expect("read the shipped layout")
    }

    /// The shipped file reads, names every widget once, and the words [`to_text`] writes for it are
    /// its body exactly: so a file the Arrange panel saves looks like the one a person edits.
    #[test]
    fn the_shipped_layout_reads_and_writes_back_the_same() {
        let text = shipped();
        let layout = parse(&text).expect("the shipped layout reads");
        for k in KINDS {
            assert!(layout.slot(k).is_some(), "the shipped layout lists {k}");
        }
        let body = &text[header(&text).len()..];
        assert_eq!(to_text(&layout).replace("\r\n", "\n"), body.replace("\r\n", "\n"), "to_text writes the shipped file's body");
        assert_eq!(parse(&to_text(&layout)).expect("reads back"), layout);
    }

    /// The exe's built-in copy is the shipped file, so a data folder without it still lays out.
    #[test]
    fn the_built_in_copy_reads() {
        parse(humanity_core::embedded_data::YOUR_HOME_RON).expect("the built-in layout reads");
    }

    /// A widget the page does not know, one listed twice, a tile too small to see or a band that
    /// runs backwards are refused, so a typo never draws a broken page.
    #[test]
    fn a_layout_the_page_cannot_draw_is_refused() {
        let good = to_text(&parse(&shipped()).unwrap());
        for (bad, why) in [
            (good.replace("\"drone\"", "\"drones\""), "an unknown widget"),
            (good.replace("\"drone\"", "\"water\""), "a widget twice"),
            (good.replace("things: [\"storage\"", "things: [\"stores\""), "an unknown section of Your things"),
            (good.replace("things: [\"storage\", \"garden\"", "things: [\"storage\", \"storage\""), "a section of Your things twice"),
            (good.replace("things: [\"storage\"", "things: [\"pack\""), "Avatar's pack in Your things"),
            (good.replace("tile_size: 30.0", "tile_size: 2.0"), "a tiny tile"),
            (good.replace("good: (19.5, 23.5)", "good: (23.5, 19.5)"), "a backwards band"),
        ] {
            assert_ne!(bad, good, "the test changed the words for {why}");
            assert!(parse(&bad).is_err(), "{why} is refused");
        }
    }

    /// Saving writes a file that reads back as what was saved, its explanation kept, in a scratch
    /// data folder (tests never touch the real one).
    #[test]
    fn saving_keeps_the_explanation_and_reads_back() {
        let dir = std::env::temp_dir().join(format!("hos_your_home_layout_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("gui")).unwrap();
        std::fs::write(dir.join(FILE), shipped()).unwrap();
        let mut layout = parse(&shipped()).unwrap();
        layout.widgets.swap(0, 1);
        layout.widgets[2].show = false;
        save(&dir, &layout).expect("saves");
        let text = std::fs::read_to_string(dir.join(FILE)).unwrap();
        assert!(text.starts_with("// YOUR HOME'S DASHBOARD"), "the explanation stays at the top");
        assert_eq!(parse(&text).unwrap(), layout);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A copy with Windows line endings (git's checkout on Windows, or Notepad) is cut between its
    /// notes and its body at the right byte, and saved back whole in its own endings. Found
    /// 2026-12-18: with the notes measured line by line without their endings, the shipped-file
    /// test failed on a CRLF checkout, its body beginning mid-sentence ("to 26.7 C (the same
    /// table).").
    #[test]
    fn a_windows_copy_keeps_its_notes_and_its_line_endings() {
        let lf = shipped().replace("\r\n", "\n");
        let crlf = lf.replace('\n', "\r\n");
        assert_eq!(header(&crlf).replace("\r\n", "\n"), header(&lf), "the same notes either way");
        assert!(crlf[header(&crlf).len()..].starts_with('('), "the body starts at its first line");
        let dir = std::env::temp_dir().join(format!("hos_your_home_layout_crlf_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("gui")).unwrap();
        std::fs::write(dir.join(FILE), &crlf).unwrap();
        let layout = parse(&crlf).unwrap();
        save(&dir, &layout).expect("saves");
        let text = std::fs::read_to_string(dir.join(FILE)).unwrap();
        assert_eq!(text, crlf, "saved back as it was, notes and endings");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

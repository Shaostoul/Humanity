//! The Roadmap: where HumanityOS is going, from `data/roadmap.json`, the file the website's /roadmap shows
//! too (written from docs/ROADMAP.md by scripts/roadmap-to-json.js, the list the maintainers build from).
//!
//! It is a path to fly along (roadmap/fly.rs, since 2026-12-25; docs/design/roadmap-flight.md), or the plain
//! list (roadmap/list.rs) for whoever chooses it and where the path has no room. Each item has a short name
//! and one plain line by key (`roadmap.items.<id>`), and its whole text for whoever wants to read on.
//!
//! The website's twin is web/pages/roadmap.html with roadmap-app.js: the same file, the same words by key;
//! `tests/page_parity_lint.rs` holds both to the file.
//!
//! The file is read again whenever it changes on disk (its modified time is the version it is kept
//! under), so a regenerated roadmap shows without a restart; with the reuse switch off it is read
//! every frame.

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::gui::kept_json::KeptJson;
use crate::gui::pages::devlog::DevlogState;
use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::GuiState;
use humanity_core::i18n::t_dyn;

pub mod flight;
mod fly;
mod list;
mod paint;

/// One item of the roadmap: its status, the words, and the version it shipped in (if any). Its name and its
/// plain line are words by key, found by its id (`words`); those of Recently shipped have neither.
#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct Item {
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub version: Option<String>,
}

/// A theme: its title, what it is for, its items and how many are done.
#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct RoadmapTheme {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub items: Vec<Item>,
    #[serde(default)]
    pub done: usize,
    #[serde(default)]
    pub total: usize,
}

#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct Summary {
    #[serde(default)]
    pub done: usize,
    #[serde(default)]
    pub total: usize,
}

/// `data/roadmap.json`, as the website reads it.
#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct Roadmap {
    #[serde(default)]
    pub now: Vec<Item>,
    #[serde(default)]
    pub themes: Vec<RoadmapTheme>,
    #[serde(default)]
    pub recent: Vec<Item>,
    #[serde(default)]
    pub summary: Summary,
}

/// The statuses an item may have, in the filter's order after All (roadmap-app.js `FILTERS`).
pub const STATUSES: [&str; 5] = ["building", "next", "planned", "future", "done"];

/// The Roadmap page's own state.
pub struct RoadmapState {
    /// The status shown, or "all".
    pub filter: String,
    /// The themes folded away, by their place in the file.
    pub folded: BTreeSet<usize>,
    /// The items of the list whose whole text is open, by id.
    pub read: BTreeSet<String>,
    /// The newest three update cards at the top of the list.
    pub updates: DevlogState,
    /// Where on the path the person is.
    pub flight: fly::Flight,
}

impl Default for RoadmapState {
    fn default() -> Self {
        RoadmapState { filter: "all".into(), folded: BTreeSet::new(), read: BTreeSet::new(), updates: DevlogState::default(), flight: Default::default() }
    }
}

/// The roadmap, read from `data/roadmap.json` again whenever the file's modified time changes; None
/// when it cannot be read (the page says so, as the website does).
pub fn roadmap() -> Option<Arc<Roadmap>> {
    // reuse: site: the parsed roadmap, kept while the file's modified time matches
    // (`reuse::keeps`, in gui/kept_json.rs); with the switch off the file is read again every time.
    static ROADMAP: KeptJson<Roadmap> = KeptJson::new("roadmap.json");
    ROADMAP.get()
}

/// A status's colour: done green, building amber, next the accent, planned blue, future muted (the
/// website's `.status-badge.*`).
fn status_colour(theme: &Theme, status: &str) -> egui::Color32 {
    match status {
        "done" => theme.success(),
        "building" => theme.warning(),
        "next" => theme.accent(),
        "planned" => theme.info(),
        _ => theme.text_muted(),
    }
}

/// A status's word, by key (`roadmap.status_<status>`); an unknown status shows as itself.
fn status_word(status: &str) -> String {
    let s = if status.is_empty() { "planned" } else { status };
    if STATUSES.contains(&s) {
        t_dyn(&format!("roadmap.status_{s}")).to_string()
    } else {
        s.to_string()
    }
}

/// An item's own words: its `name` or its `line`.
fn words(id: &str, which: &str) -> &'static str {
    t_dyn(&format!("roadmap.items.{id}.{which}"))
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let map = roadmap();
    ctx.root_ui(|root| {
        // The path goes to the page's edges; the list has the frame every page has.
        let room = state.governance.roadmap.flight.no_room != Some(root.available_size());
        match &map {
            Some(map) if room && !state.prefs.settings.roadmap_list => {
                egui::CentralPanel::default().frame(egui::Frame::NONE.fill(theme.map_space())).show(root, |ui| fly::page(ui, theme, state, map));
            }
            _ => {
                egui::CentralPanel::default().frame(widgets::page_frame(theme)).show(root, |ui| list::page(ui, theme, state, map.as_deref(), room));
            }
        }
    });
}

#[cfg(test)]
#[path = "roadmap_tests.rs"]
mod tests;

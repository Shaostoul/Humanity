//! SCREEN WALLS (in-world screens rung 3, the control room, 2026-11-27; docs/design/in-world-screens.md
//! section 6, "A control room: one fixed screen per page").
//!
//! The operator, 2026-11-06: "I feel like we should design a control room with a fixed display screen
//! to each menu page. The inventory display is only ever inventory. That way we can see all of the
//! screens at once." And 2026-11-21: "We can treat the bedroom as the battlestation/command center for
//! one player. So, we can setup multiple TVs to cover all the game menu pages."
//!
//! A screen wall is ONE entry in a home's machine file (`MachineHome::screen_walls`) that expands at
//! load into ordinary placed screens, one per page, the way `arrays` expands into machines
//! (`MachineHome::all_instances`). So every cell is a screen like any other: the cog, the build
//! editor's handles, and its own saved size. The first edit to a cell (a resize, a move, another page
//! from the cog) turns the whole wall into ordinary instances with the same ids, positions, sizes and
//! pages (`MachineHome::detach_array_member`), exactly as an array cell does, so the edit saves.
//!
//! THE LAYOUT. `origin` is the FIRST cell's base centre, zone-local like `MachineInstance::offset`;
//! the columns step along `along` (the wall's direction, horizontal) by one body width plus `gap_m`;
//! the rows step DOWN by one body height plus `gap_m`. The pages fill the top row first, in `along`
//! order, then the next row down: `pages[0]` is the first cell, so the list reads in the order a
//! person reads the wall when `along` runs to their right. Each cell's body is the def's, or, with
//! `size_m`, the picture size plus the def's bezel (`body_size_for_display`), the same size a cell
//! resized by hand would have.
//!
//! THE RULES. Infinite-of-X: the page list is data, one line per wall. A page named twice is REFUSED
//! with a warning (the inventory display is only ever inventory, and one is enough): a second mention
//! in any wall of the file, or a page an ordinary screen in the same room already shows. Its cell is
//! left empty, so the other cells stay where the author put them. An unknown page id is NOT checked
//! here (this crate does not know the app's pages): its cell shows the screens' own notice, "No source
//! named ...", the way a typo in any screen's source does.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::{body_size_for_display, default_machine_zone, MachineDef, MachineInstance};

fn one_row() -> u32 {
    1
}

/// One wall of page screens (see the module doc).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScreenWall {
    /// The cells' id prefix: a cell is `<id_prefix>_<page>` (`bedroom_inventory`).
    pub id_prefix: String,
    /// The catalog type every cell is (a machine with a `screen`, such as `wall_screen`).
    pub machine: String,
    /// The SHIP ZONE the wall lives in; every cell inherits it. "home" by default.
    #[serde(default = "default_machine_zone")]
    pub zone: String,
    /// The room id (advisory in a box home, as for every machine; also what the "a page an ordinary
    /// screen in this room already shows" rule compares).
    pub room: String,
    /// The first cell's base centre, zone-local metres (y up from the zone's floor).
    pub origin: (f32, f32, f32),
    /// The wall's direction, the way the columns step: (x, y, z), only x and z are read.
    pub along: (f32, f32, f32),
    /// Every cell's yaw in degrees (which way the pictures face), as `MachineInstance::rotation`.
    #[serde(default)]
    pub rotation: f32,
    /// Each picture's (width, height) in metres; None = the def's own size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_m: Option<(f32, f32)>,
    /// Metres between neighbouring bodies, across and down.
    #[serde(default)]
    pub gap_m: f32,
    /// How many rows the pages are laid in (filled top row first). At least one.
    #[serde(default = "one_row")]
    pub rows: u32,
    /// The pages, by the ids `gui::dispatch::page_id` gives ("inventory", "maps", ...).
    pub pages: Vec<String>,
}

/// A page id as written, without a "page:" prefix and spaces.
pub fn page_of(s: &str) -> &str {
    let s = s.trim();
    s.strip_prefix("page:").map(str::trim).unwrap_or(s)
}

impl ScreenWall {
    /// Columns per row: the pages spread over `rows`, rounded up.
    pub fn columns(&self) -> usize {
        let rows = self.rows.max(1) as usize;
        self.pages.len().div_ceil(rows).max(1)
    }

    /// The id of the cell showing `page`.
    pub fn cell_id(&self, page: &str) -> String {
        let clean: String = page_of(page).chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
        format!("{}_{}", self.id_prefix, clean)
    }

    /// The body every cell has: its size (w, h, d) and how wide it is along the wall.
    fn body(&self, def: Option<&MachineDef>) -> ((f32, f32, f32), f32) {
        let Some(def) = def else { return ((1.0, 1.0, 0.1), 1.0) };
        let size = match (&def.screen, self.size_m) {
            (Some(sd), Some(display)) => body_size_for_display(def.size, &sd.face, sd.bezel_m, display),
            _ => def.size,
        };
        let face = def.screen.as_ref().map(|s| s.face.as_str()).unwrap_or("front");
        let across = if matches!(face, "left" | "right") { size.2 } else { size.0 };
        (size, across)
    }

    /// Where the cell at `index` in `pages` stands (zone-local base centre).
    pub fn cell_offset(&self, index: usize, def: Option<&MachineDef>) -> (f32, f32, f32) {
        let ((_, h, _), across) = self.body(def);
        let cols = self.columns();
        let (row, col) = (index / cols, index % cols);
        let (ax, az) = (self.along.0, self.along.2);
        let len = (ax * ax + az * az).sqrt();
        let (ux, uz) = if len > 1e-6 { (ax / len, az / len) } else { (1.0, 0.0) };
        let step = across + self.gap_m.max(0.0);
        let down = h + self.gap_m.max(0.0);
        (
            self.origin.0 + ux * step * col as f32,
            self.origin.1 - down * row as f32,
            self.origin.2 + uz * step * col as f32,
        )
    }
}

/// The page an ordinary screen shows, when its source is a page (`page:x` or a bare `x`).
fn instance_page(inst: &MachineInstance) -> Option<&str> {
    let s = inst.screen_source.as_deref()?.trim();
    match s.split_once(':') {
        Some(("page", id)) => Some(id.trim()),
        Some(_) => None,
        None => Some(s),
    }
}

/// Every wall's cells as ordinary placed screens, and a sentence for each page refused (see the
/// module doc). `explicit` is the file's ordinary instances (for the same-room rule), `catalog` its
/// machine types (each cell's body size).
pub fn expand(walls: &[ScreenWall], explicit: &[MachineInstance], catalog: &BTreeMap<String, MachineDef>) -> (Vec<MachineInstance>, Vec<String>) {
    let mut out = Vec::new();
    let mut refused = Vec::new();
    // Each page named so far, with where.
    let mut named: Vec<(String, String)> = Vec::new();
    for wall in walls {
        let def = catalog.get(&wall.machine);
        for (i, page) in wall.pages.iter().enumerate() {
            let page = page_of(page);
            if let Some((_, first)) = named.iter().find(|(p, _)| p == page) {
                refused.push(format!("screen wall {}: page {page:?} is named twice (first by {first}); its cell is left empty", wall.id_prefix));
                continue;
            }
            if let Some(other) = explicit.iter().find(|e| e.room == wall.room && instance_page(e) == Some(page)) {
                refused.push(format!("screen wall {}: page {page:?} is already on screen {} in {}; its cell is left empty", wall.id_prefix, other.id, wall.room));
                continue;
            }
            named.push((page.to_string(), format!("screen wall {}", wall.id_prefix)));
            out.push(MachineInstance {
                id: wall.cell_id(page),
                machine: wall.machine.clone(),
                room: wall.room.clone(),
                offset: wall.cell_offset(i, def),
                rotation: wall.rotation,
                zone: wall.zone.clone(),
                screen_source: Some(format!("page:{page}")),
                screen_size_m: wall.size_m,
            });
        }
    }
    (out, refused)
}

#[cfg(test)]
#[path = "screen_walls_tests.rs"]
mod tests;

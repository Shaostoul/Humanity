//! WHERE THE LINES ON THE SIDEWALKS LEAD (2026-12-24, docs/design/surface-marks.md, "Lines that show the way"): the doors
//! of a ring's places, read off the ship's own grid once when the ship is read, and the door of the person's own home,
//! which stays on this computer. renderer/way_lines.rs finds the ways to them, and `ways` in data/marks/paths.ron says
//! which place each line leads to.

use humanity_ship::home_cells::PlotKey;
use humanity_ship::ring_plots::SharedPlaces;
use humanity_ship::ship_gen::{GenRules, RingGrid};

use crate::engine::state::EngineState;
use crate::renderer::path_stones::Here;
use crate::renderer::way_lines::{Name, Net, Places, Ways};

/// The name every tram stop goes by, whatever else stands over it.
const TRAM: &str = "tram";

/// How far along the ring the middle of the street is that a row of homes faces: an even row's is on its fore side and
/// an odd one's on its aft.
fn street_of(g: &RingGrid, row: u64) -> f64 {
    g.round_path_x((row + 1) / 2) + g.round_path_m / 2.0
}

/// The doors of ring `ring`'s places on its streets, by each place's name. A cell of the grid opens in its middle on the
/// street its row faces, but the last before a cross path opens on that, as its design does (ring_plots.rs).
pub(crate) fn places(ring: usize, g: &RingGrid, rules: &GenRules, shared: &SharedPlaces) -> Places {
    let mut out = Places::new();
    if g.blocks == 0 || g.rows < 2 || g.cells_around < g.blocks {
        return out;
    }
    let mut add = |name: &str, at: [f64; 2]| out.entry(name.to_string()).or_default().push(at);
    let per = g.cells_around / g.blocks;
    let cell_m = (g.block_pitch_m - g.path_around_m) / per as f64;
    let door = |row: u64, col: u64| {
        if col % per + 1 == per {
            return [g.row_x(rules, row) + rules.grid.cell_along_m / 2.0, (col / per + 1) as f64 * g.block_pitch_m];
        }
        [street_of(g, row), g.cell_s(col) + cell_m / 2.0]
    };
    // The shared places stand on the first ring alone, beside Main Street, each on a pair of rows.
    let mut taken = Vec::new();
    for p in shared.places.iter().filter(|_| ring == 0) {
        let Some(pair) = g.mid_pair().checked_add_signed(p.pair).filter(|k| *k < g.pairs) else { continue };
        taken.push(pair);
        let at = [street_of(g, pair * 2), g.cell_s(0) + f64::from(p.door)];
        add(&p.zone.id, at);
        if p.tram_stop.is_some() {
            add(TRAM, at);
        }
    }
    let free = |(row, col): (u64, u64)| col != 0 || !taken.contains(&(row / 2));
    for (cell, kind) in g.cell_kinds(rules) {
        if let Some(k) = kind.shared().filter(|_| free(cell)) {
            add(&rules.shared_cells[k].id, door(cell.0, cell.1));
        }
    }
    for cell in g.stop_cells(rules).into_iter().filter(|c| free(*c)) {
        add(TRAM, door(cell.0, cell.1));
    }
    out
}

/// The ring the person's own home stands on, and where its door is on that ring's streets.
fn own_door(state: &EngineState, here: &Here) -> Option<(usize, [f64; 2])> {
    let ship = state.gui_state.build.ship_structure.as_ref()?;
    let plot = ship.home_plot()?;
    let key = PlotKey::of(&plot.id)?;
    let g = here.rings.get(key.ring as usize)?.grid;
    Some((key.ring as usize, [street_of(g, key.row), ship.floor.as_ref()?.round_at(f64::from(plot.door.lat))]))
}

/// Which lines lie on every ring's streets, with what they were laid for: the ship as it was read, and the person's own door.
#[derive(Default)]
pub(crate) struct WayNets {
    laid_for: Option<(u64, Option<(usize, [f64; 2])>)>,
    pub nets: Vec<Net>,
    /// Their names, which are drawn beside the game: until they are done the lines go without.
    pub names: Vec<Option<Name>>,
    drawing: Option<std::thread::JoinHandle<Vec<Option<Name>>>>,
}

impl WayNets {
    /// Laid again when the ship was read again or the person's home has moved.
    /// reuse: site: which ship and which door they were laid for.
    pub(crate) fn lay(&mut self, state: &EngineState, here: &Here, ways: Option<&Ways>, towns: u32) {
        let Some(ways) = ways else { return *self = Self::default() };
        if self.names.is_empty() && self.drawing.is_none() {
            let ways = ways.clone();
            self.drawing = Some(std::thread::spawn(move || crate::engine::street_names::drawn(&ways, &humanity_core::storage::data_dir())));
        }
        if let Some(done) = self.drawing.take_if(|d| d.is_finished()) {
            // None is drawn again when it failed: the lines are then without.
            self.names = done.join().unwrap_or_else(|_| vec![None; ways.lines.len()]);
        }
        let home = own_door(state, here);
        let now = Some((state.zone_view.read_as(), home));
        if self.laid_for == now && humanity_core::reuse::enabled() {
            return;
        }
        self.nets = here.rings.iter().enumerate().map(|(i, r)| Net::lay(ways, r.grid, towns, r.doors, home.filter(|h| h.0 == i).map(|h| h.1))).collect();
        self.laid_for = now;
    }
}

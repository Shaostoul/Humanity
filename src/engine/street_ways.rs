//! WHERE THE LINES ON THE SIDEWALKS LEAD (2026-12-24, docs/design/surface-marks.md, "Lines that show the way"): the doors
//! of a ring's places, read off the ship's own grid once when the ship is read, and the door of the person's own home,
//! which stays on this computer. engine/way_lines.rs finds the ways to them, and `ways` in data/marks/paths.ron says
//! which place each line leads to.

use humanity_ship::home_cells::PlotKey;
use humanity_ship::ring_plots::SharedPlaces;
use humanity_ship::ship_gen::{CellKind, GenRules, RingGrid};

use crate::engine::state::EngineState;
use crate::engine::path_stones::Here;
use crate::engine::way_lines::{Name, Net, Places, Ways};
use crate::engine::way_tracks::Left;

/// The name every tram stop goes by, whatever else stands over it.
const TRAM: &str = "tram";

/// How far along the ring the middle of the street is that a row of homes faces: an even row's is on its fore side and
/// an odd one's on its aft.
fn street_of(g: &RingGrid, row: u64) -> f64 {
    g.round_path_x((row + 1) / 2) + g.round_path_m / 2.0
}

/// The doors of a ring's places on its streets, by each place's name: every town centre's, and the shared cells'. A cell of the grid opens in its middle on the
/// street its row faces, but the last before a cross path opens on that, as its design does (ring_plots.rs).
pub(crate) fn places(g: &RingGrid, rules: &GenRules, shared: &SharedPlaces) -> Places {
    let mut out = Places::new();
    if g.blocks == 0 || g.rows < 2 || g.cells_around < g.blocks {
        return out;
    }
    let mut add = |name: &str, at: [f64; 2]| out.entry(name.to_string()).or_default().push(at);
    let per = g.cells_around / g.blocks;
    let door = |row: u64, col: u64| {
        if col % per + 1 == per {
            // Cross path 0 starts before the lowest point.
            let (edge, wide) = g.path_at(col / per + 1);
            return [g.row_x(rules, row) + rules.grid.cell_along_m / 2.0, edge + wide / 2.0];
        }
        [street_of(g, row), g.cell_s(col) + g.ways_round().cell / 2.0]
    };
    let stops = g.stop_cells(rules);
    for ((row, col), kind) in g.cell_kinds(rules) {
        match kind {
            CellKind::Shared(k) => {
                add(&rules.shared_cells[k].id, door(row, col));
                if stops.contains(&(row, col)) {
                    add(TRAM, door(row, col));
                }
            }
            // A town centre's place stands on a pair of rows, with its door on the street the first of them faces.
            CellKind::Centre(k) if row % 2 == 0 => {
                let Some(p) = shared.places.get(k) else { continue };
                let at = [street_of(g, row), g.cell_s(col) + f64::from(p.door)];
                add(&p.zone.id, at);
                if p.tram_stop.is_some() {
                    add(TRAM, at);
                }
            }
            CellKind::Home | CellKind::Grass(_) | CellKind::Centre(_) | CellKind::Kept(_) => {}
        }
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
    /// For each ring and line, how many metres are left to the door (engine/way_tracks.rs).
    pub left: Vec<Vec<Left>>,
    /// Their names, which are drawn beside the game: until they are done the lines go without.
    pub names: Vec<Option<Name>>,
    drawing: Option<std::thread::JoinHandle<Vec<Option<Name>>>>,
    /// The language they are drawn for: another chosen, and they are drawn again.
    names_in: &'static str,
}

impl WayNets {
    /// Laid again when the ship was read again or the person's home has moved.
    /// reuse: site: which ship and which door they were laid for.
    pub(crate) fn lay(&mut self, state: &EngineState, here: &Here, ways: Option<&Ways>, towns: u32) {
        let Some(ways) = ways else { return *self = Self::default() };
        let language = humanity_core::i18n::language();
        if (self.names.is_empty() || self.names_in != language) && self.drawing.is_none() {
            let ways = ways.clone();
            self.names_in = language;
            self.drawing = Some(std::thread::spawn(move || crate::engine::street_names::drawn(&ways, &humanity_core::storage::data_dir(), language)));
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
        self.left = self.nets.iter().zip(&here.rings).map(|(n, r)| (0..ways.lines.len()).map(|l| Left::of(n, ways, r.grid, l)).collect()).collect();
        self.laid_for = now;
    }
}

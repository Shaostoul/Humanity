//! THE GROUND ROUND YOU WHERE NOTHING STANDS (2027-01-01, docs/design/home-grid.md section 13.8; the operator: "I want
//! people a chance to explore everywhere.").
//!
//! WHAT WAS WRONG. Two dozen homes and parks stand as themselves, the nearest to you, with their gardens' ground and the
//! grass on it (engine/plot_gardens.rs). Every other is a copy on a picture of it from above, and the picture shows from 15 m
//! off (data/ship/drums.ron `far_plots`): nearer than that the floor is the ring's own, one flat green. So wherever fewer stand
//! than there are cells round you, and where none ever does, you walked on bare colour: the homes nobody can have yet, the
//! towns still to be built, the herds' pasture, the rows kept free behind the glass front.
//!
//! WHAT THIS DOES. It tells the ground of every cell within `REACH_M` of you that does not stand: a home's or a park's as its own
//! garden plan lays it, so that the paths, the beds and the lawns lie where its picture has them; a town's place the same, the
//! squares laid out before the halls come; and whatever is bare in one look, `PASTURE`, whose colours are the ring's own floor's. Also the
//! verge between each of them and its street. What grows on all of it is data/ship/lawns.ron's, as on any garden's ground.
//!
//! BUDGET: some thirty cells of a dozen areas, four vertices each, told in well under a millisecond on the thread that lays the
//! gardens' ground (engine/surroundings.rs), again each dozen metres you walk. The blades count within the lawns' own budget, which is that of a lawn all
//! round you (engine/lawns.rs). Nothing is kept, saved or sent.

use glam::Vec3;

use crate::gardens::{GardenPlan, GroundArea};
use crate::home_structure::{rect_without, Zone};
use crate::plot_floor::PlotFloor;
use crate::ring_plots::{standing_cells, VERGE_M};
use crate::ship_gen::{GenRules, RingPlan};
use crate::ship_structure::{ShipStructure, HOME_ZONE_ID};

/// How near to you a cell's edge is when its ground is told, metres: past the farthest that grass is drawn at the settings as shipped, and a
/// dozen metres for the way you go before it is told again.
pub const REACH_M: f32 = 92.0;

/// What bare ground is laid in: a row of data/ship/lawns.ron says what grows there, and one of data/ship/looks.ron has the
/// colours of the ring's own floor, which shows between the blades and past them.
pub const PASTURE: &str = "pasture";

/// What the verge is laid in, as the verges of the homes that stand are (engine/plot_gardens.rs).
const VERGE: &str = "home_verge";

/// A plan's ground higher than this over its cell is a roof's or a planter's in a hall, which is not there, metres.
const ON_THE_GROUND_M: f32 = 0.3;

/// What lies on the ground of a picture's home or place (`GardenPlan::ground_on`): each area and how high.
pub type Laid = Vec<(GroundArea, f32)>;

/// What a picture's cell is laid in near you.
#[derive(Debug, Clone, PartialEq)]
pub enum Cover {
    /// A home's, a park's: these areas, and the rest is what stands on it.
    Home(Laid),
    /// A town's place of two rows, this one the first or the second: these areas, and the rest of it is bare until its halls are built.
    Place(Laid, usize),
}

/// The cells of a ring and what each is laid in.
#[derive(Debug, Clone)]
pub struct NearGround {
    along_m: f32,
    around_m: f32,
    /// Each row's fore edge, the plan's metres, and how many columns there are.
    rows: Vec<f64>,
    columns: u64,
    /// How many cells there are from one cross path to the next.
    block: u64,
    /// A cell's picture and whether it stands turned half round, row by row; None for bare ground.
    what: Vec<Option<(usize, bool)>>,
    covers: Vec<Cover>,
}

/// A piece of ground, ship metres.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub area: GroundArea,
    /// How high it lies over the ring's floor.
    pub floor: f32,
    /// The corner of the cell its metres are counted from, and its far corner where it is turned half round.
    corner: Vec3,
    turned: Option<(f32, f32)>,
}

impl Piece {
    /// Where a spot of the area's own metres is on the ship.
    pub fn at(&self, (x, z): (f32, f32)) -> Vec3 {
        let (x, z) = self.turned.map_or((x, z), |(along, around)| (along - x, around - z));
        self.corner + Vec3::new(x, self.floor, z)
    }
}

/// The ground of `plans` on a body with the rooms `zones`, without a roof's.
pub fn laid<'a>(plans: impl IntoIterator<Item = &'a GardenPlan>, zones: &[Zone]) -> Laid {
    plans.into_iter().flat_map(|p| p.ground_on(zones)).filter(|(_, floor)| floor.abs() < ON_THE_GROUND_M).collect()
}

impl NearGround {
    /// The cells of `ring`, which show what `floor` deals them, each picture laid as `covers` has it.
    pub fn new(ring: &RingPlan, rules: &GenRules, floor: &PlotFloor, covers: Vec<Cover>) -> Self {
        let g = &ring.grid;
        let cells = (0..g.rows).flat_map(|r| (0..g.cells_around).map(move |c| (r, c)));
        NearGround {
            along_m: rules.grid.cell_along_m as f32,
            around_m: rules.grid.cell_around_m as f32,
            rows: (0..g.rows).map(|r| ring.x0 + g.row_x(rules, r)).collect(),
            columns: g.cells_around,
            block: u64::from(rules.grid.block_cells).max(1),
            what: cells.map(|(r, c)| floor.at(r, c).map(|(picture, _, turned)| (picture, turned))).collect(),
            covers,
        }
    }

    /// The ground round `at` (ship metres, x and z) of every cell of the first ring nothing of `ship` stands on.
    pub fn round(&self, ship: &ShipStructure, at: (f32, f32)) -> Vec<Piece> {
        let Some(floor) = ship.floor.as_ref() else { return Vec::new() };
        let stands = standing_cells(ship, 0, self.columns);
        let places: Vec<(f32, f32, f32, f32)> =
            ship.zones.iter().filter(|z| z.id != HOME_ZONE_ID && z.origin.1.abs() < 1.0).map(|z| (z.origin.0, z.origin.2, z.origin.0 + z.body.width, z.origin.2 + z.body.depth)).collect();
        let (along, around, round) = (self.along_m, self.around_m, floor.round_m() as f32);
        let past = |lo: f32, size: f32, v: f32| (lo - v).max(v - lo - size).max(0.0);
        let mut out = Vec::new();
        for (row, &row_x) in self.rows.iter().enumerate() {
            let x = (row_x - floor.origin_x) as f32;
            if past(x, along, at.0) > REACH_M {
                continue;
            }
            for col in 0..self.columns {
                let corner = floor.cell_corner(row_x, col).as_vec3();
                let off = [-round, 0.0, round].map(|way| past(corner.z, around, at.1 + way)).into_iter().fold(f32::MAX, f32::min);
                if crate::det_math::hypot(off, past(x, along, at.0)) > REACH_M || stands.contains(&(row as u64, col)) {
                    continue;
                }
                let cell = (corner.x, corner.z, corner.x + along, corner.z + around);
                // A town's place that stands has its own ground, and the edge of its cells with it.
                if places.iter().any(|p| cell.0.max(p.0) + 0.05 < cell.2.min(p.2) && cell.1.max(p.1) + 0.05 < cell.3.min(p.3)) {
                    continue;
                }
                self.cell(row, col, corner, &mut out);
                self.verges(row, col, cell, &mut out);
            }
        }
        out
    }

    /// One cell's ground.
    fn cell(&self, row: usize, col: u64, corner: Vec3, out: &mut Vec<Piece>) {
        let whole = (0.0, 0.0, self.along_m, self.around_m);
        let what = self.what[row * self.columns as usize + col as usize].and_then(|(p, turned)| Some((self.covers.get(p)?, turned)));
        match what {
            Some((Cover::Home(laid), turned)) => {
                let turned = turned.then_some((self.along_m, self.around_m));
                out.extend(laid.iter().map(|(area, floor)| Piece { area: area.clone(), floor: *floor, corner, turned }));
            }
            // The place's metres start at its first row, and its second tells what is bare of its own half alone.
            Some((Cover::Place(laid, half), _)) => {
                let from = self.along_m * *half as f32;
                if *half == 0 {
                    out.extend(laid.iter().map(|(area, floor)| Piece { area: area.clone(), floor: *floor, corner, turned: None }));
                }
                let holes: Vec<_> = laid.iter().map(|(a, _)| a.rect()).map(|r| (r.0 - from, r.1, r.2 - from, r.3)).collect();
                out.extend(rect_without(whole, &holes).into_iter().filter(|r| r.2 - r.0 > 0.05 && r.3 - r.1 > 0.05).map(|r| bare(PASTURE, r, corner)));
            }
            None => out.push(bare(PASTURE, whole, corner)),
        }
    }

    /// The metre between a cell and the street it lies on, and the cross path after the last of a block, which has its paving from there on.
    fn verges(&self, row: usize, col: u64, cell: (f32, f32, f32, f32), out: &mut Vec<Piece>) {
        let (x0, z0, x1, z1) = cell;
        let street = if row % 2 == 0 { (x0 - VERGE_M, z0, x0, z1) } else { (x1, z0, x1 + VERGE_M, z1) };
        out.push(bare(VERGE, street, Vec3::ZERO));
        if (col + 1) % self.block == 0 {
            out.push(bare(VERGE, (x0, z1, x1, z1 + VERGE_M), Vec3::ZERO));
        }
    }
}

/// A whole rectangle of one look.
fn bare(look: &str, (x0, z0, x1, z1): (f32, f32, f32, f32), corner: Vec3) -> Piece {
    Piece { area: GroundArea { look: look.to_string(), from: (x0, z0), to: (x1, z1), height: 0.0, shape: Default::default(), back: Default::default() }, floor: 0.0, corner, turned: None }
}

#[cfg(test)]
#[path = "near_ground_tests.rs"]
mod tests;

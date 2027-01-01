//! WHICH HOME STANDS ON EACH CELL OF THE FAR FLOOR (the ship generator's rung 3b,
//! docs/design/ship-generator.md section 9): a small table the ring's floor reads in its shader, one
//! entry a cell, saying which picture from above (`plot_bake`) that cell shows. The steel ship's ring has
//! 18,432 cells and draws a few homes as themselves; this is all of them.
//!
//! THE TABLE is a picture of 8-bit RGBA texels, `cells_around` wide. Row 0 is its head: the grid's own
//! measures, each a whole number of millimetres in one texel (red the lowest byte), so the shader
//! finds a spot's cell by the numbers the ship was generated from (`RingGrid`) and nothing is
//! written down twice. Each row after it is a row of cells, fore to aft: red the picture's number
//! plus one (0: the bare ground, for the herds' grass and for a cell with no picture; a home, a park or a town centre's
//! place that stands as itself lies over its picture, `ring_plots::standing_cells`), green a
//! number of its own for each plot, so neighbours can differ in tone, and blue 1 where what stands there is turned half
//! round (half_turn.rs).
//!
//! THE STREETS between the cells go on all the way, where the streets that stand as themselves
//! (`ring_plots`) end with the last drawn home: the head holds the bands each is laid in, sidewalks, planted strips, road
//! and grass (`streets`), where the strips stand open, and the whole looks they are drawn in (data/ship/looks.ron), so the two are one street.
//!
//! WHAT EACH CELL SHOWS. A home's cell the model home its plot is (`home_variety::model_of`, by the plot's own
//! name), the same as stands there when it stands whole; a park, a commons or the meadow where nothing is built yet the design
//! it has there (`ring_plots::design_of`, `shared_cell_faces`). The herds' grass alone is bare ground.

use crate::drums::FarPlots;
use crate::home_cells::PlotKey;
use crate::home_variety::{model_of, seed_of};
use crate::ring_plots::{design_of, shared_cell_faces, CellDesign, PLOT_KIND};
use crate::ship_gen::sizing::RingGrid;
use crate::ship_gen::{CellKind, GenRules, WaysRound};
use crate::ship_looks::ShipLooks;
use crate::streets::{Laid, Streets, Way, MOST_BANDS, MOST_LOOKS, MOST_OPENINGS};

/// Where the head's bands (each kind of street's, as `Way::ALL` has them), the strips' openings and the looks begin (`head`).
/// LOCKSTEP with `plot_street`, `plot_open` and `ship_homes` in assets/shaders/pbr/90-fragment-main.wgsl.
const BANDS_AT: usize = 12;
const OPENINGS_AT: usize = BANDS_AT + Way::ALL.len() * MOST_BANDS;
const LOOKS_AT: usize = OPENINGS_AT + MOST_OPENINGS;
/// The texels one look takes.
const LOOK: usize = 5;

/// How many texels of the head are used.
pub const HEAD: usize = LOOKS_AT + MOST_LOOKS * LOOK;

/// The most pictures the shader's one array holds: 256 layers (WebGPU's own limit), three a picture.
pub const MOST_PICTURES: usize = 85;

/// A picture's name: the design's kind and which of the kind's model homes it is (`home_variety::models`; None:
/// the kind has no recipe, so its one design).
pub type Picture = (String, Option<usize>);

/// The table. Its numbers count into a list of pictures shared by every ring of the ship.
#[derive(Debug, Clone, PartialEq)]
pub struct PlotFloor {
    pub width: u32,
    pub height: u32,
    pub texels: Vec<[u8; 4]>,
}

/// What a ring's cells are dealt from.
pub struct Deal<'a> {
    pub rules: &'a GenRules,
    /// The ship's id, and this ring's number, counted from the bow (`PlotKey::ring`).
    pub ship: &'a str,
    pub ring: u64,
    /// Each shared kind's designs (`ring_plots::cell_designs`).
    pub designs: &'a [Option<[CellDesign; 2]>],
    /// The pictures of a town centre's places (`SharedPlaces::pictures`).
    pub places: &'a [String],
    /// How many model homes a home kind has; None for a kind with no recipe.
    pub models: &'a dyn Fn(&str) -> Option<usize>,
    /// How far from the eye the pictures begin to show and show fully (data/ship/drums.ron).
    pub far: FarPlots,
    /// What lies across the streets between the cells, and the looks it is drawn in.
    pub streets: &'a Streets,
    pub looks: &'a ShipLooks,
}

/// Where a spot of the floor is: its cell, and how far across it, 0 to 1 along the axis and round the ring.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    pub row: u64,
    pub col: u64,
    pub along: f64,
    pub around: f64,
}

impl Spot {
    /// How far across the design standing on the cell it is, `turned` half round or not: along the axis, and round.
    pub fn on_design(&self, turned: bool) -> (f64, f64) {
        if turned { (1.0 - self.along, 1.0 - self.around) } else { (self.along, self.around) }
    }
}

/// The head: a block and its cross path round the ring; that path, a plain avenue's; a cell round; a cell along; two
/// rows and their round path; the fore edge of row 0 from the ring's fore end; the ring's fore end;
/// the cells in a block (a count, not millimetres); how far from the eye the pictures begin to show;
/// and how far they show fully; a town centre's avenue; every how many blocks one is (a count); the bands across a town
/// centre's avenue, another avenue and a street round the ring, each where it ends in the low three bytes and the number of
/// its look, from 1, in the highest, that of its look where the strips stand open above it in the same byte (0 is the bare
/// ground; a band that ends at 0 is none); where the strips stand open, from and to in centimetres; then the looks, each the four numbers any ship look hands the shader (as an
/// f32's bits) and its colour and roughness, a byte each.
fn head(grid: &RingGrid, rules: &GenRules, ring_x0: f64, deal: &Deal) -> [u32; HEAD] {
    let mm = |m: f64| (m * 1000.0).round().max(0.0) as u32;
    let far = deal.far;
    let first = [
        mm(grid.block_pitch_m),
        mm(grid.path_around_m),
        mm(rules.grid.cell_around_m),
        mm(rules.grid.cell_along_m),
        mm(grid.pair_pitch_m),
        mm(grid.row_x(rules, 0)),
        mm(ring_x0),
        rules.grid.block_cells,
        mm(far.from_m),
        mm(far.full_m),
        mm(grid.town_path_m),
        grid.town_every as u32,
    ];
    let mut out = [0; HEAD];
    out[..BANDS_AT].copy_from_slice(&first);
    for (row, way) in out[BANDS_AT..OPENINGS_AT].chunks_exact_mut(MOST_BANDS).zip(Way::ALL) {
        let wide = [grid.town_path_m, grid.path_around_m, rules.grid.path_min_m][way as usize];
        let number = |look: Option<usize>| look.map_or(0, |l| l as u32 + 1);
        for (t, b) in row.iter_mut().zip(deal.streets.laid(way, wide)) {
            *t = mm(b.to) | (number(b.look) << 24) | (number(b.open) << 28);
        }
    }
    for (t, &(from, to)) in out[OPENINGS_AT..LOOKS_AT].iter_mut().zip(&deal.streets.openings_m) {
        let cm = |m: f64| (m * 100.0).round() as u32;
        *t = cm(from) | (cm(to) << 16);
    }
    for (t, name) in out[LOOKS_AT..].chunks_exact_mut(LOOK).zip(deal.streets.looks()) {
        let look = deal.looks.of(name);
        let (r, g, b) = look.colour;
        let rough = (look.roughness.clamp(0.0, 1.0) * 255.0).round() as u8;
        t[..4].copy_from_slice(&look.shader_params2().map(f32::to_bits));
        t[4] = u32::from_le_bytes([r, g, b, rough]);
    }
    out
}

impl PlotFloor {
    /// The table of one ring standing from `ring_x0` along the axis, adding to `pictures` each one
    /// it needs that is not there yet.
    pub fn new(grid: &RingGrid, ring_x0: f64, deal: &Deal, pictures: &mut Vec<Picture>) -> PlotFloor {
        let (rules, ship) = (deal.rules, deal.ship);
        // A ring of few cells still has room for the head, its last columns bare.
        let (w, rows) = ((grid.cells_around as usize).max(HEAD), grid.rows as usize);
        let mut texels = vec![[0u8; 4]; w * (rows + 1)];
        for (t, mm) in texels.iter_mut().zip(head(grid, rules, ring_x0, deal)) {
            *t = mm.to_le_bytes();
        }
        let homes = (deal.models)(PLOT_KIND);
        for ((row, col), kind) in grid.cell_kinds(rules) {
            let id = PlotKey::at(deal.ring, row, col, grid.cells_around).to_string();
            // Each cell a shade of its own, and a place's two rows one between them.
            let tone = match kind {
                CellKind::Centre(_) => seed_of(&[ship, &PlotKey::at(deal.ring, row - row % 2, col, grid.cells_around).to_string(), "tone"]),
                _ => seed_of(&[ship, &id, "tone"]),
            };
            let (picture, turned) = match kind {
                CellKind::Home => ((PLOT_KIND, homes.map(|n| model_of(ship, &id, n))), row % 2 == 1),
                CellKind::Shared(_) | CellKind::Kept(_) => match design_of(rules, deal.designs, kind).and_then(|k| shared_cell_faces(grid, rules, deal.designs, k, row, col)) {
                    Some((d, turned)) => ((d.kind.as_str(), None), turned),
                    None => continue,
                },
                // A place covers its pair's two rows, a picture each, the fore one first.
                CellKind::Centre(p) => match deal.places.get(p) {
                    Some(place) => ((place.as_str(), Some(row as usize % 2)), false),
                    None => continue,
                },
                CellKind::Grass(_) => continue,
            };
            // Past the most there is room for, a new picture's cells stand bare.
            let n = pictures.iter().position(|(k, m)| (k.as_str(), *m) == picture).or_else(|| {
                (pictures.len() < MOST_PICTURES).then(|| {
                    pictures.push((picture.0.to_string(), picture.1));
                    pictures.len() - 1
                })
            });
            texels[(row as usize + 1) * w + col as usize] = [n.map_or(0, |n| n as u8 + 1), (tone >> 56) as u8, u8::from(turned), 255];
        }
        PlotFloor { width: w as u32, height: rows as u32 + 1, texels }
    }

    /// The table's texels with no home on any cell: grass and streets alone, for a home looked at by itself.
    pub fn bare(&self) -> Vec<[u8; 4]> {
        let head = self.width as usize;
        self.texels.iter().enumerate().map(|(i, t)| if i < head { *t } else { [0; 4] }).collect()
    }

    /// Which picture cell (`row`, `col`) shows, its tone, and whether it stands turned half round: None for bare ground.
    pub fn at(&self, row: u64, col: u64) -> Option<(usize, u8, bool)> {
        let t = self.texels.get((row as usize + 1) * self.width as usize + col as usize)?;
        Some((t[0].checked_sub(1)? as usize, t[1], t[2] == 1))
    }

    /// The head's texel `i`, a length.
    fn metres(&self, i: usize) -> f64 {
        f64::from(u32::from_le_bytes(self.texels[i])) / 1000.0
    }

    /// The ways round the ring as the head has them (`RingGrid::ways_round`).
    fn ways(&self) -> WaysRound {
        let count = |i: usize| i64::from(u32::from_le_bytes(self.texels[i])).max(1);
        WaysRound { town: self.metres(10), path: self.metres(1), cell: self.metres(2), per: count(7), every: count(11) }
    }

    /// The cell holding the spot `round_m` round the floor from its lowest point (0 to its whole way
    /// round) and `x` along the ship's axis, or None on a path. THE SHADER'S TWIN: `plot_spot` in
    /// assets/shaders/pbr/90-fragment-main.wgsl does these same steps on this same head.
    pub fn spot(&self, round_m: f64, x: f64) -> Option<Spot> {
        let mm = |i| self.metres(i);
        let ways = self.ways();
        let (block, per, pair) = (mm(0), ways.per as f64, mm(4));
        let s = ways.evened(round_m) - ways.path / 2.0;
        let b = (s / block).floor();
        let across = (s - b * block) / ways.cell;
        let a = x - mm(6) - mm(5);
        let p = (a / pair).floor();
        let along = (a - p * pair) / mm(3);
        let (col, row) = (b * per + across.floor(), p * 2.0 + along.floor());
        if across >= per || along >= 2.0 || col < 0.0 || row < 0.0 || col >= self.width as f64 || row >= (self.height - 1) as f64 {
            return None;
        }
        Some(Spot { row: row as u64, col: col as u64, along: along.fract(), around: across.fract() })
    }

    /// The bands across a street of a kind, as the head holds them.
    fn bands(&self, way: Way) -> Vec<Laid> {
        let at = BANDS_AT + way as usize * MOST_BANDS;
        let mut from = 0.0;
        self.texels[at..at + MOST_BANDS]
            .iter()
            .map_while(|t| {
                let to = f64::from(u32::from_le_bytes([t[0], t[1], t[2], 0])) / 1000.0;
                let look = |n: u8| (n as usize).checked_sub(1);
                (to > from).then(|| Laid { from: std::mem::replace(&mut from, to), to, look: look(t[3] & 15), open: look(t[3] >> 4) })
            })
            .collect()
    }

    /// Which of the streets' looks (`Streets::looks`) lies on the spot, found the same two ways as `spot`: None on a
    /// street's grass and off the streets. THE SHADER'S TWIN: `plot_street`, beside `plot_spot`.
    pub fn street(&self, round_m: f64, x: f64) -> Option<usize> {
        let mm = |i| self.metres(i);
        let (ways, block, pair) = (self.ways(), mm(0), mm(4));
        let v = ways.evened(round_m);
        // How far into the avenue nearest it round the ring the spot is, and into the street that follows its pair of rows,
        // or from the last one's fore edge. The avenue goes over the street where they cross.
        let k = (v / block).round();
        let (way, off, wide) = if ways.is_town(k as i64) { (Way::TownAvenue, round_m - ways.from_evened(k * block), ways.town) } else { (Way::Avenue, v - k * block, ways.path) };
        let across = off + wide / 2.0;
        let a = x - mm(6) - mm(5);
        let along = a - (a / pair).floor() * pair - 2.0 * mm(3);
        let on = |way: Way, at: f64| self.bands(way).into_iter().find(|b| (b.from..b.to).contains(&at));
        if !(0.0..wide).contains(&across) {
            return on(Way::Street, along)?.look;
        }
        let band = on(way, across)?;
        if self.open_at(along.rem_euclid(pair)) { band.open } else { band.look }
    }

    /// Whether the planted strips stand open `along` metres from the last street's fore edge (`Streets::open_at`).
    fn open_at(&self, along: f64) -> bool {
        self.texels[OPENINGS_AT..LOOKS_AT].iter().any(|t| {
            let [from, to] = [[t[0], t[1]], [t[2], t[3]]].map(|b| f64::from(u16::from_le_bytes(b)) / 100.0);
            (from..to).contains(&along)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drums::Drums;
    use crate::home_cells::Homes;
    use crate::home_variety::{looks_of_plots, models, Recipe};
    use crate::ring_plots::{cell_designs, cell_of, world_ship, SharedPlaces};
    use crate::ship_gen::shell::{Cutaway, Face};
    use crate::ship_gen::{generate, GenData, ShipPlan};
    use crate::ship_looks::{Pattern, ShipLooks};
    use humanity_core::surface_patches::PatchKey;
    use std::collections::{BTreeMap, BTreeSet};
    use std::f64::consts::TAU;

    fn data_dir() -> std::path::PathBuf {
        std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    fn steel_ship() -> (Drums, GenData, ShipPlan) {
        let d = GenData::load(&data_dir()).expect("the generator's data loads");
        let drums = Drums::load(&data_dir()).expect("drums.ron loads");
        let order = &d.orders.iter().find(|(id, _)| *id == drums.world_ship).expect("the world ship's order").1;
        let plan = generate(&drums.world_ship, order, &d.rules, &d.bow);
        (drums, d, plan)
    }

    /// Ring `i`'s table and the pictures it needs.
    fn floor_of(drums: &Drums, d: &GenData, plan: &ShipPlan, i: usize) -> (PlotFloor, Vec<Picture>) {
        let dir = data_dir();
        let ring = &plan.rings[i];
        let mut pictures = Vec::new();
        let (streets, looks) = (Streets::load(&dir).expect("streets.ron"), ShipLooks::load(&dir).expect("looks.ron"));
        let deal = Deal {
            rules: &d.rules,
            ship: &plan.order_id,
            ring: i as u64,
            designs: &cell_designs(&d.rules),
            places: &SharedPlaces::load(&dir).expect("shared_places.ron").pictures(),
            models: &|k| Recipe::load(&dir, k).map(|r| r.models),
            far: drums.far_plots,
            streets: &streets,
            looks: &looks,
        };
        (PlotFloor::new(&ring.grid, ring.x0, &deal, &mut pictures), pictures)
    }

    /// EVERY SPOT FINDS THE CELL THE SHIP WAS GENERATED WITH (2026-12-22): the middle and near each
    /// corner of cells at both ends of the ring, either side of where the floor closes on itself,
    /// and of every kind of row; the paths belong to none; and a home's street wall is the one
    /// its own round path runs past, which on an odd row is its aft one.
    #[test]
    fn plot_floor_every_spot_finds_its_own_cell() {
        let (drums, d, plan) = steel_ship();
        for (i, ring) in plan.rings.iter().enumerate() {
            let floor = floor_of(&drums, &d, &plan, i).0;
            let g = &ring.grid;
            let (along, around) = (d.rules.grid.cell_along_m, d.rules.grid.cell_around_m);
            assert_eq!((floor.width as u64, floor.height as u64), (g.cells_around, g.rows + 1));
            // Beside Main Street, beside the avenue next to it and either side of another town centre's too.
            let town = d.rules.grid.block_cells as u64 * g.town_every;
            for row in [0, 1, 2, g.rows / 2, g.rows - 2, g.rows - 1] {
                for col in [0, 1, d.rules.grid.block_cells as u64, town - 1, town, town + 1, g.cells_around / 2, g.cells_around - 1] {
                    let (x, s) = (ring.x0 + g.row_x(&d.rules, row), g.cell_s(col));
                    for (fx, fs) in [(0.5, 0.5), (0.01, 0.02), (0.99, 0.02), (0.01, 0.98), (0.99, 0.98)] {
                        let at = floor.spot(s + fs * around, x + fx * along).unwrap_or_else(|| panic!("row {row} column {col} at ({fx}, {fs}) is on a path"));
                        assert_eq!((at.row, at.col), (row, col));
                        assert!((at.along - fx).abs() < 1e-3 && (at.around - fs).abs() < 1e-3, "row {row} column {col} at ({fx}, {fs}): {at:?}");
                        if g.cell_kind(&d.rules, row, col) == CellKind::Home {
                            let (_, _, turned) = floor.at(row, col).expect("a home's cell has its picture");
                            let (street, _) = at.on_design(turned);
                            assert!((street - if row % 2 == 0 { fx } else { 1.0 - fx }).abs() < 1e-3, "row {row} column {col}: {street} from its street");
                        }
                    }
                }
            }
            // The paths: a round path before a pair, a cross path either side of the lowest point,
            // and the last round path at the ring's aft end.
            let mid = g.cell_s(0) + around / 2.0;
            assert_eq!(floor.spot(mid, ring.x0 + g.row_x(&d.rules, 4) - 1.0), None);
            assert_eq!(floor.spot(0.5, ring.x0 + g.row_x(&d.rules, 4) + 1.0), None);
            assert_eq!(floor.spot(TAU * g.radius_m - 0.5, ring.x0 + g.row_x(&d.rules, 4) + 1.0), None);
            assert_eq!(floor.spot(mid, ring.x0 + g.length_m - 1.0), None);
        }
    }

    /// A HOME LOOKED AT BY ITSELF (engine/home_look.rs) has grass and streets round it: the same ground, and no home's picture.
    #[test]
    fn plot_floor_bare_keeps_the_streets_and_shows_no_home() {
        let (drums, d, plan) = steel_ship();
        let floor = floor_of(&drums, &d, &plan, 0).0;
        let bare = PlotFloor { texels: floor.bare(), ..floor.clone() };
        let shown = |f: &PlotFloor| (0..u64::from(f.height) - 1).flat_map(|r| (0..u64::from(f.width)).map(move |c| (r, c))).filter(|&(r, c)| f.at(r, c).is_some()).count();
        assert!(shown(&floor) > 100 && shown(&bare) == 0, "{} homes, {} left", shown(&floor), shown(&bare));
        let g = &plan.rings[0].grid;
        let whole = TAU * plan.rings[0].radius_m;
        for i in 0..400 {
            let (round, x) = (whole * f64::from(i) / 400.0, plan.rings[0].x0 + g.length_m * f64::from(i % 37) / 37.0);
            assert_eq!(floor.street(round, x), bare.street(round, x), "the street at ({round}, {x})");
        }
    }

    /// THE FAR STREETS LIE WHERE THE NEAR ONES GO ON (2026-12-22): the bands in the table are under every street that
    /// stands as itself, each where the near one lays it (`Streets::near`), and go on past both its ends; and no
    /// cell has any. (Beside a shared place a street that stands as itself is a verge wider: it reaches the place.)
    #[test]
    fn plot_floor_the_streets_go_on_past_the_drawn_ones() {
        let (drums, d, plan) = steel_ship();
        let ship = world_ship(&data_dir()).expect("the world ship reads");
        let floor = floor_of(&drums, &d, &plan, 0).0;
        let flat = ship.floor.expect("the ship has its floor");
        let whole = TAU * plan.rings[0].radius_m;
        let on = |x: f64, z: f64| floor.street(flat.round_at(z).rem_euclid(whole), x + flat.origin_x);
        let paved = |x: f64, z: f64| on(x, z).is_some();
        let streets = Streets::load(&data_dir()).expect("streets.ron");
        let look = |name: &str| streets.looks().iter().position(|l| *l == name);
        let mut seen = 0;
        // Every piece of a street that stands as itself, near its four corners and in its middle: the same look, and the one
        // look all over it, so no piece hides an edge the far one has.
        let mut pieces = 0;
        for zone in ship.zones.iter().filter(|z| z.purpose == "street") {
            for p in streets.near(&flat, zone) {
                let ((x0, z0), (x1, z1)) = (p.from, p.to);
                for (x, z) in [(x0 + 0.02, z0 + 0.02), (x1 - 0.02, z0 + 0.02), (x0 + 0.02, z1 - 0.02), (x1 - 0.02, z1 - 0.02), ((x0 + x1) / 2.0, (z0 + z1) / 2.0)] {
                    // Beside a place open onto it a street's lane reaches the place, a verge past where the far one ends.
                    let beside = !crate::streets::runs_along(zone) && x < flat.street_at(x1 - 1.0).0 + f64::from(crate::ring_plots::VERGE_M);
                    assert!(beside || on(x, z) == Some(p.look), "{} has {:?} at ({x}, {z}), and from afar {:?}", zone.id, p.look, on(x, z));
                }
                pieces += 1;
            }
        }
        assert!(pieces > 500, "{pieces} pieces");
        assert_eq!(streets.looks().len(), 4, "the sidewalk, the strip, the curb and the road");
        let [walk, strip, curb, road] = ["street_sidewalk", "street_strip", "street_curb", "street_road"].map(|name| look(name).expect(name));
        for zone in ship.zones.iter().filter(|z| z.purpose == "street") {
            let (x0, z0) = (f64::from(zone.origin.0), f64::from(zone.origin.2));
            let (x1, z1) = (x0 + f64::from(zone.body.width), z0 + f64::from(zone.body.depth));
            let round = zone.id != crate::ring_plots::SPINE_ID && crate::ring_plots::avenue_number(&zone.id).is_none();
            let x0 = if round { x1 - (d.rules.grid.path_min_m - 2.0 * f64::from(crate::ring_plots::VERGE_M)) } else { x0 };
            for (x, z) in [(x0 + 0.1, z0 + 0.1), (x1 - 0.1, z1 - 0.1), ((x0 + x1) / 2.0, (z0 + z1) / 2.0)] {
                assert!(paved(x, z), "{} at ({x}, {z}) has no paving under it", zone.id);
            }
            if !round {
                assert!(paved((x0 + x1) / 2.0 + 300.0, (z0 + z1) / 2.0), "Main Street goes on along the ring");
                // Main Street is a town centre's, and so is every eighth avenue from it. Its zone begins 1 m past its own edge.
                let town = zone.id == crate::ring_plots::SPINE_ID;
                let bands = if town {
                    [(0.5, walk), (1.9, walk), (2.4, strip), (2.9, curb), (4.0, road), (5.75, road), (7.0, road), (8.6, curb), (9.0, strip), (9.6, walk), (11.4, walk)]
                } else {
                    [(0.5, walk), (1.4, walk), (1.7, strip), (1.9, curb), (2.5, road), (3.75, road), (5.0, road), (5.6, curb), (5.8, strip), (6.1, walk), (7.4, walk)]
                };
                // A bed 10 m past the last street, the same far on; and the crossing itself, where the strips stand open.
                let (street, pitch) = flat.streets_x();
                let last = street + ((x1 - street) / pitch).floor() * pitch;
                for (across, want) in bands {
                    for (past, open) in [(10.0, false), (10.0 + 4.0 * pitch, false), (3.0, true), (3.0 - 4.0 * pitch, true)] {
                        let want = if open && want == strip { walk } else { want };
                        assert_eq!(on(last + past, z0 - 1.0 + across), Some(want), "{} at {across} m across, {past} m past a street", zone.id);
                    }
                }
            } else {
                // A street's second part runs the other way round from Main Street.
                let past = if crate::room_types::whole_room(&zone.id) == zone.id { z1 + 20.0 } else { z0 - 20.0 };
                assert!(paved((x0 + x1) / 2.0, past), "{} goes on past its last home", zone.id);
                assert!(!paved(x1 + 0.5, past) && !paved(x0 - 0.5, past), "{}'s verges are grass", zone.id);
            }
            seen += 1;
        }
        assert!(seen > 6, "only {seen} streets");
        for i in 0..40_000u32 {
            let (s, x) = (f64::from(i) * 0.36, f64::from(i % 997) * 2.6);
            assert!(floor.spot(s, x).is_none() || floor.street(s, x).is_none(), "paving in a cell at ({s}, {x})");
        }
    }

    /// EVERY CELL SHOWS A HOME, A PARK OR A COMMONS BUT THE SHARED PLACES' AND PARKS' (2026-12-22):
    /// the middle of every park and shared place `ring_plots` stands on the ring is on a bare cell,
    /// and no other cell with a design is bare; every home's plot stands on the cell it is named by
    /// (2026-12-23), and every home's cell shows the model home its plot is dealt, every model shown
    /// somewhere; every park its own design; and the cells of the ways (stairs, ramps, shafts) and the rows
    /// kept free, which have nothing built on them yet, the open meadow.
    #[test]
    fn plot_floor_shows_a_home_on_every_cell_but_the_shared_ones() {
        let (drums, d, plan) = steel_ship();
        let ring = &plan.rings[0];
        let g = &ring.grid;
        let ship = world_ship(&data_dir()).expect("the world ship reads");
        let kinds = g.cell_kinds(&d.rules);
        let (floor, pictures) = floor_of(&drums, &d, &plan, 0);
        // Where each stands, worked back from its place in the world.
        let flat = ship.floor.expect("the ship has its floor");
        let cell = |o: (f32, f32, f32), along: f32, around: f32| {
            let (x, z) = ((o.0 + along / 2.0) as f64 + flat.origin_x, (o.2 + around / 2.0) as f64);
            let s = floor.spot(flat.round_at(z).rem_euclid(TAU * g.radius_m), x).unwrap_or_else(|| panic!("({x}, {z}) is on a path"));
            (s.row, s.col)
        };
        let on = |p: &crate::ship_structure::Plot| cell(p.origin, p.size.0, p.size.2);
        let mut stand: BTreeSet<(u64, u64)> = BTreeSet::new();
        for p in &ship.plots {
            let (row, col) = on(p);
            assert_eq!(cell_of(&p.id), Some(PlotKey::at(0, row, col, g.cells_around)), "{} stands on the cell it is named by", p.id);
            // The same design from far away as whole, and the same way round.
            let (picture, _, turned) = floor.at(row, col).unwrap_or_else(|| panic!("{} has no picture", p.id));
            assert_eq!((pictures[picture].0.as_str(), turned), (p.kind.as_str(), p.half_turn()), "{}", p.id);
        }
        let (along, around) = (d.rules.grid.cell_along_m as f32, d.rules.grid.cell_around_m as f32);
        for c in &ship.corridors {
            let place = ship.zones.iter().find(|z| z.id == c.to_zone).expect("a corridor's place");
            let (o, b) = (place.origin, &place.body);
            // Every cell it reaches 2 m into, from the middle of each piece.
            for i in 0..2 {
                for j in 0..3 {
                    let (a, r) = (i as f32 * along, j as f32 * around);
                    if b.width - a > 2.0 && b.depth - r > 2.0 {
                        stand.insert(cell((o.0 + a, o.1, o.2 + r), along.min(b.width - a), around.min(b.depth - r)));
                    }
                }
            }
        }
        // The cells the grid keeps for the town centre whose column is open are the ones its places stand on.
        let open = Homes::load(&data_dir()).and_then(|h| h.columns_of(g.cells_around)).expect("homes.ron");
        let centre = |k: &CellKind| matches!(k, CellKind::Centre(_));
        let kept: BTreeSet<(u64, u64)> = kinds.iter().filter(|((_, col), k)| open.contains(col) && centre(k)).map(|(cell, _)| *cell).collect();
        assert!(kept.len() >= 12, "{kept:?}");
        assert_eq!(kept, stand, "the cells kept for a town centre are the ones its places stand on");
        let designs = cell_designs(&d.rules);
        let recipe = Recipe::load(&data_dir(), PLOT_KIND).expect("the homestead's recipe");
        let homes = models(&recipe, &plan.order_id);
        let ids: Vec<String> = ship.plots.iter().filter(|p| p.kind == PLOT_KIND).map(|p| p.id.clone()).collect();
        let near = looks_of_plots(&data_dir(), &ship.id, ids.iter().map(|id| (id.as_str(), PLOT_KIND)));
        let places = SharedPlaces::load(&data_dir()).expect("shared_places.ron").pictures();
        let (mut each, mut same): (BTreeMap<usize, u64>, usize) = Default::default();
        let mut grass = 0;
        for ((row, col), holds) in kinds {
            let shows = floor.at(row, col).map(|(p, _, _)| pictures[p].clone());
            match holds {
                CellKind::Centre(p) => assert_eq!(shows, Some((places[p].clone(), Some(row as usize % 2))), "({row}, {col}) is a town centre's"),
                CellKind::Home => {
                    let (kind, model) = shows.unwrap_or_else(|| panic!("({row}, {col}) is a bare home cell"));
                    assert_eq!(kind, PLOT_KIND);
                    let model = model.expect("a homestead is one of its models");
                    *each.entry(model).or_default() += 1;
                    if let Some(look) = near.get(&PlotKey::at(0, row, col, g.cells_around).to_string()) {
                        assert_eq!(look, &homes[model], "({row}, {col}) is another home from far away than it is whole");
                        same += 1;
                    }
                }
                CellKind::Shared(_) | CellKind::Kept(_) => {
                    let k = design_of(&d.rules, &designs, holds).unwrap_or_else(|| panic!("({row}, {col}) has no design"));
                    assert_eq!(shows.map(|(kind, _)| kind), shared_cell_faces(g, &d.rules, &designs, k, row, col).map(|(c, _)| c.kind.clone()), "({row}, {col})");
                }
                CellKind::Grass(_) => {
                    assert_eq!(shows, None, "({row}, {col}) is grass");
                    grass += 1;
                }
            }
        }
        assert_eq!(grass, g.grass, "every cell of the herds' grass is bare ground");
        assert_eq!((each.len(), same), (recipe.models, ids.len()), "every model stands somewhere, and every plot of the ship's was looked at");
    }

    /// THE DRAWN FLOOR HANDS THE SHADER THE RIGHT METRES (2026-12-22). Every ring's floor, the top of
    /// its deck, is the one surface with the Homes look, and each vertex of its patches carries its
    /// own metres round and along the ring, whole, so the cell the shader works out from them is the
    /// cell the vertex stands on. (Every other surface's metres wrap each 3 km, and the floor is
    /// 14.4 km round.)
    #[test]
    fn plot_floor_the_drawn_floor_carries_its_own_metres() {
        let (drums, d, plan) = steel_ship();
        let looks = ShipLooks::load(&data_dir()).expect("looks.ron");
        let hull = &d.orders.iter().find(|(id, _)| *id == plan.order_id).expect("the order").1.hull_material;
        let at = glam::DVec3::new(10.0, 2300.0, -4.0);
        let shell = drums.shell_of(&plan, Cutaway::Whole, hull, &looks, true, at);
        let mut rings = BTreeSet::new();
        for (root, &(s, ..)) in shell.roots.iter().enumerate() {
            let surf = &shell.surfaces[s as usize];
            let part = &plan.parts[surf.part];
            let homes = looks.of(&drums.face_material(part.role, surf.own_depth_m, hull, surf.face).0).pattern == Pattern::Homes;
            assert_eq!(homes, part.role == "deck" && surf.face == Face::Inner, "{}'s {:?} face", part.id, surf.face);
            assert_eq!(surf.whole_uv, homes);
            if !homes {
                continue;
            }
            let ring = plan.ring_of(&part.id).expect("a deck's ring");
            rings.insert(ring);
            let g = &plan.rings[ring].grid;
            // A corner patch of each root, six splits down: about 10 m a side.
            let key = (0..6u8).fold(PatchKey::root(root as u32), |k, q| k.child(q % 4));
            let mesh = shell.patch_mesh(&key).expect("a patch of the floor");
            for v in mesh.vertices.iter().step_by(23) {
                let p = mesh.anchor + glam::DVec3::new(v.position[0] as f64, v.position[1] as f64, v.position[2] as f64) - at;
                // The skirts hang under the floor at the same place round and along.
                let round = p.z.atan2(-p.y).rem_euclid(TAU) * g.radius_m;
                let gap = (v.uv[0] as f64 - round).rem_euclid(TAU * g.radius_m);
                assert!(gap.min(TAU * g.radius_m - gap) < 0.02 && (v.uv[1] as f64 - p.x).abs() < 0.02, "{}: {:?} at {round} round, {} along", part.id, v.uv, p.x);
            }
        }
        assert_eq!(rings.len(), plan.rings.len(), "every ring's floor");
    }
}

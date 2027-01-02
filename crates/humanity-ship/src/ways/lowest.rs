//! THE LOWEST FLOOR (2026-12-31, docs/design/ship-network.md section 4, step 1b; home-grid.md sections 12.5 to 12.9): what
//! stands 18 m under the homes, worked out from where you are. Under every street round the ring lies a HALL, 55 m wide, where
//! the homes' craft stand, with a road along its aft edge. Between two halls lies a STRIP, where the homes' pods stand back to
//! back. A fire wall runs along both sides of every strip. Under every avenue without a tram a LANE crosses them all.
//!
//! NOTHING OF IT IS KEPT. Every cell of four homes round the ring is like the next, so "what is here?" is arithmetic on the
//! plane's metres (`crate::floor`), for the whole ring and for a ring of any size.
//!
//! THE FLOOR IS FLAT PLATES here as above it, the same ones turned the same, so a hall's floor lies 18 m under a street's all
//! the way. But 18 m farther from the axis the plates are longer: `joint_m` is how much past its plate's edge each piece goes,
//! so that two of them meet there.

use glam::Vec3;

use crate::floor::Floor;
use crate::home_cells::PlotKey;
use crate::home_structure::{OpeningKind, ShellCut};
use crate::ring_plots::HomePod;
use crate::ship_gen::{GenRules, RingGrid, RingPlan, Shape, ShipPlan};
use crate::ship_structure::{ShipStructure, ShipZone};
use crate::wall_collision::{SegmentKind, WallSegment};

use super::{At, Kind, HALL_ROAD, LANE, TRAM};

/// How far from a joint a yard's door has its near jamb, metres: a pier of the wall stands there.
pub const PIER_M: f64 = 0.67;
/// The free height of a lane's way through a fire wall.
pub const LANE_DOOR_M: f64 = 4.5;

/// How deep the hung ways' floor is with what carries it.
pub const TRAM_FLOOR_M: f64 = 0.5;

/// A stretch along x, ship metres.
pub type Along = [f64; 2];

/// What a plate of the floor is under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Under {
    /// A home's cell, by its column.
    Cell(u64),
    /// An avenue with a lane under it, which runs aft (`true`) or fore.
    Lane { aft: bool },
    /// An avenue with a tram line under it.
    Tram,
}

/// The fore wall of a strip, or its aft one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Fore,
    Aft,
}

/// An opening in a fire wall: where it is along the wall, metres of the plane, and from how high to how high over the floor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Opening {
    pub z: [f64; 2],
    pub sill_m: f64,
    pub top_m: f64,
}

/// So near a fire wall's middle a wall of the ship's own places stands against it.
pub(super) const AGAINST_M: f64 = 1.2;

/// A way through the fire wall that one of the ship's own places has: a town station's door.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Through {
    pub strip: usize,
    pub side: Side,
    pub opening: Opening,
}

/// What a closed pod is, as boxes from its plot's corner: its room, its refuge and its lift's shaft (data/ship/home_pod.ron).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PodBoxes {
    pub room: (Vec3, Vec3),
    pub refuge: (Vec3, Vec3),
    pub shaft: (Vec3, Vec3),
    /// Its roller door: where along x, how high, and the z of its wall's outer face.
    pub door: (f32, f32, f32),
    pub door_z: f32,
}

/// Where one end of a ring stops you, the plane's x: the face of its steel wall on this floor, and up on the grass the same wall's or
/// the glass front's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RingEnd {
    pub under_m: f64,
    pub over_m: f64,
    /// The end toward x growing; the other is toward the bow.
    pub aft: bool,
}

/// How thick a ring's end is to a body, half of it, and how far over the grass it stops one: as high as the walk knows the floor.
const END_HALF_M: f32 = 0.25;
const END_HIGH_M: f32 = 30.0;
/// Between the two levels, in the deck: where the lower face gives way to the upper.
const END_MIDDLE_M: f32 = -1.0;

/// The lowest floor of a ring, as the arithmetic needs it.
#[derive(Debug, Clone, PartialEq)]
pub struct Lowest {
    pub floor: Floor,
    /// The heights, metres of the plane: the floor itself, the deck's underside over it, and the floor of what hangs there.
    pub y: f64,
    pub ceiling_y: f64,
    pub hung_y: f64,
    /// Every hall and every strip along the ring, ship metres, from the glass end.
    pub halls: Vec<Along>,
    pub strips: Vec<Along>,
    pub road: Kind,
    pub lane: Kind,
    /// How wide a tram line is, both tracks.
    pub tram_m: f64,
    pub fire_wall_m: f64,
    pub door_m: (f64, f64),
    /// The hall under the towns' street, and the plates with one more door into it.
    pub middle_hall: usize,
    town_doors: Vec<i64>,
    /// A cell's size along the ring and round it, and where the first row begins.
    pub(super) cell: (f64, f64),
    row_x: Vec<f64>,
    /// Every how many avenues a tram runs, how many cells to a block, how many round.
    tram_every: u64,
    cols: u64,
    /// The cells that hold homes, row by row.
    homes: Vec<bool>,
    pub pod: PodBoxes,
    pub through: Vec<Through>,
    /// Both ends of every ring of the ship, which all have their floors at one height.
    pub ends: Vec<RingEnd>,
}

impl PodBoxes {
    /// The boxes of `pod`, whose refuge stands past the pod's own room and whose tallest walls are its shaft's.
    pub fn of(pod: &HomePod) -> Option<PodBoxes> {
        let at = Vec3::new(pod.at.0, 0.0, pod.at.2);
        let b = &pod.body;
        // What a set of points on the floor spans: its least corner and its greatest.
        let span = |points: &[(f32, f32)]| {
            let (first, rest) = points.split_first()?;
            Some(rest.iter().fold((*first, *first), |(lo, hi), p| ((lo.0.min(p.0), lo.1.min(p.1)), (hi.0.max(p.0), hi.1.max(p.1)))))
        };
        // The shaft's walls are the ones that go on up past the pod's own roof.
        let shaft = span(&b.walls.iter().filter(|w| w.y_range().1 > b.height + 1.0).flat_map(|w| [w.a, w.b]).collect::<Vec<_>>())?;
        // The roller door: the widest one.
        let (wall, door) = b.walls.iter().flat_map(|w| w.openings.iter().map(move |o| (w, o))).max_by(|a, b| a.1.width.total_cmp(&b.1.width))?;
        let door_z = wall.a.1 + wall.thickness.unwrap_or(0.2) * 0.5;
        let x0 = wall.a.0 - door.at - door.width;
        // What stands outside the pod's own room is the refuge.
        let refuge = span(&b.walls.iter().filter(|w| w.a.1.max(w.b.1) > door_z + 0.5).flat_map(|w| [w.a, w.b]).collect::<Vec<_>>())?;
        let v = |x: f32, y: f32, z: f32| at + Vec3::new(x, y, z);
        Some(PodBoxes {
            room: (v(0.0, 0.0, 0.0), v(b.width, b.height, door_z)),
            refuge: (v(refuge.0 .0 - 0.1, 0.0, door_z), v(refuge.1 .0 + 0.1, b.height, b.depth)),
            shaft: (v(shaft.0 .0 - 0.075, 0.0, shaft.0 .1 - 0.075), v(shaft.1 .0 + 0.075, -pod.at.1, shaft.1 .1 + 0.075)),
            door: (at.x + x0, at.x + x0 + door.width, door.height),
            door_z: at.z + door_z,
        })
    }

    /// The whole of it, turned as a home of an aft row is, in a cell `cell` metres (along, round).
    pub fn turned(&self, (along, round): (f32, f32), b: (Vec3, Vec3)) -> (Vec3, Vec3) {
        (Vec3::new(along - b.1.x, b.0.y, round - b.1.z), Vec3::new(along - b.0.x, b.1.y, round - b.0.z))
    }
}

impl Lowest {
    /// The floor under `ring`, whose cells that hold homes `home` names (row, column). None on a ring without roads.
    pub fn new(ring: &RingPlan, rules: &GenRules, floor: Floor, pod: &HomePod, home: impl Fn(u64, u64) -> bool) -> Option<Lowest> {
        let (w, g): (_, &RingGrid) = (&rules.ways, &ring.grid);
        let (_, road) = w.laid_on(HALL_ROAD, g.radius_m)?;
        let (_, lane) = w.laid_on(LANE, g.radius_m)?;
        let (tram, tram_kind) = w.laid_on(TRAM, g.radius_m)?;
        let At::EveryBlock { .. } = tram.at else { return None };
        // The plan's x of the ring's own fore end is 0 in the grid's bands: a street's fore edge says where that is on the plane.
        let from = floor.streets_x().0 - g.round_path_x(0);
        let on_plane = |b: (f64, f64)| [b.0 + from, b.1 + from];
        let bands = |halls: bool| g.underside_bands(rules.stack.hangar_m, halls).into_iter().map(on_plane).collect::<Vec<_>>();
        let (halls, strips) = (bands(true), bands(false));
        if halls.len() != strips.len() + 1 {
            return None;
        }
        let down = rules.stack.deck_m + rules.stack.underside_m;
        let (rows, cols) = (g.pairs * 2, g.cells_around);
        Some(Lowest {
            floor,
            y: -down,
            ceiling_y: -rules.stack.deck_m,
            hung_y: -w.ring.hung_m,
            halls,
            strips,
            road: road.clone(),
            lane: lane.clone(),
            tram_m: tram_kind.wide_m(),
            fire_wall_m: w.ring.fire_wall_m,
            door_m: w.ring.door_m,
            middle_hall: g.mid_pair() as usize + 1,
            town_doors: w.ring.town_doors.clone(),
            cell: (rules.grid.cell_along_m, rules.grid.cell_around_m),
            row_x: (0..rows).map(|r| g.row_x(rules, r) + from).collect(),
            tram_every: g.tram_every(rules),
            cols,
            homes: (0..rows).flat_map(|r| (0..cols).map(move |c| (r, c))).map(|(r, c)| home(r, c)).collect(),
            pod: PodBoxes::of(pod)?,
            through: Vec::new(),
            ends: Vec::new(),
        })
    }

    /// How far past a plate's edge what lies `y` metres high on it goes, for the next plate's to meet it.
    pub fn joint_m(&self, plate: i64, y: f64) -> f64 {
        let p = self.floor.plate(plate);
        (p.z[1] - p.z[0]) * 0.5 * (-y / p.level_m).max(0.0)
    }

    /// What plate `n` of the floor is under.
    pub fn under(&self, n: i64) -> Under {
        match self.floor.cross_path(n) {
            Some(path) if path % self.tram_every == 0 => Under::Tram,
            // The lanes are counted on from the first tram's: the first runs aft, the next fore, turn about.
            Some(path) => Under::Lane { aft: (path - path / self.tram_every - 1) % 2 == 0 },
            None => Under::Cell(self.floor.cell_col(n).unwrap_or(0)),
        }
    }

    /// Whether the cell at `row` and `col` holds a home.
    pub fn is_home(&self, row: usize, col: u64) -> bool {
        self.homes.get(row * self.cols as usize + col as usize).copied().unwrap_or(false)
    }

    /// The same floor with a home in every cell, so that a check sees the halls at the ring's ends filled too: on the shipped ring those
    /// lie beside the race track and the herds' grass.
    #[cfg(test)]
    pub(crate) fn all_homes(mut self) -> Self {
        self.homes.fill(true);
        self
    }

    /// The strip's two rows of cells: the fore one's and the aft one's.
    pub fn rows_of(strip: usize) -> [usize; 2] {
        [strip * 2, strip * 2 + 1]
    }

    /// The plane's x of a row's fore edge.
    pub fn row_x(&self, row: usize) -> f64 {
        self.row_x.get(row).copied().unwrap_or(0.0)
    }

    /// A cell's size along the ring and round it, metres.
    pub fn cell_m(&self) -> (f64, f64) {
        self.cell
    }

    /// The hall `x` is in, and the strip.
    pub fn hall_at(&self, x: f64) -> Option<usize> {
        self.halls.iter().position(|h| (h[0]..=h[1]).contains(&x))
    }

    pub fn strip_at(&self, x: f64) -> Option<usize> {
        self.strips.iter().position(|s| (s[0]..=s[1]).contains(&x))
    }

    /// Whether a place is on this level at all: between its floor and the deck, and within the ring's ends.
    pub fn holds(&self, p: Vec3) -> bool {
        self.under_the_deck(p, (self.ceiling_y - self.y) as f32)
    }

    /// Whether somebody's eye at `p` is under the deck, no higher than `high` metres over this floor.
    pub fn under_the_deck(&self, p: Vec3, high: f32) -> bool {
        let (Some(a), Some(b)) = (self.halls.first(), self.halls.last()) else { return false };
        (a[0]..=b[1]).contains(&f64::from(p.x)) && (-2.0..high).contains(&(p.y - self.y as f32))
    }

    /// How many columns of cells there are round the ring.
    pub fn cols(&self) -> u64 {
        self.cols
    }

    /// The openings of a strip's fire wall on plate `n`. A home's yard has its door beside the joint after its cell, toward its
    /// own hall: the fore row's in the fore wall of the next cell, the aft row's, turned half round, in the aft wall of the one
    /// before. Where a tram stops the strip has the same doors with no home there: from the stop you come into both halls. A lane goes
    /// through whole, as wide as its path. With them the doors of the ship's own places that stand against the wall (`through`).
    pub fn openings(&self, strip: usize, side: Side, n: i64) -> Vec<Opening> {
        let [z0, z1] = self.floor.plate(n).z;
        let mut out = self.yard_openings(strip, side, n);
        out.extend(self.through.iter().filter(|t| t.strip == strip && t.side == side).map(|t| t.opening).filter(|o| o.z[0] >= z0 - 1e-6 && o.z[1] <= z1 + 1e-6));
        out.sort_by(|a, b| a.z[0].total_cmp(&b.z[0]));
        out
    }

    /// Those of them that lead between a hall and the strip's yard: behind a stop's own door stand the stop's own walls.
    pub(super) fn yard_openings(&self, strip: usize, side: Side, n: i64) -> Vec<Opening> {
        let [z0, z1] = self.floor.plate(n).z;
        let mut out = Vec::new();
        match self.under(n) {
            Under::Lane { .. } => out.push(Opening { z: [z0, z1], sill_m: 0.0, top_m: LANE_DOOR_M }),
            // The tram goes through under the deck, its floor's beams with it.
            Under::Tram => out.push(Opening { z: [z0, z1], sill_m: self.hung_y - TRAM_FLOOR_M - self.y, top_m: self.ceiling_y - self.y }),
            Under::Cell(_) => {
                let row = Self::rows_of(strip)[usize::from(side == Side::Aft)];
                let whose = if side == Side::Fore { self.cell_before(n) } else { self.cell_after(n) };
                let a_tram_stops = || self.through.iter().any(|t| t.strip == strip && (z0..z1).contains(&t.opening.z[0]));
                let to_the_town = || side == Side::Aft && strip + 1 == self.middle_hall && self.town_doors.contains(&self.floor.nearest(n));
                if self.is_home(row, whose) || a_tram_stops() || to_the_town() {
                    let z = if side == Side::Fore { [z0 + PIER_M, z0 + PIER_M + self.door_m.0] } else { [z1 - PIER_M - self.door_m.0, z1 - PIER_M] };
                    out.push(Opening { z, sill_m: 0.0, top_m: self.door_m.1 });
                }
            }
        }
        out
    }

    /// The column of the nearest cell before plate `n` round the ring, and after it: over an avenue if there is one.
    fn cell_before(&self, n: i64) -> u64 {
        self.floor.cell_col(n - 1).or_else(|| self.floor.cell_col(n - 2)).unwrap_or(0)
    }

    fn cell_after(&self, n: i64) -> u64 {
        self.floor.cell_col(n + 1).or_else(|| self.floor.cell_col(n + 2)).unwrap_or(0)
    }

    /// A fire wall's middle, x.
    pub fn wall_x(&self, strip: usize, side: Side) -> f64 {
        let half = self.fire_wall_m * 0.5;
        let s = self.strips[strip];
        if side == Side::Fore { s[0] + half } else { s[1] - half }
    }

    /// The fire walls within `reach` metres of `p`, as what stops a body: each plate's wall between its openings, and the wall
    /// over them.
    pub fn walls_near(&self, p: Vec3, reach: f32) -> Vec<WallSegment> {
        let mut out = Vec::new();
        let (from, to) = (self.floor.plate_at(f64::from(p.z - reach)), self.floor.plate_at(f64::from(p.z + reach)));
        for strip in 0..self.strips.len() {
            for side in [Side::Fore, Side::Aft] {
                let x = self.wall_x(strip, side) as f32;
                if (x - p.x).abs() > reach {
                    continue;
                }
                for n in from..=to {
                    let [z0, z1] = self.floor.plate(n).z;
                    let mut wall = |z: [f64; 2], y: [f64; 2], kind: SegmentKind| {
                        if z[1] - z[0] > 1e-3 && y[1] - y[0] > 1e-3 {
                            out.push(WallSegment {
                                a: (x, z[0] as f32),
                                b: (x, z[1] as f32),
                                half_thickness: (self.fire_wall_m * 0.5) as f32,
                                y0: (self.y + y[0]) as f32,
                                y1: (self.y + y[1]) as f32,
                                kind,
                            });
                        }
                    };
                    let high = self.ceiling_y - self.y;
                    let mut at = z0;
                    for o in self.openings(strip, side, n) {
                        wall([at, o.z[0]], [0.0, high], SegmentKind::Wall);
                        wall(o.z, [0.0, o.sill_m], SegmentKind::Wall);
                        wall(o.z, [o.top_m, high], SegmentKind::Lintel);
                        at = o.z[1];
                    }
                    wall([at, z1], [0.0, high], SegmentKind::Wall);
                }
            }
        }
        out
    }

    /// Where the rings of `plan` end: what closes a ring's ends is the plan's, and what stops a walker there is the same faces.
    pub fn close_ends(&mut self, plan: &ShipPlan) {
        const CLOSES: [&str; 4] = ["edge_wall", "edge_wall_shield", "end_cap", "end_cap_shield"];
        for ring in &plan.rings {
            let mut ends = [false, true].map(|aft| {
                let x = if aft { ring.x1 } else { ring.x0 };
                RingEnd { under_m: x, over_m: x, aft }
            });
            for part in plan.parts.iter().filter(|p| CLOSES.contains(&p.role) && p.id.strip_prefix(ring.id.as_str()).is_some_and(|rest| rest.starts_with('.'))) {
                let Shape::Ring { x0, x1, r_in, r_out } = part.shape else { continue };
                let aft = x0 + x1 > ring.x0 + ring.x1;
                let end = &mut ends[usize::from(aft)];
                let face = |was: f64| if aft { was.min(x0) } else { was.max(x1) };
                // A glazed front is steel below the grass alone: up there the glass stands at the ring's very end.
                if r_out > ring.radius_m {
                    end.under_m = face(end.under_m);
                }
                if r_in < ring.radius_m - 1e-6 {
                    end.over_m = face(end.over_m);
                }
            }
            self.ends.extend(ends.map(|e| RingEnd { under_m: e.under_m - self.floor.origin_x, over_m: e.over_m - self.floor.origin_x, ..e }));
        }
    }

    /// The ends of the rings within `reach` metres of `p`, on this floor and up on the grass, as what stops a body: past them is nothing
    /// to stand on. Each runs along the ring as far as the reach goes.
    pub fn ends_near(&self, p: Vec3, reach: f32) -> Vec<WallSegment> {
        let levels = self.ends.iter().flat_map(|e| [(e.under_m, e.aft, self.y as f32, END_MIDDLE_M), (e.over_m, e.aft, END_MIDDLE_M, END_HIGH_M)]);
        levels
            .filter(|(x, ..)| (*x as f32 - p.x).abs() < reach)
            .map(|(x, aft, y0, y1)| {
                let x = x as f32 + if aft { END_HALF_M } else { -END_HALF_M };
                WallSegment { a: (x, p.z - reach), b: (x, p.z + reach), half_thickness: END_HALF_M, y0, y1, kind: SegmentKind::Wall }
            })
            .collect()
    }

    /// The homes' pods within `reach` metres of `p`, each as its row, its plate and the corner of its cell, ship metres.
    pub fn pods_near(&self, p: Vec3, reach: f64) -> Vec<(usize, i64, Vec3)> {
        let mut out = Vec::new();
        let (x, z) = (f64::from(p.x), f64::from(p.z));
        let (from, to) = (self.floor.plate_at(z - reach), self.floor.plate_at(z + reach));
        for n in from..=to {
            let Under::Cell(col) = self.under(n) else { continue };
            for (row, &x0) in self.row_x.iter().enumerate() {
                if x0 + self.cell.0 < x - reach || x0 > x + reach || !self.is_home(row, col) {
                    continue;
                }
                out.push((row, n, Vec3::new(x0 as f32, self.y as f32, self.floor.plate(n).z[0] as f32)));
            }
        }
        out
    }

    /// The cell that plate `n` is in `row`, as its plot's key: its address is a word for a sign.
    pub fn key(&self, row: usize, n: i64) -> Option<PlotKey> {
        Some(PlotKey::at(0, row as u64, self.floor.cell_col(n)?, self.cols))
    }

    /// The doors of the ship's own places down here that stand against a fire wall (a town station's), which the wall opens for:
    /// each place says where its door is, and nobody says it twice.
    pub fn open_for(&mut self, zones: &[ShipZone]) {
        let mut through = Vec::new();
        for zone in zones.iter().filter(|z| (f64::from(z.origin.1) - self.y).abs() < 0.1) {
            for w in zone.body.walls.iter().filter(|w| (w.a.0 - w.b.0).abs() < 0.01) {
                let x = f64::from(zone.origin.0 + w.a.0);
                let on = if w.b.1 > w.a.1 { 1.0 } else { -1.0 };
                for o in w.openings.iter().filter(|o| o.kind == OpeningKind::Door && o.sill < 0.1) {
                    let (a, b) = (w.a.1 + on * o.at, w.a.1 + on * (o.at + o.width));
                    let z = [f64::from(zone.origin.2 + a.min(b)), f64::from(zone.origin.2 + a.max(b))];
                    for strip in 0..self.strips.len() {
                        for side in [Side::Fore, Side::Aft] {
                            if (self.wall_x(strip, side) - x).abs() < AGAINST_M {
                                through.push(Through { strip, side, opening: Opening { z, sill_m: 0.0, top_m: f64::from(o.height) } });
                            }
                        }
                    }
                }
            }
        }
        self.through = through;
    }
}

impl ShipStructure {
    /// Where zone `zi`, a place on the lowest floor (a home's pod, the foot of a tram stop), is open to the floor round it: every
    /// stretch of its edges its design leaves open, since there you step out into a yard or a hall, which are no zones.
    pub fn lowest_floor_cuts(&self, zi: usize) -> Vec<ShellCut> {
        let Some((z, low)) = self.zones.get(zi).zip(self.lowest.as_ref()) else { return Vec::new() };
        if (f64::from(z.origin.1) - low.y).abs() > 0.1 {
            return Vec::new();
        }
        let open = z.body.open_shell.iter().filter(|s| s.height <= crate::wall_collision::STEP_UP_M);
        let on = open.filter_map(|s| s.on_edge(z.body.width, z.body.depth));
        on.map(|(edge, from, to)| ShellCut { edge, at: from, width: to - from, base: 0.0, height: z.body.height }).collect()
    }
}
